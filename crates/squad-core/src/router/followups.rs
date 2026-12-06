//! Resolve exact committed artifacts inside the authoritative transaction.
use super::*;
use rusqlite::{Connection, OptionalExtension};
use squad_protocol::followup::*;
pub struct Resolved {
    pub patch_validation: Option<PatchValidation>,
    /// Visible output allowance sized to the Patch's saved material.
    pub patch_visible_tokens: Option<u32>,
    /// Visible output allowance of the closing final-PRD write.
    pub final_write_visible_tokens: Option<u32>,
    pub input: UserMessageInput,
    pub parsed: Option<ParsedInput>,
    pub grill: Option<GrillSetup>,
}
/// Recover the canonical PRD source before either quoting or admitting a retry.
/// Other modes retain their existing replay paths.
pub fn normalize_prd_source(
    db: &Connection,
    source: SavedFollowup,
    roster: &[MemberNick],
) -> Result<SavedFollowup> {
    fn normalize(db: &Connection, mut source: SavedFollowup, depth: u8) -> Result<SavedFollowup> {
        if source.mode != FollowupMode::RepeatOriginal {
            return Ok(source);
        }
        if depth >= 32 {
            return Err(StoreError::Domain(
                ErrorCode::INVALID_REFERENCE,
                "Saved PRD retries form a cycle. Choose another result or leave",
            ));
        }
        let Some(event) = squad_store::events::by_id(db, source.question)? else {
            return Ok(source);
        };
        current_saved_event(db, &event)?;
        let saved = match &event.content {
            EnvelopePayload::BassAckwardsPrdSetup(setup) => {
                source.mode = FollowupMode::Prd;
                setup
                    .settings
                    .get("savedFollowup")
                    .cloned()
                    .map(serde_json::from_value::<SavedFollowup>)
                    .transpose()?
            }
            EnvelopePayload::UserMessage(message) => {
                if let Some(raw) = message
                    .input
                    .text
                    .as_str()
                    .strip_prefix(SAVED_FOLLOWUP_PREFIX)
                {
                    Some(serde_json::from_str::<SavedFollowup>(raw)?)
                } else {
                    if prd_fields(db, &event.content, &source.participants)?.is_some() {
                        source.mode = FollowupMode::Prd;
                    }
                    None
                }
            }
            _ => None,
        };
        if let Some(saved) = saved {
            let mut saved = normalize(db, saved, depth + 1)?;
            if saved.mode == FollowupMode::Prd {
                saved.participants = source.participants;
                saved.leader = source.leader;
                saved.summary |= source.summary;
                saved.prd_staged |= source.prd_staged;
                saved.prd_free_roster |= source.prd_free_roster;
                return Ok(saved);
            }
        }
        Ok(source)
    }
    if source.mode == FollowupMode::RepeatOriginal
        && source
            .participants
            .iter()
            .any(|nick| !roster.contains(nick))
    {
        return Err(StoreError::Domain(
            ErrorCode::UNKNOWN_RECIPIENT,
            "Choose current room members, or leave",
        ));
    }
    normalize(db, source, 0)
}

fn current_saved_event(db: &Connection, event: &CommittedEnvelope) -> Result<()> {
    let floor = squad_store::events::boundaries(db)?.replay_floor;
    let superseded: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM superseded WHERE superseded_event_id=?)",
        [event.base.id.to_string()],
        |row| row.get(0),
    )?;
    if superseded || floor.is_some_and(|floor| event.commit.seq <= floor) {
        return Err(StoreError::Domain(
            ErrorCode::INVALID_REFERENCE,
            "Saved material was cleared or replaced. Choose a current result or leave",
        ));
    }
    Ok(())
}

/// Read historical binding identities, including older sessions without retry metadata.
/// A new roster binding is eligible even when it reuses an exhausted member's nick.
pub(super) fn failed_patch_models(
    db: &Connection,
    source: &SavedFollowup,
) -> Result<std::collections::BTreeSet<String>> {
    let mut query = db.prepare("SELECT e.payload,json_extract(w.scheduling_meta,'$.binding.model'),w.error_json FROM work w JOIN events e ON e.id=w.trigger_event_id WHERE w.status='failed' AND json_extract(w.scheduling_meta,'$.patchValidation') IS NOT NULL")?;
    let rows = query.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, Option<String>>(2)?,
        ))
    })?;
    let mut failed = std::collections::BTreeSet::new();
    for row in rows {
        let (raw, model, error) = row?;
        if error
            .as_deref()
            .map(serde_json::from_str::<ErrorPayload>)
            .transpose()?
            .as_ref()
            .is_some_and(squad_protocol::free_quota::is_allowance_refusal)
        {
            continue;
        }
        let message: UserMessage = serde_json::from_str(&raw)?;
        if saved_followup_source(message.input.text.as_str())
            .is_some_and(|previous| source.same_patch_material(&previous))
        {
            failed.insert(model);
        }
    }
    Ok(failed)
}

struct PrdFields {
    goal: String,
    today: Option<String>,
    updates: Vec<VariableUpdate>,
}

fn prd_fields(
    db: &Connection,
    payload: &EnvelopePayload,
    participants: &[MemberNick],
) -> Result<Option<PrdFields>> {
    match payload {
        EnvelopePayload::BassAckwardsPrdSetup(setup) => {
            let goal = setup
                .settings
                .get("endResult")
                .and_then(|value| value.as_str())
                .ok_or(StoreError::Domain(
                    ErrorCode::INVALID_REFERENCE,
                    "The original PRD goal is unavailable. Choose another result or leave",
                ))?;
            let today = setup
                .settings
                .get("today")
                .and_then(|value| value.as_str())
                .filter(|text| !text.trim().is_empty())
                .map(str::to_owned);
            let updates = setup
                .settings
                .get("variableUpdates")
                .cloned()
                .map(serde_json::from_value::<Vec<VariableUpdate>>)
                .transpose()
                .map_err(|_| {
                    StoreError::Domain(
                        ErrorCode::INVALID_REFERENCE,
                        "The original PRD settings are damaged. Choose another result or leave",
                    )
                })?
                .unwrap_or_default();
            if updates.iter().any(|update| {
                !squad_protocol::envelopes::variable_value(&update.name, update.value)
            }) {
                return Err(StoreError::Domain(
                    ErrorCode::INVALID_REFERENCE,
                    "The original PRD settings are damaged. Choose another result or leave",
                ));
            }
            Ok(Some(PrdFields {
                goal: goal.to_owned(),
                today,
                updates,
            }))
        }
        EnvelopePayload::UserMessage(message)
            if !message
                .input
                .text
                .as_str()
                .starts_with(SAVED_FOLLOWUP_PREFIX) =>
        {
            // Native material is authoritative even when the control message
            // contains only a placeholder, or its old member names disappeared.
            if let Some(contest) = message.contest_id {
                let setup_id:Option<String>=db.query_row("SELECT id FROM events WHERE kind='bass_ackwards_prd.setup' AND json_extract(payload,'$.contestId')=? ORDER BY seq LIMIT 1",[contest.to_string()],|row|row.get(0)).optional()?;
                if let Some(setup_id) = setup_id {
                    let event = squad_store::events::by_id(
                        db,
                        setup_id.parse().map_err(|_| StoreError::Unavailable)?,
                    )?
                    .ok_or(StoreError::Unavailable)?;
                    current_saved_event(db, &event)?;
                    return prd_fields(db, &event.content, participants);
                }
            }
            // This context is only for extracting fields from a trusted stored
            // command. The new dispatch roster is validated separately above.
            let mut ctx = snapshot(db, participants.to_vec())?;
            if let Ok(tokens) = parser::lexer::tokenize(message.input.text.as_str()) {
                for token in tokens {
                    if let parser::lexer::TokenKind::Mention(nick)
                    | parser::lexer::TokenKind::Exclusion(nick) = token.kind
                        && let Ok(nick) = nick.parse::<MemberNick>()
                        && !ctx.roster.contains(&nick)
                    {
                        ctx.roster.push(nick);
                    }
                }
            }
            let meta = parser::SubmissionMeta {
                quote: message.input.quote.clone().unwrap_or_default(),
                reply_to: message.input.reply_to.clone().unwrap_or_default(),
            };
            Ok(match parse(message.input.text.as_str(), &meta, &ctx).ok() {
                Some(ParsedInput::BassAckwardsPrd {
                    end_result,
                    today,
                    input,
                    ..
                }) => Some(PrdFields {
                    goal: end_result,
                    today,
                    updates: input.variable_updates,
                }),
                _ => None,
            })
        }
        _ => Ok(None),
    }
}

fn saved_material(
    db: &Connection,
    source: &SavedFollowup,
    bindings: &BTreeMap<String, ExecutorBinding>,
    content: &FollowupContent,
    bare_prd_goal: Option<&str>,
) -> Result<String> {
    // Forge's per-entry summaries retain every requested final entry. The
    // authoritative quote checks their combined size rather than dropping entries.
    if source.mode == FollowupMode::Forge {
        return Ok(content.material(source.mode, source.summary));
    }
    let staged = source.mode == FollowupMode::Prd && source.prd_staged;
    if !source.summary && !staged {
        return Ok(bare_prd_goal
            .map(str::to_owned)
            .unwrap_or_else(|| content.material(source.mode, false)));
    }
    let smallest = source
        .participants
        .iter()
        .map(|nick| nick.as_str())
        .chain(std::iter::once("judge"))
        .filter_map(|nick| bindings.get(nick))
        .map(|binding| {
            db.query_row(
                "SELECT context_length FROM catalog WHERE slug=?",
                [binding.model.as_str()],
                |row| row.get::<_, i64>(0),
            )
        })
        .collect::<rusqlite::Result<Vec<_>>>()?
        .into_iter()
        .min()
        .unwrap_or(131_072);
    let byte_budget = squad_protocol::followup::context_summary_byte_budget(smallest);
    let prefix = if staged {
        "[Staged PRD: smaller documents generated in separate stages; partial source coverage.]\n"
    } else {
        ""
    };
    let direct = bare_prd_goal.map(|goal| FollowupContent {
        question: goal.to_owned(),
        plan: String::new(),
        final_entries: vec![],
        findings: vec![],
    });
    let content = direct.as_ref().unwrap_or(content);
    Ok(format!(
        "{prefix}{}",
        content.context_summary(source.mode, byte_budget.saturating_sub(prefix.len()))
    ))
}

pub fn resolve(
    db: &Connection,
    id: EventId,
    source: SavedFollowup,
    roster: &[MemberNick],
    bindings: &BTreeMap<String, ExecutorBinding>,
) -> Result<Resolved> {
    let mut source = normalize_prd_source(db, source, roster)?;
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
    if source.mode == FollowupMode::Patch {
        let failed = failed_patch_models(db, &source)?;
        let available = |nick: &&MemberNick| {
            bindings
                .get(nick.as_str())
                .is_some_and(|binding| !failed.contains(binding.model.as_str()))
        };
        if source.leader.as_ref().filter(available).is_none() {
            let next = roster.iter().find(available).ok_or_else(|| {
                let mut error = super::error(ErrorCode::MODEL_UNAVAILABLE,
                    "Every current Patch author has failed for this saved material. Choose different models, keep the saved result, or leave.");
                error.recovery = Some(RecoveryDecision {
                    options: vec![
                        RecoveryOption { entry_tokens: None, key: "m".into(), label: "Choose different models".into(), selected: true, action: RecoveryAction::Models, draft: None },
                        RecoveryOption { entry_tokens: None, key: "e".into(), label: "Edit a fresh brief; keep the saved result".into(), selected: false, action: RecoveryAction::Edit, draft: Some(source.mode.editor_prefix().into()) },
                        RecoveryOption { entry_tokens: None, key: "q".into(), label: "Back to the saved result".into(), selected: false, action: RecoveryAction::Cancel, draft: None },
                    ], details: serde_json::json!({"failedModels": failed}),
                });
                StoreError::Refusal(Box::new(error))
            })?;
            source.leader = Some(next.clone());
            source.participants = vec![next.clone()];
        }
    }
    let content = resolve_saved_followup(&source, |event| payloads.get(&event).cloned())
        .map_err(|e| StoreError::DomainOwned(ErrorCode::INVALID_REFERENCE, e))?;
    let patch_validation = (source.mode == FollowupMode::Patch).then(|| PatchValidation {
        source_words: squad_protocol::followup::plan_words(&content.plan),
        source_sections: squad_protocol::followup::plan_sections(&content.plan),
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
    let prd = if source.mode == FollowupMode::Prd {
        payloads
            .get(&source.question)
            .map(|payload| prd_fields(db, payload, &source.participants))
            .transpose()?
            .flatten()
    } else {
        None
    };
    let bare_prd_goal = if source.mode == FollowupMode::Prd
        && source.plan.is_none()
        && source.findings.is_empty()
        && source.final_entries.is_empty()
    {
        prd.as_ref().map(|fields| fields.goal.as_str())
    } else {
        None
    };
    let material = saved_material(db, &source, bindings, &content, bare_prd_goal)?;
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
        FollowupMode::Patch | FollowupMode::Ask | FollowupMode::FinalWrite => {
            format!("@{leader} saved-plan")
        }
        FollowupMode::Grill => String::new(),
        FollowupMode::TournamentRematch => format!(
            "{selectors} {} $tournament saved-question",
            if tournament
                .as_ref()
                .is_some_and(|s| s.jury == TournamentJury::Peers)
            {
                "@peers"
            } else {
                "@judge"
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
            patch_visible_tokens: None,
            final_write_visible_tokens: None,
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
        if let Some(EnvelopePayload::CensusSetup(setup)) = payloads.get(&source.question) {
            let mut parsed = parse(
                &format!("{selectors} $census saved-plan"),
                &Default::default(),
                &ctx,
            )
            .map_err(|e| StoreError::DomainOwned(e.code, e.message))?;
            if let ParsedInput::Census { plan, passes, .. } = &mut parsed {
                *plan = parser::PlanSource::Pasted {
                    text: setup.plan.text.to_string(),
                };
                *passes = setup.passes;
            }
            return Ok(Resolved {
                patch_validation,
                patch_visible_tokens: None,
                final_write_visible_tokens: None,
                input,
                parsed: Some(parsed),
                grill: None,
            });
        }
        if let Some(setup) = payloads.get(&source.question).and_then(stored_script_setup) {
            let stub = if setup.kind == ContestKind::Trace {
                "saved-question\n--\nsaved-source"
            } else if setup.kind == ContestKind::Rank {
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
                ParsedInput::Debugging {
                    brief,
                    limits,
                    rounds: count,
                    ..
                } => {
                    *brief = required("brief")?;
                    *limits = optional("limits");
                    *count = rounds()?;
                }
                ParsedInput::Trace {
                    question, sources, ..
                } => {
                    *question = required("question")?;
                    *sources = list("sources", "text")?
                        .into_iter()
                        .map(|text| parser::TraceSource::Pasted { text })
                        .collect();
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
                patch_visible_tokens: None,
                final_write_visible_tokens: None,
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
            if admitted.mode == FollowupMode::Prd {
                admitted.summary |= source.summary;
                admitted.prd_staged |= source.prd_staged;
                admitted.prd_free_roster |= source.prd_free_roster;
            }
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
            patch_visible_tokens: None,
            final_write_visible_tokens: None,
            input,
            parsed: Some(parsed),
            grill: None,
        });
    }
    let mut patch_visible_tokens = None;
    let mut final_write_visible_tokens = None;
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
            end_result,
            today,
            input: conversation,
            ..
        } => {
            *end_result = material;
            if let Some(PrdFields {
                today: retained_today,
                mut updates,
                ..
            }) = prd
            {
                *today = retained_today;
                updates.append(&mut conversation.variable_updates);
                conversation.variable_updates = updates;
            }
        }
        ParsedInput::Message { body, .. } => {
            patch_visible_tokens = patch_validation
                .is_some()
                .then(|| constants::patch_visible_tokens(material.len() as u64));
            final_write_visible_tokens = (source.mode == FollowupMode::FinalWrite)
                .then(|| constants::final_write_visible_tokens(material.len() as u64));
            *body = material;
        }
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
        patch_visible_tokens,
        final_write_visible_tokens,
        input,
        parsed: Some(parsed),
        grill: None,
    })
}

/// The closing write runs on the judge's own model at the final-write effort,
/// seated in the leader's slot so the ordinary reply machinery carries it.
/// Quote, saved work and wire request all read the bindings this returns.
pub(super) fn final_write_bindings(
    bindings: &BTreeMap<String, ExecutorBinding>,
    author: &str,
) -> Result<BTreeMap<String, ExecutorBinding>> {
    let judge = bindings.get("judge").ok_or(StoreError::Domain(
        ErrorCode::CONFIG_INVALID,
        "Judge binding is unavailable",
    ))?;
    let mut seated = bindings.clone();
    seated.insert(
        author.to_owned(),
        ExecutorBinding {
            model: judge.model.clone(),
            effort: constants::FINAL_WRITE_EFFORT,
        },
    );
    Ok(seated)
}

/// A judge whose output limit leaves less than the floor after reasoning cannot
/// write a complete PRD: refuse before any price or paid call.
pub(super) fn ensure_final_write_funded(
    db: &rusqlite::Connection,
    seated: &BTreeMap<String, ExecutorBinding>,
    author: &str,
    visible: u32,
) -> Result<()> {
    let judge = seated.get(author).ok_or(StoreError::Unavailable)?;
    let funded = super::bounds::clamped_visible(db, judge, &WorkKind::Reply, visible)?;
    if funded < constants::FINAL_WRITE_FLOOR_VISIBLE_TOKENS {
        return Err(StoreError::DomainOwned(
            ErrorCode::MODEL_PARAMETER_UNSUPPORTED,
            format!(
                "The judge model ({}) can write at most {funded} tokens after its reasoning, less than the {} a complete final PRD needs.",
                judge.model,
                constants::FINAL_WRITE_FLOOR_VISIBLE_TOKENS
            ),
        ));
    }
    Ok(())
}

/// Price the one closing write: the judge's model at the sized allowance, every
/// permitted attempt at the worst case. Read-only, like `patch_quote`.
pub(super) fn final_write_quote(
    db: &rusqlite::Connection,
    id: EventId,
    source: SavedFollowup,
    roster: &[MemberNick],
    bindings: &BTreeMap<String, ExecutorBinding>,
    max: i64,
) -> Result<DebateEstimate> {
    let leader = source
        .leader
        .clone()
        .or_else(|| source.participants.first().cloned())
        .ok_or(StoreError::Unavailable)?;
    let seated = final_write_bindings(bindings, leader.as_str())?;
    let resolved = resolve(db, id, source, roster, &seated)?;
    let visible = resolved
        .final_write_visible_tokens
        .ok_or(StoreError::Unavailable)?;
    let Some(ParsedInput::Message { body, .. }) = &resolved.parsed else {
        return Err(StoreError::Unavailable);
    };
    ensure_final_write_funded(db, &seated, leader.as_str(), visible)?;
    let steps = [super::bounds::Step {
        kind: WorkKind::Reply,
        target: leader.to_string(),
        alternatives: vec![],
        template: constants::FINAL_WRITE_SYSTEM.len() as u64,
        schema: 0,
        data: (body.len() as u64).saturating_add(512),
        visible,
        calls: 1,
        attempts: u32::from(constants::attempt_limit(&WorkKind::Reply)),
        repair_extra: None,
    }];
    let priced = super::bounds::price(db, &seated, &steps)?;
    let likely = super::expected_cost::expected(db, &seated, &steps)?;
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let spend = squad_store::accounting::daily(db, &day)?;
    Ok(DebateEstimate {
        estimated_usd: likely,
        reserved_usd: priced.reserved_usd(),
        remaining_usd: max
            .saturating_sub(spend.spent_micros)
            .saturating_sub(spend.reserved_micros)
            .max(0) as f64
            / 1e6,
        model_calls: priced.calls,
    })
}

/// Price the same fresh, one-author Patch material used by FollowupStart.
/// This is a read-only forecast, not a contest approval or a reservation.
pub(super) fn patch_quote(
    db: &rusqlite::Connection,
    id: EventId,
    source: SavedFollowup,
    roster: &[MemberNick],
    bindings: &BTreeMap<String, ExecutorBinding>,
    config: &SquadConfig,
    max: i64,
) -> Result<DebateEstimate> {
    let failed = failed_patch_models(db, &source)?;
    let resolved = resolve(db, id, source, roster, bindings)?;
    // Patch runs at Low effort; price exactly what the saved work reserves.
    let bindings = &super::bounds::patch_bindings(bindings);
    let validation = resolved
        .patch_validation
        .as_ref()
        .ok_or(StoreError::Unavailable)?;
    let Some(ParsedInput::Message {
        recipients, body, ..
    }) = &resolved.parsed
    else {
        return Err(StoreError::Unavailable);
    };
    let recipients = super::authorization::recipients(roster, recipients)?;
    let [Recipient::Member(author)] = recipients.as_slice() else {
        return Err(StoreError::Unavailable);
    };
    let member = config
        .agents
        .iter()
        .find(|member| member.nick == *author)
        .ok_or(StoreError::Domain(
            ErrorCode::MODEL_UNAVAILABLE,
            "Patch author is no longer configured; choose current models or go back",
        ))?;
    let binding = bindings
        .get(author.as_str())
        .ok_or(StoreError::Unavailable)?;
    let pack = crate::prompts::PromptPack::from_override_dir(config.prompts.directory.as_deref())
        .map_err(|_| StoreError::Unavailable)?;
    // Render through the same renderer as ordinary member execution. Override
    // templates may repeat a configured field any number of times.
    let system = crate::runtime::render_member_system(
        &pack,
        config,
        member,
        binding.model.as_str(),
    )
    .map_err(|_| {
        StoreError::Domain(
            ErrorCode::CONFIG_INVALID,
            "Cannot render the Patch author system prompt; repair the prompt override or go back",
        )
    })?;
    // The same allowance the Patch work is created with, so the quoted worst case
    // covers exactly what is reserved and sent.
    let visible = resolved
        .patch_visible_tokens
        .unwrap_or(constants::REPLY_VISIBLE_TOKENS);
    let data = (body.len() as u64)
        .saturating_add(serde_json::to_string(&validation.finding_ids)?.len() as u64)
        .saturating_add(512);
    let template = system.len() as u64;
    let steps = [super::bounds::Step {
        kind: WorkKind::Reply,
        target: author.to_string(),
        alternatives: vec![],
        template,
        schema: 0,
        data,
        visible,
        calls: 1,
        attempts: u32::from(constants::attempt_limit(&WorkKind::Reply)),
        // A repair resends the bounded previous answer plus the fixed Patch
        // repair instructions. Preserve the existing two-attempt allowance.
        repair_extra: Some(super::bounds::artifact(visible).saturating_add(1024)),
    }];
    let mut priced = super::bounds::price(db, bindings, &steps)?;
    let likely = super::expected_cost::expected(db, bindings, &steps)?;
    // Automatic replacements retain their normal shared funding pool and order.
    // Forecast all distinct eligible bounded same-class alternatives as well;
    // this does not grant any additional dispatch budget or attempts.
    let original_prices: String = db.query_row(
        "SELECT pricing_json FROM catalog WHERE slug=?",
        [binding.model.as_str()],
        |row| row.get(0),
    )?;
    let original_free = squad_protocol::pricing_is_free(&serde_json::from_str(&original_prices)?);
    let mut seen = std::collections::BTreeSet::from([binding.model.to_string()]);
    priced.calls = u32::from(constants::attempt_limit(&WorkKind::Reply));
    for nick in roster {
        let Some(candidate) = bindings.get(nick.as_str()) else {
            continue;
        };
        if failed.contains(candidate.model.as_str()) || !seen.insert(candidate.model.to_string()) {
            continue;
        }
        let prices: Option<String> = db
            .query_row(
                "SELECT pricing_json FROM catalog WHERE slug=?",
                [candidate.model.as_str()],
                |row| row.get(0),
            )
            .optional()?;
        let Some(prices) = prices else {
            continue;
        };
        let Ok(prices) = serde_json::from_str::<serde_json::Value>(&prices) else {
            continue;
        };
        if squad_protocol::pricing_is_free(&prices) != original_free {
            continue;
        }
        let Some(alternate_member) = config.agents.iter().find(|member| member.nick == *nick)
        else {
            continue;
        };
        let mut candidate_bindings = bindings.clone();
        candidate_bindings.insert(
            nick.to_string(),
            ExecutorBinding {
                effort: binding.effort,
                ..candidate.clone()
            },
        );
        let mut alternate = steps[0].clone();
        alternate.target = nick.to_string();
        let Ok(system) = crate::runtime::render_member_system(
            &pack,
            config,
            alternate_member,
            candidate.model.as_str(),
        ) else {
            continue;
        };
        alternate.template = system.len() as u64;
        match super::bounds::price(db, &candidate_bindings, &[alternate]) {
            Ok(alternate) => {
                priced.reserved_micros = priced
                    .reserved_micros
                    .checked_add(alternate.reserved_micros)
                    .ok_or(StoreError::Domain(
                        ErrorCode::COST_UNKNOWN,
                        "Patch all-author quote exceeds the supported cost range",
                    ))?;
                priced.calls = priced
                    .calls
                    .saturating_add(u32::from(constants::attempt_limit(&WorkKind::Reply)));
            }
            Err(error)
                if matches!(
                    error.domain_code(),
                    Some(
                        ErrorCode::COST_UNKNOWN
                            | ErrorCode::CONTEXT_TOO_LARGE
                            | ErrorCode::MODEL_PARAMETER_UNSUPPORTED
                    )
                ) => {}
            Err(error) => return Err(error),
        }
    }
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let spend = squad_store::accounting::daily(db, &day)?;
    Ok(DebateEstimate {
        estimated_usd: likely,
        reserved_usd: priced.reserved_usd(),
        remaining_usd: max
            .saturating_sub(spend.spent_micros)
            .saturating_sub(spend.reserved_micros)
            .max(0) as f64
            / 1e6,
        model_calls: priced.calls,
    })
}
