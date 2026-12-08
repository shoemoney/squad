#[path = "../../squad-core/tests/support/recovery_precision_fixture.rs"]
mod fixture;
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{app::App, fx::TerminalCaps};

fn check_recovery(mode: FollowupMode, width: u16, height: u16) {
    let (mut router, mut source, _root) = fixture::fixture(2_000_000, 4, 1, false);
    source.mode = mode;
    let RequestResult::Internal(InternalResult::FollowupQuote { estimate, .. }) = router
        .process(
            Request::FollowupQuote {
                request_id: EventId::new(),
                source: source.clone(),
            },
            None,
        )
        .unwrap()
        .result
    else {
        panic!("quote missing")
    };
    assert!(
        estimate.reserved_usd > 0.000001 && estimate.reserved_usd < 0.01,
        "{estimate:?}"
    );
    let RequestResult::Rejected { error, request_id } = router
        .process(
            Request::FollowupStart {
                request_id: EventId::new(),
                source,
            },
            None,
        )
        .unwrap()
        .result
    else {
        panic!("expected refusal")
    };
    assert_eq!(error.code, ErrorCode::DAILY_MAX_REACHED);
    let estimate = fixture::recovery_quote(&error);
    assert!(
        estimate.reserved_usd > 0.000001 && estimate.reserved_usd < 0.01,
        "{estimate:?}"
    );
    assert_eq!(estimate.remaining_usd, 0.000001);
    // The renderer consumes the core's actual quote token; the core test checks
    // its conservative rounding independently of the production formatter.
    let required_price = fixture::money_tokens(error.text.as_str())[0].to_owned();
    let options = &error.recovery.as_ref().unwrap().options;
    assert_eq!(
        options
            .iter()
            .filter(|o| o.label.contains("(recommended)"))
            .count(),
        1
    );
    assert!(
        options
            .iter()
            .find(|o| o.selected)
            .unwrap()
            .label
            .contains("(recommended)")
    );
    let expected_options = serde_json::to_value(options).unwrap();
    let (ledger, limit_micros) = fixture::ledger(&router, 1);
    assert_eq!(limit_micros, 1);
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (width, height).into()).unwrap());
    app.session.snapshot.daily_spend = squad_tui::session::DailySpendView {
        day: ledger.day,
        spent_usd: ledger.spent_micros as f64 / 1e6,
        reserved_usd: ledger.reserved_micros as f64 / 1e6,
        limit_usd: limit_micros as f64 / 1e6,
        unknown_calls: ledger.unknown_calls,
    };
    app.guided.screen = None;
    app.awaiting_ack = true;
    app.acknowledge(RequestResult::Rejected { request_id, error });
    assert!(!app.awaiting_ack);
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(&mut app, frame, std::time::Duration::ZERO))
        .unwrap();
    let visible = terminal
        .backend()
        .buffer()
        .content
        .chunks(usize::from(width))
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    let shown_prices = fixture::money_tokens(&visible);
    assert!(
        shown_prices.contains(&required_price.as_str()),
        "the complete core quote {required_price} must stay on screen at {width}x{height}: {visible}"
    );
    assert!(shown_prices.contains(&"$0.000001"), "{visible}");
    for expected in [
        "$0.000001".to_string(),
        "Recommended:".to_string(),
        "Ctrl+C".to_string(),
    ] {
        assert!(
            visible.contains(&expected),
            "missing {expected} at {width}x{height}: {visible}"
        );
    }
    assert!(
        visible.to_ascii_lowercase().contains("session limit"),
        "{visible}"
    );
    // The selected-label summary repeats the same recommended choice; the
    // authoritative option list above must contain exactly one recommendation.

    assert!(
        visible.contains("Esc cancel") && visible.contains("F1 help"),
        "{visible}"
    );
    assert!(
        !visible.contains("Free · paid requests disabled"),
        "the real ledger has a positive one-microdollar limit: {visible}"
    );
    // Wrapping must retain all words of the authoritative scope explanation.
    let compact: String = visible
        .chars()
        .filter(|c| !c.is_whitespace() && !('\u{2500}'..='\u{257f}').contains(c))
        .collect();
    let scope: String = squad_store::accounting::SESSION_LIMIT_SCOPE
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    assert!(compact.contains(&scope), "{visible}");
    let decision = squad_tui::recovery::decision(&app).unwrap();
    assert_eq!(
        serde_json::to_value(&decision.options).unwrap(),
        expected_options,
        "rendering must preserve the checked options and submit identities"
    );
    assert_eq!(
        decision
            .options
            .iter()
            .filter(|option| option.selected)
            .count(),
        1
    );
    assert!(
        decision
            .options
            .iter()
            .any(|o| o.action == RecoveryAction::Cancel)
    );
    fixture::assert_no_provider_calls(&router);
}
#[test]
fn followup_recovery_precision_80x24() {
    check_recovery(FollowupMode::NegativeNancy, 80, 24);
}
#[test]
fn followup_recovery_precision_120x36() {
    check_recovery(FollowupMode::NegativeNancy, 120, 36);
}
#[test]
fn prd_recovery_precision_80x24() {
    check_recovery(FollowupMode::Prd, 80, 24);
}
#[test]
fn prd_recovery_precision_120x36() {
    check_recovery(FollowupMode::Prd, 120, 36);
}

fn check_real_ledger_thousand_micro_boundary(width: u16, height: u16) {
    // This boundary is an actual ledger admission refusal. Native NN/PRD
    // attempt planners have their own bounded reservation/cap rules, covered
    // above; do not manufacture an impossible odd NN attempt reservation.
    let store = squad_store::Store::open(":memory:").unwrap();
    let (rejection, ledger) = store
        .call(|db| {
            let day: String =
                db.query_row("SELECT date('now','localtime')", [], |row| row.get(0))?;
            let before = squad_store::accounting::daily(db, &day)?;
            let failure = squad_store::accounting::admit(db, &day, 1001, 1000).unwrap_err();
            let after = squad_store::accounting::daily(db, &day)?;
            assert_eq!(before, after);
            assert_eq!(failure.domain_code(), Some(ErrorCode::DAILY_MAX_REACHED));
            Ok((
                RequestResult::Rejected {
                    request_id: EventId::new(),
                    error: squad_core::router::daily_cap_error(db, &day, 1001, 1000),
                },
                after,
            ))
        })
        .unwrap();
    assert!(
        matches!(&rejection, RequestResult::Rejected { error, .. } if error.code == ErrorCode::DAILY_MAX_REACHED)
    );
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (width, height).into()).unwrap());
    app.guided.screen = None;
    app.session.snapshot.daily_spend = squad_tui::session::DailySpendView {
        day: ledger.day,
        spent_usd: ledger.spent_micros as f64 / 1e6,
        reserved_usd: ledger.reserved_micros as f64 / 1e6,
        limit_usd: 0.001,
        unknown_calls: ledger.unknown_calls,
    };
    app.awaiting_ack = true;
    app.acknowledge(rejection);
    app.expire(std::time::Duration::ZERO);
    let decision = squad_tui::recovery::decision(&app).expect("real refusal offers navigation");
    assert_eq!(
        decision
            .options
            .iter()
            .filter(|option| option.selected)
            .count(),
        1
    );
    assert!(
        decision
            .options
            .iter()
            .any(|option| option.action == RecoveryAction::Cancel)
    );
    assert!(
        decision
            .options
            .iter()
            .all(|option| !option.key.is_empty() && !option.label.is_empty())
    );
    let expected_options = serde_json::to_value(&decision.options).unwrap();
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(&mut app, frame, std::time::Duration::ZERO))
        .unwrap();
    let visible = terminal
        .backend()
        .buffer()
        .content
        .chunks(usize::from(width))
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    let tokens = fixture::money_tokens(&visible);
    assert!(
        tokens.contains(&"$0.0011"),
        "genuine 1001-microdollar request at {width}x{height}: {visible}"
    );
    assert!(
        tokens.contains(&"$0.0010"),
        "genuine 1000-microdollar balance at {width}x{height}: {visible}"
    );
    assert!(
        visible.contains("Edit the draft and retry") && visible.contains("Esc"),
        "{visible}"
    );
    assert_eq!(
        serde_json::to_value(&squad_tui::recovery::decision(&app).unwrap().options).unwrap(),
        expected_options
    );
    assert!(!app.awaiting_ack && app.pending.is_none());
}
#[test]
fn real_ledger_thousand_micro_boundary_80x24() {
    check_real_ledger_thousand_micro_boundary(80, 24);
}
#[test]
fn real_ledger_thousand_micro_boundary_120x36() {
    check_real_ledger_thousand_micro_boundary(120, 36);
}
