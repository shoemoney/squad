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

fn active_daily_pause(
    tx: &rusqlite::Transaction<'_>,
    group: &CommitGroup,
    work: WorkId,
) -> Result<()> {
    let error = super::super::error(
        ErrorCode::RATE_LIMITED,
        "Account daily free allowance exhausted",
    );
    let mut error = error;
    error.provider_status = Some(429);
    error.provider_message = Some(serde_json::json!({"error":{"message":"free-models-per-day", "metadata":{
        "limit_source":"openrouter_free_tier_daily", "quota_received_ms":group.accepted_at.timestamp_millis(),
        "quota_reset_ms":(group.accepted_at+chrono::Duration::hours(12)).timestamp_millis()
    }}}).to_string());
    tx.execute(
        "UPDATE work SET status='failed',error_json=? WHERE work_id=?",
        params![serde_json::to_string(&error)?, work.to_string()],
    )?;
    assert!(squad_store::free_quota::active(tx, group.accepted_at)?.is_some());
    Ok(())
}

#[test]
fn unit_review5_held_quote_rejects_selected_nonheld_work_even_during_account_pause() {
    fixture(|tx, group, j| {
        active_daily_pause(tx, group, j.ordinary)?;
        tx.execute("UPDATE work SET runnable=1,scheduling_meta=json_remove(scheduling_meta,'$.quotaAutomaticHold') WHERE work_id=?",[j.seat.to_string()])?;
        let saved = snapshot(tx, j.seat)?;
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
            "an account pause cannot turn the selected nonheld seat into held work"
        );
        assert_eq!(snapshot(tx, j.seat)?, saved);
        assert_eq!(
            tx.query_row(
                "SELECT COUNT(*) FROM contest_private_maps WHERE scope_key LIKE 'quota.paid%'",
                [],
                |r| r.get::<_, i64>(0)
            )?,
            0
        );
        Ok(())
    });
}

#[test]
fn unit_review5_held_quote_rejects_nonheld_contest_even_during_account_pause() {
    fixture(|tx, group, j| {
        active_daily_pause(tx, group, j.ordinary)?;
        tx.execute("UPDATE work SET runnable=1,scheduling_meta=json_remove(scheduling_meta,'$.quotaAutomaticHold') WHERE contest_id=?",[j.contest.to_string()])?;
        assert!(
            paid_targeted(
                tx,
                group,
                EventId::new(),
                None,
                Some(j.contest),
                None,
                1_000_000
            )
            .is_err(),
            "contest selection requires that contest's own current held work"
        );
        assert_eq!(
            tx.query_row(
                "SELECT COUNT(*) FROM contest_private_maps WHERE scope_key LIKE 'quota.paid%'",
                [],
                |r| r.get::<_, i64>(0)
            )?,
            0
        );
        Ok(())
    });
}

#[test]
fn unit_review5_held_survey_quote_reads_saved_future_judge_bindings() {
    fixture(|tx, group, j| {
        tx.execute(
            "UPDATE contests SET kind='survey' WHERE contest_id=?",
            [j.contest.to_string()],
        )?;
        tx.execute(
            "DELETE FROM contest_private_maps WHERE contest_id=? AND scope_key='forge.setup'",
            [j.contest.to_string()],
        )?;
        for (slug, price) in [
            ("fixture/survey-judge:free", "0"),
            ("fixture/survey-judge", "0.000002"),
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
        let setup = SurveySetup {
            contest_id: j.contest,
            question_message_id: MessageId::new(),
            question: Text::new("Frozen survey question").unwrap(),
            participants: vec!["alice".parse().unwrap()],
            answers: vec![],
            collect: true,
        };
        tx.execute(
            "INSERT INTO survey_sources VALUES (?,?)",
            params![j.contest.to_string(), serde_json::to_string(&setup)?],
        )?;
        squad_store::contest_steps::private_map(
            tx,
            j.contest,
            "survey.bindings",
            &serde_json::json!({
                "alice":{"model":"fixture/selected:free","effort":"low"},
                "judge":{"model":"fixture/survey-judge:free","effort":"low"}
            }),
        )?;
        assert_eq!(
            tx.query_row(
                "SELECT COUNT(*) FROM work WHERE contest_id=? AND target='judge'",
                [j.contest.to_string()],
                |r| r.get::<_, i64>(0)
            )?,
            0,
            "future judge has no allocated work row yet"
        );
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
            |r| r.get(0),
        )?;
        let quote: serde_json::Value = serde_json::from_str(&raw)?;
        assert_eq!(
            quote["mapping"]["fixture/survey-judge:free"],
            "fixture/survey-judge"
        );
        assert_eq!(quote["amountMicros"], 160_000);
        Ok(())
    });
}

#[test]
fn unit_review5_held_quote_names_whole_contest_and_releases_both_selected_seats() {
    fixture(|tx, group, j| {
        tx.execute("UPDATE work SET contest_id=?1,scheduling_meta=json_set(scheduling_meta,'$.work.contestId',?1) WHERE work_id=?2",params![j.contest.to_string(),j.ordinary.to_string()])?;
        let mut markers = Vec::new();
        for work in [j.seat, j.ordinary] {
            let marker:i64=tx.query_row("SELECT seq FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='FREE_QUOTA_AUTOMATIC_LIMIT' AND json_extract(payload,'$.workId')=? ORDER BY seq DESC LIMIT 1",[work.to_string()],|r|r.get(0))?;
            markers.push((work, Cursor::new(marker).unwrap()));
            let error: ErrorPayload = serde_json::from_value(
                serde_json::json!({"code":"RATE_LIMITED","text":"Wait with saved work (recommended)","retryable":false,"workId":work,"contestId":j.contest,"recovery":{"options":[],"details":{"freeQuotaHold":{
                    "workId":work,"markerEpoch":1,"markerSeq":Cursor::new(marker).unwrap(),"expectedResetAt":null,"resetReceivedAt":null,"checkAfter":null,"resetKind":"unknown","state":"held"
                }}}}),
            )?;
            group.push(
                tx,
                envelope(
                    EventId::new(),
                    Actor::System,
                    vec![Recipient::Me],
                    EnvelopePayload::Error(error),
                ),
            )?;
        }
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
        let preview:String=tx.query_row("SELECT json_extract(payload,'$.text') FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')=? ORDER BY seq DESC LIMIT 1",[format!("FREE_QUOTA_PAID_QUOTE:{quote}")],|r|r.get(0))?;
        assert!(
            preview.contains("whole contest") && preview.contains("all held seats"),
            "the selected row must not imply a per-seat conversion: {preview}"
        );
        paid_targeted(
            tx,
            group,
            EventId::new(),
            Some(quote),
            Some(j.contest),
            Some(j.seat),
            1_000_000,
        )?;
        for work in [j.seat, j.ordinary] {
            let record = squad_store::work::record(tx, work)?.unwrap();
            assert!(
                record.runnable,
                "approval releases this selected logical contest's held seats"
            );
            let meta: serde_json::Value = serde_json::from_str(&snapshot(tx, work)?)?;
            assert!(meta.get("quotaAutomaticHold").is_none());
        }
        for (work, marker) in markers {
            let facts:String=tx.query_row("SELECT json_extract(payload,'$.recovery.details.freeQuotaHold') FROM events WHERE kind='error' AND json_extract(payload,'$.recovery.details.freeQuotaHold.workId')=? ORDER BY seq DESC LIMIT 1",[work.to_string()],|r|r.get(0))?;
            let facts: serde_json::Value = serde_json::from_str(&facts)?;
            assert_eq!(facts["markerSeq"], serde_json::json!(marker));
            assert_eq!(
                facts["state"], "rearmed",
                "paid approval must retire the actual held marker before provider start"
            );
            assert_eq!(facts["releaseReason"], "paidApproval");
            assert_eq!(tx.query_row("SELECT COUNT(*) FROM events WHERE kind='error' AND json_extract(payload,'$.recovery.details.freeQuotaHold.workId')=? AND json_extract(payload,'$.recovery.details.freeQuotaHold.state')='rearmed'",[work.to_string()],|r|r.get::<_,i64>(0))?,1);
        }
        assert_eq!(tx.query_row("SELECT COUNT(*) FROM events WHERE kind='work.state' AND json_extract(payload,'$.status')='running'",[],|r|r.get::<_,i64>(0))?,0,"paid approval publishes eligibility, not provider execution");
        let approved:String=tx.query_row("SELECT json_extract(payload,'$.text') FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='FREE_QUOTA_PAID_APPROVED' ORDER BY seq DESC LIMIT 1",[],|r|r.get(0))?;
        assert!(approved.contains("whole contest") && approved.contains("all held seats"));
        Ok(())
    });
}

#[test]
fn unit_review5_held_paid_approval_retires_both_markers_before_provider_start() {
    fixture(|tx, group, j| {
        tx.execute("UPDATE work SET contest_id=?1,scheduling_meta=json_set(scheduling_meta,'$.work.contestId',?1) WHERE work_id=?2",params![j.contest.to_string(),j.ordinary.to_string()])?;
        let mut markers = Vec::new();
        for work in [j.seat, j.ordinary] {
            let marker:i64=tx.query_row("SELECT seq FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='FREE_QUOTA_AUTOMATIC_LIMIT' AND json_extract(payload,'$.workId')=? ORDER BY seq DESC LIMIT 1",[work.to_string()],|r|r.get(0))?;
            markers.push((work, Cursor::new(marker).unwrap()));
            let error: ErrorPayload = serde_json::from_value(
                serde_json::json!({"code":"RATE_LIMITED","text":"Wait with saved work (recommended)","retryable":false,"workId":work,"contestId":j.contest,"recovery":{"options":[],"details":{"freeQuotaHold":{
                    "workId":work,"markerEpoch":1,"markerSeq":Cursor::new(marker).unwrap(),"expectedResetAt":null,"resetReceivedAt":null,"checkAfter":null,"resetKind":"unknown","state":"held"
                }}}}),
            )?;
            group.push(
                tx,
                envelope(
                    EventId::new(),
                    Actor::System,
                    vec![Recipient::Me],
                    EnvelopePayload::Error(error),
                ),
            )?;
        }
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
        let preview:String=tx.query_row("SELECT json_extract(payload,'$.text') FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')=? ORDER BY seq DESC LIMIT 1",[format!("FREE_QUOTA_PAID_QUOTE:{quote}")],|r|r.get(0))?;
        assert!(!preview.is_empty());
        paid_targeted(
            tx,
            group,
            EventId::new(),
            Some(quote),
            Some(j.contest),
            Some(j.seat),
            1_000_000,
        )?;
        for work in [j.seat, j.ordinary] {
            let record = squad_store::work::record(tx, work)?.unwrap();
            assert!(
                record.runnable,
                "approval releases this selected logical contest's held seats"
            );
            let meta: serde_json::Value = serde_json::from_str(&snapshot(tx, work)?)?;
            assert!(meta.get("quotaAutomaticHold").is_none());
        }
        for (work, marker) in markers {
            let facts:String=tx.query_row("SELECT json_extract(payload,'$.recovery.details.freeQuotaHold') FROM events WHERE kind='error' AND json_extract(payload,'$.recovery.details.freeQuotaHold.workId')=? ORDER BY seq DESC LIMIT 1",[work.to_string()],|r|r.get(0))?;
            let facts: serde_json::Value = serde_json::from_str(&facts)?;
            assert_eq!(facts["markerSeq"], serde_json::json!(marker));
            assert_eq!(
                facts["state"], "rearmed",
                "paid approval must retire the actual held marker before provider start"
            );
            assert_eq!(facts["releaseReason"], "paidApproval");
            assert_eq!(tx.query_row("SELECT COUNT(*) FROM events WHERE kind='error' AND json_extract(payload,'$.recovery.details.freeQuotaHold.workId')=? AND json_extract(payload,'$.recovery.details.freeQuotaHold.state')='rearmed'",[work.to_string()],|r|r.get::<_,i64>(0))?,1);
        }
        assert_eq!(tx.query_row("SELECT COUNT(*) FROM events WHERE kind='work.state' AND json_extract(payload,'$.status')='running'",[],|r|r.get::<_,i64>(0))?,0,"paid approval publishes eligibility, not provider execution");
        let approved:String=tx.query_row("SELECT json_extract(payload,'$.text') FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='FREE_QUOTA_PAID_APPROVED' ORDER BY seq DESC LIMIT 1",[],|r|r.get(0))?;
        assert!(!approved.is_empty());
        Ok(())
    });
}

#[test]
fn unit_review7_legacy_paid_quote_refuses_unheld_contest_during_another_jobs_pause() {
    fixture(|tx, group, j| {
        active_daily_pause(tx, group, j.ordinary)?;
        tx.execute("UPDATE work SET runnable=1,scheduling_meta=json_remove(scheduling_meta,'$.quotaAutomaticHold') WHERE contest_id=?",[j.contest.to_string()])?;
        let saved = snapshot(tx, j.seat)?;
        let reserved: i64 = tx.query_row(
            "SELECT coalesce(sum(amount_micros),0) FROM reservations",
            [],
            |r| r.get(0),
        )?;
        let result = paid(tx, group, EventId::new(), None, 1_000_000);
        assert!(
            result.is_err(),
            "the old constructor cannot quote an unheld contest merely because a different job paused the account"
        );
        assert_eq!(snapshot(tx, j.seat)?, saved);
        assert_eq!(
            tx.query_row(
                "SELECT COUNT(*) FROM contest_private_maps WHERE scope_key LIKE 'quota.paid%'",
                [],
                |r| r.get::<_, i64>(0)
            )?,
            0
        );
        assert_eq!(
            tx.query_row(
                "SELECT coalesce(sum(amount_micros),0) FROM reservations",
                [],
                |r| r.get::<_, i64>(0)
            )?,
            reserved
        );
        assert_eq!(
            tx.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?,
            0
        );
        Ok(())
    });
}

#[test]
fn unit_review7_legacy_paid_approval_refuses_a_quote_after_its_contest_is_unheld() {
    fixture(|tx, group, j| {
        active_daily_pause(tx, group, j.ordinary)?;
        paid(tx, group, EventId::new(), None, 1_000_000)?;
        let quote = latest_quote(tx)?;
        tx.execute("UPDATE work SET runnable=1,scheduling_meta=json_remove(scheduling_meta,'$.quotaAutomaticHold') WHERE contest_id=?",[j.contest.to_string()])?;
        let saved = snapshot(tx, j.seat)?;
        let reserved: i64 = tx.query_row(
            "SELECT coalesce(sum(amount_micros),0) FROM reservations",
            [],
            |r| r.get(0),
        )?;
        let result = paid(tx, group, EventId::new(), Some(quote), 1_000_000);
        assert!(
            result.is_err(),
            "an old quote cannot convert a now-unheld contest while an unrelated allowance pause is still active"
        );
        assert_eq!(snapshot(tx, j.seat)?, saved);
        assert_eq!(
            tx.query_row(
                "SELECT COUNT(*) FROM contest_private_maps WHERE scope_key='quota.paid'",
                [],
                |r| r.get::<_, i64>(0)
            )?,
            0
        );
        assert_eq!(
            tx.query_row(
                "SELECT coalesce(sum(amount_micros),0) FROM reservations",
                [],
                |r| r.get::<_, i64>(0)
            )?,
            reserved
        );
        let used: bool = tx.query_row(
            "SELECT json_extract(map_json,'$.used') FROM contest_private_maps WHERE scope_key=?",
            [format!("{QUOTE_PREFIX}{quote}")],
            |r| r.get(0),
        )?;
        assert!(!used, "refusal does not consume the one-use quote");
        assert_eq!(
            tx.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?,
            0
        );
        Ok(())
    });
}

#[test]
fn unit_review7_legacy_paid_approval_refuses_a_matching_pre_fix_unheld_quote() {
    fixture(|tx, group, j| {
        active_daily_pause(tx, group, j.ordinary)?;
        paid(tx, group, EventId::new(), None, 1_000_000)?;
        let quote = latest_quote(tx)?;
        tx.execute("UPDATE work SET runnable=1,scheduling_meta=json_remove(scheduling_meta,'$.quotaAutomaticHold') WHERE contest_id=?",[j.contest.to_string()])?;
        // Model a saved quote the old preview path could issue AFTER the hold
        // was already absent. Its digest therefore matches the unheld state;
        // approval eligibility must refuse independently of the stale guard.
        let key = format!("{QUOTE_PREFIX}{quote}");
        let raw: String = tx.query_row(
            "SELECT map_json FROM contest_private_maps WHERE scope_key=?",
            [&key],
            |r| r.get(0),
        )?;
        let mut saved_quote: PaidQuote = serde_json::from_str(&raw)?;
        assert!(!saved_quote.targeted);
        saved_quote.material_digest = material_digest(
            tx,
            &j.contest.to_string(),
            &saved_quote.mapping,
            false,
            true,
        )?;
        tx.execute(
            "UPDATE contest_private_maps SET map_json=? WHERE scope_key=?",
            params![serde_json::to_string(&saved_quote)?, key],
        )?;
        let saved = snapshot(tx, j.seat)?;
        let reserved: i64 = tx.query_row(
            "SELECT coalesce(sum(amount_micros),0) FROM reservations",
            [],
            |r| r.get(0),
        )?;
        let result = paid(tx, group, EventId::new(), Some(quote), 1_000_000);
        assert!(
            result.is_err(),
            "matching old quote material is not authority to pay for a contest whose own work is not held"
        );
        assert_eq!(snapshot(tx, j.seat)?, saved);
        assert_eq!(
            tx.query_row(
                "SELECT COUNT(*) FROM contest_private_maps WHERE scope_key='quota.paid'",
                [],
                |r| r.get::<_, i64>(0)
            )?,
            0
        );
        assert_eq!(
            tx.query_row(
                "SELECT coalesce(sum(amount_micros),0) FROM reservations",
                [],
                |r| r.get::<_, i64>(0)
            )?,
            reserved
        );
        assert!(!tx.query_row(
            "SELECT json_extract(map_json,'$.used') FROM contest_private_maps WHERE scope_key=?",
            [format!("{QUOTE_PREFIX}{quote}")],
            |r| r.get::<_, bool>(0)
        )?);
        assert_eq!(
            tx.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?,
            0
        );
        Ok(())
    });
}

#[test]
fn unit_review7_paid_contest_mapping_covers_a_later_unheld_stage_without_new_quote() {
    fixture(|tx, group, j| {
        tx.execute(
            "UPDATE contests SET plan_json=json_set(plan_json,'$.contestId',?1,'$.kind','forge','$.expiresAt',?2,'$.estimate.estimatedUsd',0,'$.estimate.remainingUsd',1,'$.estimate.modelCalls',2,'$.participants',json('[\"alice\"]'),'$.confirmationRequired',json('false')) WHERE contest_id=?1",
            params![j.contest.to_string(), (group.accepted_at + chrono::Duration::minutes(5)).to_rfc3339()],
        )?;
        active_daily_pause(tx, group, j.ordinary)?;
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
        paid_targeted(
            tx,
            group,
            EventId::new(),
            Some(quote),
            Some(j.contest),
            Some(j.seat),
            1_000_000,
        )?;
        let (mut later, binding) = squad_store::work::template(tx, j.seat)?.unwrap();
        assert_eq!(
            binding.model.as_str(),
            "fixture/selected:free",
            "saved original binding stays free; the approved contest mapping supplies paid dispatch"
        );
        let step = StepId::new();
        later.kind = WorkKind::ForgeRank;
        later.work_id = WorkId::new();
        later.message_id = MessageId::new();
        later.step_id = Some(step);
        later.in_reply_to_message_id = None;
        later.context_id = ContextId(format!("contest:{}:{step}:alice", j.contest));
        later.prompt_ref = Some(PromptRef {
            template_id: Text::new("forge.rank").unwrap(),
            pack_version: Text::new("1.0.0").unwrap(),
            template_hash: Text::new("frozen").unwrap(),
        });
        let source = squad_store::events::by_id(tx, later.trigger_event_id)?.unwrap();
        let seq = source.commit.seq;
        squad_store::history::project(
            tx,
            &squad_store::history::attributed(
                &source,
                later.context_id.clone(),
                "fixture",
                HistoryRole::User,
                None,
                "Frozen material for the next Forge stage".into(),
            )?,
        )?;
        later.history_through = HistoryPosition::new(tx.query_row(
            "SELECT MAX(pos) FROM history WHERE context_id=?",
            [&later.context_id.0],
            |row| row.get::<_, i64>(0),
        )?)
        .unwrap();
        let later_id = later.work_id;
        squad_store::contest_steps::insert(
            tx,
            &ContestStep {
                contest_id: j.contest,
                step_id: step,
                ordinal: 1,
                script_version: Text::new("fixture").unwrap(),
                move_name: ContestMove::Fanout,
                inputs: vec![],
                assignments: vec![ContestAssignment {
                    target: later.target.clone(),
                    context_id: later.context_id.clone(),
                    payload_refs: vec![],
                    work_id: Some(later_id),
                }],
            },
            seq,
        )?;
        squad_store::work::insert(tx, &later, &binding, None)?;
        let meta: serde_json::Value = serde_json::from_str(&snapshot(tx, later_id)?)?;
        assert_ne!(
            meta.get("quotaAutomaticHold").and_then(|v| v.as_bool()),
            Some(true),
            "a newly allocated later stage was never held"
        );
        assert!(
            squad_store::free_quota::active(tx, group.accepted_at)?.is_some(),
            "the unrelated free-account pause still exists"
        );
        let reserved: i64 = tx.query_row(
            "SELECT coalesce(sum(amount_micros),0) FROM reservations",
            [],
            |r| r.get(0),
        )?;
        let owner = squad_store::work::owner(&later)?;
        let grant = squad_store::leases::claim(tx, later_id, &owner, group.accepted_at, None)?.expect("the existing whole-contest approval authorizes a later stage without another hold or quote");
        assert_eq!(grant.binding.model.as_str(), "fixture/selected");
        assert_eq!(grant.work.contest_id, Some(j.contest));
        assert_eq!(grant.work.history_through, later.history_through);
        assert_eq!(tx.query_row("SELECT count(*) FROM contest_private_maps WHERE scope_key LIKE 'quota.paid.quote:%'",[],|r|r.get::<_,i64>(0))?,1);
        assert_eq!(tx.query_row("SELECT count(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='FREE_QUOTA_PAID_APPROVED'",[],|r|r.get::<_,i64>(0))?,1);
        assert_eq!(
            tx.query_row(
                "SELECT coalesce(sum(amount_micros),0) FROM reservations",
                [],
                |r| r.get::<_, i64>(0)
            )?,
            reserved,
            "claim does not enlarge the accepted quote"
        );
        assert_eq!(
            tx.query_row("SELECT count(*) FROM attempts", [], |r| r.get::<_, i64>(0))?,
            0,
            "a claim is not a provider start"
        );
        Ok(())
    });
}

#[test]
fn outstanding_legacy_paid_quota_receipt_survives_digest_upgrade() {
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
        let id = latest_quote(tx)?;
        let key = format!("{QUOTE_PREFIX}{id}");
        let raw: String = tx.query_row(
            "SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key=?",
            rusqlite::params![j.contest.to_string(), key],
            |row| row.get(0),
        )?;
        let mut saved: PaidQuote = serde_json::from_str(&raw)?;
        let digest = material_digest(tx, &j.contest.to_string(), &saved.mapping, true, false)?;
        assert_ne!(saved.material_digest, digest);
        saved.material_digest = digest;
        tx.execute(
            "UPDATE contest_private_maps SET map_json=? WHERE contest_id=? AND scope_key=?",
            rusqlite::params![serde_json::to_string(&saved)?, j.contest.to_string(), key],
        )?;
        assert!(!squad_store::work::record(tx, j.seat)?.unwrap().runnable);
        paid_targeted(
            tx,
            group,
            EventId::new(),
            Some(id),
            Some(j.contest),
            Some(j.seat),
            1_000_000,
        )?;
        assert!(squad_store::work::record(tx, j.seat)?.unwrap().runnable);
        assert!(
            paid_targeted(
                tx,
                group,
                EventId::new(),
                Some(id),
                Some(j.contest),
                Some(j.seat),
                1_000_000
            )
            .is_err()
        );
        Ok(())
    });
}
