//! Exact failed-seat checkpoints; completed siblings never need another model call.
use super::*;
use std::collections::BTreeSet;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct Seat {
    pub target: Target,
    pub material: Value,
    pub failed_models: BTreeSet<String>,
}
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct Checkpoint {
    pub stage: BassAckwardsPrdStatus,
    pub seats: Vec<Seat>,
    pub accepted: Vec<(Work, Value, EventId)>,
}

pub fn retained_stage_for_source(
    db: &Connection,
    source: Option<&SavedFollowup>,
    end_result: &str,
    today: Option<&str>,
) -> Result<Option<ContestId>> {
    let floor = squad_store::events::boundaries(db)?
        .replay_floor
        .map_or(0, |v| v.get());
    let mut q = db.prepare("SELECT c.contest_id,e.payload,e.id FROM contests c JOIN events e ON e.kind='bass_ackwards_prd.setup' AND json_extract(e.payload,'$.contestId')=c.contest_id WHERE c.kind='bass_ackwards_prd' AND c.epoch=(SELECT epoch FROM room_meta) AND json_extract(c.state_json,'$.state')='FAILED' AND e.seq>? AND NOT EXISTS(SELECT 1 FROM superseded x WHERE x.superseded_event_id=e.id) ORDER BY c.updated_seq DESC,e.seq DESC")?;
    for row in q.query_map([floor], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
        ))
    })? {
        let (id, payload, setup_event) = row?;
        let id: ContestId = id.parse().map_err(|_| invalid())?;
        if store::optional::<Checkpoint>(db, id, "stage_recovery")?.is_none()
            || store::optional::<ContestId>(db, id, "stage_recovered_by")?.is_some()
        {
            continue;
        }
        let setup = store::setup(db, id)?;
        let previous: Value = serde_json::from_str(&payload)?;
        let saved = previous["settings"]["savedFollowup"]
            .as_str()
            .and_then(|v| serde_json::from_str::<SavedFollowup>(v).ok())
            .or_else(|| {
                serde_json::from_value::<SavedFollowup>(
                    previous["settings"]["savedFollowup"].clone(),
                )
                .ok()
            });
        let matches = match source {
            Some(source) => {
                source.mode == FollowupMode::Prd
                    && (saved.is_some_and(|prior| {
                        source.question == prior.question
                            && source.plan == prior.plan
                            && source.final_entries == prior.final_entries
                            && source.findings == prior.findings
                            && source.summary == prior.summary
                            && source.prd_staged == prior.prd_staged
                    }) || (source.question.to_string() == setup_event
                        && source.plan.is_none()
                        && source.final_entries.is_empty()
                        && source.findings.is_empty()))
            }
            None => setup.end_result == end_result && setup.today.as_deref() == today,
        };
        if matches {
            return Ok(Some(id));
        }
    }
    Ok(None)
}

fn failed_seats(
    tx: &Connection,
    state: &BassAckwardsPrdState,
    failed: &[WorkId],
) -> Result<Vec<Seat>> {
    let mut seats = vec![];
    for wid in failed {
        let (work, binding) = squad_store::work::template(tx, *wid)?.ok_or_else(invalid)?;
        let raw: String = tx.query_row(
            "SELECT scheduling_meta FROM work WHERE work_id=?",
            [wid.to_string()],
            |r| r.get(0),
        )?;
        let meta: Value = serde_json::from_str(&raw)?;
        let mut failed_models: BTreeSet<String> = meta
            .get("failedModels")
            .cloned()
            .map(serde_json::from_value)
            .transpose()?
            .unwrap_or_default();
        let record = squad_store::work::record(tx, *wid)?.ok_or_else(invalid)?;
        // An account-wide allowance refusal pauses work; it is not evidence
        // against this model. Keep genuine failures from earlier bindings.
        if record
            .error
            .as_ref()
            .and_then(squad_protocol::free_quota::reset)
            .is_none()
        {
            failed_models.insert(binding.model.to_string());
        }
        seats.push(Seat {
            target: work.target,
            material: store::get(tx, state.contest_id, &format!("work:{wid}"))?,
            failed_models,
        });
    }
    Ok(seats)
}

pub(super) fn finalization_metadata(
    tx: &Transaction<'_>,
    g: &mut CommitGroup,
    id: EventId,
    state: &BassAckwardsPrdState,
    failed: &[WorkId],
) -> Result<()> {
    let seats = failed_seats(tx, state, failed)?;
    metadata(
        tx,
        g,
        id,
        state,
        &seats,
        "Final must-have decisions were not applied; the last validated PRD is preserved.",
    )
}

fn metadata(
    tx: &Transaction<'_>,
    g: &mut CommitGroup,
    id: EventId,
    state: &BassAckwardsPrdState,
    seats: &[Seat],
    missing: &str,
) -> Result<()> {
    artifact(
        tx,
        g,
        id,
        state,
        "recovery",
        json!({
            "stage":state.state,
            "seats":seats.iter().map(|seat|json!({"target":seat.target,"failedModels":seat.failed_models})).collect::<Vec<_>>(),
            "missing":missing,
        }),
    )?;
    Ok(())
}

pub(super) fn checkpoint(
    tx: &Transaction<'_>,
    g: &mut CommitGroup,
    id: EventId,
    state: &BassAckwardsPrdState,
    failed: &[WorkId],
    accepted: &[(Work, Value, EventId)],
) -> Result<()> {
    let seats = failed_seats(tx, state, failed)?;
    let missing = match state.state {
        BassAckwardsPrdStatus::DefiningDone => {
            "Completion criteria are missing; backward planning and the PRD remain unfinished."
        }
        BassAckwardsPrdStatus::FreezingDone => {
            "Acceptance criteria are missing; backward planning and the PRD remain unfinished."
        }
        BassAckwardsPrdStatus::BuildingTrees => {
            "A backward plan is missing; the merged PRD and its reviews remain unfinished."
        }
        BassAckwardsPrdStatus::Merging => {
            "The merged PRD is missing; reviews and final must-have decisions remain unfinished."
        }
        BassAckwardsPrdStatus::Revising => {
            "Review revisions are missing; final must-have decisions and finalization remain unfinished."
        }
        BassAckwardsPrdStatus::Applying => {
            "Human notes were not applied; the last validated document is preserved."
        }
        _ => "The saved PRD step has not been completed.",
    };
    let checkpoint = Checkpoint {
        stage: state.state,
        seats,
        accepted: accepted.to_vec(),
    };
    store::put(tx, state.contest_id, "stage_recovery", &checkpoint)?;
    metadata(tx, g, id, state, &checkpoint.seats, missing)?;
    g.push(
        tx,
        super::super::envelope(
            id,
            Actor::System,
            vec![Recipient::Me],
            EnvelopePayload::SystemNotice(SystemNotice {
                code: Text::new("PRD_STAGE_STOPPED").expect("notice"),
                text: Text::diagnostic(format!(
                    "{missing} Exact step inputs and completed sibling answers are saved."
                )),
                work_id: None,
                debate_id: None,
                case_id: None,
                contest_id: Some(state.contest_id),
            }),
        ),
    )?;
    Ok(())
}

pub(super) fn copy(db: &Connection, source: ContestId, destination: ContestId) -> Result<()> {
    let mut q =
        db.prepare("SELECT record_key,body FROM bass_ackwards_prd_records WHERE contest_id=?")?;
    for row in q.query_map([source.to_string()], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
    })? {
        let (key, raw) = row?;
        if matches!(
            key.as_str(),
            "setup"
                | "prompts"
                | "saved"
                | "report"
                | "checks"
                | "judge_failed"
                | "unfinished_stage"
                | "stage_recovery"
                | "stage_recovered_by"
                | "resume_merge"
                | "resume_finalization"
                | "resume_stage"
                | "retained_stage_source"
                | "retained_merge_source"
                | "retained_finalization_source"
                | "merge_assemble_only"
        ) {
            continue;
        }
        store::put(db, destination, &key, &serde_json::from_str::<Value>(&raw)?)?;
    }
    let checkpoint: Checkpoint = store::get(db, source, "stage_recovery")?;
    store::put(db, destination, "resume_stage", &checkpoint.stage)?;
    store::put(db, destination, "retained_stage_checkpoint", &checkpoint)?;
    store::put(db, destination, "retained_stage_source", &source)
}

pub(super) fn recovered(
    tx: &Transaction<'_>,
    g: &mut CommitGroup,
    id: EventId,
    state: &BassAckwardsPrdState,
) -> Result<()> {
    let Some(stage) =
        store::optional::<BassAckwardsPrdStatus>(tx, state.contest_id, "resume_stage")?
    else {
        return Ok(());
    };
    if stage != state.state {
        return Ok(());
    }
    let mut source = store::optional::<ContestId>(tx, state.contest_id, "retained_stage_source")?;
    let mut seen = BTreeSet::new();
    while let Some(previous) = source {
        if !seen.insert(previous) {
            break;
        }
        store::put(tx, previous, "stage_recovered_by", &state.contest_id)?;
        g.push(tx,super::super::envelope(id,Actor::System,vec![Recipient::Me],EnvelopePayload::SystemNotice(SystemNotice {
            code:Text::new("PRD_STAGE_RECOVERED").expect("notice"),text:Text::diagnostic("A retained retry completed this PRD step. Continue with the current result or inspect the saved earlier checkpoint."),
            work_id:None,debate_id:None,case_id:None,contest_id:Some(previous),
        })))?;
        source = store::optional(tx, previous, "retained_stage_source")?;
    }
    Ok(())
}

pub(super) fn original_seat(
    db: &Connection,
    contest: ContestId,
    stage: BassAckwardsPrdStatus,
    target: &Target,
) -> Result<Option<Seat>> {
    let checkpoint = store::optional::<Checkpoint>(db, contest, "retained_stage_checkpoint")?;
    Ok(checkpoint
        .filter(|v| v.stage == stage)
        .and_then(|v| v.seats.into_iter().find(|v| &v.target == target)))
}
