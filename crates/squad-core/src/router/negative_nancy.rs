//! Admission, reference gates and atomic script moves for Negative Nancy.
use super::{NewModeAdmission, envelope};
use crate::{orchestrator::negative_nancy as script, prompts::PromptPack};
use rusqlite::{Connection, Transaction, params};
use serde_json::{Value, json};
use squad_protocol::negative_nancy::*;
use squad_protocol::*;
use squad_store::{Result, StoreError, commit::CommitGroup};

fn invalid() -> StoreError {
    StoreError::Domain(
        ErrorCode::INVALID_STATE_TRANSITION,
        "Negative Nancy could not use this input. > Edit the plan or path and retry; /help shows commands; /quit leaves.",
    )
}
fn push(
    tx: &Transaction<'_>,
    g: &mut CommitGroup,
    id: EventId,
    c: ContestId,
    p: EnvelopePayload,
) -> Result<Cursor> {
    let seq = g.push(tx, envelope(id, Actor::System, vec![Recipient::Me], p))?;
    squad_store::contests::associate(tx, c, ContestKind::NegativeNancy, seq)?;
    Ok(seq)
}
pub fn load_state(db: &Connection, id: ContestId) -> Result<NegativeNancyState> {
    squad_store::negative_nancy::state(db, id)
}
fn plan(db: &Connection, id: ContestId) -> Result<ContestPreflight> {
    let raw: String = db.query_row(
        "SELECT plan_json FROM contests WHERE contest_id=?",
        [id.to_string()],
        |r| r.get(0),
    )?;
    Ok(serde_json::from_str(&raw)?)
}
fn save(
    tx: &Transaction<'_>,
    g: &mut CommitGroup,
    id: EventId,
    s: &mut NegativeNancyState,
) -> Result<()> {
    let previous = s.state_version;
    s.state_version = s.state_version.saturating_add(1);
    let seq = push(
        tx,
        g,
        id,
        s.contest_id,
        EnvelopePayload::NegativeNancyState(s.clone()),
    )?;
    if tx.execute("UPDATE contests SET state_version=?,state_json=?,active=?,updated_seq=? WHERE contest_id=? AND state_version=?",params![i64::try_from(s.state_version).map_err(|_| squad_store::StoreError::Domain(ErrorCode::INVALID_REFERENCE, "Stored state version overflow"))?,serde_json::to_string(s)?,!s.state.is_terminal(),seq.get(),s.contest_id.to_string(),previous as i64])?!=1{return Err(invalid());}
    if s.state.is_terminal() {
        tx.execute("UPDATE work SET status='cancelled',runnable=0,lease_fence=lease_fence+1 WHERE contest_id=? AND status IN ('queued','running')",[s.contest_id.to_string()])?;
        squad_store::accounting::release_contest(tx, s.contest_id)?;
        squad_store::history::release(tx, s.contest_id)?;
        tx.execute("UPDATE work SET held_by_contest_id=NULL,runnable=1 WHERE held_by_contest_id=? AND status='queued'",[s.contest_id.to_string()])?;
    }
    Ok(())
}
pub fn steps(
    pack: &PromptPack,
    setup: &NegativeNancySetup,
    _words: u32,
) -> Result<Vec<super::bounds::Step>> {
    use super::bounds::*;
    // Provider inputs carry one bounded digest per reason. Full member/round
    // provenance stays in the report rather than growing every later prompt.
    let base = json_text(&setup.original_question) + json_text(&setup.scope) + 4096;
    // JSON can double quote/backslash bytes; fixed keys, severity and an R720 id
    // fit in the additional 96 bytes per digest.
    let digest = 2 * (REASON_TITLE_BYTES + REASON_EVIDENCE_BYTES) as u64 + 96;
    let attack_digest = 2 * REASON_TITLE_BYTES as u64 + 96;
    let m = setup.participants.len() as u64;
    let attack_data = base
        + (2 * u64::from(setup.rounds) - 1) * m * 6 * attack_digest
        + json_text(&setup.target).max(project(artifact(
            constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS,
        )));
    let revision_data = base + json_text(&setup.target) + u64::from(setup.rounds) * m * 6 * digest;
    let mut out = vec![];
    for n in &setup.participants {
        out.push(Step {
            repair_extra: Some(2048),
            kind: WorkKind::NegativeNancyAttack,
            target: n.to_string(),
            alternatives: vec![],
            template: template(pack, "negative_nancy.attack")?,
            schema: schema_bytes(
                output_schema(&WorkKind::NegativeNancyAttack).ok_or_else(invalid)?,
            ),
            data: attack_data,
            visible: ATTACK_TOKENS,
            calls: 2 * u32::from(setup.rounds),
            attempts: 2,
        });
    }
    out.push(Step {
        repair_extra: Some(2048),
        kind: WorkKind::NegativeNancyRevision,
        target: setup.author.to_string(),
        alternatives: setup
            .participants
            .iter()
            .filter(|n| *n != &setup.author)
            .map(ToString::to_string)
            .collect(),
        template: template(pack, "negative_nancy.revision")?,
        schema: schema_bytes(output_schema(&WorkKind::NegativeNancyRevision).ok_or_else(invalid)?),
        data: revision_data,
        visible: constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS,
        calls: 1,
        attempts: 2,
    });
    Ok(out)
}
pub fn prepare(
    tx: &Transaction<'_>,
    g: &mut CommitGroup,
    id: EventId,
    input: &UserMessageInput,
    parsed: &ParsedInput,
    a: &NewModeAdmission<'_>,
) -> Result<RequestResult> {
    let ParsedInput::NegativeNancy {
        participants,
        source,
        scope,
        rounds,
        author,
        ..
    } = parsed
    else {
        return Err(invalid());
    };
    if tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM contests WHERE active=1)",
        [],
        |r| r.get::<_, bool>(0),
    )? {
        return Err(StoreError::Domain(
            ErrorCode::DEBATE_BUSY,
            "A contest is already running. Stop it before starting another.",
        ));
    }
    let (mut target, source_event_ids) = super::census::source(tx, source)?;
    let source_path = std::path::Path::new(target.trim());
    let looks_like_file = target.lines().count() == 1
        && source_path
            .extension()
            .is_some_and(|e| e == "md" || e == "txt");
    if looks_like_file && !source_path.is_file() {
        return Err(StoreError::Domain(
            ErrorCode::INVALID_STATE_TRANSITION,
            "The saved plan could not be found. > Check the path and retry; paste the plan instead; /quit leaves.",
        ));
    }
    let saved_result_path = if source_path.is_file() {
        // Keep the spelling the user supplied (including symlinked directories).
        // Resolving /var to /private/var on macOS makes a saved path unfamiliar.
        // Make relative paths durable across a resume from another directory,
        // without resolving symlinks in the user's chosen directory.
        let source_path = std::path::absolute(source_path).map_err(|_| invalid())?;
        if !source_path
            .extension()
            .is_some_and(|e| e == "md" || e == "txt")
        {
            return Err(invalid());
        }
        let bytes = std::fs::metadata(&source_path)
            .map_err(|_| invalid())?
            .len();
        if bytes > 1024 * 1024 {
            return Err(invalid());
        }
        let destination = source_path.with_file_name(format!(
            "{}-nancy.md",
            source_path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
        ));
        let read = std::fs::read_to_string(&source_path).map_err(|_| invalid())?;
        target = read;
        destination.to_string_lossy().into_owned()
    } else {
        a.config
            .map(|c| c.data_dir.join("results"))
            .unwrap_or_else(|| std::path::PathBuf::from("results"))
            .join(format!("{}-nancy.md", input.message_id))
            .to_string_lossy()
            .into_owned()
    };
    let contest_id = ContestId::new();
    // Resolve an existing source contest from the quoted event or a saved result's provenance.
    let source_contest=source_event_ids.first().and_then(|event|tx.query_row("SELECT contest_id FROM contest_events WHERE event_seq=(SELECT seq FROM events WHERE id=?)",[event.to_string()],|r|r.get::<_,String>(0)).ok()).or_else(||target.lines().find_map(|line|line.strip_prefix("- **Contest ID:** `").and_then(|s|s.strip_suffix('`')).and_then(|s|s.parse::<ContestId>().ok()).map(|id|id.to_string())));
    let champion:Option<String>=source_contest.as_ref().and_then(|contest|tx.query_row("SELECT json_extract(payload,'$.champion') FROM events e JOIN contest_events ce ON ce.event_seq=e.seq WHERE e.kind='tournament.champion' AND ce.contest_id=? ORDER BY e.seq DESC LIMIT 1",[contest],|r|r.get(0)).ok()).or_else(||target.lines().find_map(|line|line.strip_prefix("**Champion:** ").or_else(||line.strip_prefix("## Champion: ")).map(|s|s.split(" · ").next().unwrap_or(s).trim().trim_matches('@').to_owned())));
    let original_question=source_contest.as_ref().and_then(|contest|tx.query_row("SELECT json_extract(payload,'$.body') FROM events e JOIN contest_events ce ON ce.event_seq=e.seq WHERE e.kind='user.message' AND ce.contest_id=? ORDER BY e.seq LIMIT 1",[contest],|r|r.get::<_,String>(0)).ok()).unwrap_or_default();
    let selected = champion
        .and_then(|n| n.parse::<MemberNick>().ok())
        .filter(|n| participants.contains(n))
        .or_else(|| author.clone())
        .unwrap_or_else(|| participants[0].clone());
    let setup = NegativeNancySetup {
        contest_id,
        original_question,
        target: target.clone(),
        scope: scope.clone().unwrap_or_default(),
        participants: participants.clone(),
        author: selected,
        rounds: *rounds,
        source_event_ids,
        saved_result_path,
    };
    setup.validate().map_err(|_| invalid())?;
    let pack = PromptPack::from_override_dir(a.config.and_then(|c| c.prompts.directory.as_deref()))
        .map_err(|_| invalid())?;
    let words = a.config.map_or(1200, |c| c.prompts.limits.plan_words);
    let priced =
        super::bounds::price_admission(tx, a.bindings, &steps(&pack, &setup, words)?, a.daily_max)?;
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    squad_store::accounting::admit(tx, &day, priced.reserved_micros, a.daily_max)?;
    let spend = squad_store::accounting::daily(tx, &day)?;
    let mut prompts = serde_json::Map::new();
    for name in ["negative_nancy.attack", "negative_nancy.revision"] {
        let (system, user) = pack
            .composition_source(name, false)
            .map_err(|_| invalid())?;
        let (repair_system, repair_user) =
            pack.composition_source(name, true).map_err(|_| invalid())?;
        prompts.insert(name.into(),json!({"system":system,"user":user,"repairSystem":repair_system,"repairUser":repair_user,"hash":squad_store::commit::digest(&(system,user,repair_system,repair_user))?}));
    }
    let mut cost_settings = priced.settings();
    let p = ContestPreflight {
        contest_id,
        kind: ContestKind::NegativeNancy,
        plan_id: PlanId::new(),
        expires_at: g.accepted_at
            + chrono::Duration::milliseconds(constants::PREFLIGHT_EXPIRY_MS as i64),
        estimate: DebateEstimate {
            estimated_usd: priced.estimated_usd,
            reserved_usd: priced.reserved_usd(),
            remaining_usd: (a
                .daily_max
                .saturating_sub(spend.spent_micros)
                .saturating_sub(spend.reserved_micros)) as f64
                / 1e6,
            model_calls: setup.calls(),
        },
        participants: participants.clone(),
        confirmation_required: (priced.remaining_budget_cap_micros.is_some()
            || priced.requires_confirmation(a.confirmation_threshold))
            && !a.preconfirmed,
        warning: priced.cap_warning(),
        settings: {
            cost_settings.as_object_mut().ok_or_else(invalid)?.extend(json!({"attemptShares":priced.shares,"stepInputBounds":priced.input_bounds,"reservedAttempts":setup.attempts(),"memberCalls":setup.calls(),"judgeCalls":0,"bindings":a.bindings,"admissionMaxMicros":a.daily_max,"packVersion":pack.version(),"prompts":prompts,"planWords":words}).as_object().ok_or_else(invalid)?.clone());
            cost_settings
        },
    };
    let state = NegativeNancyState {
        contest_id,
        state_version: 1,
        state: if p.confirmation_required {
            NegativeNancyStatus::Preflight
        } else {
            NegativeNancyStatus::WaitingForParticipants
        },
        step_id: None,
        round: 0,
        finished: None,
        artifact_event_ids: vec![],
        terminal_reason: None,
    };
    // Insert before associations, with the first canonical event's cursor.
    let seq = g.push(
        tx,
        envelope(
            id,
            Actor::System,
            vec![Recipient::Me],
            EnvelopePayload::NegativeNancyPreflight(p.clone()),
        ),
    )?;
    tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active,plan_id,plan_json,expires_at,updated_seq) VALUES(?,'negative_nancy',(SELECT epoch FROM room_meta),1,?,1,?,?,?,?)",params![contest_id.to_string(),serde_json::to_string(&state)?,p.plan_id.to_string(),serde_json::to_string(&p)?,p.expires_at.to_rfc3339(),seq.get()])?;
    squad_store::contests::associate(tx, contest_id, ContestKind::NegativeNancy, seq)?;
    squad_store::negative_nancy::insert(tx, &setup)?;
    let mut event = envelope(
        id,
        Actor::Me,
        vec![Recipient::Me],
        EnvelopePayload::UserMessage(UserMessage {
            input: input.clone(),
            body: target,
            resolved_quotes: vec![],
            debate_id: None,
            case_id: None,
            contest_id: Some(contest_id),
        }),
    );
    event.base.id = input
        .message_id
        .to_string()
        .parse()
        .map_err(|_| invalid())?;
    let seq = g.push(tx, event)?;
    squad_store::contests::associate(tx, contest_id, ContestKind::NegativeNancy, seq)?;
    push(
        tx,
        g,
        id,
        contest_id,
        EnvelopePayload::NegativeNancySetup(ContestSetup {
            contest_id,
            kind: ContestKind::NegativeNancy,
            script_version: Text::new("negative_nancy-v1").map_err(|_| invalid())?,
            participants: participants.clone(),
            source_event_ids: setup.source_event_ids.clone(),
            settings: serde_json::to_value(&setup)?,
        }),
    )?;
    push(
        tx,
        g,
        id,
        contest_id,
        EnvelopePayload::NegativeNancyState(state),
    )?;
    let seq = push(
        tx,
        g,
        id,
        contest_id,
        EnvelopePayload::ContestPreflight(p.clone()),
    )?;
    if p.confirmation_required {
        return Ok(RequestResult::PendingConfirmation {
            request_id: id,
            preflight: PendingPreflight::Contest(p),
            cursor: seq,
        });
    }
    reserve(tx, &p)?;
    preflight_result(
        tx,
        g,
        id,
        &p,
        PreflightStatus::Confirmed,
        Some(if a.preconfirmed {
            Confirmation::Preconfirmed
        } else {
            Confirmation::Automatic
        }),
    )?;
    Ok(g.accepted(id))
}
fn reserve(tx: &Connection, p: &ContestPreflight) -> Result<()> {
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let key = format!("plan:{}", p.plan_id);
    let amount = squad_store::accounting::reservation_micros(p.estimate.reserved_usd)
        .map_err(|_| invalid())?;
    let max = p.settings["admissionMaxMicros"]
        .as_i64()
        .ok_or_else(invalid)?;
    if let Some(cap) = p.settings["remainingBudgetCapMicros"].as_i64() {
        squad_store::accounting::reserve_capped_plan(
            tx,
            p.contest_id,
            p.plan_id,
            &day,
            cap,
            p.estimate.estimated_usd,
            max,
        )?;
    } else {
        squad_store::accounting::reserve(tx, &key, None, &day, amount, max)?;
    }
    tx.execute(
        "UPDATE reservations SET contest_id=?,plan_id=? WHERE reservation_id=?",
        params![p.contest_id.to_string(), p.plan_id.to_string(), key],
    )?;
    Ok(())
}
fn preflight_result(
    tx: &Transaction<'_>,
    g: &mut CommitGroup,
    id: EventId,
    p: &ContestPreflight,
    status: PreflightStatus,
    confirmation: Option<Confirmation>,
) -> Result<()> {
    push(
        tx,
        g,
        id,
        p.contest_id,
        EnvelopePayload::ContestPreflightResult(ContestPreflightResult {
            contest_id: p.contest_id,
            plan_id: p.plan_id,
            status,
            confirmation,
            error: None,
        }),
    )?;
    Ok(())
}
pub fn resolve(
    tx: &Transaction<'_>,
    g: &mut CommitGroup,
    id: EventId,
    c: ContestId,
    pid: PlanId,
    cancel: bool,
) -> Result<RequestResult> {
    let mut s = load_state(tx, c)?;
    let p = plan(tx, c)?;
    if s.state != NegativeNancyStatus::Preflight || p.plan_id != pid {
        return Err(invalid());
    }
    let expired = g.accepted_at >= p.expires_at;
    if cancel || expired {
        s.state = if cancel {
            NegativeNancyStatus::Stopped
        } else {
            NegativeNancyStatus::Failed
        };
        s.terminal_reason = Some(
            Text::new(if cancel {
                "Cancelled before start. > /save keeps partial evidence; /help lists examples; /quit leaves."
            } else {
                "Start confirmation expired. > Run $negative_nancy again; /help lists examples; /quit leaves."
            })
            .map_err(|_| invalid())?,
        );
    } else {
        reserve(tx, &p)?;
        s.state = NegativeNancyStatus::WaitingForParticipants;
    }
    preflight_result(
        tx,
        g,
        id,
        &p,
        if cancel {
            PreflightStatus::Cancelled
        } else if expired {
            PreflightStatus::Expired
        } else {
            PreflightStatus::Confirmed
        },
        (!cancel && !expired).then_some(Confirmation::Explicit),
    )?;
    save(tx, g, id, &mut s)?;
    Ok(g.accepted(id))
}
fn stage_input(db: &Connection, s: &NegativeNancyState, _target: &Target) -> Result<Value> {
    let setup = squad_store::negative_nancy::setup(db, s.contest_id)?;
    let reasons=script::collected_before(db,s.contest_id,s.round)?.into_iter().map(|r|{
        if s.state == NegativeNancyStatus::Revising {
            json!({"reasonId":r.reason_id,"title":r.title,"severity":r.severity,"evidence":r.occurrences.last().map(|o|&o.evidence)})
        } else {
            json!({"reasonId":r.reason_id,"title":r.title,"severity":r.severity})
        }
    }).collect::<Vec<_>>();
    let revision = squad_store::negative_nancy::ballots::<NegativeNancyRevision>(
        db,
        s.contest_id,
        "revision",
    )?
    .into_iter()
    .next()
    .map(|(_, r)| r.plan.to_string());
    Ok(
        json!({"target":revision.unwrap_or(setup.target),"originalQuestion":setup.original_question,"scope":setup.scope,"round":s.round,"afterRevision":s.round>u32::from(setup.rounds)+1,"reasons":reasons,"wordLimit":if s.state==NegativeNancyStatus::Revising {6000}else{ATTACK_WORDS}}),
    )
}
pub fn validate_output(
    kind: &WorkKind,
    data: &Value,
    output: &Value,
) -> validation::ValidationResult {
    use validation::{decode, ensure};
    validate_artifact(composition(kind).unwrap_or(""), output)?;
    let words = fn_words(output);
    if *kind == WorkKind::NegativeNancyAttack {
        let a = decode::<NegativeNancyAttack>(output)?;
        // Retained non-answers never enter a later provider prompt. Keep their full
        // text even when they ignored the prose limit, within the generation cap.
        if a.off_task.is_none() || !a.reasons.is_empty() {
            ensure(words <= ATTACK_WORDS as usize, "attack exceeds 700 words")?;
        }
        for r in a.reasons {
            if let Some(id) = r.duplicate_of {
                ensure(
                    data["reasons"]
                        .as_array()
                        .is_some_and(|rows| rows.iter().any(|r| r["reasonId"] == id.as_str())),
                    "unknown repeated reason",
                )?;
            }
        }
    } else {
        ensure(words <= 6000, "revision exceeds long-entry allowance")?;
        let r = decode::<NegativeNancyRevision>(output)?;
        let ids = data["reasons"].as_array().cloned().unwrap_or_default();
        ensure(
            r.dispositions.len() == ids.len()
                && ids.iter().all(|id| {
                    r.dispositions
                        .iter()
                        .filter(|d| d.reason_id.as_str() == id["reasonId"].as_str().unwrap_or(""))
                        .count()
                        == 1
                }),
            "address or reject every collected reason exactly once",
        )?;
    }
    Ok(())
}
fn fn_words(v: &Value) -> usize {
    match v {
        Value::String(s) => s.split_whitespace().count(),
        Value::Array(a) => a.iter().map(fn_words).sum(),
        Value::Object(m) => m.values().map(fn_words).sum(),
        _ => 0,
    }
}
pub fn accepted_work(db: &Connection, w: &Work, a: &ContestArtifact, seq: Cursor) -> Result<()> {
    let mut s = load_state(db, a.contest_id)?;
    if s.step_id != w.step_id
        || s.state.is_terminal()
        || a.round != Some(s.round)
        || a.artifact_kind.as_str() != composition(&w.kind).ok_or_else(invalid)?
        || a.audience != Some(ArtifactAudience::Human)
    {
        return Err(invalid());
    }
    let body = a.body.as_ref().ok_or_else(invalid)?;
    validate_output(&w.kind, &stage_input(db, &s, &w.target)?, body).map_err(|_| invalid())?;
    squad_store::contest_steps::artifact(db, a, seq)?;
    let stage = if w.kind == WorkKind::NegativeNancyRevision {
        "revision".into()
    } else {
        format!("attack:{}", s.round)
    };
    squad_store::negative_nancy::ballot(
        db,
        s.contest_id,
        &w.target.to_string(),
        &stage,
        body,
        seq,
    )?;
    s.artifact_event_ids
        .push(squad_store::events::at(db, seq.get())?.base.id);
    db.execute(
        "UPDATE contests SET state_json=? WHERE contest_id=?",
        params![serde_json::to_string(&s)?, s.contest_id.to_string()],
    )?;
    Ok(())
}
pub fn human_answer(_tx: &Connection, _p: &parser::PendingHuman, _complete: bool) -> Result<()> {
    Err(invalid())
}
pub fn stop(tx: &Transaction<'_>, g: &mut CommitGroup, id: EventId, c: ContestId) -> Result<()> {
    let mut s = load_state(tx, c)?;
    s.state = NegativeNancyStatus::Stopped;
    s.terminal_reason = Some(
        Text::new(
            "Stopped. /save keeps partial evidence; start Nancy again to retry; /quit leaves.",
        )
        .map_err(|_| invalid())?,
    );
    save(tx, g, id, &mut s)
}
pub fn recover(db: &Connection, c: ContestId) -> Result<()> {
    let s = load_state(db, c)?;
    s.validate().map_err(|_| invalid())?;
    squad_store::negative_nancy::setup(db, c)?
        .validate()
        .map_err(|_| invalid())
}
pub fn transition(
    tx: &Transaction<'_>,
    g: &mut CommitGroup,
    id: EventId,
    submission: ContestTransitionSubmission,
) -> Result<()> {
    let mut s = load_state(tx, submission.contest_id)?;
    if submission.expected_state_version != s.state_version
        || s.state != NegativeNancyStatus::WaitingForParticipants
        || !matches!(
            submission.transition,
            ContestTransition::NegativeNancy(NegativeNancyTransition::ParticipantsReady)
        )
    {
        return Err(invalid());
    }
    s.state = NegativeNancyStatus::Attacking;
    s.round = 1;
    save(tx, g, id, &mut s)
}
pub fn produce(_tx: &Transaction<'_>, _g: &mut CommitGroup, _e: ProducerEnvelope) -> Result<()> {
    Err(invalid())
}
fn system_artifact(
    tx: &Transaction<'_>,
    g: &mut CommitGroup,
    id: EventId,
    s: &mut NegativeNancyState,
    name: &str,
    body: Value,
) -> Result<Cursor> {
    let artifact = ContestArtifact {
        contest_id: s.contest_id,
        step_id: s.step_id.ok_or_else(invalid)?,
        artifact_kind: Text::new(name).map_err(|_| invalid())?,
        work_id: None,
        source_refs: vec![],
        data: json!({}),
        kind: Some(ContestKind::NegativeNancy),
        round: Some(s.round),
        actor: Some(Actor::System),
        audience: Some(ArtifactAudience::Human),
        body: Some(body),
    };
    let seq = push(
        tx,
        g,
        id,
        s.contest_id,
        EnvelopePayload::ContestArtifact(artifact.clone()),
    )?;
    squad_store::contest_steps::artifact(tx, &artifact, seq)?;
    s.artifact_event_ids
        .push(squad_store::events::at(tx, seq.get())?.base.id);
    Ok(seq)
}
pub fn barrier(tx: &Transaction<'_>, g: &mut CommitGroup, commit: BarrierCommit) -> Result<()> {
    let mut s = load_state(tx, commit.contest_id)?;
    if s.state_version != commit.expected_state_version
        || s.step_id != Some(commit.step_id)
        || s.state.is_terminal()
        || !commit.next_work.is_empty()
        || !commit.projections.is_empty()
    {
        return Err(invalid());
    }
    complete_stage(tx, g, commit.barrier_event.base.id, &mut s)
}
fn complete_stage(
    tx: &Transaction<'_>,
    g: &mut CommitGroup,
    id: EventId,
    s: &mut NegativeNancyState,
) -> Result<()> {
    let step = s.step_id.ok_or_else(invalid)?;
    let mut q=tx.prepare("SELECT a.target,w.status FROM contest_assignments a JOIN work w ON w.work_id=a.work_id WHERE a.step_id=? AND a.outcome='pending'")?;
    let rows = q
        .query_map([step.to_string()], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for (n, status) in rows {
        if !matches!(status.as_str(), "failed" | "cancelled") {
            return Err(invalid());
        }
        squad_store::contest_steps::settle(
            tx,
            step,
            &Target::Member(n.parse().map_err(|_| invalid())?),
            Some(&super::error(
                ErrorCode::PROVIDER_ERROR,
                "This member could not finish before its attempts or time ran out. Completed critiques are retained; /save keeps evidence; /stop leaves the run.",
            )),
        )?;
    }
    let setup = squad_store::negative_nancy::setup(tx, s.contest_id)?;
    if s.state == NegativeNancyStatus::Revising
        && squad_store::negative_nancy::ballots::<NegativeNancyRevision>(
            tx,
            s.contest_id,
            "revision",
        )?
        .is_empty()
    {
        s.state = NegativeNancyStatus::Failed;
        s.terminal_reason=Some(Text::new("The rewrite could not be completed within the admitted attempts and budget. /save keeps partial evidence; start Nancy again to retry; /quit leaves.").map_err(|_| invalid())?);
    } else if s.round == 2 * u32::from(setup.rounds) + 1 {
        let mut report = script::report(tx, &setup)?;
        let events = squad_store::events::page(tx, None, usize::MAX)?;
        let changes = crate::export::result::contributor_changes(
            &events,
            Some(s.contest_id),
            None,
            "Negative Nancy",
        );
        let mut meta = crate::export::result::metadata(
            &events,
            s.contest_id,
            ContestKind::NegativeNancy,
            &setup.target,
            false,
        );
        meta.provenance = crate::export::advice::provenance_with_prices(
            &events,
            Some(s.contest_id),
            None,
            &crate::export::advice::retained_prices(tx)?,
        );
        meta.session_id = crate::export::managed_session_id(tx);
        meta.contributor_changes = changes;
        let markdown =
            crate::export::negative_nancy::saved_report_with_metadata(&report, &setup, &meta);
        if publish(&report, &markdown).is_err() {
            report.finished.saved_result_path = None;
            report.summary.push_str(" The report could not be written to disk. Use /save or /export negative_nancy to keep it; /quit leaves.");
        }
        system_artifact(
            tx,
            g,
            id,
            s,
            "negative_nancy.report",
            serde_json::to_value(&report)?,
        )?;
        s.finished = Some(report.finished.clone());
        s.state = NegativeNancyStatus::Complete;
        s.terminal_reason = Some(Text::new(report.summary).map_err(|_| invalid())?);
    } else {
        s.round += 1;
        s.state = if s.round == u32::from(setup.rounds) + 1 {
            NegativeNancyStatus::Revising
        } else {
            NegativeNancyStatus::Attacking
        };
    }
    let seq = push(
        tx,
        g,
        id,
        s.contest_id,
        EnvelopePayload::ContestReport(ContestReport {
            contest_id: s.contest_id,
            step_id: step,
            artifact_event_ids: s.artifact_event_ids.clone(),
            skipped_work_ids: vec![],
            data: json!({"nancyRound":s.round}),
        }),
    )?;
    squad_store::contest_steps::barrier(tx, step, seq)?;
    s.step_id = None;
    save(tx, g, id, s)
}
pub fn advance(tx: &Transaction<'_>, g: &mut CommitGroup, id: EventId, c: ContestId) -> Result<()> {
    let mut s = load_state(tx, c)?;
    if s.state.is_terminal() {
        return Ok(());
    }
    if s.state == NegativeNancyStatus::Preflight {
        let p = plan(tx, c)?;
        if g.accepted_at >= p.expires_at {
            resolve(tx, g, id, c, p.plan_id, false)?;
        }
        return Ok(());
    }
    // Hold newly admitted ordinary work before the runtime wake. Older replies drain.
    let setup = squad_store::negative_nancy::setup(tx, c)?;
    tx.execute("UPDATE work SET held_by_contest_id=?,runnable=0 WHERE kind='reply' AND step_id IS NULL AND status='queued' AND held_by_contest_id IS NULL AND trigger_event_seq>(SELECT MIN(e.seq) FROM events e JOIN contest_events ce ON ce.event_seq=e.seq WHERE ce.contest_id=? AND e.kind='user.message') AND target IN (SELECT value FROM json_each(?))",params![c.to_string(),c.to_string(),serde_json::to_string(&setup.participants)?])?;
    if s.state == NegativeNancyStatus::WaitingForParticipants {
        let setup = squad_store::negative_nancy::setup(tx, c)?;
        let waiting:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM work WHERE kind='reply' AND step_id IS NULL AND held_by_contest_id IS NULL AND status IN ('queued','running') AND json_type(scheduling_meta,'$.openModeDormant') IS NULL AND target IN (SELECT value FROM json_each(?)))",[serde_json::to_string(&setup.participants)?],|r|r.get(0))?;
        if waiting {
            return Ok(());
        }
        s.state = NegativeNancyStatus::Attacking;
        s.round = 1;
        save(tx, g, id, &mut s)?;
    }
    if let Some(step) = s.step_id {
        let pending: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM work WHERE step_id=? AND status IN ('queued','running'))",
            [step.to_string()],
            |r| r.get(0),
        )?;
        if !pending {
            complete_stage(tx, g, id, &mut s)?;
        }
        return Ok(());
    }
    allocate(tx, g, id, &mut s)
}
fn allocate(
    tx: &Transaction<'_>,
    g: &mut CommitGroup,
    id: EventId,
    s: &mut NegativeNancyState,
) -> Result<()> {
    let p = plan(tx, s.contest_id)?;
    let setup = squad_store::negative_nancy::setup(tx, s.contest_id)?;
    let kind = if s.state == NegativeNancyStatus::Revising {
        WorkKind::NegativeNancyRevision
    } else {
        WorkKind::NegativeNancyAttack
    };
    let ordinal = s.round;
    let visible = if kind == WorkKind::NegativeNancyRevision {
        constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS
    } else {
        ATTACK_TOKENS
    };
    let movement = ContestMove::Fanout;
    let targets = if kind == WorkKind::NegativeNancyRevision {
        vec![Target::Member(setup.author.clone())]
    } else {
        setup
            .participants
            .iter()
            .cloned()
            .map(Target::Member)
            .collect()
    };
    let step = StepId::new();
    let name = squad_protocol::negative_nancy::composition(&kind).ok_or_else(invalid)?;
    let mut works = vec![];
    let mut assignments = vec![];
    let trigger: String=tx.query_row("SELECT e.id FROM contest_events c JOIN events e ON e.seq=c.event_seq WHERE c.contest_id=? ORDER BY e.seq LIMIT 1",[s.contest_id.to_string()],|r|r.get(0))?;
    let trigger: EventId = trigger.parse().map_err(|_| invalid())?;
    for target in targets {
        let case_id = (target == Target::Judge).then(CaseId::new);
        let context = ContextId(if let Some(case) = case_id {
            format!("judge:{case}")
        } else {
            format!("contest:{}:{step}:{target}", s.contest_id)
        });
        let w = Work {
            work_id: WorkId::new(),
            message_id: MessageId::new(),
            in_reply_to_message_id: None,
            kind: kind.clone(),
            target: target.clone(),
            context_id: context.clone(),
            trigger_event_id: trigger,
            history_through: HistoryPosition::new(1).map_err(|_| invalid())?,
            attempt: 1,
            debate_id: None,
            round: Some(s.round),
            replay: None,
            case_id,
            prompt_ref: Some(PromptRef {
                template_id: Text::new(name).map_err(|_| invalid())?,
                pack_version: Text::new(p.settings["packVersion"].as_str().ok_or_else(invalid)?)
                    .map_err(|_| invalid())?,
                template_hash: Text::new(
                    p.settings["prompts"][name]["hash"]
                        .as_str()
                        .ok_or_else(invalid)?,
                )
                .map_err(|_| invalid())?,
            }),
            max_output_tokens: Some(visible),
            contest_id: Some(s.contest_id),
            step_id: Some(step),
        };
        assignments.push(ContestAssignment {
            target,
            context_id: context,
            payload_refs: vec![],
            work_id: Some(w.work_id),
        });
        works.push(w);
    }
    let step_data = ContestStep {
        contest_id: s.contest_id,
        step_id: step,
        ordinal,
        script_version: Text::new("negative_nancy-v1").map_err(|_| invalid())?,
        move_name: movement,
        inputs: vec![],
        assignments,
    };
    let seq = push(
        tx,
        g,
        id,
        s.contest_id,
        EnvelopePayload::ContestStep(step_data.clone()),
    )?;
    squad_store::contest_steps::insert(tx, &step_data, seq)?;
    let source = squad_store::events::at(tx, seq.get())?;
    s.step_id = Some(step);
    for mut w in works {
        let data = stage_input(tx, s, &w.target)?;
        let binding: ExecutorBinding =
            serde_json::from_value(p.settings["bindings"][w.target.to_string()].clone())?;
        let (length, output, params_json): (u32, Option<u32>, String) = tx.query_row(
            "SELECT context_length,max_output,supported_params_json FROM catalog WHERE slug=?",
            [binding.model.as_str()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        let parameters: Vec<String> = serde_json::from_str(&params_json)?;
        let supports_structured_output = ["response_format", "structured_outputs"]
            .iter()
            .all(|key| parameters.iter().any(|p| p == key));
        let frozen = json!({"data":data,"prompt":p.settings["prompts"][name],"contextLength":length,"outputLimit":output.unwrap_or(65536),"visibleTokens":visible,"supportsStructuredOutput":supports_structured_output,"supportsReasoning":parameters.iter().any(|p|p=="reasoning")});
        let boundary = squad_store::history::project(
            tx,
            &HistoryProjection {
                context_id: w.context_id.clone(),
                origin_event_id: source.base.id,
                projection_key: Text::new("negative_nancy.input").map_err(|_| invalid())?,
                role: HistoryRole::User,
                name: None,
                content: frozen.to_string(),
                meta: HistoryMetadata::Anonymous { anonymous: True },
            },
        )?;
        w.history_through = boundary.ok_or_else(invalid)?;
        squad_store::work::insert(tx, &w, &binding, None)?;
        squad_store::contest_steps::attach_work(tx, step, &w)?;
        super::contests::queued(tx, g, &w)?;
    }
    save(tx, g, id, s)
}

/// Readiness avoids writing an empty engine receipt on every streaming wakeup.
pub fn needs_advance(db: &Connection, c: ContestId) -> Result<bool> {
    let s = load_state(db, c)?;
    if s.state.is_terminal() {
        return Ok(false);
    }
    if s.state == NegativeNancyStatus::Preflight {
        return Ok(chrono::Utc::now() >= plan(db, c)?.expires_at);
    }
    let setup = squad_store::negative_nancy::setup(db, c)?;
    let needs_hold:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM work WHERE kind='reply' AND step_id IS NULL AND status='queued' AND held_by_contest_id IS NULL AND trigger_event_seq>(SELECT MIN(e.seq) FROM events e JOIN contest_events ce ON ce.event_seq=e.seq WHERE ce.contest_id=? AND e.kind='user.message') AND target IN (SELECT value FROM json_each(?)))",params![c.to_string(),serde_json::to_string(&setup.participants)?],|r|r.get(0))?;
    if needs_hold {
        return Ok(true);
    }
    if s.state == NegativeNancyStatus::WaitingForParticipants {
        let waiting:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM work WHERE kind='reply' AND step_id IS NULL AND held_by_contest_id IS NULL AND status IN ('queued','running') AND json_type(scheduling_meta,'$.openModeDormant') IS NULL AND target IN (SELECT value FROM json_each(?)))",[serde_json::to_string(&setup.participants)?],|r|r.get(0))?;
        return Ok(!waiting);
    }
    let Some(step) = s.step_id else {
        return Ok(true);
    };
    Ok(!db.query_row(
        "SELECT EXISTS(SELECT 1 FROM work WHERE step_id=? AND status IN ('queued','running'))",
        [step.to_string()],
        |r| r.get::<_, bool>(0),
    )?)
}

/// Same-directory atomic publication makes a repeated final engine move safe after a crash.
fn publish(report: &NegativeNancyReport, markdown: &str) -> std::io::Result<()> {
    use std::io::Write;
    let path = std::path::Path::new(
        report
            .finished
            .saved_result_path
            .as_deref()
            .ok_or_else(|| std::io::Error::other("No report destination"))?,
    );
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| std::path::Path::new("."));
    let mut directory = std::fs::DirBuilder::new();
    directory.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        directory.mode(0o700);
    }
    directory.create(parent)?;
    let temporary = parent.join(format!(".nancy-{}.tmp", uuid::Uuid::new_v4()));
    let result = (|| {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut f = options.open(&temporary)?;
        f.write_all(markdown.as_bytes())?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&temporary, path)?;
        #[cfg(unix)]
        std::fs::File::open(parent)?.sync_all()?;
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(temporary);
    }
    result
}
