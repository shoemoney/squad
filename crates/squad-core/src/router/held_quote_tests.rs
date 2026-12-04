use super::*;

struct Jobs {
    contest: ContestId,
    seat: WorkId,
    ordinary: WorkId,
    other_contest: ContestId,
}

// Commit native allocation/history/held-marker events; both jobs are held in the
// same room, but only the contest has a frozen multi-call paid plan.
fn jobs(tx: &rusqlite::Transaction<'_>, group: &mut CommitGroup) -> Result<Jobs> {
    let contest = ContestId::new();
    let other_contest = ContestId::new();
    let plan = PlanId::new();
    let source = EventId::new();
    let seq = group.push(
        tx,
        envelope(
            source,
            Actor::System,
            vec![Recipient::Me],
            EnvelopePayload::SystemNotice(SystemNotice {
                code: Text::new("FIXTURE").unwrap(),
                text: Text::new("Frozen held jobs").unwrap(),
                work_id: None,
                debate_id: None,
                case_id: None,
                contest_id: None,
            }),
        ),
    )?;
    let event = squad_store::events::at(tx, seq.get())?;
    let source = event.base.id;
    squad_store::history::project(
        tx,
        &squad_store::history::attributed(
            &event,
            ContextId("alice".into()),
            "fixture",
            HistoryRole::User,
            None,
            "Keep both original jobs and their free choices".into(),
        )?,
    )?;
    tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active,plan_id,plan_json) VALUES (?,'forge',1,1,'{}',1,?,?)",params![contest.to_string(), plan.to_string(), serde_json::json!({"planId":plan,"estimate":{"reservedUsd":0},"settings":{"reservedAttempts":4}}).to_string()])?;
    tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active,plan_json) VALUES (?,'forge',1,1,'{}',0,'{}')",[other_contest.to_string()])?;
    for (slug, price) in [
        ("fixture/selected:free", "0"),
        ("fixture/selected", "0.000001"),
    ] {
        tx.execute(
            "INSERT INTO catalog VALUES (?,10000,4096,?,'[]',?)",
            params![
                slug,
                serde_json::json!({"prompt":price,"completion":price}).to_string(),
                group.accepted_at.to_rfc3339()
            ],
        )?;
    }
    tx.execute("INSERT INTO contest_private_maps VALUES (?,'forge.setup',?)",params![contest.to_string(),serde_json::json!({"participants":["alice"],"models":{"alice":{"model":"fixture/selected:free","effort":"low"},"judge":{"model":"fixture/selected:free","effort":"low"}}}).to_string()])?;
    let mut ids = Vec::new();
    for scoped in [true, false] {
        let work = Work {
            work_id: WorkId::new(),
            message_id: MessageId::new(),
            in_reply_to_message_id: Some(MessageId::new()),
            kind: WorkKind::Reply,
            target: Target::Member("alice".parse().unwrap()),
            context_id: ContextId("alice".into()),
            trigger_event_id: source,
            history_through: HistoryPosition::new(1).unwrap(),
            attempt: 1,
            debate_id: None,
            round: None,
            replay: None,
            case_id: None,
            prompt_ref: None,
            max_output_tokens: Some(2048),
            contest_id: None,
            step_id: None,
        };
        squad_store::work::insert(
            tx,
            &work,
            &ExecutorBinding {
                model: Text::new("fixture/selected:free").unwrap(),
                effort: ReasoningEffort::Low,
            },
            None,
        )?;
        tx.execute("UPDATE work SET runnable=0,scheduling_meta=json_set(scheduling_meta,'$.quotaAutomaticHold',json('true'),'$.quotaAutomaticReplacements',3,'$.quotaFirstPauseMs',?) WHERE work_id=?",params![group.accepted_at.timestamp_millis(),work.work_id.to_string()])?;
        if scoped {
            tx.execute("UPDATE work SET contest_id=?1,scheduling_meta=json_set(scheduling_meta,'$.work.contestId',?1,'$.planId',?2) WHERE work_id=?3",params![contest.to_string(),plan.to_string(),work.work_id.to_string()])?;
        }
        group.push(
            tx,
            envelope(
                EventId::new(),
                Actor::System,
                vec![Recipient::Me],
                EnvelopePayload::SystemNotice(SystemNotice {
                    code: Text::new("FREE_QUOTA_AUTOMATIC_LIMIT").unwrap(),
                    text: Text::new("Saved held job").unwrap(),
                    work_id: Some(work.work_id),
                    debate_id: None,
                    case_id: None,
                    contest_id: scoped.then_some(contest),
                }),
            ),
        )?;
        ids.push(work.work_id);
    }
    let day = group
        .accepted_at
        .with_timezone(&chrono::Local)
        .format("%Y-%m-%d")
        .to_string();
    let pool = format!("plan:{plan}");
    squad_store::accounting::reserve(tx, &pool, None, &day, 0, 1_000_000)?;
    tx.execute(
        "UPDATE reservations SET contest_id=?,plan_id=? WHERE reservation_id=?",
        params![contest.to_string(), plan.to_string(), pool],
    )?;
    Ok(Jobs {
        contest,
        seat: ids[0],
        ordinary: ids[1],
        other_contest,
    })
}

fn latest_quote(tx: &rusqlite::Transaction<'_>) -> Result<EventId> {
    let value:String=tx.query_row("SELECT json_extract(map_json,'$.quoteId') FROM contest_private_maps WHERE scope_key LIKE 'quota.paid.quote:%' ORDER BY rowid DESC LIMIT 1",[],|r|r.get(0))?;
    Ok(value.parse().unwrap())
}
fn snapshot(tx: &rusqlite::Transaction<'_>, id: WorkId) -> Result<String> {
    tx.query_row(
        "SELECT scheduling_meta FROM work WHERE work_id=?",
        [id.to_string()],
        |r| r.get(0),
    )
    .map_err(Into::into)
}
fn fixture(
    test: impl FnOnce(&rusqlite::Transaction<'_>, &mut CommitGroup, Jobs) -> Result<()> + Send + 'static,
) {
    let store = squad_store::Store::open(":memory:").unwrap();
    store
        .call(move |db| {
            let id = EventId::new();
            squad_store::commit::commit(
                db,
                id,
                "targeted held quote",
                &id.to_string(),
                |tx, group| {
                    let jobs = jobs(tx, group)?;
                    test(tx, group, jobs)?;
                    Ok(group.accepted(id))
                },
            )?;
            Ok(())
        })
        .unwrap();
}

#[test]
fn selected_held_quote_never_falls_back_to_another_job() {
    fixture(|tx, group, j| {
        let original = snapshot(tx, j.ordinary)?;
        let result = paid_targeted(
            tx,
            group,
            EventId::new(),
            None,
            None,
            Some(j.ordinary),
            1_000_000,
        );
        assert!(
            result.is_err(),
            "a standalone row cannot silently quote the held contest"
        );
        assert_eq!(tx.query_row("SELECT COUNT(*) FROM contest_private_maps WHERE scope_key LIKE 'quota.paid.quote:%'",[],|r|r.get::<_,i64>(0))?,0);
        assert_eq!(snapshot(tx, j.ordinary)?, original);
        assert!(
            paid_targeted(
                tx,
                group,
                EventId::new(),
                None,
                Some(j.other_contest),
                None,
                1_000_000
            )
            .is_err(),
            "an inactive target cannot select the newer active contest"
        );
        Ok(())
    });
}

#[test]
fn selected_held_quote_approval_is_identity_bound_and_isolated() {
    fixture(|tx, group, j| {
        let before = snapshot(tx, j.ordinary)?;
        paid_targeted(
            tx,
            group,
            EventId::new(),
            None,
            Some(j.contest),
            Some(j.seat),
            1_000_000,
        )?;
        let quote = latest_quote(tx)?;
        assert!(
            !squad_store::work::record(tx, j.seat)?.unwrap().runnable,
            "quoting never authorizes a paid call"
        );
        assert!(
            paid_targeted(
                tx,
                group,
                EventId::new(),
                Some(quote),
                Some(j.other_contest),
                Some(j.seat),
                1_000_000
            )
            .is_err(),
            "approval must reject another selected contest"
        );
        assert!(
            paid_targeted(
                tx,
                group,
                EventId::new(),
                Some(quote),
                Some(j.contest),
                Some(j.ordinary),
                1_000_000
            )
            .is_err(),
            "approval must reject another selected row"
        );
        assert!(
            paid_targeted(
                tx,
                group,
                EventId::new(),
                Some(quote),
                Some(j.contest),
                Some(j.seat),
                1
            )
            .is_err(),
            "current daily cap still bounds explicit approval"
        );
        assert_eq!(snapshot(tx, j.ordinary)?, before);
        paid_targeted(
            tx,
            group,
            EventId::new(),
            Some(quote),
            Some(j.contest),
            Some(j.seat),
            1_000_000,
        )?;
        assert!(squad_store::work::record(tx, j.seat)?.unwrap().runnable);
        assert!(!squad_store::work::record(tx, j.ordinary)?.unwrap().runnable);
        assert_eq!(snapshot(tx, j.ordinary)?, before);
        assert_eq!(
            squad_store::free_quota::paid_binding(tx, Some(j.contest), "fixture/selected:free")?
                .as_deref(),
            Some("fixture/selected")
        );
        assert!(
            squad_store::free_quota::paid_binding(tx, None, "fixture/selected:free")?.is_none()
        );
        assert_eq!(
            tx.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?,
            0
        );
        assert_eq!(
            tx.query_row(
                "SELECT COUNT(*) FROM reservations WHERE amount_micros>0 AND contest_id IS NOT ?",
                [j.contest.to_string()],
                |r| r.get::<_, i64>(0)
            )?,
            0
        );
        assert!(
            paid_targeted(
                tx,
                group,
                EventId::new(),
                Some(quote),
                Some(j.contest),
                Some(j.seat),
                1_000_000
            )
            .is_err()
        );
        Ok(())
    });
}

#[test]
fn selected_held_quote_rejects_replaced_or_changed_material() {
    fixture(|tx, group, j| {
        paid_targeted(
            tx,
            group,
            EventId::new(),
            None,
            Some(j.contest),
            Some(j.seat),
            1_000_000,
        )?;
        let quote = latest_quote(tx)?;
        tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.binding.effort','high') WHERE work_id=?",[j.seat.to_string()])?;
        assert!(
            paid_targeted(
                tx,
                group,
                EventId::new(),
                Some(quote),
                Some(j.contest),
                Some(j.seat),
                1_000_000
            )
            .is_err()
        );
        tx.execute(
            "UPDATE work SET status='failed' WHERE work_id=?",
            [j.seat.to_string()],
        )?;
        tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.replacedBy',json('null')) WHERE work_id=?",[j.seat.to_string()])?;
        assert!(
            paid_targeted(
                tx,
                group,
                EventId::new(),
                None,
                Some(j.contest),
                Some(j.seat),
                1_000_000
            )
            .is_err(),
            "JSON-null replacedBy is retired, not a selectable live seat"
        );
        Ok(())
    });
}

#[test]
fn selected_held_quote_excludes_unrelated_room_models_but_keeps_future_judge() {
    fixture(|tx, group, j| {
        tx.execute("INSERT INTO models VALUES ('unrelated','member',0,'fixture/unrelated:free','fixture/unrelated:free',10000,'{\"prompt\":\"0\",\"completion\":\"0\"}',?)",[group.accepted_at.to_rfc3339()])?;
        for (slug, price) in [("fixture/judge:free", "0"), ("fixture/judge", "0.000002")] {
            tx.execute(
                "INSERT INTO catalog VALUES (?,10000,4096,?,'[]',?)",
                params![
                    slug,
                    serde_json::json!({"prompt":price,"completion":price}).to_string(),
                    group.accepted_at.to_rfc3339()
                ],
            )?;
        }
        // The judge has not run yet; its paid call must still be in this quote.
        let setup = serde_json::json!({"participants":["alice"],"models":{
            "alice":{"model":"fixture/selected:free","effort":"low"},
            "judge":{"model":"fixture/judge:free","effort":"low"},
            "unrelated":{"model":"fixture/unrelated:free","effort":"low"}
        }});
        tx.execute(
            "UPDATE contest_private_maps SET map_json=?2 WHERE contest_id=?1 AND scope_key='forge.setup'",
            params![j.contest.to_string(), setup.to_string()],
        )?;
        paid_targeted(
            tx,
            group,
            EventId::new(),
            None,
            Some(j.contest),
            Some(j.seat),
            1_000_000,
        )?;
        let raw: String = tx.query_row(
            "SELECT map_json FROM contest_private_maps WHERE scope_key=?",
            [format!("{QUOTE_PREFIX}{}", latest_quote(tx)?)],
            |row| row.get(0),
        )?;
        let quote: serde_json::Value = serde_json::from_str(&raw)?;
        assert_eq!(
            quote["mapping"]["fixture/selected:free"],
            "fixture/selected"
        );
        assert_eq!(quote["mapping"]["fixture/judge:free"], "fixture/judge");
        assert!(quote["mapping"].get("fixture/unrelated:free").is_none());
        assert_eq!(quote["unitMicros"], 40_000);
        assert_eq!(quote["amountMicros"], 160_000);
        let selected_quote = latest_quote(tx)?;
        let ordinary = snapshot(tx, j.ordinary)?;
        // A room-only roster edit is neither selected material nor consent.
        tx.execute(
            "UPDATE models SET resolved_slug='fixture/still-unrelated:free' WHERE nick='unrelated'",
            [],
        )?;
        paid_targeted(
            tx,
            group,
            EventId::new(),
            Some(selected_quote),
            Some(j.contest),
            Some(j.seat),
            1_000_000,
        )?;
        assert_eq!(snapshot(tx, j.ordinary)?, ordinary);
        assert!(!squad_store::work::record(tx, j.ordinary)?.unwrap().runnable);
        assert_eq!(
            tx.query_row(
                "SELECT SUM(amount_micros) FROM reservations WHERE contest_id=?",
                [j.contest.to_string()],
                |row| row.get::<_, i64>(0)
            )?,
            160_000
        );
        Ok(())
    });
}

#[test]
fn selected_held_quote_refuses_missing_frozen_future_judge_without_spending() {
    fixture(|tx, group, j| {
        tx.execute(
            "DELETE FROM contest_private_maps WHERE contest_id=? AND scope_key='forge.setup'",
            [j.contest.to_string()],
        )?;
        tx.execute(
            "UPDATE contests SET kind='crosscheck' WHERE contest_id=?",
            [j.contest.to_string()],
        )?;
        tx.execute(
            "INSERT INTO contest_private_maps VALUES (?,'crosscheck.setup',?)",
            params![
                j.contest.to_string(),
                serde_json::json!({"value":{"participants":["alice","bob","carol"]}}).to_string()
            ],
        )?;
        let before = snapshot(tx, j.seat)?;
        let rejection = paid_targeted(
            tx,
            group,
            EventId::new(),
            None,
            Some(j.contest),
            Some(j.seat),
            1_000_000,
        )
        .unwrap_err();
        assert_eq!(rejection.domain_code(), Some(ErrorCode::INVALID_COMMAND));
        assert!(
            rejection
                .to_string()
                .contains("lacks frozen model bindings"),
            "{rejection}"
        );
        assert!(rejection.to_string().contains("recommended"));
        assert_eq!(snapshot(tx, j.seat)?, before);
        assert!(!squad_store::work::record(tx, j.seat)?.unwrap().runnable);
        assert_eq!(
            tx.query_row(
                "SELECT COUNT(*) FROM contest_private_maps WHERE scope_key LIKE 'quota.paid%'",
                [],
                |row| row.get::<_, i64>(0)
            )?,
            0
        );
        assert_eq!(
            tx.query_row(
                "SELECT COALESCE(SUM(amount_micros),0) FROM reservations",
                [],
                |row| row.get::<_, i64>(0)
            )?,
            0
        );
        assert_eq!(
            tx.query_row("SELECT COUNT(*) FROM attempts", [], |row| row
                .get::<_, i64>(0))?,
            0
        );
        Ok(())
    });
}
