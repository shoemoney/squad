//! The documented 80x24 minimum must keep the whole-path Tournament approval usable,
//! and every approval names the limit that applies (paid e2e BUG-7, BUG-2).
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use squad_protocol::*;
use squad_tui::{app::App, fx::TerminalCaps};
use std::time::Duration;

fn app(size: (u16, u16)) -> App {
    let mut app = App::new(
        TerminalCaps::resolve(|_| None, false, ratatui::layout::Size::new(size.0, size.1)).unwrap(),
    );
    app.guided.enabled = true;
    app.viewport_size = ratatui::layout::Size::new(size.0, size.1);
    app.confirmation_limit_usd = 2.0;
    app
}

/// The shape the paid e2e saw: three members, peer voting, a partial PRD source.
fn e2e_plan() -> PendingPreflight {
    PendingPreflight::Contest(ContestPreflight {
        contest_id: ContestId::new(),
        kind: ContestKind::Tournament,
        plan_id: PlanId::new(),
        expires_at: "2027-01-01T00:00:00Z".parse().unwrap(),
        estimate: DebateEstimate {
            estimated_usd: 0.25,
            reserved_usd: 1.56,
            remaining_usd: 7.933207,
            model_calls: 17,
        },
        participants: ["haiku", "flash", "sol"]
            .map(|nick| nick.parse().unwrap())
            .into(),
        confirmation_required: true,
        warning: None,
        settings: serde_json::json!({
            "jury": "peers",
            "defaultField": {"selected": 3, "available": 3},
            "votingCalls": 6,
            "honoraryJudgeReservedCalls": 6,
            "worstCaseUsd": 10.799912,
            "guidedChain": {"stages": [
                {"stage":"tournament","firstPassBoundUsd":1.56,"reservedUsd":10.799912,"unavailable":null},
                {"stage":"attack","firstPassBoundUsd":1.58,"reservedUsd":4.083996,"unavailable":null},
                {"stage":"patch","firstPassBoundUsd":1.60,"reservedUsd":3.28874,"unavailable":null},
                {"stage":"nancy","firstPassBoundUsd":0.9,"reservedUsd":2.9,"unavailable":null},
                {"stage":"prd","firstPassBoundUsd":1.2,"reservedUsd":6.79,"unavailable":null,
                 "sourceCoverage":"partial"}
            ],"reservedUsd":27.863674,"remainingUsd":7.933207,"affordable":false,
            "nextStageAffordable":false,"method":"Offline e2e-shaped quote."}
        }),
    })
}

fn draw(a: &mut App, size: (u16, u16)) -> String {
    let mut t = ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.0, size.1)).unwrap();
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

fn open(size: (u16, u16)) -> App {
    let mut a = app(size);
    a.guided.admission_origin = Some((
        squad_tui::guided::Door::Build,
        "$tournament".into(),
        "Plan a tiny pomodoro timer CLI.".into(),
        "@all".into(),
    ));
    a.acknowledge(RequestResult::PendingConfirmation {
        request_id: EventId::new(),
        preflight: e2e_plan(),
        cursor: Cursor::new(1).unwrap(),
    });
    a
}

#[test]
fn whole_path_approval_is_usable_at_the_documented_minimum() {
    for size in [(80, 24), (120, 36)] {
        let mut a = open(size);
        let visible = draw(&mut a, size);
        assert!(!visible.contains("needs 80"), "{size:?}: {visible}");
        assert!(!visible.contains("approval is disabled"), "{visible}");
        for must in [
            "at most $10.80",
            "Contest limit $2.00 (SQUAD_DEBATE_CONFIRM_USD)",
            "3/t/T",
            "spends up to $10.80",
            "Esc/q Cancel",
        ] {
            assert!(visible.contains(must), "{size:?} missing {must}: {visible}");
        }
        insta::assert_snapshot!(
            format!("tournament_approval_{}x{}", size.0, size.1),
            visible
        );
        // The approve key really approves once the full quote has been drawn.
        a.handle(
            Event::Key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(
            matches!(a.pending, Some(Request::ContestConfirm { .. })),
            "{size:?}: approve key must work: {:?}",
            a.pending
        );
    }
}

#[test]
fn contest_approval_reason_names_the_limit_that_applies() {
    let view = squad_tui::widgets::preflight::PreflightView {
        plan: e2e_plan(),
        pending: false,
    };
    let reason = view.approval_reason(1.0);
    assert!(
        reason.contains("$1.00 contest confirmation limit (SQUAD_DEBATE_CONFIRM_USD)"),
        "{reason}"
    );
}
