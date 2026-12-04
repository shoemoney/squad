#[test]
fn enter_confirmation_contract_inside_above_and_without_limit() {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    use squad_tui::{app::App, fx::TerminalCaps};
    for size in [(80, 24), (120, 36)] {
        for (limit, enter_runs) in [(1.0, true), (0.01, false), (0.0, false)] {
            for code in [KeyCode::Enter, KeyCode::Esc, KeyCode::Char('n'), KeyCode::Char('y')] {
                let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
                app.guided.screen = None;
                app.confirmation_limit_usd = limit;
                app.session.snapshot.preflights.push(debate(3, true, false, false, 10).plan);
                app.handle(Event::Key(KeyEvent::new(code, KeyModifiers::NONE)), std::time::Duration::ZERO);
                let approve = code == KeyCode::Char('y') || (code == KeyCode::Enter && enter_runs);
                assert!(if approve {
                    matches!(app.pending, Some(Request::DebateConfirm { .. }))
                } else {
                    matches!(app.pending, Some(Request::DebateCancel { .. }))
                }, "{size:?}, limit {limit}, {code:?}: {:?}", app.pending);
            }
        }
    }
}

