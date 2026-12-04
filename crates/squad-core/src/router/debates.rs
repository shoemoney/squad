//! Versioned debate lifecycle commits. The engine chooses signals; this gate
//! checks their durable evidence and never runs a round strategy.
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use squad_protocol::*;
use squad_store::{Result, StoreError, commit::CommitGroup};

pub fn invalid() -> StoreError {
    StoreError::Domain(
        ErrorCode::INVALID_STATE_TRANSITION,
        "Invalid debate transition",
    )
}
pub fn save(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    state: &DebateState,
    expected: Option<u64>,
) -> Result<()> {
    state.validate().map_err(|_| invalid())?;
    let seq = group.push(
        tx,
        super::envelope(
            id,
            Actor::System,
            vec![Recipient::Me],
            EnvelopePayload::DebateState(state.clone()),
        ),
    )?;
    squad_store::contests::save_debate(tx, state, expected, seq)?;
    squad_store::contests::associate(tx, state.debate_id, ContestKind::Debate, seq)?;
    if state.state.is_terminal() {
        if state.state == DebateStatus::Failed {
            cancel_unsent(tx, group, id, state.debate_id)?;
        }
        release_terminal_plan(tx, state.debate_id)?;
        squad_store::history::release(tx, state.debate_id)?;
        tx.execute("UPDATE work SET held_by_contest_id=NULL,runnable=1 WHERE held_by_contest_id=? AND status='queued'", [state.debate_id.to_string()])?;
    }
    Ok(())
}

fn cancel_unsent(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    debate: DebateId,
) -> Result<()> {
    let mut work = tx.prepare(
        "SELECT w.work_id FROM work w
         WHERE w.debate_id=? AND w.status IN ('queued','running')
           AND NOT EXISTS(SELECT 1 FROM attempts a WHERE a.work_id=w.work_id
               AND a.attempt=w.attempt AND a.unresolved=1)
           AND NOT EXISTS(SELECT 1 FROM admission_starts s
               WHERE s.generation_work_id=w.work_id AND s.state='sending')
         ORDER BY w.trigger_event_seq,w.work_id",
    )?;
    let ids = work
        .query_map([debate.to_string()], |row| row.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut prepared = tx.prepare(
        "SELECT start_id FROM admission_starts WHERE generation_work_id=? AND state='prepared'
           AND sent_at IS NULL AND provider_request_id IS NULL",
    )?;
    for work in &ids {
        let starts = prepared
            .query_map([work], |row| row.get::<_, String>(0))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        for start in starts {
            crate::admission::abandon_prepared_in(tx, &start)
                .map_err(|_| StoreError::Unavailable)?;
        }
    }
    super::stop::cancel_work(tx, group, id, ids)
}

/// Return unused cash. Keep the plan identity until outstanding sends settle.
pub(crate) fn release_terminal_plan(tx: &Transaction<'_>, debate: DebateId) -> Result<()> {
    let debate = debate.to_string();
    let mut reservations = tx.prepare(
        "SELECT r.reservation_id,r.day,r.amount_micros FROM reservations r
         JOIN contests c ON c.contest_id=r.contest_id
         WHERE c.contest_id=? AND c.kind='debate' AND c.active=0
           AND r.work_id IS NULL AND r.unresolved=0",
    )?;
    let rows = reservations
        .query_map([&debate], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    if rows.is_empty() {
        return Ok(());
    }
    let in_flight: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM attempts a
         WHERE a.debate_id=?1 AND (a.unresolved=1 OR EXISTS(
             SELECT 1 FROM admission_starts s WHERE s.state IN ('sending','unknown')
             AND ((s.generation_work_id=a.work_id AND s.generation_attempt=a.attempt)
               OR (s.work_id=a.work_id AND s.attempt=a.attempt)))))",
        [&debate],
        |row| row.get(0),
    )?;
    for (reservation, day, amount) in rows {
        if amount != 0 {
            squad_store::accounting::release_daily(tx, &day, amount)?;
        }
        if in_flight {
            tx.execute(
                "UPDATE reservations SET amount_micros=0,amount_usd=0 WHERE reservation_id=?",
                [reservation],
            )?;
        } else {
            tx.execute(
                "DELETE FROM reservations WHERE reservation_id=?",
                [reservation],
            )?;
        }
    }
    Ok(())
}
pub fn prepare(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    request: &Request,
    bindings: &std::collections::BTreeMap<String, ExecutorBinding>,
) -> Result<()> {
    let Request::UserMessage {
        parsed:
            ParsedInput::Debate {
                debaters,
                rounds,
                judge_requested,
                ..
            },
        ..
    } = request
    else {
        return Err(invalid());
    };
    let state = DebateState {
        debate_id: ContestId::new(),
        state: DebateStatus::Preparing,
        debaters: debaters.clone(),
        round: 0,
        total_rounds: u32::from(*rounds),
        judge_model: bindings
            .get("judge")
            .map(|b| b.model.to_string())
            .unwrap_or_default(),
        judge_requested: *judge_requested,
        state_version: 1,
        terminal_reason: None,
        case_id: None,
        case_ids: vec![],
    };
    save(tx, group, id, &state, None)?;
    tx.execute(
        "UPDATE contests SET pending_request_json=? WHERE contest_id=?",
        params![serde_json::to_string(request)?, state.debate_id.to_string()],
    )?;
    let Request::UserMessage { input, .. } = request else {
        return Err(invalid());
    };
    let mut sources = Vec::new();
    for source in input.reply_to.iter().flatten() {
        sources.push(
            squad_store::events::by_id(tx, *source)?.ok_or(StoreError::Domain(
                ErrorCode::INVALID_REFERENCE,
                "Invalid solution reference",
            ))?,
        );
    }
    if sources.is_empty() {
        for nick in debaters {
            let seq:Option<i64>=tx.query_row("SELECT MAX(seq) FROM events WHERE kind='message.final' AND sender=? AND NOT EXISTS(SELECT 1 FROM superseded WHERE superseded_event_id=events.id)",[nick.as_str()],|r|r.get(0)).optional()?.flatten();
            if let Some(seq) = seq {
                sources.push(squad_store::events::at(tx, seq)?);
            }
        }
    }
    let quotes = super::references::quotes(tx, input.quote.as_deref().unwrap_or_default())?;
    squad_store::contest_steps::private_map(
        tx,
        state.debate_id,
        "admission",
        &serde_json::json!({"request":request,"sources":sources,"quotes":quotes}),
    )?;
    Ok(())
}
fn evidence(db: &Connection, event: EventId, state: &DebateState, kind: &str) -> Result<()> {
    let event = squad_store::events::by_id(db, event)?.ok_or_else(invalid)?;
    let valid = match (&event.content, kind) {
        (EnvelopePayload::DebateTurn(t), "turn") => {
            t.debate_id == state.debate_id
                && t.round == state.round
                && state.debaters.contains(&t.speaker)
        }
        (EnvelopePayload::DebateRoundScore(s), "score") => s.validate_against(state).is_ok(),
        (EnvelopePayload::Verdict(v), "verdict") => v
            .validate_against(state, &squad_store::round_scores::tally(db, state)?)
            .is_ok(),
        _ => false,
    };
    if !valid {
        return Err(invalid());
    }
    Ok(())
}
pub fn transition(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    submission: ContestTransitionSubmission,
) -> Result<()> {
    let (contest, version, signal) = submission.into_debate().map_err(|_| invalid())?;
    let mut state = squad_store::contests::debate(tx, contest)?;
    if state.state_version != version {
        return Err(invalid());
    }
    if matches!(
        signal,
        DebateTransition::Confirm
            | DebateTransition::JudgeOnlyConfirmed
            | DebateTransition::Cancel
            | DebateTransition::JudgeOnlyCancelled
            | DebateTransition::Expire
            | DebateTransition::JudgeOnlyExpired
    ) {
        let plan: Option<String> = tx.query_row(
            "SELECT plan_id FROM contests WHERE contest_id=?",
            [contest.to_string()],
            |r| r.get(0),
        )?;
        let plan = plan.ok_or_else(invalid)?.parse().map_err(|_| invalid())?;
        if matches!(
            signal,
            DebateTransition::Expire | DebateTransition::JudgeOnlyExpired
        ) {
            let expired: bool = tx.query_row(
                "SELECT expires_at<=? FROM contests WHERE contest_id=?",
                params![group.accepted_at.to_rfc3339(), contest.to_string()],
                |r| r.get(0),
            )?;
            if !expired {
                return Err(invalid());
            }
        }
        super::preflight::resolve(
            tx,
            group,
            id,
            contest,
            plan,
            matches!(
                signal,
                DebateTransition::Cancel | DebateTransition::JudgeOnlyCancelled
            ),
        )?;
        return Ok(());
    }
    if matches!(
        signal,
        DebateTransition::OpeningBarrierCommitted
            | DebateTransition::NumberedBarrierCommitted
            | DebateTransition::JudgedFinalBarrierCommitted
            | DebateTransition::UnjudgedFinalBarrierCommitted
    ) {
        let committed:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM contest_steps WHERE contest_id=? AND committed=1 AND updated_seq>(SELECT updated_seq FROM contests WHERE contest_id=?))",params![contest.to_string(),contest.to_string()],|r|r.get(0))?;
        if !committed {
            return Err(invalid());
        }
    }
    use DebateStatus as S;
    use DebateTransition as T;
    let next = match signal {
        T::Prepare if state.state == S::Preparing => S::Preparing,
        T::PlanReady | T::JudgeOnlyPlanReady if state.state == S::Preparing => {
            let ready: bool = tx.query_row(
                "SELECT plan_json IS NOT NULL FROM contests WHERE contest_id=?",
                [contest.to_string()],
                |r| r.get(0),
            )?;
            if !ready {
                return Err(invalid());
            }
            S::AwaitingConfirmation
        }
        T::PlanRejected if state.state == S::Preparing => S::Rejected,
        T::Confirm if state.state == S::AwaitingConfirmation => S::WaitingForDebaters,
        T::Cancel if state.state == S::AwaitingConfirmation => S::Cancelled,
        T::Expire if state.state == S::AwaitingConfirmation => S::Expired,
        T::WaitForDebaters if state.state == S::WaitingForDebaters => S::WaitingForDebaters,
        T::DebatersReady if state.state == S::WaitingForDebaters => {
            let pending:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM work WHERE kind='reply' AND status IN ('queued','running') AND held_by_contest_id IS NULL AND target IN (?,?))",params![state.debaters[0].as_str(),state.debaters[1].as_str()],|r|r.get(0))?;
            if pending {
                return Err(invalid());
            }
            S::RoundRunning
        }
        T::RoundEntered if state.state == S::RoundRunning => {
            let count:i64=tx.query_row("SELECT COUNT(*) FROM work WHERE debate_id=? AND round=? AND kind='debate.turn' AND history_through IS NOT NULL AND json_type(scheduling_meta,'$.replacedBy') IS NULL",params![contest.to_string(),state.round],|r|r.get(0))?;
            if count != 2 {
                return Err(invalid());
            }
            S::RoundRunning
        }
        T::SlotResolved { outcome_event_id } if state.state == S::RoundRunning => {
            evidence(tx, outcome_event_id, &state, "turn")?;
            S::RoundRunning
        }
        T::RoundResolved if state.state == S::RoundRunning => {
            let count:i64=tx.query_row("SELECT COUNT(DISTINCT json_extract(payload,'$.speaker')) FROM events WHERE kind='debate.turn' AND json_extract(payload,'$.debateId')=? AND json_extract(payload,'$.round')=?",params![contest.to_string(),state.round],|r|r.get(0))?;
            if count != 2 {
                return Err(invalid());
            }
            S::RoundCommitting
        }
        T::OpeningBarrierCommitted if state.state == S::RoundCommitting && state.round == 0 => {
            state.round = 1;
            S::RoundRunning
        }
        T::NumberedBarrierCommitted
            if state.state == S::RoundCommitting
                && state.round > 0
                && state.round < state.total_rounds =>
        {
            state.round += 1;
            S::RoundRunning
        }
        T::JudgedFinalBarrierCommitted
            if state.state == S::RoundCommitting
                && state.round == state.total_rounds
                && state.judge_requested =>
        {
            S::Judging
        }
        T::UnjudgedFinalBarrierCommitted
            if state.state == S::RoundCommitting
                && state.round == state.total_rounds
                && !state.judge_requested =>
        {
            S::CompleteUnjudged
        }
        T::VerdictAccepted { verdict_event_id } if state.state == S::Judging => {
            evidence(tx, verdict_event_id, &state, "verdict")?;
            S::Completed
        }
        T::FinalJudgingFailed if state.state == S::Judging => S::Failed,
        T::StopRequested if !state.state.is_terminal() => S::Stopping,
        T::StopCommitted if state.state == S::Stopping => S::Stopped,
        T::UnrecoverableFailure if !state.state.is_terminal() => S::Failed,
        T::RoundScoreAccepted { score_event_id }
            if matches!(
                state.state,
                S::RoundRunning | S::RoundCommitting | S::Judging
            ) =>
        {
            evidence(tx, score_event_id, &state, "score")?;
            state.state.clone()
        }
        T::RoundScoringFinished if state.state == S::Judging => {
            let pending:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM work WHERE debate_id=? AND kind='judge.round' AND status IN ('queued','running'))",[contest.to_string()],|r|r.get(0))?;
            if pending {
                return Err(invalid());
            }
            S::Judging
        }
        T::JudgeOnlyRequested
            if matches!(state.state, S::Stopped | S::CompleteUnjudged | S::Failed) =>
        {
            tx.execute(
                "UPDATE contests SET pending_request_json=? WHERE contest_id=?",
                params![
                    serde_json::json!({"priorState":state}).to_string(),
                    contest.to_string()
                ],
            )?;
            S::Preparing
        }
        T::JudgeOnlyConfirmed if state.state == S::AwaitingConfirmation => S::Judging,
        T::JudgeOnlyCancelled | T::JudgeOnlyExpired | T::JudgeOnlyPlanRejected
            if matches!(state.state, S::Preparing | S::AwaitingConfirmation) =>
        {
            let pending: String = tx.query_row(
                "SELECT pending_request_json FROM contests WHERE contest_id=?",
                [contest.to_string()],
                |r| r.get(0),
            )?;
            let prior: DebateState = serde_json::from_value(
                serde_json::from_str::<serde_json::Value>(&pending)?["priorState"].clone(),
            )?;
            state = prior;
            state.state.clone()
        }
        _ => return Err(invalid()),
    };
    state.state = next;
    state.state_version = version + 1;
    save(tx, group, id, &state, Some(version))
}
#[cfg(test)]
mod plan_teardown_tests {
    use super::*;

    #[test]
    fn failed_debate_keeps_plan_while_a_closing_turn_is_sending_or_unknown() {
        for phase in ["sending", "unknown"] {
            let store = squad_store::Store::open(":memory:").unwrap();
            store.call(move |db| {
                let tx = db.transaction()?;
                let mut group = CommitGroup::speculative(&tx)?;
                let id = EventId::new();
                let now = group.accepted_at.to_rfc3339();
                let day = "2026-12-04";
                let contest = ContestId::new();
                let plan = PlanId::new();
                let pool = format!("plan:{plan}");
                let mut state = DebateState {
                    debate_id: contest,
                    state: DebateStatus::Preparing,
                    debaters: ["alice".parse().unwrap(), "bob".parse().unwrap()],
                    round: 0,
                    total_rounds: 2,
                    judge_model: "fixture/judge".into(),
                    judge_requested: true,
                    state_version: 1,
                    terminal_reason: None,
                    case_id: None,
                    case_ids: vec![],
                };
                save(&tx, &mut group, id, &state, None)?;
                tx.execute("UPDATE contests SET plan_id=? WHERE contest_id=?",
                    params![plan.to_string(), contest.to_string()])?;
                squad_store::accounting::reserve(&tx, &pool, None, day, 100, 1_000_000)?;
                tx.execute("UPDATE reservations SET contest_id=?,plan_id=? WHERE reservation_id=?",
                    params![contest.to_string(), plan.to_string(), &pool])?;
                // The physical send owns 40 micros independently of the 100
                // still available for unsent calls on the canonical plan.
                let work = WorkId::new().to_string();
                tx.execute(
                    "INSERT INTO attempts(work_id,attempt,epoch,target,context_id,model,day,started_at,
                       outcome,unresolved,debate_id,contest_id)
                     VALUES (?1,1,1,'alice','alice','fixture/turn',?2,?3,'unknown',1,?4,?4)",
                    params![&work, day, &now, contest.to_string()],
                )?;
                tx.execute(
                    "INSERT INTO admission_starts(start_id,run_id,job_id,scope,fingerprint,amount_micros,
                       day,state,prepared_at,sent_at,generation_work_id,generation_attempt)
                     VALUES ('closing-turn','native-room','closing-turn','wire','fixture',40,?1,?2,?3,?3,?4,1)",
                    params![day, phase, &now, &work],
                )?;
                tx.execute("UPDATE spend_daily SET reserved_micros=140,unknown_calls=1 WHERE day=?", [day])?;

                state.state = DebateStatus::Failed;
                state.state_version = 2;
                state.terminal_reason = Some("COST_UNKNOWN".into());
                save(&tx, &mut group, EventId::new(), &state, Some(1))?;

                let retained: Option<i64> = tx.query_row(
                    "SELECT amount_micros FROM reservations WHERE reservation_id=?",
                    [&pool],
                    |row| row.get(0),
                ).optional()?;
                assert_eq!(retained, Some(0), "{phase}: retain plan identity, return only unused cash");
                assert_eq!(squad_store::accounting::daily(&tx, day)?.reserved_micros, 40);
                assert_eq!(squad_store::accounting::daily(&tx, day)?.unknown_calls, 1);
                let physical: (String, i64) = tx.query_row(
                    "SELECT state,amount_micros FROM admission_starts WHERE generation_work_id=?",
                    [&work],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )?;
                assert_eq!(physical, (phase.to_owned(), 40));

                tx.execute("UPDATE admission_starts SET state='settled',settled_cost_micros=11 WHERE generation_work_id=?", [&work])?;
                tx.execute("UPDATE attempts SET outcome='completed',unresolved=0,reported_cost_micros=11 WHERE work_id=?", [&work])?;
                tx.execute("UPDATE spend_daily SET spent_micros=11,reserved_micros=0,unknown_calls=0 WHERE day=?", [day])?;
                release_terminal_plan(&tx, contest)?;
                release_terminal_plan(&tx, contest)?;
                let removed: bool = tx.query_row(
                    "SELECT NOT EXISTS(SELECT 1 FROM reservations WHERE reservation_id=?)",
                    [&pool],
                    |row| row.get(0),
                )?;
                assert!(removed);
                let settled = squad_store::accounting::daily(&tx, day)?;
                assert_eq!((settled.spent_micros,settled.reserved_micros,settled.unknown_calls),(11,0,0));
                Ok(())
            }).unwrap();
        }
    }
}
