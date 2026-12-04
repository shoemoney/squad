#[path = "support/m6_room.rs"]
mod support;
use squad_protocol::*;
use support::{fake_openrouter::streaming, *};
use wiremock::{
    Mock,
    matchers::{method, path},
};

async fn fixture(free: bool) -> Fixture {
    fixture_context(free, 1_000_000).await
}
async fn fixture_context(free: bool, context: u32) -> Fixture {
    let mut f = Fixture::with_roster(3).await;
    f.config.budget.debate_confirm_usd = 0.;
    f.config.budget.daily_max_usd = if free { 0. } else { 10_000. };
    if context == 8192 {
        for agent in &mut f.config.agents {
            agent.reasoning_effort = Some(ReasoningEffort::Low);
        }
    }
    let models = f.config.agents.iter().map(|a| a.model.clone())
        .chain(std::iter::once(f.config.judge.model.clone()))
        .enumerate().map(|(i, id)| {
            let rate = if free { 0. } else { (i + 1) as f64 * 0.000001 };
            serde_json::json!({"id":id,"context_length":context,"top_provider":{"max_completion_tokens":65536},"supported_parameters":["reasoning","response_format","structured_outputs"],"pricing":{"prompt":rate.to_string(),"completion":(rate*2.).to_string()}})
        }).collect::<Vec<_>>();
    f.fake.server.reset().await;
    f.fake.catalog(serde_json::json!({"data":models})).await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(streaming("A bounded collected solution.", "stop"))
        .mount(&f.fake.server)
        .await;
    f
}
fn pending(result: RequestResult) -> ContestPreflight {
    match result {
        RequestResult::PendingConfirmation {
            preflight: PendingPreflight::Contest(p),
            ..
        } => p,
        other => panic!("whole-job quote must precede collection: {other:?}"),
    }
}
async fn confirm(room: &squad_core::room::RoomHandle, p: &ContestPreflight) {
    let result = room
        .submit(Request::ContestConfirm {
            request_id: EventId::new(),
            contest_id: p.contest_id,
            plan_id: p.plan_id,
        })
        .await;
    assert!(
        matches!(&result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
}

#[tokio::test]
async fn paid_question_first_forms_no_provider_work_until_whole_job_quote_is_accepted() {
    for mode in ["debate", "grill"] {
        let f = fixture(false).await;
        let room = f.open(OpenMode::Interactive).await;
        let quote = pending(
            room.submit(f.request(&format!(
                "@all ${mode} ${}=1 Compare designs",
                if mode == "grill" {
                    "GRILL_ROUNDS"
                } else {
                    "ROUNDS"
                }
            )))
            .await,
        );
        assert!(quote.confirmation_required && quote.estimate.reserved_usd > 0.);
        assert_eq!(
            f.scalar("SELECT COUNT(*) FROM work"),
            0,
            "no provider request may be formed before acceptance"
        );
        assert_eq!(f.scalar("SELECT COUNT(*) FROM attempts"), 0);
        assert!(f.fake.captured_bodies().await.is_empty());
        assert_eq!(room.state().await.pending_preflights.len(), 1);
        confirm(&room, &quote).await;
        f.wait(|| f.scalar("SELECT COUNT(*) FROM events WHERE kind='contest.pick_requested'") == 1)
            .await;
        assert_eq!(f.fake.captured_bodies().await.len(), 3);
        room.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn whole_job_worst_case_covers_ordinary_collection_plus_selected_native_contest() {
    for mode in ["debate", "grill"] {
        let f = fixture(false).await;
        let ceiling = "\u{0001}".repeat(constants::REPLY_VISIBLE_TOKENS as usize * 4);
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .respond_with(support::fake_openrouter::raw_sse(
                support::fake_openrouter::stream_body_chunked(&ceiling, "stop", ceiling.len()),
            ))
            .with_priority(1)
            .mount(&f.fake.server)
            .await;
        let room = f.open(OpenMode::Interactive).await;
        let Request::UserMessage { input, parsed, .. } = f.request("@all Compare designs") else {
            unreachable!()
        };
        room.submit(Request::QuestionStart {
            input,
            parsed,
            preconfirmed: false,
        })
        .await;
        let ordinary: f64 = f
            .db()
            .query_row("SELECT worst_case_usd FROM room_questions", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert!(ordinary > 0.);
        let quote = pending(
            room.submit(f.request(&format!(
                "@all ${mode} ${}=1 Compare designs",
                if mode == "grill" {
                    "GRILL_ROUNDS"
                } else {
                    "ROUNDS"
                }
            )))
            .await,
        );
        confirm(&room, &quote).await;
        f.wait(|| f.scalar("SELECT COUNT(*) FROM events WHERE kind='contest.pick_requested'") == 1)
            .await;
        let pick = room
            .events_after(None, 500)
            .await
            .unwrap()
            .into_iter()
            .find_map(|e| match e.content {
                EnvelopePayload::ContestPickRequested(p) => Some(p),
                _ => None,
            })
            .unwrap();
        // Include the dearest candidates rather than assuming the first pair/leader.
        let names = if mode == "debate" {
            vec!["member1", "member2"]
        } else {
            vec!["member2"]
        };
        let result = room
            .submit(Request::ContestPick {
                request_id: EventId::new(),
                contest_id: pick.contest_id,
                nicks: names.into_iter().map(|n| n.parse().unwrap()).collect(),
            })
            .await;
        let contest = if mode == "grill" {
            pending(result).estimate
        } else {
            f.wait(|| f.scalar("SELECT COUNT(*) FROM events WHERE kind='debate.preflight'") == 1)
                .await;
            room.events_after(None, 500)
                .await
                .unwrap()
                .into_iter()
                .find_map(|e| match e.content {
                    EnvelopePayload::DebatePreflight(p) => Some(p.estimate),
                    _ => None,
                })
                .unwrap()
        };
        assert!(
            quote.estimate.reserved_usd + 1e-9 >= ordinary + contest.reserved_usd,
            "{mode}: whole {} < collection {ordinary} + contest {}",
            quote.estimate.reserved_usd,
            contest.reserved_usd
        );
        assert_eq!(
            f.fake.captured_bodies().await.len(),
            3,
            "later selected-participant review remains before contest calls"
        );
        room.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn free_question_first_runs_without_confirmation_even_at_zero_daily_limit() {
    for (mode, context) in [
        ("debate", 1_000_000),
        ("grill", 1_000_000),
        ("debate", 8192),
        ("grill", 8192),
    ] {
        let f = fixture_context(true, context).await;
        let room = f.open(OpenMode::Interactive).await;
        let result = room
            .submit(f.request(&format!("@all ${mode} Compare designs")))
            .await;
        assert!(
            matches!(&result, RequestResult::Accepted { .. }),
            "{result:?}"
        );
        f.wait(|| {
            let failed: Vec<String> = f
                .db()
                .prepare("SELECT COALESCE(error_json,'unknown') FROM work WHERE status='failed'")
                .unwrap()
                .query_map([], |r| r.get(0))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap();
            assert!(failed.is_empty(), "{mode}/{context}: {failed:?}");
            f.scalar("SELECT COUNT(*) FROM events WHERE kind='contest.pick_requested'") == 1
        })
        .await;
        assert_eq!(f.fake.captured_bodies().await.len(), 3);
        assert!(room.state().await.pending_preflights.is_empty());
        room.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn paid_under_threshold_collection_runs_automatically_with_a_whole_job_quote() {
    for mode in ["debate", "grill"] {
        let mut f = fixture(false).await;
        f.config.budget.debate_confirm_usd = 10_000.;
        let room = f.open(OpenMode::Interactive).await;
        let result = room
            .submit(f.request(&format!("@all ${mode} Compare designs")))
            .await;
        assert!(
            matches!(&result, RequestResult::Accepted { .. }),
            "{result:?}"
        );
        f.wait(|| f.scalar("SELECT COUNT(*) FROM events WHERE kind='contest.pick_requested'") == 1)
            .await;
        assert!(room.state().await.pending_preflights.is_empty());
        assert_eq!(f.fake.captured_bodies().await.len(), 3);
        let price_events = if mode == "debate" {
            f.scalar("SELECT COUNT(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='QUESTION_FIRST_QUOTE'")
        } else {
            f.scalar("SELECT COUNT(*) FROM events WHERE kind='contest.preflight'")
        };
        assert_eq!(price_events, 1);
        room.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn pending_quote_survives_unrelated_reply_restart_and_can_cancel_without_collection() {
    for mode in ["debate", "grill"] {
        let f = fixture(false).await;
        let room = f.open(OpenMode::Interactive).await;
        let quote = pending(
            room.submit(f.request(&format!("@all ${mode} Compare designs")))
                .await,
        );
        room.submit(f.request("@member0 Unrelated ordinary reply"))
            .await;
        f.finals(1).await;
        assert_eq!(
            f.scalar("SELECT COUNT(*) FROM events WHERE kind='contest.pick_requested'"),
            0
        );
        assert_eq!(room.state().await.pending_preflights.len(), 1);
        assert_eq!(f.fake.captured_bodies().await.len(), 1);
        room.shutdown().await.unwrap();
        let room = f.open(OpenMode::Interactive).await;
        assert_eq!(room.state().await.pending_preflights.len(), 1);
        let result = room
            .submit(Request::ContestCancel {
                request_id: EventId::new(),
                contest_id: quote.contest_id,
                plan_id: quote.plan_id,
            })
            .await;
        assert!(
            matches!(&result, RequestResult::Accepted { .. }),
            "{result:?}"
        );
        assert!(room.state().await.pending_preflights.is_empty());
        assert_eq!(
            f.scalar("SELECT COUNT(*) FROM work WHERE contest_id IS NOT NULL"),
            0
        );
        assert_eq!(f.fake.captured_bodies().await.len(), 1);
        let late = room
            .submit(Request::ContestConfirm {
                request_id: EventId::new(),
                contest_id: quote.contest_id,
                plan_id: quote.plan_id,
            })
            .await;
        assert!(
            matches!(&late,RequestResult::Rejected{error,..} if error.code==ErrorCode::CONTEST_PLAN_STALE),
            "{late:?}"
        );
        room.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn expired_unaffordable_or_repriced_quote_never_forms_collection_requests() {
    for mode in ["debate", "grill"] {
        for reason in ["expired", "budget", "price"] {
            let f = fixture(false).await;
            let room = f.open(OpenMode::Interactive).await;
            let quote = pending(
                room.submit(f.request(&format!("@all ${mode} Compare designs")))
                    .await,
            );
            if reason == "expired" {
                let past = (chrono::Utc::now() - chrono::Duration::seconds(1)).to_rfc3339();
                f.db().execute("UPDATE contests SET expires_at=?,plan_json=json_set(plan_json,'$.preflight.expiresAt',?) WHERE contest_id=?",rusqlite::params![past,past,quote.contest_id.to_string()]).unwrap();
            } else if reason == "price" {
                f.db().execute("UPDATE catalog SET pricing_json=json_object('prompt','0.01','completion','0.02')",[]).unwrap();
            } else {
                let day = chrono::Local::now().format("%Y-%m-%d").to_string();
                f.db().execute("INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES (?,10000000000,0,0) ON CONFLICT(day) DO UPDATE SET spent_micros=10000000000",[day]).unwrap();
            }
            let result = room
                .submit(Request::ContestConfirm {
                    request_id: EventId::new(),
                    contest_id: quote.contest_id,
                    plan_id: quote.plan_id,
                })
                .await;
            if reason == "budget" {
                assert!(
                    matches!(&result,RequestResult::Rejected{error,..} if error.code==ErrorCode::DAILY_MAX_REACHED),
                    "{result:?}"
                );
                assert!(room.state().await.pending_preflights.is_empty());
            } else {
                let replacement = pending(result);
                assert_ne!(replacement.plan_id, quote.plan_id);
                assert_eq!(replacement.contest_id, quote.contest_id);
                assert_eq!(room.state().await.pending_preflights.len(), 1);
            }
            assert_eq!(f.scalar("SELECT COUNT(*) FROM work"), 0);
            assert!(f.fake.captured_bodies().await.is_empty());
            room.shutdown().await.unwrap();
        }
    }
}

#[tokio::test]
async fn expired_question_first_quote_is_renewed_on_restart_without_requests() {
    for mode in ["debate", "grill"] {
        let f = fixture(false).await;
        let room = f.open(OpenMode::Interactive).await;
        let quote = pending(
            room.submit(f.request(&format!("@all ${mode} Compare designs")))
                .await,
        );
        let past = (chrono::Utc::now() - chrono::Duration::seconds(1)).to_rfc3339();
        f.db().execute("UPDATE contests SET expires_at=?,plan_json=json_set(plan_json,'$.preflight.expiresAt',?) WHERE contest_id=?",rusqlite::params![past,past,quote.contest_id.to_string()]).unwrap();
        room.shutdown().await.unwrap();
        let room = f.open(OpenMode::Interactive).await;
        let state = room.state().await;
        assert!(
            state.active_contest.is_some(),
            "{mode}: renewed review lost its selection"
        );
        assert_eq!(state.pending_preflights.len(), 1);
        let PendingPreflight::Contest(replacement) = &state.pending_preflights[0] else {
            panic!("expected replacement")
        };
        assert_ne!(replacement.plan_id, quote.plan_id);
        assert!(
            replacement
                .warning
                .as_ref()
                .unwrap()
                .as_str()
                .contains("expired")
        );
        assert_eq!(f.scalar("SELECT COUNT(*) FROM contests WHERE active=1"), 1);
        assert_eq!(f.scalar("SELECT COUNT(*) FROM work"), 0);
        assert_eq!(f.scalar("SELECT COUNT(*) FROM events WHERE kind='contest.preflight.result' AND json_extract(payload,'$.status')='expired'"),1);
        assert!(f.fake.captured_bodies().await.is_empty());
        room.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn expired_or_increased_quote_is_replaced_in_place_and_only_new_plan_can_start() {
    for mode in ["debate", "grill"] {
        for reason in ["expired", "price"] {
            let f = fixture(false).await;
            let room = f.open(OpenMode::Interactive).await;
            let old = pending(
                room.submit(f.request(&format!("@all ${mode} Compare designs")))
                    .await,
            );
            if reason == "expired" {
                let past = (chrono::Utc::now() - chrono::Duration::seconds(1)).to_rfc3339();
                f.db().execute("UPDATE contests SET expires_at=?,plan_json=json_set(plan_json,'$.preflight.expiresAt',?) WHERE contest_id=?",rusqlite::params![past,past,old.contest_id.to_string()]).unwrap();
            } else {
                f.db().execute("UPDATE catalog SET pricing_json=json_object('prompt','0.00001','completion','0.00002')",[]).unwrap();
            }
            let new = pending(
                room.submit(Request::ContestConfirm {
                    request_id: EventId::new(),
                    contest_id: old.contest_id,
                    plan_id: old.plan_id,
                })
                .await,
            );
            assert_eq!(new.contest_id, old.contest_id);
            assert_ne!(new.plan_id, old.plan_id);
            assert!(new.confirmation_required);
            let warning = new.warning.as_ref().unwrap().as_str().to_lowercase();
            if reason == "expired" {
                assert!(warning.contains("expired"));
            } else {
                assert!(new.estimate.reserved_usd > old.estimate.reserved_usd);
                assert!(
                    warning.contains("from $") && warning.contains(" to $"),
                    "{warning}"
                );
            }
            assert_eq!(f.scalar("SELECT COUNT(*) FROM work"), 0);
            assert!(f.fake.captured_bodies().await.is_empty());
            let late = room
                .submit(Request::ContestConfirm {
                    request_id: EventId::new(),
                    contest_id: old.contest_id,
                    plan_id: old.plan_id,
                })
                .await;
            let current = pending(late);
            assert_eq!(
                current.plan_id, new.plan_id,
                "old approval must show the replacement, never execute it"
            );
            assert_eq!(room.state().await.pending_preflights.len(), 1);
            assert_eq!(f.scalar("SELECT COUNT(*) FROM work"), 0);
            confirm(&room, &new).await;
            f.wait(|| {
                f.scalar("SELECT COUNT(*) FROM events WHERE kind='contest.pick_requested'") == 1
            })
            .await;
            assert_eq!(f.fake.captured_bodies().await.len(), 3);
            room.shutdown().await.unwrap();
        }
    }
}

#[tokio::test]
async fn expected_cost_exactly_at_threshold_runs_automatically() {
    for mode in ["debate", "grill"] {
        let mut f = fixture(false).await;
        let room = f.open(OpenMode::Interactive).await;
        let quote = pending(
            room.submit(f.request(&format!("@all ${mode} Compare designs")))
                .await,
        );
        room.submit(Request::ContestCancel {
            request_id: EventId::new(),
            contest_id: quote.contest_id,
            plan_id: quote.plan_id,
        })
        .await;
        room.shutdown().await.unwrap();
        f.config.budget.debate_confirm_usd = quote.estimate.estimated_usd;
        let room = f.open(OpenMode::Interactive).await;
        let result = room
            .submit(f.request(&format!("@all ${mode} Compare designs")))
            .await;
        assert!(
            matches!(result, RequestResult::Accepted { .. }),
            "{result:?}"
        );
        f.wait(|| f.scalar("SELECT COUNT(*) FROM events WHERE kind='contest.pick_requested'") == 1)
            .await;
        assert_eq!(f.fake.captured_bodies().await.len(), 3);
        room.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn trunk_unquoted_collection_waits_for_whole_job_review_on_reopen() {
    for (mode, sql) in [
        (
            "debate",
            include_str!("fixtures/question_first_trunk/debate.sql"),
        ),
        (
            "grill",
            include_str!("fixtures/question_first_trunk/grill.sql"),
        ),
    ] {
        let f = fixture(false).await;
        std::fs::create_dir_all(&f.config.data_dir).unwrap();
        f.db().execute_batch(sql).unwrap();
        assert_eq!(
            f.scalar("SELECT COUNT(*) FROM work WHERE status='queued'"),
            3
        );
        assert_eq!(
            f.scalar("SELECT COUNT(*) FROM events WHERE kind='contest.preflight.result'"),
            0
        );
        let room = f.open(OpenMode::Interactive).await;
        let state = room.state().await;
        assert_eq!(
            state.pending_preflights.len(),
            1,
            "{mode}: unquoted legacy collection resumed"
        );
        let PendingPreflight::Contest(quote) = state.pending_preflights[0].clone() else {
            panic!("expected quote")
        };
        assert!(quote.confirmation_required && quote.estimate.reserved_usd > 0.);
        assert_eq!(f.scalar("SELECT COUNT(*) FROM attempts"), 0);
        assert!(f.fake.captured_bodies().await.is_empty());
        assert_eq!(f.scalar("SELECT COUNT(*) FROM work WHERE runnable=1 AND held_by_contest_id IS NULL AND status IN ('queued','running')"),0);
        room.shutdown().await.unwrap();
        let room = f.open(OpenMode::Interactive).await;
        assert_eq!(room.state().await.pending_preflights.len(), 1);
        assert!(f.fake.captured_bodies().await.is_empty());
        confirm(&room, &quote).await;
        f.wait(|| f.scalar("SELECT COUNT(*) FROM events WHERE kind='contest.pick_requested'") == 1)
            .await;
        assert_eq!(f.fake.captured_bodies().await.len(), 3);
        assert_eq!(
            f.scalar("SELECT COUNT(*) FROM work"),
            3,
            "resume reuses original work"
        );
        assert_eq!(
            f.scalar("SELECT COUNT(*) FROM events WHERE kind='user.message'"),
            1,
            "resume must not duplicate history"
        );
        room.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn trunk_collection_free_and_under_threshold_resume_and_cancel_retires_held_work() {
    for (mode, sql) in [
        (
            "debate",
            include_str!("fixtures/question_first_trunk/debate.sql"),
        ),
        (
            "grill",
            include_str!("fixtures/question_first_trunk/grill.sql"),
        ),
    ] {
        for action in ["free", "under", "cancel", "budget"] {
            let mut f = fixture(action == "free").await;
            if action == "under" {
                f.config.budget.debate_confirm_usd = 10_000.;
            }
            if action == "budget" {
                f.config.budget.daily_max_usd = 0.;
            }
            std::fs::create_dir_all(&f.config.data_dir).unwrap();
            f.db().execute_batch(sql).unwrap();
            if action == "free" {
                f.db().execute("UPDATE catalog SET pricing_json=json_object('prompt','0','completion','0')",[]).unwrap();
            }
            let room = f.open(OpenMode::Interactive).await;
            if matches!(action, "cancel" | "budget") {
                let PendingPreflight::Contest(quote) =
                    room.state().await.pending_preflights[0].clone()
                else {
                    panic!("expected quote")
                };
                let result = if action == "budget" {
                    room.submit(Request::ContestConfirm {
                        request_id: EventId::new(),
                        contest_id: quote.contest_id,
                        plan_id: quote.plan_id,
                    })
                    .await
                } else {
                    room.submit(Request::ContestCancel {
                        request_id: EventId::new(),
                        contest_id: quote.contest_id,
                        plan_id: quote.plan_id,
                    })
                    .await
                };
                if action == "budget" {
                    assert!(
                        matches!(&result,RequestResult::Rejected{error,..} if error.code==ErrorCode::DAILY_MAX_REACHED),
                        "{mode}: {result:?}"
                    );
                } else {
                    assert!(
                        matches!(result, RequestResult::Accepted { .. }),
                        "{mode}: {result:?}"
                    );
                }
                assert_eq!(
                    f.scalar("SELECT COUNT(*) FROM work WHERE status='cancelled'"),
                    3
                );
                assert_eq!(f.scalar("SELECT COUNT(*) FROM attempts"), 0);
                assert!(f.fake.captured_bodies().await.is_empty());
            } else {
                f.wait(|| {
                    f.scalar("SELECT COUNT(*) FROM events WHERE kind='contest.pick_requested'") == 1
                })
                .await;
                assert!(room.state().await.pending_preflights.is_empty());
                assert_eq!(f.fake.captured_bodies().await.len(), 3);
                assert_eq!(f.scalar("SELECT COUNT(*) FROM work"), 3);
            }
            room.shutdown().await.unwrap();
            let room = f.open(OpenMode::Interactive).await;
            assert!(
                room.state().await.pending_preflights.is_empty(),
                "{mode}/{action}: duplicated quote"
            );
            assert_eq!(
                f.fake.captured_bodies().await.len(),
                if matches!(action, "cancel" | "budget") {
                    0
                } else {
                    3
                }
            );
            room.shutdown().await.unwrap();
        }
    }
}

#[tokio::test]
async fn previously_accepted_collection_keeps_its_receipt_across_migration() {
    for mode in ["debate", "grill"] {
        let f = fixture(false).await;
        let room = f.open(OpenMode::OneShot).await;
        let quote = pending(
            room.submit(f.request(&format!("@all ${mode} Compare designs")))
                .await,
        );
        confirm(&room, &quote).await;
        assert_eq!(f.scalar("SELECT COUNT(*) FROM work"), 3);
        assert!(f.fake.captured_bodies().await.is_empty());
        room.shutdown().await.unwrap();
        // ffa0be01a recorded acceptance but did not yet write this migration marker.
        f.db().execute("UPDATE contests SET pending_request_json=json_remove(pending_request_json,'$.questionFirstAccepted')",[]).unwrap();
        let room = f.open(OpenMode::Interactive).await;
        assert!(room.state().await.pending_preflights.is_empty());
        f.wait(|| f.scalar("SELECT COUNT(*) FROM events WHERE kind='contest.pick_requested'") == 1)
            .await;
        assert_eq!(f.fake.captured_bodies().await.len(), 3);
        assert_eq!(f.scalar("SELECT COUNT(*) FROM work"), 3);
        room.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn changed_models_keep_saved_paid_collection_quoted_and_cancellable() {
    for sql in [
        include_str!("fixtures/question_first_trunk/debate.sql"),
        include_str!("fixtures/question_first_trunk/grill.sql"),
    ] {
        let mut f = fixture(true).await;
        std::fs::create_dir_all(&f.config.data_dir).unwrap();
        f.db().execute_batch(sql).unwrap();
        f.config.budget.daily_max_usd = 10_000.;
        for agent in &mut f.config.agents {
            agent.model = format!("fixture/new-{}", agent.nick);
        }
        f.fake.server.reset().await;
        let current = f
            .config
            .agents
            .iter()
            .map(|a| a.model.clone())
            .chain(std::iter::once(f.config.judge.model.clone()));
        let old = (0..3).map(|i| format!("fixture/member{i}"));
        let models=current.map(|id|(id,false)).chain(old.map(|id|(id,true))).map(|(id,paid)|serde_json::json!({"id":id,"context_length":1000000,"top_provider":{"max_completion_tokens":65536},"supported_parameters":["reasoning","response_format","structured_outputs"],"pricing":{"prompt":if paid {"0.000001"}else{"0"},"completion":if paid {"0.000002"}else{"0"}}})).collect::<Vec<_>>();
        f.fake.catalog(serde_json::json!({"data":models})).await;
        // Force the reopened room to resolve the edited roster against the new catalog.
        f.db()
            .execute_batch(
                "DELETE FROM startup_resolution; DELETE FROM catalog; DELETE FROM alias_cache;",
            )
            .unwrap();
        let room = f.open(OpenMode::Interactive).await;
        let PendingPreflight::Contest(quote) = room.state().await.pending_preflights[0].clone()
        else {
            panic!("expected mixed-binding quote")
        };
        assert!(
            quote.confirmation_required && quote.estimate.reserved_usd > 0.,
            "saved paid answers cannot become a free shortcut"
        );
        assert!(f.fake.captured_bodies().await.is_empty());
        assert_eq!(f.scalar("SELECT COUNT(*) FROM attempts"), 0);
        let result = room
            .submit(Request::ContestCancel {
                request_id: EventId::new(),
                contest_id: quote.contest_id,
                plan_id: quote.plan_id,
            })
            .await;
        assert!(
            matches!(result, RequestResult::Accepted { .. }),
            "{result:?}"
        );
        assert_eq!(
            f.scalar("SELECT COUNT(*) FROM work WHERE status='cancelled'"),
            3
        );
        assert!(f.fake.captured_bodies().await.is_empty());
        room.shutdown().await.unwrap();
    }
}
