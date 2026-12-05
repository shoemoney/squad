#[path = "support/human_price.rs"]
mod human_price;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use squad_protocol::*;
use squad_tui::{app::App, fx::TerminalCaps};
use std::time::Duration;
fn app() -> App {
    let mut app = App::new(
        TerminalCaps::resolve(|_| None, false, ratatui::layout::Size::new(120, 36)).unwrap(),
    );
    app.guided.enabled = true;
    app.viewport_size = ratatui::layout::Size::new(120, 36);
    app
}
fn paid_plan() -> PendingPreflight {
    PendingPreflight::Contest(ContestPreflight {
        contest_id: ContestId::new(),
        kind: ContestKind::Tournament,
        plan_id: PlanId::new(),
        expires_at: "2027-01-01T00:00:00Z".parse().unwrap(),
        estimate: DebateEstimate {
            estimated_usd: 2.3498,
            reserved_usd: 3.15,
            remaining_usd: 4.,
            model_calls: 9,
        },
        participants: ["a", "b", "c"].map(|nick| nick.parse().unwrap()).into(),
        confirmation_required: false,
        warning: None,
        settings: serde_json::json!({"worstCaseUsd":3.5246,"rollingReservation":true,"guidedChain":{"stages":[{"stage":"tournament","firstPassBoundUsd":2.3498,"reservedUsd":3.5246,"unavailable":null},{"stage":"attack","firstPassBoundUsd":4.74,"reservedUsd":12.66,"unavailable":null},{"stage":"patch","firstPassBoundUsd":0.1,"reservedUsd":0.2,"unavailable":null},{"stage":"nancy","firstPassBoundUsd":0.2,"reservedUsd":0.4,"unavailable":null},{"stage":"prd","firstPassBoundUsd":0.3,"reservedUsd":0.6,"unavailable":null}],"reservedUsd":17.3846,"remainingUsd":4.,"affordable":false,"nextStageAffordable":false,"method":"Offline captured paid first-stage quote and subsequent attack refusal."}}),
    })
}

fn stage_bound_meaning(size: (u16, u16)) {
    for limit in [4., 0.1, 0.] {
        let mut a = app();
        a.viewport_size = size.into();
        a.confirmation_limit_usd = limit;
        let plan = paid_plan();
        let PendingPreflight::Contest(frozen) = &plan else {
            unreachable!()
        };
        let plan_id = frozen.plan_id;
        a.acknowledge(RequestResult::PendingConfirmation {
            request_id: EventId::new(),
            preflight: plan,
            cursor: Cursor::new(1).unwrap(),
        });
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.0, size.1)).unwrap();
        terminal
            .draw(|frame| squad_tui::ui::render(&mut a, frame, Duration::ZERO))
            .unwrap();
        let screen = terminal
            .backend()
            .buffer()
            .content
            .chunks(usize::from(size.0))
            .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            !screen.contains("Window too small"),
            "supported quote must fit: {screen}"
        );
        let meaning = "Planned full-attempt bounds: upper limits, not charges.";
        assert!(
            screen.contains(meaning),
            "stage amounts need a visible meaning: {screen}"
        );
        assert_eq!(
            screen.matches("Planned full-attempt bounds:").count(),
            1,
            "{screen}"
        );
        for (stage, first, all) in [
            ("tournament", "2.35", "3.53"),
            ("attack", "4.74", "12.66"),
            ("patch", "0.10", "0.20"),
            ("nancy", "0.20", "0.40"),
            ("prd", "0.30", "0.60"),
        ] {
            let row = format!("{stage}: first-pass bound ${first}; all attempts ${all}");
            assert!(
                screen.lines().any(|line| human_price::contains(line, &row)),
                "full stage bound and both uncut prices must share a row: {row}: {screen}"
            );
            assert!(
                screen.find(meaning).unwrap() < screen.find(&row).unwrap(),
                "{screen}"
            );
        }
        for amount in ["$2.35", "$3.53", "$4.00", "$17.39"] {
            assert!(
                human_price::contains(&screen, amount),
                "full quote missing {amount}: {screen}"
            );
        }
        assert!(screen.contains("Session limit:"), "{screen}");
        assert!(
            screen.contains("Applies to this session only; resets each local calendar day."),
            "{screen}"
        );
        assert!(
            screen.contains("New sessions have separate ledgers."),
            "{screen}"
        );
        assert!(
            screen.contains("Esc/q Cancel") && screen.contains("F1 Help"),
            "{screen}"
        );
        assert!(
            screen.contains(if limit == 4. { "> 3/t" } else { "> 4/q" }),
            "{screen}"
        );
        assert_eq!(screen.matches("(recommended)").count(), 1, "{screen}");
        // The complete quote was really drawn; explicit approval still targets
        // the same frozen plan, with no direct visibility-receipt injection.
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::Char('3'), KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(matches!(a.pending,
            Some(Request::ContestConfirm {plan_id: received, ..}) if received == plan_id));
    }
}
#[test]
fn stage_bound_meaning_80x24() {
    stage_bound_meaning((80, 24));
}
#[test]
fn stage_bound_meaning_120x36() {
    stage_bound_meaning((120, 36));
}
