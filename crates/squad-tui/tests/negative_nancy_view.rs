#[path = "support/nancy_view.rs"]
mod nancy_view;
#[test]
fn registered_result_wraps_every_row_at_80_columns() {
    use squad_protocol::*;
    use squad_tui::{
        composed::Composed,
        fx::{ColorTier, Palette, ThemeMode},
    };
    let session = nancy_view::session(NegativeNancyStatus::Complete);
    let id = *session.contests.keys().next().unwrap();
    for mode in [ThemeMode::Dark, ThemeMode::Light, ThemeMode::Mono] {
        let mut composed = Composed::default();
        composed.prepare(
            &session,
            80,
            &Palette::with_mode(ColorTier::TrueColor, mode),
        );
        let card = composed
            .transcript
            .message(id.to_string().parse().unwrap())
            .unwrap();
        assert!(card.widget_rows.iter().all(|l| l.width() <= 80));
        let text = card
            .widget_rows
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(!text.contains("/quit"), "{text}");
        for needle in [
            "Capacity fails",
            "round 1",
            "round 2",
            "REVISED PLAN",
            "Reasons this will fail",
            "What the author proposes to address",
            "Authenticate requests",
            "/save",
            "Ctrl+C when idle: leave",
        ] {
            assert!(text.contains(needle), "missing {needle}: {text}");
        }
    }
}
