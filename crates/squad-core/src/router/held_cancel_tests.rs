//! Native committed markers: no provider calls or synthetic cancellation events.
use super::*;
use rusqlite::params;
use squad_store::{Store, commit::commit};

#[derive(Clone, Copy)]
enum Kind {
    Reply,
    Case,
    Debate,
}
struct Fixture {
    store: Store,
    held: WorkId,
    sibling: WorkId,
    marker: Cursor,
    case: Option<CaseId>,
    debate: Option<DebateId>,
    debate_peer: Option<WorkId>,
}
fn fixture(kind: Kind) -> Fixture {
    let store = Store::open(":memory:").unwrap();
    let (held,sibling,marker,case,debate,debate_peer) = store.call(move |db| {
        let mut saved=None;
        let request=EventId::new();
        commit(db,request,"fixture","held cancellation",|tx,group| {
            tx.execute("INSERT INTO catalog VALUES ('fixture/model:free',1000000,65536,'{\"prompt\":\"0\",\"completion\":\"0\"}','[]',?)",[group.accepted_at.to_rfc3339()])?;
            let source=EventId::new();
            let mut envelope=super::super::envelope(source,Actor::System,vec![Recipient::Me],EnvelopePayload::SystemNotice(SystemNotice {code:Text::new("FIXTURE").unwrap(),text:Text::new("Saved admitted material").unwrap(),work_id:None,debate_id:None,case_id:None,contest_id:None}));
            envelope.base.id=source;
            let seq=group.push(tx,envelope)?;
            let event=squad_store::events::at(tx,seq.get())?;
            let case=matches!(kind,Kind::Case).then(CaseId::new);
            let debate=matches!(kind,Kind::Debate).then(DebateId::new);
            if let Some(debate)=debate {
                let state=DebateState {debate_id:debate,state:DebateStatus::RoundRunning,debaters:["alice".parse().unwrap(),"bob".parse().unwrap()],round:1,total_rounds:2,judge_model:"fixture/model:free".into(),judge_requested:false,state_version:1,terminal_reason:None,case_id:None,case_ids:vec![]};
                super::super::debates::save(tx,group,request,&state,None)?;
            }
            let context=if let Some(case)=case {ContextId(format!("judge:{case}"))} else {ContextId("alice".into())};
            let boundary=squad_store::history::project(tx,&squad_store::history::attributed(&event,context.clone(),"fixture",HistoryRole::User,None,"Saved admitted material".into())?)?.unwrap();
            let binding=ExecutorBinding {model:Text::new("fixture/model:free").unwrap(),effort:ReasoningEffort::Low};
            let work=Work {work_id:WorkId::new(),message_id:MessageId::new(),in_reply_to_message_id:if case.is_none() && debate.is_none() {Some(MessageId::new())} else {None},kind:if case.is_some(){WorkKind::Judge}else if debate.is_some(){WorkKind::DebateTurn}else{WorkKind::Reply},target:if case.is_some(){Target::Judge}else{Target::Member("alice".parse().unwrap())},context_id:context,trigger_event_id:source,history_through:boundary,attempt:1,debate_id:debate,round:debate.map(|_|1),replay:None,case_id:case,prompt_ref:None,max_output_tokens:Some(128),contest_id:debate,step_id:None};
            if let Some(case_id)=case {
                let opened=CaseOpened {case_id,judge_invocation_id:EventId::new(),work_id:Some(work.work_id),judge_model:binding.model.clone(),material:CaseMaterial::Standalone {messages:vec![ResolvedQuote {event_id:source,author:Actor::System,text:"Saved admitted material".into()}],question:Text::new("Saved admitted question").unwrap()},debate_id:None,contest_id:None};
                let seq=group.push(tx,super::super::envelope(request,Actor::System,vec![Recipient::Me],EnvelopePayload::CaseOpened(opened.clone())))?;
                squad_store::cases::open(tx,&opened,seq)?;
            }
            squad_store::work::insert(tx,&work,&binding,None)?;
            let debate_peer=if debate.is_some() {
                let context=ContextId("bob".into());
                let boundary=squad_store::history::project(tx,&squad_store::history::attributed(&event,context.clone(),"fixture",HistoryRole::User,None,"Saved peer material".into())?)?.unwrap();
                let peer=Work {work_id:WorkId::new(),message_id:MessageId::new(),target:Target::Member("bob".parse().unwrap()),context_id:context,history_through:boundary,..work.clone()};
                squad_store::work::insert(tx,&peer,&binding,None)?;
                squad_store::accounting::reserve(tx,"debate-peer",Some(peer.work_id),"2026-12-04",109,1000000)?;
                Some(peer.work_id)
            } else {None};
            tx.execute("UPDATE work SET runnable=0,scheduling_meta=json_set(scheduling_meta,'$.quotaAutomaticHold',json('true')) WHERE work_id=?",[work.work_id.to_string()])?;
            let sibling=Work {work_id:WorkId::new(),message_id:MessageId::new(),in_reply_to_message_id:Some(MessageId::new()),kind:WorkKind::Reply,target:Target::Member("carol".parse().unwrap()),context_id:ContextId("carol".into()),trigger_event_id:source,history_through:HistoryPosition::new(1).unwrap(),attempt:1,debate_id:None,round:None,replay:None,case_id:None,prompt_ref:None,max_output_tokens:Some(128),contest_id:None,step_id:None};
            squad_store::history::project(tx,&squad_store::history::attributed(&event,sibling.context_id.clone(),"fixture",HistoryRole::User,None,"Saved unrelated material".into())?)?;
            squad_store::work::insert(tx,&sibling,&binding,None)?;
            squad_store::accounting::reserve(tx,"held",Some(work.work_id),"2026-12-04",103,1000000)?;
            squad_store::accounting::reserve(tx,"sibling",Some(sibling.work_id),"2026-12-04",107,1000000)?;
            let marker=group.push(tx,super::super::envelope(request,Actor::System,vec![Recipient::Me],EnvelopePayload::SystemNotice(SystemNotice {code:Text::new("FREE_QUOTA_AUTOMATIC_LIMIT").unwrap(),text:Text::new("Held; keep saved is recommended").unwrap(),work_id:Some(work.work_id),debate_id:debate,case_id:case,contest_id:debate})))?;
            saved=Some((work.work_id,sibling.work_id,marker,case,debate,debate_peer));
            Ok(group.accepted(request))
        })?;
        Ok(saved.unwrap())
    }).unwrap();
    Fixture {
        store,
        held,
        sibling,
        marker,
        case,
        debate,
        debate_peer,
    }
}
fn cancel(
    f: &Fixture,
    work: WorkId,
    marker: Cursor,
) -> squad_store::Result<squad_store::commit::CommitOutcome> {
    f.store.call(move |db| {
        let id = EventId::new();
        commit(
            db,
            id,
            "fixture",
            "explicit held cancellation",
            |tx, group| {
                apply(tx, group, id, work, marker)?;
                Ok(group.accepted(id))
            },
        )
    })
}
fn assert_cancelled(f: &Fixture) {
    let held = f.held;
    let sibling = f.sibling;
    f.store.call(move |db| {
        let record=squad_store::work::record(db,held)?.unwrap();assert_eq!(record.status,WorkStatus::Cancelled);assert!(!record.runnable);
        assert_eq!(db.query_row("SELECT COUNT(*) FROM reservations WHERE work_id=?",[held.to_string()],|r|r.get::<_,i64>(0))?,0);
        assert_eq!(db.query_row("SELECT amount_micros FROM reservations WHERE work_id=?",[sibling.to_string()],|r|r.get::<_,i64>(0))?,107);
        assert_eq!(squad_store::work::record(db,sibling)?.unwrap().status,WorkStatus::Queued);
        assert_eq!(db.query_row("SELECT COUNT(*) FROM events WHERE kind='work.state' AND json_extract(payload,'$.workId')=? AND json_extract(payload,'$.status')='cancelled'",[held.to_string()],|r|r.get::<_,i64>(0))?,1);
        assert_eq!(db.query_row("SELECT json_extract(scheduling_meta,'$.quotaAutomaticHold') FROM work WHERE work_id=?",[held.to_string()],|r|r.get::<_,Option<bool>>(0))?,None);
        Ok(())
    }).unwrap();
}
#[test]
fn held_cancel_reply_releases_only_selected_unstarted_reservation_once() {
    let f = fixture(Kind::Reply);
    cancel(&f, f.held, f.marker).unwrap();
    assert_cancelled(&f);
    assert!(cancel(&f, f.held, f.marker).is_err());
    assert_cancelled(&f);
}
#[test]
fn held_cancel_case_seals_only_selected_case() {
    let f = fixture(Kind::Case);
    cancel(&f, f.held, f.marker).unwrap();
    assert_cancelled(&f);
    let case = f.case.unwrap();
    f.store
        .call(move |db| {
            assert!(db.query_row(
                "SELECT decision_event_seq IS NOT NULL FROM cases WHERE case_id=?",
                [case.to_string()],
                |r| r.get::<_, bool>(0)
            )?);
            Ok(())
        })
        .unwrap();
}
#[test]
fn held_cancel_debate_updates_selected_debate_without_cancelling_other_jobs() {
    let f = fixture(Kind::Debate);
    cancel(&f, f.held, f.marker).unwrap();
    assert_cancelled(&f);
    let debate = f.debate.unwrap();
    let peer = f.debate_peer.unwrap();
    f.store
        .call(move |db| {
            assert_eq!(
                squad_store::contests::debate(db, debate)?.state,
                DebateStatus::Stopped
            );
            assert_eq!(
                squad_store::work::record(db, peer)?.unwrap().status,
                WorkStatus::Cancelled
            );
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM reservations WHERE work_id=?",
                    [peer.to_string()],
                    |r| r.get::<_, i64>(0)
                )?,
                0
            );
            Ok(())
        })
        .unwrap();
}
#[test]
fn held_cancel_rejects_wrong_marker_and_rearmed_work_without_side_effects() {
    let f = fixture(Kind::Reply);
    assert!(cancel(&f, f.sibling, f.marker).is_err());
    assert!(cancel(&f, f.held, Cursor::new(f.marker.get() - 1).unwrap()).is_err());
    let held = f.held;
    f.store.call(move|db| {db.execute("UPDATE work SET runnable=1,scheduling_meta=json_remove(scheduling_meta,'$.quotaAutomaticHold') WHERE work_id=?",[held.to_string()])?;Ok(())}).unwrap();
    assert!(cancel(&f, f.held, f.marker).is_err());
    f.store
        .call(move |db| {
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM reservations", [], |r| r
                    .get::<_, i64>(0))?,
                2
            );
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM events WHERE kind='work.state'",
                    [],
                    |r| r.get::<_, i64>(0)
                )?,
                0
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn held_cancel_preserves_started_unknown_charge_and_fences_selected_work() {
    let f = fixture(Kind::Reply);
    let sibling = f.sibling;
    f.store
        .call(move |db| {
            let now = chrono::Utc::now();
            let mut grant = squad_store::leases::claim(
                db,
                sibling,
                &ExecutorKey::Member("carol".parse().unwrap()),
                now,
                None,
            )?
            .unwrap();
            squad_store::accounting::start_budgeted(
                db,
                &mut grant,
                now,
                "2026-12-04",
                Some(128),
                1000000,
            )?;
            db.execute(
                "UPDATE attempts SET ended_at=? WHERE work_id=?",
                params![now.to_rfc3339(), sibling.to_string()],
            )?;
            db.execute(
                "UPDATE work SET status='failed',lease_owner=NULL,lease_until=NULL WHERE work_id=?",
                [sibling.to_string()],
            )?;
            Ok(())
        })
        .unwrap();
    let before=f.store.call(move|db| Ok((db.query_row("SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE work_id=?",[sibling.to_string()],|r|r.get::<_,i64>(0))?,db.query_row("SELECT COUNT(*) FROM attempts WHERE work_id=? AND reported_cost_micros IS NULL",[sibling.to_string()],|r|r.get::<_,i64>(0))?))).unwrap();
    assert!(
        before.1 > 0,
        "fixture must retain a started unresolved call"
    );
    cancel(&f, f.held, f.marker).unwrap();
    let held = f.held;
    f.store.call(move|db| {
        assert_eq!(db.query_row("SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE work_id=?",[sibling.to_string()],|r|r.get::<_,i64>(0))?,before.0);
        assert_eq!(db.query_row("SELECT COUNT(*) FROM attempts WHERE work_id=? AND reported_cost_micros IS NULL",[sibling.to_string()],|r|r.get::<_,i64>(0))?,before.1);
        assert!(db.query_row("SELECT lease_fence FROM work WHERE work_id=?",[held.to_string()],|r|r.get::<_,i64>(0))?>0);
        assert!(squad_store::leases::claim(db,held,&ExecutorKey::Member("alice".parse().unwrap()),chrono::Utc::now(),None)?.is_none());
        Ok(())
    }).unwrap();
}

#[test]
fn held_cancel_requires_latest_hold_marker_for_same_work() {
    let f = fixture(Kind::Reply);
    let work_id = f.held;
    let latest = f
        .store
        .call(move |db| {
            let id = EventId::new();
            let mut latest = None;
            commit(db, id, "fixture", "new hold episode", |tx, group| {
                latest = Some(group.push(
                    tx,
                    super::super::envelope(
                        id,
                        Actor::System,
                        vec![Recipient::Me],
                        EnvelopePayload::SystemNotice(SystemNotice {
                            code: Text::new("FREE_QUOTA_AUTOMATIC_LIMIT").unwrap(),
                            text: Text::new("New saved hold").unwrap(),
                            work_id: Some(work_id),
                            debate_id: None,
                            case_id: None,
                            contest_id: None,
                        }),
                    ),
                )?);
                Ok(group.accepted(id))
            })?;
            Ok(latest.unwrap())
        })
        .unwrap();
    assert!(cancel(&f, f.held, f.marker).is_err());
    cancel(&f, f.held, latest).unwrap();
    assert_cancelled(&f);
}

#[test]
fn held_cancel_rejects_marker_from_previous_epoch() {
    let f = fixture(Kind::Reply);
    f.store
        .call(|db| {
            db.execute("UPDATE room_meta SET epoch=epoch+1", [])?;
            Ok(())
        })
        .unwrap();
    assert!(cancel(&f, f.held, f.marker).is_err());
    let held = f.held;
    f.store
        .call(move |db| {
            assert_eq!(
                squad_store::work::record(db, held)?.unwrap().status,
                WorkStatus::Queued
            );
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM reservations", [], |r| r
                    .get::<_, i64>(0))?,
                2
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn held_cancel_rejects_retired_json_null_even_when_marker_still_matches() {
    let f = fixture(Kind::Reply);
    let held = f.held;
    f.store.call(move|db| {db.execute("UPDATE work SET status='failed' WHERE work_id=?",[held.to_string()])?;db.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.replacedBy',json('null')) WHERE work_id=?",[held.to_string()])?;Ok(())}).unwrap();
    assert!(cancel(&f, f.held, f.marker).is_err());
    f.store
        .call(move |db| {
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM reservations", [], |r| r
                    .get::<_, i64>(0))?,
                2
            );
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM events WHERE kind='work.state'",
                    [],
                    |r| r.get::<_, i64>(0)
                )?,
                0
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn held_cancel_router_receipt_is_one_use_with_exact_marker() {
    let f = fixture(Kind::Reply);
    let mut router = super::super::Router::new(
        f.store.clone(),
        vec!["alice".parse().unwrap(), "carol".parse().unwrap()],
        Default::default(),
        1000000,
    )
    .unwrap();
    let request = Request::CancelHeldWork {
        request_id: EventId::new(),
        work_id: f.held,
        marker_seq: f.marker,
    };
    let first = router.process(request.clone(), None).unwrap();
    assert!(matches!(first.result, RequestResult::Accepted { .. }));
    let replay = router.process(request, None).unwrap();
    // Router bootstrap may append unrelated setup events to the first response.
    // The durable request receipt must replay without a second cancellation.
    assert!(matches!(replay.result, RequestResult::Accepted { .. }));
    assert!(replay.duplicate);
    assert!(replay.events.is_empty());
    assert_cancelled(&f);
}

#[test]
fn held_cancel_debate_fences_started_peer_without_releasing_unknown_charge() {
    let f = fixture(Kind::Debate);
    let peer = f.debate_peer.unwrap();
    f.store
        .call(move |db| {
            let now = chrono::Utc::now();
            let mut grant = squad_store::leases::claim(
                db,
                peer,
                &ExecutorKey::Member("bob".parse().unwrap()),
                now,
                None,
            )?
            .unwrap();
            squad_store::accounting::start_budgeted(
                db,
                &mut grant,
                now,
                "2026-12-04",
                Some(128),
                1000000,
            )?;
            Ok(())
        })
        .unwrap();
    let before=f.store.call(move|db| Ok(db.query_row("SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE work_id=? AND unresolved=1",[peer.to_string()],|r|r.get::<_,i64>(0))?)).unwrap();
    assert!(
        before > 0,
        "fixture must retain a started peer's possible charge"
    );
    cancel(&f, f.held, f.marker).unwrap();
    f.store.call(move|db| {
        assert_eq!(squad_store::work::record(db,peer)?.unwrap().status,WorkStatus::Cancelled);
        assert_eq!(db.query_row("SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE work_id=? AND unresolved=1",[peer.to_string()],|r|r.get::<_,i64>(0))?,before);
        assert_eq!(db.query_row("SELECT COUNT(*) FROM attempts WHERE work_id=? AND unresolved=1 AND reported_cost_micros IS NULL",[peer.to_string()],|r|r.get::<_,i64>(0))?,1);
        Ok(())
    }).unwrap();
}
