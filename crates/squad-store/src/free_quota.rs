//! Daily quota barriers survive closing and reopening the session.
use crate::Result;
use rusqlite::{Connection, OptionalExtension};
use squad_protocol::*;

pub fn active(db: &Connection, now: DateTime) -> Result<Option<DateTime>> {
    // Match the saved error to its earliest local work-state receipt. Retries
    // can clear completed_event_seq, so that column alone loses the anchor.
    // Compare copied scalar receipt facts: native event serialization sorts
    // object keys, while executor error_json retains ErrorPayload field order.
    let mut query = db.prepare("SELECT w.error_json, COALESCE((SELECT e.accepted_at FROM events e WHERE e.kind='work.state' AND e.epoch=w.epoch AND json_extract(e.payload,'$.workId')=w.work_id AND json_extract(e.payload,'$.error.code')=json_extract(w.error_json,'$.code') AND json_extract(e.payload,'$.error.providerStatus') IS json_extract(w.error_json,'$.providerStatus') AND json_extract(e.payload,'$.error.providerMessage')=json_extract(w.error_json,'$.providerMessage') ORDER BY e.seq LIMIT 1), (SELECT MIN(a.ended_at) FROM attempts a WHERE a.work_id=w.work_id)) FROM work w WHERE w.epoch=(SELECT epoch FROM room_meta) AND w.error_json IS NOT NULL AND (instr(w.error_json,'openrouter_free_tier_daily')>0 OR instr(w.error_json,'free-models-per-day')>0)")?;
    let errors = query
        .query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(errors
        .iter()
        .filter_map(|(raw, received)| {
            let error = serde_json::from_str::<ErrorPayload>(raw).ok()?;
            let received = received
                .as_deref()
                .and_then(|v| chrono::DateTime::parse_from_rfc3339(v).ok());
            received.map_or_else(
                || squad_protocol::free_quota::reset(&error),
                |at| squad_protocol::free_quota::reset_at(&error, at.timestamp_millis()),
            )
        })
        .filter(|reset| *reset > now)
        .max())
}

pub fn blocked(db: &Connection, model: &str, now: DateTime) -> Result<bool> {
    if active(db, now)?.is_none() {
        return Ok(false);
    }
    let pricing: Option<String> = db
        .query_row(
            "SELECT pricing_json FROM catalog WHERE slug=?",
            [model],
            |r| r.get(0),
        )
        .optional()?;
    Ok(pricing
        .as_deref()
        .and_then(|raw| serde_json::from_str(raw).ok())
        .as_ref()
        .is_some_and(pricing_is_free))
}

/// Paid variants are explicit, durable choices for this retained contest.
pub fn paid_binding(
    db: &Connection,
    contest: Option<ContestId>,
    model: &str,
) -> Result<Option<String>> {
    let Some(contest) = contest else {
        return Ok(None);
    };
    let raw: Option<String> = db.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='quota.paid'", [contest.to_string()], |r| r.get(0)).optional()?;
    Ok(raw
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
        .and_then(|map| map.get(model).and_then(|v| v.as_str()).map(str::to_owned)))
}

/// A mapped model and its already accepted contest receipt.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaidBindingApproval {
    pub receipt_id: EventId,
    pub original_model: String,
    pub model: String,
    pub cap_micros: i64,
    pub unit_micros: i64,
}

/// Resolve an exact model mapping against the accepted receipt in this epoch.
/// A mapping on its own is not a receipt.
pub fn approved_paid_binding(
    db: &Connection,
    contest: ContestId,
    original_model: &str,
) -> Result<Option<PaidBindingApproval>> {
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct SavedApproval {
        quote_id: EventId,
        contest_id: ContestId,
        epoch: i64,
        mapping: std::collections::BTreeMap<String, String>,
        amount_micros: i64,
        unit_micros: i64,
        used: bool,
    }

    let active: Option<(String, i64)> = db.query_row(
        "SELECT m.map_json,c.epoch FROM contest_private_maps m JOIN contests c USING(contest_id)
         WHERE m.contest_id=? AND m.scope_key='quota.paid'
           AND c.active=1 AND c.epoch=(SELECT epoch FROM room_meta)",
        [contest.to_string()],
        |row| Ok((row.get(0)?,row.get(1)?)),
    ).optional()?;
    let Some((raw, epoch)) = active else {
        return Ok(None);
    };
    let mapping: std::collections::BTreeMap<String, String> = serde_json::from_str(&raw)?;
    let Some(model) = mapping.get(original_model) else {
        return Ok(None);
    };
    let receipt: Option<(String, String)> = db
        .query_row(
            "SELECT scope_key,map_json FROM contest_private_maps
         WHERE contest_id=? AND scope_key LIKE 'quota.paid.quote:%'
           AND json_extract(map_json,'$.used')=1 ORDER BY rowid DESC LIMIT 1",
            [contest.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let Some((key, raw)) = receipt else {
        return Ok(None);
    };
    let saved: SavedApproval = serde_json::from_str(&raw)?;
    if !saved.used
        || saved.epoch != epoch
        || saved.contest_id != contest
        || key != format!("quota.paid.quote:{}", saved.quote_id)
        || saved.mapping != mapping
        || saved.unit_micros <= 0
        || saved.amount_micros < saved.unit_micros
    {
        return Err(crate::StoreError::Domain(
            squad_protocol::ErrorCode::CONTEST_PLAN_STALE,
            "Paid contest approval no longer matches its saved mapping",
        ));
    }
    Ok(Some(PaidBindingApproval {
        receipt_id: saved.quote_id,
        original_model: original_model.to_owned(),
        model: model.clone(),
        cap_micros: saved.amount_micros,
        unit_micros: saved.unit_micros,
    }))
}

pub(crate) fn work_paid_approval(
    db: &Connection,
    work: &Work,
    bound_model: &str,
) -> Result<Option<PaidBindingApproval>> {
    let raw: Option<String> = db.query_row(
        "SELECT json_extract(scheduling_meta,'$.quotaPaidApproval') FROM work WHERE work_id=?",
        [work.work_id.to_string()],
        |row| row.get(0),
    )?;
    let Some(raw) = raw else { return Ok(None) };
    let saved: PaidBindingApproval = serde_json::from_str(&raw)?;
    let live = work
        .contest_id
        .map(|contest| approved_paid_binding(db, contest, &saved.original_model))
        .transpose()?
        .flatten();
    if saved.model != bound_model || live.as_ref() != Some(&saved) {
        return Err(crate::StoreError::Domain(
            squad_protocol::ErrorCode::CONTEST_PLAN_STALE,
            "Paid contest receipt no longer covers this work",
        ));
    }
    Ok(live)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn native_work_state_receipt_matches_both_saved_error_key_orders() {
        for declaration_order in [true, false] {
            let store = crate::Store::open(":memory:").unwrap();
            let trigger = EventId::new();
            let received = 1_800_000_000_000_i64;
            let valid_reset = received + 86_400_000;
            store.commit(trigger,"native quota receipt fixture".into(),trigger.to_string(),move |tx,group| {
                group.accepted_at=chrono::DateTime::from_timestamp_millis(received).unwrap();
                group.push(tx,ProducerEnvelope {
                    base:EnvelopeBase {version:1,id:trigger,room_id:MainRoom::Main,correlation_id:trigger,causation_id:None,sender:Actor::System,recipients:vec![Recipient::Me],created_at:group.accepted_at},
                    content:EnvelopePayload::SystemNotice(SystemNotice {code:Text::new("FIXTURE").unwrap(),text:Text::new("Native receipt fixture").unwrap(),work_id:None,debate_id:None,case_id:None,contest_id:None}),
                })?;
                for reset in [valid_reset,received+7*86_400_000] {
                    let work_id=WorkId::new();
                    let nick:MemberNick="alice".parse().unwrap();
                    let work=Work {work_id,message_id:MessageId::new(),in_reply_to_message_id:Some(MessageId::new()),kind:WorkKind::Reply,target:Target::Member(nick),context_id:ContextId("alice".into()),trigger_event_id:trigger,history_through:HistoryPosition::new(1).unwrap(),attempt:1,debate_id:None,round:None,replay:None,case_id:None,prompt_ref:None,max_output_tokens:Some(100),contest_id:None,step_id:None};
                    crate::work::insert(tx,&work,&ExecutorBinding {model:Text::new("fixture/quota:free").unwrap(),effort:ReasoningEffort::Low},None)?;
                    let error:ErrorPayload=serde_json::from_value(json!({"code":"RATE_LIMITED","text":"Daily free quota reached","retryable":false,"workId":work_id,"providerStatus":429,"providerMessage":json!({"error":{"message":"free-models-per-day","metadata":{"quota_reset_ms":reset}}}).to_string()}))?;
                    let declared=serde_json::to_string(&error)?;
                    let sorted=serde_json::to_string(&serde_json::to_value(&error)?)?;
                    assert_ne!(declared,sorted,"fixture must exercise different real serializer key orders");
                    tx.execute("UPDATE work SET status='failed',runnable=0,attempt=1,error_json=? WHERE work_id=?",rusqlite::params![if declaration_order {declared}else{sorted},work_id.to_string()])?;
                    group.push(tx,ProducerEnvelope {
                        base:EnvelopeBase {version:1,id:EventId::new(),room_id:MainRoom::Main,correlation_id:trigger,causation_id:Some(trigger),sender:Actor::System,recipients:vec![Recipient::Me],created_at:group.accepted_at},
                        content:EnvelopePayload::WorkState(WorkStateEvent {work_id,trigger_event_id:trigger,target:work.target,context_id:work.context_id,attempt:1,status:WorkStatus::Failed,error:Some(error),debate_id:None,case_id:None,contest_id:None}),
                    })?;
                }
                Ok(group.accepted(trigger))
            }).unwrap();
            store.call(move |db| {
                assert_eq!(db.query_row("SELECT COUNT(*) FROM attempts",[],|r|r.get::<_,i64>(0))?,0,"no attempt-ended fallback may hide a failed native receipt match");
                assert_eq!(active(db,chrono::DateTime::from_timestamp_millis(received+6*3_600_000).unwrap())?.map(|at|at.timestamp_millis()),Some(valid_reset),"valid native receipt must match saved error; declaration_order={declaration_order}");
                assert_eq!(active(db,chrono::DateTime::from_timestamp_millis(received+6*86_400_000).unwrap())?,None,"bogus seven-day reset must remain ignored at replay");
                Ok(())
            }).unwrap();
        }
    }

    #[test]
    fn legacy_receipt_is_filtered_at_durable_local_time_even_after_reopen() {
        let path =
            std::env::temp_dir().join(format!("squad-quota-anchor-{}.sqlite", WorkId::new()));
        let received = 1_800_000_000_000_i64;
        let reset = received + 7 * 86_400_000;
        {
            let db = Connection::open(&path).unwrap();
            db.execute_batch("CREATE TABLE room_meta(epoch INTEGER); INSERT INTO room_meta VALUES(1); CREATE TABLE work(work_id TEXT,epoch INTEGER,error_json TEXT); CREATE TABLE events(seq INTEGER PRIMARY KEY,epoch INTEGER,kind TEXT,payload TEXT,accepted_at TEXT); CREATE TABLE attempts(work_id TEXT,ended_at TEXT);").unwrap();
            let error = json!({"code":"RATE_LIMITED","text":"Daily free quota reached","retryable":false,"providerStatus":429,"providerMessage":json!({"error":{"message":"free-models-per-day","metadata":{"quota_reset_ms":reset}}}).to_string()});
            db.execute("INSERT INTO work VALUES('legacy',1,?)", [error.to_string()])
                .unwrap();
            db.execute(
                "INSERT INTO events(epoch,kind,payload,accepted_at) VALUES(1,'work.state',?,?)",
                rusqlite::params![
                    json!({"workId":"legacy","error":error}).to_string(),
                    chrono::DateTime::from_timestamp_millis(received)
                        .unwrap()
                        .to_rfc3339()
                ],
            )
            .unwrap();
            assert_eq!(
                active(
                    &db,
                    chrono::DateTime::from_timestamp_millis(received).unwrap()
                )
                .unwrap(),
                None
            );
        }
        let db = Connection::open(&path).unwrap();
        assert_eq!(
            active(
                &db,
                chrono::DateTime::from_timestamp_millis(received + 6 * 86_400_000).unwrap()
            )
            .unwrap(),
            None
        );
        // A believable legacy reset remains valid with the same saved receipt.
        let raw: String = db
            .query_row("SELECT error_json FROM work", [], |r| r.get(0))
            .unwrap();
        let mut error: serde_json::Value = serde_json::from_str(&raw).unwrap();
        error["providerMessage"]=json!(json!({"error":{"message":"free-models-per-day","metadata":{"quota_reset_ms":received+86_400_000}}}).to_string());
        db.execute("UPDATE work SET error_json=?", [error.to_string()])
            .unwrap();
        db.execute(
            "UPDATE events SET payload=?",
            [json!({"workId":"legacy","error":error}).to_string()],
        )
        .unwrap();
        assert_eq!(
            active(
                &db,
                chrono::DateTime::from_timestamp_millis(received).unwrap()
            )
            .unwrap(),
            chrono::DateTime::from_timestamp_millis(received + 86_400_000)
        );
        drop(db);
        std::fs::remove_file(path).unwrap();
    }
}
