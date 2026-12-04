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
    let pack = PromptPack::from_override_dir(config.prompts.directory.as_deref())
        .map_err(|_| invalid())?;
    let mut steps = vec![];
    let mut names = vec![];
    for recipient in &recipients {
        let Recipient::Member(nick) = recipient else {
            return Err(invalid());
        };
        let history = super::bounds::history_bytes(tx, nick)?;
        names.push(nick.clone());
        steps.push(Step {
            repair_extra: Some(2048),
            kind: WorkKind::Reply,
            target: nick.to_string(),
            alternatives: vec![],
            template: super::bounds::template(&pack, "reply")?,
            schema: 0,
            data: history + body.len() as u64 + 512,
            visible: constants::REPLY_VISIBLE_TOKENS,
            calls: 1,
            attempts: 2,
        });
    }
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
        || crate::admission::upper_bound_from_usd(expected).map_err(|_| invalid())?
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
    if status != "pending_confirmation" {
        return Err(invalid());
    }
    if expires.parse::<DateTime>().map_err(|_| invalid())? <= g.accepted_at {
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
        tx.execute("UPDATE room_questions SET status='cancelled' WHERE run_id=? AND status='pending_confirmation'", [run.to_string()])?;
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
            SELECT s.run_id,w.work_id,w.target,w.status,w.error_json,w.rowid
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
    let mut q = db.prepare(&(cte.clone()+"SELECT run_id,target,status,json_extract(error_json,'$.code') FROM owned ORDER BY rowid DESC"))?;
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
    let mut q = db.prepare(&(cte.clone()+"SELECT w.run_id,e.sender,e.payload FROM owned w JOIN events e ON json_extract(e.payload,'$.workId')=w.work_id WHERE e.kind='message.final' ORDER BY e.seq"))?;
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
