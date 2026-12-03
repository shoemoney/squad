//! Resolve exact committed artifacts inside the authoritative transaction.
use super::*;
use rusqlite::{Connection, OptionalExtension};
use squad_protocol::followup::*;
pub struct Resolved {
    pub patch_validation: Option<PatchValidation>,
    pub input: UserMessageInput,
    pub parsed: Option<ParsedInput>,
    pub grill: Option<GrillSetup>,
}
pub fn resolve(
    db: &Connection,
    id: EventId,
    mut source: SavedFollowup,
    roster: &[MemberNick],
    bindings: &BTreeMap<String, ExecutorBinding>,
) -> Result<Resolved> {
    if source.participants.is_empty()
        || source.participants.iter().any(|n| !roster.contains(n))
        || source
            .participants
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            != source.participants.len()
    {
        return Err(StoreError::Domain(
            ErrorCode::UNKNOWN_RECIPIENT,
            "Choose current room members, or leave",
        ));
    }
    let mut payloads = BTreeMap::new();
    if source.final_entries.len() + source.findings.len() > 256 {
        return Err(StoreError::Domain(
            ErrorCode::INVALID_REFERENCE,
            "Too many saved steps; start a new chain from the current plan",
        ));
    }
    let floor = squad_store::events::boundaries(db)?.replay_floor;
    for event in std::iter::once(source.question)
        .chain(source.plan)
        .chain(source.final_entries.iter().copied())
        .chain(source.findings.iter().copied())
    {
        if let Some(saved) = squad_store::events::by_id(db, event)? {
            let superseded: bool = db.query_row(
                "SELECT EXISTS(SELECT 1 FROM superseded WHERE superseded_event_id=?)",
                [event.to_string()],
                |r| r.get(0),
            )?;
            if superseded || floor.is_some_and(|floor| saved.commit.seq <= floor) {
                return Err(StoreError::Domain(
                    ErrorCode::INVALID_REFERENCE,
                    "Saved material was cleared or replaced. Choose a current result or leave",
                ));
            }
            payloads.insert(event, saved.content);
        }
    }
    let mut ctx = snapshot(db, roster.to_vec())?;
    if source.mode == FollowupMode::RepeatOriginal {
        ctx.roster = source.participants.clone();
    }
    if source.mode == FollowupMode::Ask
        && source
            .leader
            .as_ref()
            .is_none_or(|n| !source.participants.contains(n))
    {
        return Err(StoreError::Domain(
            ErrorCode::UNKNOWN_RECIPIENT,
            "The champion is not seated. Choose models, discuss the saved plan with @member, or leave",
        ));
    }
    // Manual retry must also leave a member whose Patch just exhausted repair.
    if source.mode == FollowupMode::Patch {
        let failed: Option<String> = db.query_row(
            "SELECT CASE WHEN status='failed' THEN target END FROM work WHERE json_extract(scheduling_meta,'$.patchValidation') IS NOT NULL ORDER BY rowid DESC LIMIT 1",
            [], |r| r.get::<_, Option<String>>(0),
        ).optional()?.flatten();
        if source
            .leader
            .as_ref()
            .is_some_and(|n| failed.as_deref() == Some(n.as_str()))
            && let Some(next) = roster
                .iter()
                .find(|n| failed.as_deref() != Some(n.as_str()))
        {
            source.leader = Some(next.clone());
            if !source.participants.contains(next) {
                source.participants.push(next.clone());
            }
        }
    }
    let content = resolve_saved_followup(&source, |event| payloads.get(&event).cloned())
        .map_err(|e| StoreError::DomainOwned(ErrorCode::INVALID_REFERENCE, e))?;
    let patch_validation = (source.mode == FollowupMode::Patch).then(|| PatchValidation {
        finding_ids: content
            .findings
            .iter()
            .filter_map(|row| {
                let row: serde_json::Value = serde_json::from_str(row).ok()?;
                (row["status"] != "fixed")
                    .then(|| row["id"].as_str().map(str::to_owned))
                    .flatten()
            })
            .collect(),
    });
    // Forge must retain an excerpt of every final entry. Its existing per-entry
    // summaries are checked by the same authoritative quote as the other inputs.
    let material = if source.summary && source.mode != FollowupMode::Forge {
        let smallest = source
            .participants
            .iter()
            .map(|n| n.as_str())
            .chain(std::iter::once("judge"))
            .filter_map(|nick| bindings.get(nick))
            .map(|binding| {
                db.query_row(
                    "SELECT context_length FROM catalog WHERE slug=?",
                    [binding.model.as_str()],
                    |r| r.get::<_, i64>(0),
                )
            })
            .collect::<rusqlite::Result<Vec<_>>>()?
            .into_iter()
            .min()
            .unwrap_or(131_072);
        content.context_summary(source.mode, (smallest / 32).clamp(512, 8192) as usize)
    } else {
        content.material(source.mode, source.summary)
    };
    if source.summary
        && let Some(validation) = &patch_validation
    {
        for id in &validation.finding_ids {
            let field = format!("\"id\":{}", serde_json::to_string(id)?);
            if !material.contains(&field) {
                return Err(StoreError::Domain(
                    ErrorCode::CONTEXT_TOO_LARGE,
                    "The summary cannot carry every required finding ID. Choose larger-context models or edit the brief.",
                ));
            }
        }
    }
    let leader = source
        .leader
        .as_ref()
        .filter(|n| source.participants.contains(n))
        .or_else(|| source.participants.first())
        .ok_or(StoreError::Unavailable)?;
    let selectors = source
        .participants
        .iter()
        .map(|n| format!("@{n}"))
        .collect::<Vec<_>>()
        .join(" ");
    let tournament = if source.mode == FollowupMode::TournamentRematch {
        let original = match payloads.get(&source.question) {
            Some(EnvelopePayload::TournamentSetup(s)) => Some(s.contest_id),
            Some(EnvelopePayload::UserMessage(m)) => m.contest_id,
            _ => None,
        };
        squad_store::events::page(db, None, usize::MAX)?
            .into_iter()
            .find_map(|e| match e.content {
                EnvelopePayload::TournamentSetup(s) if Some(s.contest_id) == original => Some(s),
                _ => None,
            })
    } else {
        None
    };
    let command = match source.mode {
        FollowupMode::BlowItUp => format!("{selectors} $blow_it_up saved-plan"),
        FollowupMode::NegativeNancy => format!("{selectors} $negative_nancy saved-plan --rounds 3"),
        FollowupMode::Forge => format!("{selectors} $forge saved-plan"),
        FollowupMode::Prd => format!("{selectors} $bass_ackwards_prd saved-plan"),
        FollowupMode::Patch | FollowupMode::Ask => format!("@{leader} saved-plan"),
        FollowupMode::Grill => String::new(),
        FollowupMode::TournamentRematch => format!(
            "{selectors} {} $tournament saved-question",
            if tournament
                .as_ref()
                .is_some_and(|s| s.jury == TournamentJury::Peers)
            {
                "@peers"
            } else {
                ""
            }
        ),
        FollowupMode::DebateRematch => format!(
            "@all {} $debate saved-question",
            roster
                .iter()
                .filter(|n| !source.participants.contains(n))
                .map(|n| format!("-{n}"))
                .collect::<Vec<_>>()
                .join(" ")
        ),
        FollowupMode::RepeatOriginal => String::new(),
    };
    let input = UserMessageInput {
        message_id: id.to_string().parse().expect("same UUID"),
        text: Text::new(format!(
            "{}{}",
            SAVED_FOLLOWUP_PREFIX,
            serde_json::to_string(&source)?
        ))
        .map_err(|_| StoreError::Unavailable)?,
        quote: None,
        reply_to: None,
        tournament_entry_tokens: tournament.as_ref().and_then(|s| s.entry_tokens),
    };
    if source.mode == FollowupMode::Grill {
        let plan_id = source.plan.ok_or(StoreError::Domain(
            ErrorCode::INVALID_REFERENCE,
            "Choose a final plan",
        ))?;
        let source_event =
            squad_store::events::by_id(db, plan_id)?.ok_or(StoreError::Unavailable)?;
        let message = match &source_event.content {
            EnvelopePayload::TournamentEntry(e) => e.generation.message_id,
            EnvelopePayload::DebateTurn(e) => e.generation.message_id,
            EnvelopePayload::MessageFinal(e) => e.completed.generation.message_id,
            _ => plan_id.to_string().parse().expect("same UUID"),
        };
        return Ok(Resolved {
            patch_validation,
            input,
            parsed: None,
            grill: Some(GrillSetup {
                contest_id: id.to_string().parse().expect("same UUID"),
                leader: leader.clone(),
                grillers: source
                    .participants
                    .iter()
                    .filter(|n| *n != leader)
                    .cloned()
                    .collect(),
                source_message_id: message,
                initial_plan: material,
                focus: "Cross-examine the current saved plan against its original question".into(),
                total_rounds: u32::from(
                    ctx.vars
                        .get(&VariableName::GrillRounds)
                        .copied()
                        .unwrap_or(VariableName::GrillRounds.spec().default),
                ),
            }),
        });
    }
    if source.mode == FollowupMode::RepeatOriginal {
        if let Some(setup) = payloads.get(&source.question).and_then(stored_script_setup) {
            let stub = if setup.kind == ContestKind::Rank {
                "saved-goal\n--\none\ntwo\nthree"
            } else {
                "saved-goal"
            };
            let mut parsed = parse(
                &format!("{selectors} ${} {stub}", setup.kind.as_str()),
                &Default::default(),
                &ctx,
            )
            .map_err(|e| StoreError::DomainOwned(e.code, e.message))?;
            let missing = || {
                StoreError::Domain(
                    ErrorCode::INVALID_REFERENCE,
                    "The original task fields are unavailable. Choose another saved result or leave",
                )
            };
            let required = |key: &str| {
                setup
                    .settings
                    .get(key)
                    .and_then(|v| v.as_str())
                    .map(str::to_owned)
                    .ok_or_else(missing)
            };
            let optional = |key: &str| {
                setup
                    .settings
                    .get(key)
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.trim().is_empty())
                    .map(str::to_owned)
            };
            let rounds = || {
                setup
                    .settings
                    .get("rounds")
                    .and_then(|v| v.as_u64())
                    .and_then(|n| u8::try_from(n).ok())
                    .ok_or_else(missing)
            };
            let list = |key: &str, field: &str| -> Result<Vec<String>> {
                setup
                    .settings
                    .get(key)
                    .and_then(|v| v.as_array())
                    .ok_or_else(missing)?
                    .iter()
                    .map(|v| {
                        v.as_str()
                            .or_else(|| v.get(field).and_then(|v| v.as_str()))
                            .map(str::to_owned)
                            .ok_or_else(missing)
                    })
                    .collect()
            };
            match &mut parsed {
                ParsedInput::NegativeNancy {
                    source: target,
                    scope,
                    rounds: count,
                    author,
                    ..
                } => {
                    *target = parser::PlanSource::Pasted {
                        text: required("target")?,
                    };
                    *scope = optional("scope");
                    *count = rounds()?;
                    *author = source.leader.clone();
                }
                ParsedInput::BlowItUp {
                    source: target,
                    scope,
                    ..
                } => {
                    *target = parser::PlanSource::Pasted {
                        text: required("target")?,
                    };
                    *scope = optional("scope");
                }
                ParsedInput::BassAckwardsPrd {
                    end_result, today, ..
                } => {
                    *end_result = required("endResult")?;
                    *today = optional("today");
                }
                ParsedInput::Forge {
                    brief, constraints, ..
                } => {
                    *brief = required("brief")?;
                    *constraints = optional("constraints");
                }
                ParsedInput::Forecast {
                    question,
                    background,
                    ..
                } => {
                    *question = required("question")?;
                    *background = optional("background");
                }
                ParsedInput::Decide {
                    decision, options, ..
                } => {
                    *decision = required("decision")?;
                    *options = list("options", "name")?;
                }
                ParsedInput::Rank {
                    criterion, items, ..
                } => {
                    *criterion = required("criterion")?;
                    *items = list("items", "text")?;
                }
                ParsedInput::Readback {
                    source,
                    rounds: count,
                    ..
                } => {
                    *source = parser::PlanSource::Pasted {
                        text: required("spec")?,
                    };
                    *count = rounds()?;
                }
                ParsedInput::Negotiate {
                    our_side,
                    counterpart,
                    rounds: count,
                    ..
                } => {
                    *our_side = required("ourSide")?;
                    *counterpart = optional("counterpart");
                    *count = rounds()?;
                }
                _ => return Err(missing()),
            }
            return Ok(Resolved {
                patch_validation,
                input,
                parsed: Some(parsed),
                grill: None,
            });
        }
        let Some(EnvelopePayload::UserMessage(original)) = payloads.get(&source.question) else {
            return Err(StoreError::Domain(
                ErrorCode::INVALID_REFERENCE,
                "The original admitted question is unavailable",
            ));
        };
        if let Some(raw) = original
            .input
            .text
            .as_str()
            .strip_prefix(SAVED_FOLLOWUP_PREFIX)
        {
            let mut admitted: SavedFollowup = serde_json::from_str(raw)?;
            if admitted.mode == FollowupMode::RepeatOriginal && admitted.question == source.question
            {
                return Err(StoreError::Domain(
                    ErrorCode::INVALID_REFERENCE,
                    "The admitted retry material refers to itself. Choose another result or leave",
                ));
            }
            admitted.participants = source.participants;
            admitted.leader = source.leader;
            return resolve(db, id, admitted, roster, bindings);
        }
        let meta = parser::SubmissionMeta {
            quote: original.input.quote.clone().unwrap_or_default(),
            reply_to: original.input.reply_to.clone().unwrap_or_default(),
        };
        let parsed = parse(original.input.text.as_str(), &meta, &ctx)
            .map_err(|e| StoreError::DomainOwned(e.code, e.message))?;
        return Ok(Resolved {
            patch_validation,
            input,
            parsed: Some(parsed),
            grill: None,
        });
    }
    let mut parsed = parse(&command, &Default::default(), &ctx)
        .map_err(|e| StoreError::DomainOwned(e.code, e.message))?;
    match &mut parsed {
        ParsedInput::BlowItUp { source, .. } => {
            *source = parser::PlanSource::Pasted { text: material }
        }
        ParsedInput::NegativeNancy { source, author, .. } => {
            *source = parser::PlanSource::Pasted { text: material };
            *author = Some(leader.clone());
        }
        ParsedInput::Forge { brief, .. } => *brief = material,
        ParsedInput::BassAckwardsPrd {
            end_result, today, ..
        } => {
            *end_result = material;
            if let Some(EnvelopePayload::BassAckwardsPrdSetup(setup)) =
                payloads.get(&source.question)
            {
                *today = setup
                    .settings
                    .get("today")
                    .and_then(|v| v.as_str())
                    .map(str::to_owned);
            }
        }
        ParsedInput::Message { body, .. } => *body = material,
        ParsedInput::Tournament { prompt, .. } => *prompt = content.question,
        ParsedInput::QuestionFirst { question, .. } => *question = content.question,
        _ => {
            return Err(StoreError::Domain(
                ErrorCode::INVALID_COMMAND,
                "Choose a supported saved-result follow-up",
            ));
        }
    }
    Ok(Resolved {
        patch_validation,
        input,
        parsed: Some(parsed),
        grill: None,
    })
}
