//! Durable limits shared by every provider POST descended from one saved question.
use super::*;
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use squad_store::commit::{CommitGroup, CommitOutcome};

pub const REQUEST_LIMIT: u64 = 100;
pub const ELAPSED_SECONDS: i64 = 3600;
const PREFIX: &str = "chain.limits:";
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Budget {
    question: EventId,
    started: DateTime,
    deadline: DateTime,
    requests: u64,
    maximum: u64,
    stopped: bool,
}

fn source_question(payload: &serde_json::Value) -> Option<EventId> {
    payload
        .pointer("/settings/savedFollowup")
        .and_then(|value| {
            value
                .as_str()
                .and_then(|raw| serde_json::from_str::<SavedFollowup>(raw).ok())
                .or_else(|| serde_json::from_value::<SavedFollowup>(value.clone()).ok())
        })
        .map(|source| source.question)
        .or_else(|| {
            payload
                .pointer("/input/text")
                .or_else(|| payload.get("text"))
                .and_then(|v| v.as_str())
                .and_then(|s| s.strip_prefix(SAVED_FOLLOWUP_PREFIX))
                .and_then(|s| serde_json::from_str::<SavedFollowup>(s).ok())
                .map(|s| s.question)
        })
}
fn root_event(db: &Connection, mut event: EventId) -> Result<EventId> {
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..32 {
        if !seen.insert(event) {
            return Err(StoreError::Unavailable);
        }
        let raw: Option<String> = db
            .query_row(
                "SELECT payload FROM events WHERE id=?",
                [event.to_string()],
                |r| r.get(0),
            )
            .optional()?;
        let next = raw
            .as_deref()
            .map(serde_json::from_str::<serde_json::Value>)
            .transpose()?
            .as_ref()
            .and_then(source_question);
        match next {
            Some(next) => event = next,
            None => return Ok(event),
        }
    }
    Err(StoreError::Unavailable)
}
fn input_for(
    db: &Connection,
    contest: Option<ContestId>,
    trigger: Option<EventId>,
) -> Result<Option<EventId>> {
    let raw: Option<String> = db.query_row(
        "SELECT id FROM events WHERE (kind='user.message' OR kind LIKE '%.setup') AND (json_extract(payload,'$.contestId')=?1 OR id=?2 OR correlation_id=?2 OR seq IN (SELECT event_seq FROM contest_events WHERE contest_id=?1)) ORDER BY CASE WHEN kind='user.message' THEN 0 ELSE 1 END, seq LIMIT 1",
        params![contest.map(|c|c.to_string()),trigger.map(|t|t.to_string())],|r|r.get(0)).optional()?;
    raw.map(|s| s.parse().map_err(|_| StoreError::Unavailable))
        .transpose()
}
fn work_root(db: &Connection, work: &Work) -> Result<Option<EventId>> {
    if let Some(contest) = work.contest_id {
        let guided: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM contests WHERE contest_id=? AND kind IN ('tournament','blow_it_up','negative_nancy','bass_ackwards_prd'))",
            [contest.to_string()], |row| row.get(0),
        )?;
        if !guided {
            return Ok(None);
        }
    }
    input_for(db, work.contest_id, Some(work.trigger_event_id))?
        .map(|id| root_event(db, id))
        .transpose()
}
fn key(question: EventId) -> String {
    format!("{PREFIX}{question}")
}
fn load(db: &Connection, question: EventId) -> Result<Option<(ContestId, Budget)>> {
    let row: Option<(String,String)> = db.query_row("SELECT contest_id,map_json FROM contest_private_maps WHERE scope_key=? ORDER BY rowid LIMIT 1",[key(question)],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;
    row.map(|(id, raw)| {
        Ok((
            id.parse().map_err(|_| StoreError::Unavailable)?,
            serde_json::from_str(&raw)?,
        ))
    })
    .transpose()
}
fn save(db: &Connection, owner: ContestId, budget: &Budget) -> Result<()> {
    db.execute("INSERT INTO contest_private_maps(contest_id,scope_key,map_json) VALUES(?,?,?) ON CONFLICT(contest_id,scope_key) DO UPDATE SET map_json=excluded.map_json",params![owner.to_string(),key(budget.question),serde_json::to_string(budget)?])?;
    Ok(())
}
fn ensure(
    db: &Connection,
    owner: ContestId,
    question: EventId,
    now: DateTime,
) -> Result<(ContestId, Budget)> {
    if let Some(b) = load(db, question)? {
        return Ok(b);
    }
    let started = db
        .query_row(
            "SELECT accepted_at FROM events WHERE id=?",
            [question.to_string()],
            |r| r.get::<_, String>(0),
        )
        .optional()?
        .and_then(|s| s.parse().ok())
        .unwrap_or(now);
    let b = Budget {
        question,
        started,
        deadline: started + chrono::Duration::seconds(ELAPSED_SECONDS),
        requests: 0,
        maximum: REQUEST_LIMIT,
        stopped: false,
    };
    save(db, owner, &b)?;
    Ok((owner, b))
}
fn text(b: &Budget, now: DateTime) -> String {
    format!(
        "Plan chain: {} / {} provider requests authorized; {} / {} minutes elapsed. Defaults: 100 provider requests and 60 minutes per approved block. Saved work is kept.",
        b.requests,
        b.maximum,
        now.signed_duration_since(b.started).num_minutes().max(0),
        b.deadline.signed_duration_since(b.started).num_minutes()
    )
}
fn notice(
    tx: &Transaction<'_>,
    g: &mut CommitGroup,
    id: EventId,
    owner: ContestId,
    b: &Budget,
    code: &str,
    work: Option<WorkId>,
) -> Result<()> {
    let suffix = if b.stopped {
        " [r] Approve 100 more requests for 60 minutes with the chosen price class; [v] inspect saved work; [q/Esc] keep saved work and stop (recommended). Paid work still requires its separate quote and approval."
    } else {
        " /stop cancels."
    };
    g.push(
        tx,
        envelope(
            id,
            Actor::System,
            vec![Recipient::Me],
            EnvelopePayload::SystemNotice(SystemNotice {
                code: Text::new(format!("{code}:{}", b.question))
                    .map_err(|_| StoreError::Unavailable)?,
                text: Text::diagnostic(format!("{}{}", text(b, g.accepted_at), suffix)),
                work_id: work,
                debate_id: None,
                case_id: None,
                contest_id: Some(owner),
            }),
        ),
    )?;
    Ok(())
}
fn stop(
    tx: &Transaction<'_>,
    g: &mut CommitGroup,
    id: EventId,
    owner: ContestId,
    b: &mut Budget,
) -> Result<()> {
    b.stopped = true;
    save(tx, owner, b)?;
    let mut q = tx.prepare("SELECT contest_id FROM contests WHERE active=1 AND kind IN ('tournament','blow_it_up','negative_nancy','bass_ackwards_prd')")?;
    let ids = q
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    drop(q);
    for raw in ids {
        let contest: ContestId = raw.parse().map_err(|_| StoreError::Unavailable)?;
        if input_for(tx, Some(contest), None)?
            .map(|e| root_event(tx, e))
            .transpose()?
            != Some(b.question)
        {
            continue;
        }
        // Native PRD retains its precise failed-seat checkpoint and validated partial.
        let (kind, state, plan): (String, String, Option<String>) = tx.query_row(
            "SELECT kind,state_json,plan_id FROM contests WHERE contest_id=?",
            [&raw],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        if serde_json::from_str::<serde_json::Value>(&state)?["state"] == "PREFLIGHT" {
            let plan: PlanId = plan
                .ok_or(StoreError::Unavailable)?
                .parse()
                .map_err(|_| StoreError::Unavailable)?;
            if kind == "tournament" {
                // Cancellation never reserves money; zero grants no new spend.
                super::tournaments::resolve(tx, g, id, contest, plan, true, 0)?;
            } else {
                super::preflight::resolve(tx, g, id, contest, plan, true)?;
            }
            continue;
        }
        if kind == "bass_ackwards_prd" {
            super::bass_ackwards_prd::chain_limit_stop(
                tx,
                g,
                id,
                contest,
                &text(b, g.accepted_at),
            )?;
        } else {
            super::stop::contest(tx, g, id, contest)?;
        }
    }
    let mut q = tx.prepare("SELECT work_id FROM work WHERE status IN ('queued','running')")?;
    let ids = q
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    drop(q);
    let mut cancel = vec![];
    for raw in ids {
        let wid = raw.parse().map_err(|_| StoreError::Unavailable)?;
        let (w, _) = squad_store::work::template(tx, wid)?.ok_or(StoreError::Unavailable)?;
        if work_root(tx, &w)? == Some(b.question) {
            cancel.push(raw)
        }
    }
    super::stop::cancel_work(tx, g, id, cancel)?;
    notice(tx, g, id, owner, b, "CHAIN_LIMIT_REACHED", None)
}
fn error(b: &Budget, now: DateTime) -> ErrorPayload {
    let mut e = super::error(ErrorCode::WORK_CANCELLED, &text(b, now));
    e.text = Text::diagnostic(format!(
        "{} [r] Renew a bounded block in the chosen price class; [v] inspect saved work; [q] stop and keep saved work (recommended). Reopen the session with squad -r.",
        text(b, now)
    ));
    e.recovery = Some(RecoveryDecision {
        options: vec![],
        details: serde_json::json!({"chainBudget":{"question":b.question,"requests":b.requests,"maximum":b.maximum,"deadline":b.deadline}}),
    });
    e
}
/// A retained retry cannot create new work under an exhausted resource block.
/// Quotes remain readable; only actual follow-up admission uses this check.
pub(super) fn followup_refusal(
    tx: &Transaction<'_>,
    g: &mut CommitGroup,
    id: EventId,
    source: &SavedFollowup,
) -> Result<Option<ErrorPayload>> {
    let question = root_event(tx, source.question)?;
    let Some((owner, mut budget)) = load(tx, question)? else {
        return Ok(None);
    };
    if budget.stopped || g.accepted_at >= budget.deadline || budget.requests >= budget.maximum {
        stop(tx, g, id, owner, &mut budget)?;
        return Ok(Some(error(&budget, g.accepted_at)));
    }
    Ok(None)
}
/// Count at the transport's pre-call yield: each optional-parameter/rate retry is a new token.
#[allow(clippy::too_many_arguments)]
pub fn authorize(
    store: &squad_store::Store,
    id: EventId,
    owner: ExecutorKey,
    wid: WorkId,
    attempt: u32,
    fence: u64,
    epoch: u64,
    reserve: bool,
) -> Result<CommitOutcome> {
    let digest = squad_store::commit::digest(&(wid, attempt, fence, epoch, reserve))?;
    store.commit(id, serde_json::to_string(&owner)?, digest, move |tx, g| {
        let w = squad_store::work::check_failure_fence(tx, wid, &owner, attempt, fence, epoch)?;
        let Some(question) = work_root(tx, &w)? else {
            return Ok(g.accepted(id));
        };
        let existing = load(tx, question)?;
        let owner_contest = existing.as_ref().map(|v| v.0).or(w.contest_id).or_else(|| {
            tx.query_row(
                "SELECT json_extract(payload,'$.contestId') FROM events WHERE id=?",
                [question.to_string()],
                |r| r.get::<_, Option<String>>(0),
            )
            .ok()
            .flatten()
            .and_then(|s| s.parse().ok())
        });
        let Some(owner_contest) = owner_contest else {
            return Ok(g.accepted(id));
        };
        let (owner_contest, mut b) = ensure(tx, owner_contest, question, g.accepted_at)?;
        if b.stopped || g.accepted_at >= b.deadline || (reserve && b.requests >= b.maximum) {
            stop(tx, g, id, owner_contest, &mut b)?;
            return Ok(RequestResult::Rejected {
                request_id: id,
                error: error(&b, g.accepted_at),
            });
        }
        if reserve {
            b.requests = b.requests.saturating_add(1);
            save(tx, owner_contest, &b)?;
            notice(tx, g, id, owner_contest, &b, "CHAIN_BUDGET", Some(wid))?;
        }
        Ok(RequestResult::Internal(InternalResult::Text {
            text: serde_json::json!({"chainDeadline":b.deadline}).to_string(),
        }))
    })
}
/// Explicitly approve one more resource block, retaining total usage and price class.
pub fn extend(store: &squad_store::Store, id: EventId, question: EventId) -> Result<CommitOutcome> {
    store.commit(
        id,
        "me".into(),
        squad_store::commit::digest(&question)?,
        move |tx, g| {
            let (owner, mut b) = load(tx, question)?.ok_or(StoreError::Unavailable)?;
            if !b.stopped {
                return Err(StoreError::Domain(
                    ErrorCode::INVALID_COMMAND,
                    "The current chain block has not stopped",
                ));
            }
            b.maximum = b.requests.saturating_add(REQUEST_LIMIT);
            b.deadline = g.accepted_at + chrono::Duration::seconds(ELAPSED_SECONDS);
            b.stopped = false;
            save(tx, owner, &b)?;
            notice(tx, g, id, owner, &b, "CHAIN_BUDGET_RENEWED", None)?;
            Ok(g.accepted(id))
        },
    )
}
/// The engine calls this even during participant/quota waits, not just generation.
pub fn maintain(router: &mut Router, now: DateTime) -> Result<Vec<CommitOutcome>> {
    let needed = router.store.call(move |db| {
        let mut q = db.prepare("SELECT contest_id FROM contests WHERE active=1 AND kind IN ('tournament','blow_it_up','negative_nancy','bass_ackwards_prd')")?;
        let mut items = vec![];
        for row in q.query_map([], |r| r.get::<_, String>(0))? {
            let c: ContestId = row?.parse().map_err(|_| StoreError::Unavailable)?;
            if let Some(e) = input_for(db, Some(c), None)? {
                let root = root_event(db, e)?;
                if load(db, root)?.is_none_or(|(_, b)| !b.stopped && now >= b.deadline) {
                    items.push((c, root));
                }
            }
        }
        Ok(items)
    })?;
    let mut outcomes = vec![];
    for (c, question) in needed {
        let id = EventId::new();
        outcomes.push(router.store.commit(
            id,
            "chain-timer".into(),
            id.to_string(),
            move |tx, g| {
                let (owner, mut b) = ensure(tx, c, question, now)?;
                if now >= b.deadline {
                    stop(tx, g, id, owner, &mut b)?
                } else {
                    notice(tx, g, id, owner, &b, "CHAIN_BUDGET_STARTED", None)?
                }
                Ok(g.accepted(id))
            },
        )?);
    }
    Ok(outcomes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_stages_and_native_prd_share_one_durable_chain_budget() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE events(seq INTEGER PRIMARY KEY,id TEXT,kind TEXT,payload TEXT,correlation_id TEXT,accepted_at TEXT); CREATE TABLE contest_events(contest_id TEXT,event_seq INTEGER); CREATE TABLE contest_private_maps(contest_id TEXT,scope_key TEXT,map_json TEXT,PRIMARY KEY(contest_id,scope_key));").unwrap();
        let root = EventId::new();
        let now = chrono::Utc::now();
        let owner = ContestId::new();
        db.execute(
            "INSERT INTO events VALUES(1,?,'user.message','{}',?,?)",
            params![root.to_string(), root.to_string(), now.to_rfc3339()],
        )
        .unwrap();
        let mut previous = root;
        for (index, mode) in [
            FollowupMode::BlowItUp,
            FollowupMode::Patch,
            FollowupMode::NegativeNancy,
            FollowupMode::Prd,
        ]
        .into_iter()
        .enumerate()
        {
            let id = EventId::new();
            let contest = ContestId::new();
            let saved = SavedFollowup {
                mode,
                question: previous,
                plan: None,
                final_entries: vec![],
                findings: vec![],
                participants: vec![],
                leader: None,
                summary: false,
                prd_staged: false,
                prd_free_roster: false,
            };
            let (kind, payload) = if mode == FollowupMode::Prd {
                (
                    "bass_ackwards_prd.setup",
                    serde_json::json!({"contestId":contest,"settings":{"savedFollowup":saved}}),
                )
            } else {
                (
                    "user.message",
                    serde_json::json!({"contestId":contest,"text":format!("{SAVED_FOLLOWUP_PREFIX}{}",serde_json::to_string(&saved).unwrap())}),
                )
            };
            db.execute(
                "INSERT INTO events VALUES(?,?,?,?,?,?)",
                params![
                    i64::try_from(index).unwrap() + 2,
                    id.to_string(),
                    kind,
                    payload.to_string(),
                    id.to_string(),
                    now.to_rfc3339()
                ],
            )
            .unwrap();
            let input = input_for(&db, Some(contest), None).unwrap().unwrap();
            assert_eq!(root_event(&db, input).unwrap(), root);
            previous = id;
        }
        let (_, mut budget) = ensure(&db, owner, root, now).unwrap();
        budget.requests = 99;
        save(&db, owner, &budget).unwrap();
        let (_, retained) = ensure(
            &db,
            ContestId::new(),
            root,
            now + chrono::Duration::minutes(59),
        )
        .unwrap();
        assert_eq!(
            retained.requests, 99,
            "a new phase must not reset request usage"
        );
        assert_eq!(
            retained.deadline, budget.deadline,
            "a new phase must not reset elapsed time"
        );
        assert_eq!(retained.maximum, 100);
    }
}
