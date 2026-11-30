//! Durable MCP ordinary questions. Replies use the normal room work and ledger.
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
    threshold: f64,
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
            StoreError::Domain(ErrorCode::DAILY_MAX_REACHED, _) => StoreError::Domain(
                ErrorCode::DAILY_MAX_REACHED,
                squad_store::accounting::preview_refusal(
                    expected,
                    minimum,
                    max,
                    squad_store::accounting::daily(tx, &day)?.spent_micros,
                ),
            ),
            other => other,
        });
    }
    let expires =
        g.accepted_at + chrono::Duration::milliseconds(constants::PREFLIGHT_EXPIRY_MS as i64);
    let status = if preconfirmed || expected <= threshold {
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
    let mut q = tx.prepare("SELECT work_id FROM work WHERE trigger_event_id=? AND status IN ('queued','running') AND contest_id IS NULL")?;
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
    let mut q = db.prepare("SELECT run_id,participants_json,estimated_usd,worst_case_usd,status,expires_at FROM room_questions ORDER BY rowid DESC")?;
    let rows = q
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, f64>(2)?,
                r.get::<_, f64>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut out = vec![];
    for (id, names, estimate, worst, mut status, expires) in rows {
        let (queued,running,completed,failed,cancelled): (i64,i64,i64,i64,i64) = db.query_row("SELECT COUNT(*) FILTER(WHERE status='queued'),COUNT(*) FILTER(WHERE status='running'),COUNT(*) FILTER(WHERE status='completed'),COUNT(*) FILTER(WHERE status='failed'),COUNT(*) FILTER(WHERE status='cancelled') FROM work WHERE trigger_event_id=?", [&id], |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))?;
        let names: Vec<MemberNick> = serde_json::from_str(&names)?;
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
        let (calls,cost,unknown): (i64,i64,i64) = db.query_row("SELECT COUNT(*),COALESCE(SUM(a.reported_cost_micros),0),COALESCE(SUM(a.unresolved),0) FROM attempts a JOIN work w ON w.work_id=a.work_id WHERE w.trigger_event_id=?", [&id], |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
        let reserved: i64 = db.query_row("SELECT COALESCE(SUM(r.amount_micros),0) FROM reservations r JOIN work w ON w.work_id=r.work_id WHERE w.trigger_event_id=?", [&id], |r|r.get(0))?;
        let mut replies = vec![];
        let mut e = db.prepare("SELECT seq FROM events WHERE kind='message.final' AND json_extract(payload,'$.triggerEventId')=? ORDER BY seq")?;
        for seq in e.query_map([&id], |r| r.get::<_, i64>(0))? {
            let event = squad_store::events::at(db, seq?)?;
            if let EnvelopePayload::MessageFinal(reply) = event.content
                && let Actor::Member(member) = event.base.sender
            {
                replies.push(serde_json::json!({"member":member,"reply":reply.content}));
            }
        }
        let mut member_replies = Vec::new();
        for member in &names {
            let work: Option<(String,Option<String>)> = db.query_row(
                "SELECT status,json_extract(error_json,'$.code') FROM work WHERE trigger_event_id=? AND target=? ORDER BY rowid DESC LIMIT 1",
                params![id,member.as_str()], |r| Ok((r.get(0)?,r.get(1)?)),
            ).optional()?;
            let (member_status, error) = work.unwrap_or_else(|| {
                (
                    if status == "pending_confirmation" {
                        "pending_confirmation"
                    } else if status == "cancelled" || status == "expired" {
                        status.as_str()
                    } else {
                        "failed"
                    }
                    .into(),
                    None,
                )
            });
            let reply = replies
                .iter()
                .find(|r| r["member"] == member.as_str())
                .map(|r| r["reply"].clone());
            member_replies.push(serde_json::json!({"member":member,"status":member_status,"reply":reply,"error":error}));
        }
        let mut q = db.prepare("SELECT json_extract(error_json,'$.code') FROM work WHERE trigger_event_id=?1 AND error_json IS NOT NULL UNION SELECT json_extract(payload,'$.code') FROM events WHERE kind='error' AND correlation_id=?1")?;
        let errors = q
            .query_map([&id], |r| r.get::<_, Option<String>>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
        out.push(serde_json::json!({"runId":id,"kind":"question","status":status,"participants":names,"estimatedUsd":estimate,"worstCaseUsd":worst,"reservedUsd":reserved as f64/1e6,"expiresAt":expires,"reservationPolicy":"Each provider attempt reserves its full bounded cost before it starts; the run can stop at the daily cap.","work":{"queued":queued,"running":running,"completed":completed,"failed":failed,"cancelled":cancelled},"usage":{"calls":calls,"costUsd":cost as f64/1e6,"unknownCalls":unknown},"replies":member_replies,"errors":errors}));
    }
    Ok(out)
}
