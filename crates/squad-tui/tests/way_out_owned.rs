#[path = "support/saved_followups.rs"]
mod saved_followups;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    now_what::{Action, ResultPlan},
    save::SavedResult,
    session::LifecycleStatus,
};
use std::{path::PathBuf, time::Duration};
fn app(size: (u16, u16)) -> App {
    let mut a = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
    a.guided.screen = None;
    a.tips_enabled = false;
    a
}
fn key(a: &mut App, code: KeyCode) {
    a.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
fn draw(a: &mut App, size: (u16, u16)) -> String {
    let mut t = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
    t.draw(|f| squad_tui::ui::render(a, f, Duration::ZERO))
        .unwrap();
    t.backend()
        .buffer()
        .content
        .chunks(usize::from(size.0))
        .map(|row| {
            row.iter()
                .map(|c| c.symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
fn paid_plan() -> PendingPreflight {
    PendingPreflight::Contest(ContestPreflight {
        contest_id: ContestId::new(),
        kind: ContestKind::Tournament,
        plan_id: PlanId::new(),
        expires_at: "2027-01-01T00:00:00Z".parse().unwrap(),
        estimate: DebateEstimate {
            estimated_usd: 2.3498,
            reserved_usd: 3.5246,
            remaining_usd: 4.,
            model_calls: 9,
        },
        participants: ["a", "b", "c"].map(|nick| nick.parse().unwrap()).into(),
        confirmation_required: true,
        warning: None,
        settings: serde_json::json!({"guidedChain":{"stages":[{"stage":"tournament","firstPassBoundUsd":2.3498,"reservedUsd":3.5246,"unavailable":null},{"stage":"attack","firstPassBoundUsd":4.74,"reservedUsd":12.66,"unavailable":null},{"stage":"patch","firstPassBoundUsd":0.1,"reservedUsd":0.2,"unavailable":null},{"stage":"nancy","firstPassBoundUsd":0.2,"reservedUsd":0.4,"unavailable":null},{"stage":"prd","firstPassBoundUsd":0.3,"reservedUsd":0.6,"unavailable":null}],"reservedUsd":17.3846,"remainingUsd":4.,"affordable":false,"nextStageAffordable":false,"method":"Offline captured paid first-stage quote and subsequent attack refusal."}}),
    })
}

fn chain(size: (u16, u16), unquotable: bool) -> App {
    chain_choice(size, unquotable, false)
}
fn chain_choice(size: (u16, u16), unquotable: bool, paid: bool) -> App {
    let mut a = app(size);
    a.guided.enabled = true;
    a.confirmation_limit_usd = if paid { 3.0 } else { 0.1 };
    a.guided_chain_price_class = paid.then_some(squad_tui::wizard::PaidPriceClass::Cheap);
    let mut plan = paid_plan();
    if let PendingPreflight::Contest(p) = &mut plan {
        if unquotable {
            p.settings["guidedChain"]["reservedUsd"] = serde_json::Value::Null;
            p.settings["guidedChain"]["stages"][1]["reservedUsd"] = serde_json::Value::Null;
        } else {
            p.estimate.remaining_usd = 150.;
            p.settings["guidedChain"]["remainingUsd"] = serde_json::json!(150.);
            p.settings["guidedChain"]["affordable"] = serde_json::json!(true);
            p.settings["guidedChain"]["nextStageAffordable"] = serde_json::json!(true);
        }
    }
    a.acknowledge(RequestResult::PendingConfirmation {
        request_id: EventId::new(),
        cursor: Cursor::new(1).unwrap(),
        preflight: plan,
    });
    a.notice = None;
    a
}
fn native(size: (u16, u16), pending: bool) -> App {
    let mut a = app(size);
    a.confirmation_limit_usd = 0.1;
    let mut plan = paid_plan();
    if let PendingPreflight::Contest(p) = &mut plan {
        p.settings = serde_json::json!({"totalRounds":1,"setup":{"initialPlan":"Keep the original marketplace design, its bounded queue and the retained requirements while reviewing this paid stage."}});
        p.kind = ContestKind::Grill;
        p.participants = [
            "long_member_alice",
            "long_member_beatrice",
            "long_member_charlie",
        ]
        .map(|n| n.parse().unwrap())
        .into();
    }
    if let PendingPreflight::Contest(p) = &plan {
        a.session.snapshot.context.roster = p.participants.clone();
        a.session.snapshot.models = p
            .participants
            .iter()
            .enumerate()
            .map(|(i, nick)| Model {
                nick: Actor::Member(nick.clone()),
                requested_slug: "fixture/paid".parse().unwrap(),
                resolved_slug: "fixture/paid".parse().unwrap(),
                roster_order: Some(i as u32),
                context_length: 131072,
                pricing: serde_json::json!({"prompt":"0.000001","completion":"0.000002"}),
                resolved_at: "2026-12-01T00:00:00Z".parse().unwrap(),
            })
            .collect();
        a.session.snapshot.daily_spend.day = "2026-12-04".into();
        a.session.snapshot.daily_spend.limit_usd = 4.;
    }
    a.session.snapshot.preflights.push(plan);
    a.awaiting_ack = pending;
    a
}
fn followup_wait(size: (u16, u16)) -> App {
    let (width, height) = size;
    let limit = 0.1;
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (120, 36).into()).unwrap());
    app.guided.screen = None;
    app.confirmation_limit_usd = limit;
    app.session.snapshot.context.roster = (0..4)
        .map(|i| format!("member{i}").parse().unwrap())
        .collect();
    let model = Model {
        nick: Actor::Member("member0".parse().unwrap()),
        requested_slug: "fixture/member0".parse().unwrap(),
        resolved_slug: "fixture/member0".parse().unwrap(),
        roster_order: Some(0),
        context_length: 1_000_000,
        pricing: serde_json::json!({"prompt":"0.000001","completion":"0.000002"}),
        resolved_at: "2026-12-01T00:00:00Z".parse().unwrap(),
    };
    app.session.snapshot.models = (0..4)
        .map(|i| Actor::Member(format!("member{i}").parse().unwrap()))
        .chain(std::iter::once(Actor::Judge))
        .map(|nick| Model {
            nick,
            ..model.clone()
        })
        .collect();
    let mut result = ResultPlan {
        repeat: None,
        chain: None,
        id: ContestId::new(),
        kind: ContestKind::Tournament,
        question: "Design an offline marketplace".into(),
        rematch_prompt: "Design an offline marketplace".into(),
        rematch_command: None,
        plan: Some("Use a bounded queue".into()),
        action: None,
        champion: Some("member0".into()),
        members: (0..4).map(|i| format!("member{i}")).collect(),
        saved: Some(SavedResult {
            path: PathBuf::from("quoted-followup-fixture.md"),
            markdown: "Use a bounded queue.".into(),
            acknowledgement: "saved".into(),
        }),
        root: None,
        findings: None,
        status: LifecycleStatus::Complete,
        error: None,
        can_save: true,
    };
    saved_followups::attach(&mut app, &mut result);
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    let action_key = app
        .now_what
        .menu
        .as_ref()
        .unwrap()
        .options
        .iter()
        .find(|option| option.action == Action::BlowUp)
        .unwrap()
        .key;
    key(&mut app, KeyCode::Char(action_key));

    app.handle(Event::Resize(width, height), Duration::ZERO);
    app
}
fn followup_above(size: (u16, u16)) -> App {
    let mut a = followup_wait(size);
    let Some(Request::FollowupQuote { request_id, .. }) = a.pending.take() else {
        panic!("quote request")
    };
    a.acknowledge(RequestResult::Internal(InternalResult::FollowupQuote {
        approval: Some(FollowupQuoteAuthority {
            quote_request_id: request_id,
            fingerprint: "ab".repeat(32),
            disclosure: None,
        }),
        estimate: DebateEstimate {
            estimated_usd: 0.5,
            reserved_usd: 1.25,
            remaining_usd: 6.,
            model_calls: 9,
        },
    }));
    a
}
#[test]
fn chain_recommendation_is_stable_and_free_without_a_paid_choice() {
    for size in [(80, 24), (120, 36)] {
        for unquotable in [false, true] {
            let mut a = chain(size, unquotable);
            for moved in [false, true] {
                if moved {
                    key(&mut a, KeyCode::Up);
                }
                let screen = draw(&mut a, size);
                assert_eq!(screen.matches("(recommended)").count(), 1, "{screen}");
                assert!(
                    screen
                        .lines()
                        .any(|l| l.contains("1/f Free models") && l.contains("(recommended)")),
                    "{screen}"
                );
            }
        }
    }
}
#[test]
fn explicit_paid_choice_keeps_its_recommendation_after_navigation() {
    for size in [(80, 24), (120, 36)] {
        let mut a = chain_choice(size, false, true);
        for moved in [false, true] {
            if moved {
                key(&mut a, KeyCode::Down);
            }
            let screen = draw(&mut a, size);
            assert_eq!(screen.matches("(recommended)").count(), 1, "{screen}");
            assert!(
                screen
                    .lines()
                    .any(|l| l.contains("3/t") && l.contains("(recommended)")),
                "{screen}"
            );
        }
    }
}
#[test]
fn plain_recovery_recommends_keep_without_following_the_cursor() {
    for size in [(80, 24), (120, 36)] {
        let mut a = app(size);
        let mut error = squad_core::router::error(
            ErrorCode::CONTEXT_TOO_LARGE,
            "Choose a smaller request or keep the saved draft.",
        );
        error.recovery = Some(RecoveryDecision {
            options: vec![
                RecoveryOption {
                    key: "1".into(),
                    label: "Try shorter input".into(),
                    selected: true,
                    action: RecoveryAction::Submit,
                    draft: Some("@all retry".into()),
                    entry_tokens: None,
                },
                RecoveryOption {
                    key: "2".into(),
                    label: "Choose models".into(),
                    selected: false,
                    action: RecoveryAction::Models,
                    draft: None,
                    entry_tokens: None,
                },
                RecoveryOption {
                    key: "q".into(),
                    label: "Keep draft and leave choices".into(),
                    selected: false,
                    action: RecoveryAction::Cancel,
                    draft: None,
                    entry_tokens: None,
                },
            ],
            details: serde_json::json!({}),
        });
        a.session.error_payload = Some(error);
        for moved in [false, true] {
            if moved {
                key(&mut a, KeyCode::Down);
            }
            let screen = draw(&mut a, size);
            assert_eq!(screen.matches("(recommended)").count(), 1, "{screen}");
            assert!(
                screen
                    .lines()
                    .any(|l| l.contains("Keep draft and leave") && l.contains("(recommended)")),
                "{screen}"
            );
        }
    }
}
#[test]
fn pending_preflight_names_wait_and_a_live_cancel() {
    for size in [(80, 24), (120, 36)] {
        let mut a = native(size, true);
        let screen = draw(&mut a, size);
        assert!(screen.contains("Wait (recommended)"), "{screen}");
        assert!(screen.contains("Ctrl+C"), "{screen}");
        assert_eq!(screen.matches("(recommended)").count(), 1, "{screen}");
        assert!(!screen.contains("Y Run"), "{screen}");
    }
}
#[test]
fn pending_chain_model_change_escape_and_q_cancel_even_after_late_ack() {
    let mut failures = Vec::new();
    for size in [(80, 24), (120, 36)] {
        for change in ['f', 'c'] {
            for exit in [KeyCode::Esc, KeyCode::Char('q')] {
                let mut a = chain(size, false);
                a.input.restore_submission("KEEP THIS BRIEF");
                let _ = draw(&mut a, size);
                key(&mut a, KeyCode::Char(change));
                let Some(Request::ContestCancel { request_id, .. }) = a.pending.take() else {
                    panic!("cancel paid preview first")
                };
                let screen = draw(&mut a, size);
                if !screen.contains("Esc/q")
                    || !screen.contains("Cancel model change")
                    || !screen.contains("Wait (recommended)")
                {
                    failures.push(format!(
                        "{size:?}: pending change lacks visible wait/cancel choices"
                    ));
                }
                key(&mut a, exit);
                if a.guided_chain_review.is_some() || a.pending.is_some() {
                    failures.push(format!(
                        "{size:?}, {change}, {exit:?}: model change was not cancelled"
                    ));
                }
                a.acknowledge(RequestResult::Accepted {
                    request_id,
                    cursor: Some(Cursor::new(2).unwrap()),
                    event_ids: vec![],
                });
                if a.picker_requested || a.input.text() != "KEEP THIS BRIEF" {
                    failures.push(format!("{size:?}, {change}, {exit:?}: late acknowledgement opened picker or lost brief"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
#[test]
fn full_price_decision_snapshots() {
    for size in [(80, 24), (120, 36)] {
        for (name, mut a) in [
            ("native_preflight", native(size, false)),
            ("guided_path", chain(size, true)),
            ("followup_calculating", followup_wait(size)),
            ("followup_above_limit", followup_above(size)),
        ] {
            let screen = draw(&mut a, size);
            assert_eq!(screen.lines().count(), usize::from(size.1));
            let expected: &[&str] = match name {
                "native_preflight" => &[
                    "$2.349800",
                    "$3.524600",
                    "long_member_alice",
                    "long_member_charlie",
                    "Back (recommended)",
                    "Y Run",
                ],
                "guided_path" => &[
                    "1/f Free models",
                    "4/q Cancel",
                    "(recommended)",
                    "$3.524600",
                ],
                "followup_calculating" => &["Calculating price", "Back", "F1"],
                "followup_above_limit" => &["$0.500000", "$1.250000", "Back", "Y"],
                _ => unreachable!(),
            };
            for expected in expected {
                assert!(
                    screen.contains(expected),
                    "{name} {size:?}: missing {expected}\n{screen}"
                );
            }
            insta::assert_snapshot!(format!("{name}_{}x{}", size.0, size.1), screen);
        }
    }
}
