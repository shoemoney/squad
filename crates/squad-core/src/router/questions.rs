//! Durable MCP ordinary questions. Replies use the normal room work and ledger.
pub(crate) mod prepared;
use super::bounds::{Step, price};
use crate::prompts::PromptPack;
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use squad_protocol::*;
use squad_store::{Result, StoreError, commit::CommitGroup};
use std::collections::BTreeMap;

fn invalid() -> StoreError {
    StoreError::Domain(
        ErrorCode::INVALID_STATE_TRANSITION,
        "Question is no longer awaiting confirmation",
    )
}
fn question_steps(
    db: &Connection,
    names: &[MemberNick],
    body: &str,
    config: &SquadConfig,
) -> Result<Vec<Step>> {
    let pack = PromptPack::from_override_dir(config.prompts.directory.as_deref())
        .map_err(|_| invalid())?;
    let template = super::bounds::template(&pack, "reply")?;
    names
        .iter()
        .map(|nick| {
            let history = super::bounds::history_bytes(db, nick)?;
            Ok(Step {
                repair_extra: Some(2048),
                kind: WorkKind::Reply,
                target: nick.to_string(),
                alternatives: vec![],
                template,
                schema: 0,
                data: history + body.len() as u64 + 512,
                visible: constants::REPLY_VISIBLE_TOKENS,
                calls: 1,
                attempts: 2,
            })
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
pub fn prepare(
    tx: &Transaction<'_>,
    g: &mut CommitGroup,
    id: EventId,
    input: UserMessageInput,
    parsed: ParsedInput,
    preconfirmed: bool,
    roster: &[MemberNick],
    bindings: &BTreeMap<String, ExecutorBinding>,
    config: &SquadConfig,
    max: i64,
) -> Result<()> {
    let context = super::snapshot(tx, roster.to_vec())?;
    let meta = parser::SubmissionMeta::default();
    let authoritative = parse(input.text.as_str(), &meta, &context)
        .map_err(|_| StoreError::Domain(ErrorCode::INVALID_COMMAND, "Invalid ordinary question"))?;
    if authoritative != parsed {
        return Err(invalid());
    }
    let ParsedInput::Message {
        recipients, body, ..
    } = &parsed
    else {
        return Err(invalid());
    };
    let recipients = super::authorization::recipients(roster, recipients)?;
    let names = recipients
        .into_iter()
        .map(|recipient| match recipient {
            Recipient::Member(nick) => Ok(nick),
            _ => Err(invalid()),
        })
        .collect::<Result<Vec<_>>>()?;
    let steps = question_steps(tx, &names, body.as_str(), config)?;
    if steps.is_empty() {
        return Err(invalid());
    }
    let priced = price(tx, bindings, &steps)?;
    let expected = super::expected_cost::expected(tx, bindings, &steps)?;
    let minimum = priced.shares.values().copied().max().unwrap_or(0);
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    if let Err(failure) = squad_store::accounting::admit(tx, &day, minimum, max) {
        return Err(match failure {
            StoreError::Domain(ErrorCode::DAILY_MAX_REACHED, _)
            | StoreError::DomainOwned(ErrorCode::DAILY_MAX_REACHED, _) => StoreError::DomainOwned(
                ErrorCode::DAILY_MAX_REACHED,
                squad_store::accounting::preview_refusal_with_held(
                    expected,
                    minimum,
                    max,
                    squad_store::accounting::daily(tx, &day)?.spent_micros,
                    squad_store::accounting::daily(tx, &day)?.reserved_micros,
                ),
            ),
            other => other,
        });
    }
    let expires =
        g.accepted_at + chrono::Duration::milliseconds(constants::PREFLIGHT_EXPIRY_MS as i64);
    let status = if preconfirmed
        || u64::try_from(priced.reserved_micros).map_err(|_| invalid())?
            <= config.budget.ordinary_confirm_micros
    {
        "running"
    } else {
        "pending_confirmation"
    };
    let request = Request::UserMessage {
        input: input.clone(),
        parsed: parsed.clone(),
        preconfirmed: true,
    };
    tx.execute("INSERT INTO room_questions(run_id,request_json,participants_json,estimated_usd,worst_case_usd,status,expires_at) VALUES (?,?,?,?,?,?,?)", params![id.to_string(), serde_json::to_string(&request)?, serde_json::to_string(&names)?, expected, priced.reserved_usd(), status, expires.to_rfc3339()])?;
    if status == "running" {
        super::ordinary_message(tx, g, id, input, parsed, roster, bindings)?;
    }
    Ok(())
}

pub fn resolve(
    tx: &Transaction<'_>,
    g: &mut CommitGroup,
    id: EventId,
    run: EventId,
    confirm: bool,
    roster: &[MemberNick],
    bindings: &BTreeMap<String, ExecutorBinding>,
) -> Result<()> {
    let (status, expires, request): (String, String, String) = tx
        .query_row(
            "SELECT status,expires_at,request_json FROM room_questions WHERE run_id=?",
            [run.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?
        .ok_or(StoreError::Domain(
            ErrorCode::CONTEST_NOT_FOUND,
            "Question run not found",
        ))?;
    if status != "pending_confirmation" && (confirm || status != "expired") {
        return Err(invalid());
    }
    if confirm && expires.parse::<DateTime>().map_err(|_| invalid())? <= g.accepted_at {
        tx.execute(
            "UPDATE room_questions SET status='expired' WHERE run_id=?",
            [run.to_string()],
        )?;
        return Ok(());
    }
    if !confirm {
        prepared::retire_review(tx, run)?;
    }
    tx.execute(
        "UPDATE room_questions SET status=? WHERE run_id=?",
        params![
            if confirm { "running" } else { "cancelled" },
            run.to_string()
        ],
    )?;
    if confirm {
        let Request::UserMessage { input, parsed, .. } = serde_json::from_str(&request)? else {
            return Err(invalid());
        };
        super::ordinary_message(tx, g, run, input, parsed, roster, bindings)?;
    }
    let _ = id;
    Ok(())
}

pub fn cancel(tx: &Transaction<'_>, g: &mut CommitGroup, id: EventId, run: EventId) -> Result<()> {
    let exists: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM room_questions WHERE run_id=?)",
        [run.to_string()],
        |r| r.get(0),
    )?;
    if !exists {
        return Err(StoreError::Domain(
            ErrorCode::CONTEST_NOT_FOUND,
            "Question run not found",
        ));
    }
    prepared::retire_review(tx, run)?;
    let mut q = tx.prepare(
        "SELECT work_id FROM work WHERE status IN ('queued','running') AND contest_id IS NULL
         AND (trigger_event_id=?1 OR json_extract(scheduling_meta,'$.nativeJob.jobId')=?1)",
    )?;
    let ids = q
        .query_map([run.to_string()], |r| r.get(0))?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    if !ids.is_empty() {
        super::stop::cancel_work(tx, g, id, ids)?;
        tx.execute(
            "UPDATE room_questions SET status='cancelled' WHERE run_id=?",
            [run.to_string()],
        )?;
    } else {
        tx.execute("UPDATE room_questions SET status='cancelled' WHERE run_id=? AND status IN ('pending_confirmation','expired')", [run.to_string()])?;
    }
    Ok(())
}

pub fn list(db: &Connection) -> Result<Vec<serde_json::Value>> {
    selected(db, None)
}
pub fn get(db: &Connection, id: EventId) -> Result<Option<serde_json::Value>> {
    Ok(selected(db, Some(id))?.pop())
}
fn selected(db: &Connection, run: Option<EventId>) -> Result<Vec<serde_json::Value>> {
    let id = run.map(|id| id.to_string());
    let filter = if id.is_some() {
        "WHERE run_id=?1"
    } else {
        "WHERE ?1 IS NULL"
    };
    let cte = format!(
        "WITH selected AS (SELECT run_id FROM room_questions {filter}), owned AS (
            SELECT s.run_id,w.work_id,w.target,w.status,w.error_json,w.rowid,
                   json_type(w.scheduling_meta,'$.replacedBy') IS NULL AND NOT EXISTS (
                       SELECT 1 FROM superseded m WHERE m.superseded_message_id=w.message_id
                   ) AS current_work
            FROM work w JOIN selected s ON s.run_id=COALESCE(
                json_extract(w.scheduling_meta,'$.nativeJob.jobId'),w.trigger_event_id)
        ) "
    );
    let mut q = db.prepare(&format!("SELECT run_id,participants_json,estimated_usd,worst_case_usd,status,expires_at,json_extract(request_json,'$.review') FROM room_questions {filter} ORDER BY rowid DESC"))?;
    let rows = q
        .query_map([&id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, f64>(2)?,
                r.get::<_, f64>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, Option<String>>(6)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut work = BTreeMap::<String, Vec<(String, String, Option<String>)>>::new();
    let mut errors = BTreeMap::<String, std::collections::BTreeSet<String>>::new();
    let mut q = db.prepare(&(cte.clone()+"SELECT run_id,target,status,json_extract(error_json,'$.code') FROM owned WHERE current_work ORDER BY rowid DESC"))?;
    for row in q.query_map([&id], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, Option<String>>(3)?,
        ))
    })? {
        let (run, target, status, error) = row?;
        if let Some(error) = &error {
            errors.entry(run.clone()).or_default().insert(error.clone());
        }
        work.entry(run).or_default().push((target, status, error));
    }
    let mut paused = BTreeMap::<String, std::collections::BTreeSet<String>>::new();
    let now = chrono::Utc::now();
    {
        let mut q = db.prepare(
            &(cte.clone()
                + "SELECT work_id,run_id,target FROM owned WHERE status='queued' AND current_work"),
        )?;
        for row in q.query_map([&id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })? {
            let (work_id, run, target) = row?;
            let (_, binding) =
                squad_store::work::template(db, work_id.parse().map_err(|_| invalid())?)?
                    .ok_or_else(invalid)?;
            if super::quota_limits::paused(db, work_id.parse().map_err(|_| invalid())?, now)?
                || squad_store::free_quota::blocked(db, binding.model.as_str(), now)?
            {
                paused.entry(run).or_default().insert(target);
            }
        }
    }
    let mut usage = BTreeMap::new();
    let mut q = db.prepare(&(cte.clone()+"SELECT w.run_id,COUNT(*),COALESCE(SUM(a.reported_cost_micros),0),SUM(a.unresolved) FROM attempts a JOIN owned w ON w.work_id=a.work_id GROUP BY w.run_id"))?;
    for row in q.query_map([&id], |r| {
        Ok((
            r.get::<_, String>(0)?,
            (
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, i64>(3)?,
            ),
        ))
    })? {
        let (run, amount) = row?;
        usage.insert(run, amount);
    }
    let mut reservations = BTreeMap::new();
    let mut q = db.prepare(&(cte.clone()+"SELECT run_id,SUM(amount) FROM (
        SELECT w.run_id,r.amount_micros AS amount FROM reservations r JOIN owned w ON w.work_id=r.work_id
        UNION ALL SELECT w.run_id,a.amount_micros FROM admission_starts a JOIN owned w
            ON w.work_id=a.generation_work_id WHERE a.state IN ('prepared','sending','unknown')
        UNION ALL SELECT s.run_id,j.held_micros FROM admission_jobs j JOIN selected s ON j.job_id=s.run_id
    ) GROUP BY run_id"))?;
    for row in q.query_map([&id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))? {
        let (run, amount) = row?;
        reservations.insert(run, amount);
    }
    let mut replies = BTreeMap::<String, BTreeMap<String, serde_json::Value>>::new();
    let mut q = db.prepare(&(cte.clone()+"SELECT w.run_id,e.sender,e.payload FROM owned w JOIN events e ON json_extract(e.payload,'$.workId')=w.work_id WHERE e.kind='message.final' AND w.current_work ORDER BY e.seq"))?;
    for row in q.query_map([&id], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
        ))
    })? {
        let (run, sender, payload) = row?;
        let reply: Completion = serde_json::from_str(&payload)?;
        replies
            .entry(run)
            .or_default()
            .entry(sender)
            .or_insert(serde_json::json!(reply.content));
    }
    let mut q = db.prepare(&(cte+"SELECT e.correlation_id,json_extract(e.payload,'$.code') FROM events e JOIN selected s ON s.run_id=e.correlation_id WHERE e.kind='error'"))?;
    for row in q.query_map([&id], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?))
    })? {
        let (run, error) = row?;
        if let Some(error) = error {
            errors.entry(run).or_default().insert(error);
        }
    }
    let mut out = Vec::new();
    for (id, names, estimate, worst, mut status, expires, review) in rows {
        let names: Vec<MemberNick> = serde_json::from_str(&names)?;
        let work = work.remove(&id).unwrap_or_default();
        let count = |s: &str| work.iter().filter(|(_, status, _)| status == s).count() as i64;
        let (queued, running, completed, failed, cancelled) = (
            count("queued"),
            count("running"),
            count("completed"),
            count("failed"),
            count("cancelled"),
        );
        let paused_members = paused.remove(&id).unwrap_or_default();
        if status == "running"
            && running == 0
            && queued > 0
            && paused_members.len() as i64 == queued
        {
            status = "paused".into();
        }
        if status == "running" && queued + running == 0 {
            status = if failed > 0 {
                "failed"
            } else if cancelled > 0 {
                "cancelled"
            } else if completed == names.len() as i64 {
                "complete"
            } else {
                "failed"
            }
            .into();
        }
        if status == "pending_confirmation"
            && expires.parse::<DateTime>().map_err(|_| invalid())? <= chrono::Utc::now()
        {
            status = "expired".into();
        }
        let (calls, cost, unknown) = usage.remove(&id).unwrap_or_default();
        let reserved = reservations.remove(&id).unwrap_or_default();
        let replies = replies.remove(&id).unwrap_or_default();
        let member_replies=names.iter().map(|member| {
            let (member_status,error)=work.iter().find(|(target,_,_)|target==member.as_str()).map(|(_,s,e)|(s.as_str(),e.clone())).unwrap_or_else(||(if status=="pending_confirmation" || status=="cancelled" || status=="expired" {status.as_str()} else {"failed"},None));
            let member_status = if member_status == "queued" && paused_members.contains(member.as_str()) { "paused" } else { member_status };
            serde_json::json!({"member":member,"status":member_status,"reply":replies.get(member.as_str()),"error":error})
        }).collect::<Vec<_>>();
        let errors = errors.remove(&id).unwrap_or_default();
        let mut result = serde_json::json!({"runId":id,"kind":"question","status":status,"participants":names,"estimatedUsd":estimate,"worstCaseUsd":worst,"reservedUsd":reserved as f64/1e6,"expiresAt":expires,"reservationPolicy":"Each provider attempt reserves its full bounded cost before it starts; the run can stop at the daily cap.","work":{"queued":queued,"running":running,"completed":completed,"failed":failed,"cancelled":cancelled},"usage":{"calls":calls,"costUsd":cost as f64/1e6,"unknownCalls":unknown},"replies":member_replies,"errors":errors});
        if let Some(review) = review {
            let mut saved: QuestionPreflight = serde_json::from_str(&review)?;
            if status == "expired" {
                saved.reason = QuestionReviewReason::Expired;
            }
            result["review"] = serde_json::to_value(saved)?;
        }
        out.push(result);
    }
    Ok(out)
}

#[cfg(test)]
mod review_tests {
    use super::*;
    fn resumed_question(completed: bool) -> serde_json::Value {
        resumed_question_after_retry(completed, false)
    }
    fn resumed_question_after_retry(completed: bool, manual_retry: bool) -> serde_json::Value {
        let store = squad_store::Store::open(":memory:").unwrap();
        let run = EventId::new();
        store.commit(run, "fixture".into(), format!("resumed-{completed}"), move |tx, group| {
            let mut trigger = super::super::envelope(run, Actor::System, vec![Recipient::Me], EnvelopePayload::SystemNotice(SystemNotice { code: Text::new("FIXTURE").unwrap(), text: Text::new("Question input").unwrap(), work_id: None, debate_id: None, case_id: None, contest_id: None }));
            trigger.base.id = run;
            group.push(tx, trigger)?;
            tx.execute("INSERT INTO room_questions VALUES (?,'{}','[\"alice\"]',0,0,'running','2099-01-01T00:00:00Z')", [run.to_string()])?;
            let mut old_id = WorkId::new();
            let reply_to = MessageId::new();
            let mut work = Work { work_id: old_id, message_id: MessageId::new(), in_reply_to_message_id: Some(reply_to), kind: WorkKind::Reply, target: Target::Member("alice".parse().unwrap()), context_id: ContextId("alice".into()), trigger_event_id: run, history_through: HistoryPosition::new(1).unwrap(), attempt: 1, debate_id: None, round: None, replay: None, case_id: None, prompt_ref: None, max_output_tokens: None, contest_id: None, step_id: None };
            let binding = ExecutorBinding {model: Text::new("fixture/free").unwrap(), effort: ReasoningEffort::Low};
            squad_store::work::insert(tx, &work, &binding, None)?;
            if manual_retry {
                tx.execute("UPDATE work SET status='failed',runnable=0 WHERE work_id=?", [old_id.to_string()])?;
                super::super::retry::apply(tx, group, EventId::new(), old_id)?;
                let next: String = tx.query_row("SELECT replacement_work_id FROM superseded WHERE superseded_message_id=?", [work.message_id.to_string()], |r| r.get(0))?;
                old_id = next.parse().unwrap();
                work = squad_store::work::template(tx, old_id)?.unwrap().0;
            }
            let mut error = super::super::error(ErrorCode::RATE_LIMITED, "Daily quota exhausted");
            error.provider_status = Some(429);
            error.provider_message = Some(serde_json::json!({"error":{"message":"free-models-per-day-high-balance","metadata":{"quota_reset_ms":(group.accepted_at+chrono::Duration::hours(12)).timestamp_millis()}}}).to_string());
            tx.execute("INSERT INTO catalog VALUES ('fixture/free',1000000,65536,'{\"prompt\":\"0\",\"completion\":\"0\"}','[]',?)",[group.accepted_at.to_rfc3339()])?;
            assert!(super::super::failover::try_next(tx, group, EventId::new(), &work, &error)?);
            let next: String = tx.query_row("SELECT json_extract(scheduling_meta,'$.replacedBy') FROM work WHERE work_id=?", [old_id.to_string()], |r| r.get(0))?;
            let next_id = next.parse().unwrap();
            work = squad_store::work::template(tx, next_id)?.unwrap().0;
            if completed {
                let event = super::super::envelope(run, Actor::Member("alice".parse().unwrap()), vec![Recipient::Me], EnvelopePayload::MessageFinal(Completion { completed: CompletedGeneration { generation: GenerationIdentity {message_id:work.message_id,work_id:next_id,trigger_event_id:run,attempt:1}, model: binding.model, finish_reason: FinishReason::Stop, usage:None }, in_reply_to_message_id:reply_to,content:"Retained answer".into() }));
                let seq = group.push(tx,event)?;
                tx.execute("UPDATE work SET status='completed',runnable=0,completed_event_seq=? WHERE work_id=?",params![seq.get(),next_id.to_string()])?;
            }
            Ok(group.accepted(run))
        }).unwrap();
        store.call(move |db| Ok(get(db, run)?.unwrap())).unwrap()
    }

    #[test]
    fn resumed_question_counts_current_work_and_retains_answer() {
        let value = resumed_question(true);
        assert_eq!(value["status"], "complete");
        assert_eq!(value["work"]["completed"], 1);
        assert_eq!(value["work"]["failed"], 0);
        assert_eq!(value["replies"][0]["reply"], "Retained answer");
        assert_eq!(value["replies"][0]["status"], "completed");
    }

    #[test]
    fn resumed_question_reports_quota_wait_as_paused() {
        let value = resumed_question(false);
        assert_eq!(value["status"], "paused");
        assert_eq!(value["work"]["queued"], 1);
        assert_eq!(value["work"]["failed"], 0);
        assert_eq!(value["replies"][0]["status"], "paused");
    }

    #[test]
    fn quota_followup_manual_retry_counts_only_current_assignment() {
        for completed in [true, false] {
            let value = resumed_question_after_retry(completed, true);
            assert_eq!(value["work"]["failed"], 0, "{value}");
            assert_eq!(
                value["status"],
                if completed { "complete" } else { "paused" }
            );
            assert_eq!(
                value["work"][if completed { "completed" } else { "queued" }],
                1
            );
            assert_eq!(
                value["replies"][0]["status"],
                if completed { "completed" } else { "paused" }
            );
        }
    }

    #[test]
    fn review_reply_lookup_uses_trigger_index() {
        let mut db = Connection::open_in_memory().unwrap();
        squad_store::schema::migrate(&mut db).unwrap();
        let mut q=db.prepare("EXPLAIN QUERY PLAN SELECT payload,sender FROM events WHERE kind='message.final' AND json_extract(payload,'$.triggerEventId')=? ORDER BY seq").unwrap();
        let plan = q
            .query_map([EventId::new().to_string()], |r| r.get::<_, String>(3))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        assert!(
            plan.iter()
                .any(|p| p.contains("SEARCH events USING INDEX question_reply_trigger")),
            "{plan:?}"
        );
    }
    #[test]
    fn review_single_question_does_not_decode_unrelated_runs() {
        let mut db = Connection::open_in_memory().unwrap();
        squad_store::schema::migrate(&mut db).unwrap();
        let id = EventId::new();
        for (run, names) in [
            (id, r#"["a"]"#),
            (EventId::new(), r#"["invalid nickname"]"#),
        ] {
            db.execute("INSERT INTO room_questions VALUES (?,'{}',?,0,0,'pending_confirmation','2099-01-01T00:00:00Z')",params![run.to_string(),names]).unwrap();
        }
        let question = get(&db, id).unwrap().unwrap();
        assert_eq!(question["runId"], id.to_string());
    }
}
