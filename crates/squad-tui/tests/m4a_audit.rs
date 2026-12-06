//! M4 first-half audit: exercise the actual app, not only presentation helpers.
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    ui,
    widgets::input::EditorAction,
};
use std::time::Duration;

fn app() -> App {
    let mut app = App::new(
        TerminalCaps::resolve(
            |key| match key {
                "SQUAD_FX" => Some("off".into()),
                "NO_COLOR" => Some("1".into()),
                _ => None,
            },
            false,
            (120, 40).into(),
        )
        .unwrap(),
    );
    app.session.snapshot.context.roster = ["alpha", "beta", "gamma"]
        .map(|n| n.parse().unwrap())
        .to_vec();
    app
}
fn draw(app: &mut App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|frame| ui::render(app, frame, Duration::ZERO))
        .unwrap();
    let buffer = terminal.backend().buffer();
    assert!(
        buffer
            .content
            .iter()
            .all(|cell| cell.fg == ratatui::style::Color::Reset)
    );
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
#[test]
fn expanded_input_and_f12_redacted_diagnostics_snapshot_at_both_viewports() {
    for (width, height) in [(120, 40), (80, 24)] {
        let mut app = app();
        app.input
            .apply(EditorAction::Insert(
                (1..=10)
                    .map(|n| format!("line {n}"))
                    .collect::<Vec<_>>()
                    .join("\n"),
            ))
            .unwrap();
        insta::assert_snapshot!(
            format!("expanded_input_{width}"),
            draw(&mut app, width, height)
        );
        app.draws = 23;
        app.feed_items = 41;
        app.max_feed_batch = 17;
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::F(12), KeyModifiers::NONE)),
            Duration::ZERO,
        );
        let debug = draw(&mut app, width, height);
        assert!(debug.contains("max_feed_batch 17"));
        assert!(debug.contains("feed_items 41"));
        for member in ["alpha", "beta", "gamma"] {
            assert!(
                !debug.contains(member),
                "diagnostics leaves a roster fragment: {debug}"
            );
        }
        insta::assert_snapshot!(format!("debug_{width}"), debug);
    }
}

#[tokio::test]
async fn census_report_search_reveals_copy_and_quote_without_delivering() {
    use squad_tui::session::{FakeRoom, RoomPort};
    let room = FakeRoom::new();
    let id = ContestId::new();
    room.commit(
        Actor::System,
        EnvelopePayload::CensusState(CensusState {
            contest_id: id,
            state_version: 1,
            status: CensusStatus::Complete,
            pass: 1,
            plan_version: 1,
            step_id: None,
            artifact_event_ids: vec![],
            unfinished_work_ids: vec![],
            terminal_reason: None,
        }),
    );
    let report_id = room.commit(
        Actor::System,
        EnvelopePayload::CensusReport(CensusReport {
            contest_id: id,
            pass: 1,
            plan_version: 1,
            gaps: vec![],
            additions: vec![],
            missing: vec![CensusMissing {
                member: "alpha".parse().unwrap(),
                step: Text::new("unique-needle").unwrap(),
            }],
            input_gap_ids: vec![],
            f1: 0,
            f2: 0,
            formula_branch: Text::new("zero_doubletons").unwrap(),
            unseen: 0.,
            estimate_low: None,
            estimate_high: None,
            discovery: vec![],
        }),
    );
    let mut app = app();
    app.session.restore(room.state().await);
    assert!(app.session.snapshot.context.record(report_id).is_some());
    draw(&mut app, 120, 40);
    app.search.query = "unique-needle".into();
    app.refresh_search();
    assert_eq!(app.search.matches.len(), 1);
    assert_eq!(app.msg_focus, Some(report_id));
    assert!(app.composed.verdict_expanded);
    assert!(!app.session.transcript.follow);
    assert!(draw(&mut app, 120, 40).contains("unique-needle"));
    app.copy_selected();
    assert!(app.take_copy().is_some());
    assert!(app.pending.is_none());
    app.close_search();
    app.input
        .apply(EditorAction::Insert("draft remains".into()))
        .unwrap();
    app.focus_input = false;
    for _ in 0..2 {
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            Duration::ZERO,
        );
    }
    assert_eq!(app.quotes.ids, [report_id]);
    assert_eq!(app.input.text(), "draft remains");
    assert!(app.pending.is_none());
    let anchor = app.composed.anchor;
    draw(&mut app, 80, 24);
    assert_eq!(app.composed.anchor, anchor);
    let mut older = app
        .session
        .snapshot
        .context
        .record(report_id)
        .unwrap()
        .clone();
    older.event_id = EventId::new();
    app.session.snapshot.context.records.insert(0, older);
    app.search.query = "unique-needle".into();
    app.refresh_search();
    assert_eq!(
        app.search.matches.len(),
        1,
        "retained report versions share one exported source"
    );
    assert!(draw(&mut app, 80, 24).contains("unique-needle"));
}
