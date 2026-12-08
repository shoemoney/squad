#[path = "support/nancy_view.rs"]
mod nancy_view;
#[test]
fn result_screen_80x24_and_140x42() {
    for (w, h) in [(80, 24), (140, 42)] {
        let screen = nancy_view::capture(w, h);
        assert!(screen.contains("capacity"), "{screen}");
        assert!(screen.contains("/save"), "{screen}");
        assert!(screen.contains("Ctrl+C"), "{screen}");
        assert!(screen.contains("when idle"), "{screen}");
        assert!(screen.contains("leave"), "{screen}");
        assert!(!screen.contains("/quit"), "{screen}");
        insta::assert_snapshot!(format!("nancy_{w}x{h}"), screen);
    }
}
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

#[test]
fn saved_report_locator_hides_internal_uuid_directories_in_compact_view() {
    use squad_protocol::*;
    use squad_tui::{
        composed::Composed,
        fx::{ColorTier, Palette},
    };
    let path = "/tmp/sessions/01900000-0000-7000-8000-000000000009/results/01900000-0000-7000-8000-000000000010-nancy.md";
    let mut session = nancy_view::session(NegativeNancyStatus::Complete);
    let id = *session.contests.keys().next().unwrap();
    let view = session.contests.get_mut(&id).unwrap();
    for a in view
        .artifacts
        .values_mut()
        .chain(view.negative_nancy.artifacts.values_mut())
    {
        a.body.as_mut().unwrap()["finished"]["savedResultPath"] = serde_json::json!(path);
    }
    let artifact = session.contests[&id]
        .negative_nancy
        .artifacts
        .values()
        .next()
        .unwrap();
    let report: squad_protocol::negative_nancy::NegativeNancyReport =
        serde_json::from_value(artifact.body.clone().unwrap()).unwrap();
    let canonical = squad_core::export::negative_nancy::report_text(&report, true);
    assert!(canonical.contains(path), "{canonical}");
    let compact_report = squad_core::export::negative_nancy::report_text(&report, false);
    assert!(!compact_report.contains(path), "{compact_report}");
    assert!(!compact_report.contains("01900000-"), "{compact_report}");
    assert!(
        compact_report.contains("session folder"),
        "{compact_report}"
    );
    let mut composed = Composed::default();
    composed.prepare(&session, 80, &Palette::new(ColorTier::TrueColor));
    let card = composed
        .transcript
        .message(id.to_string().parse().unwrap())
        .unwrap();
    assert!(card.widget_rows.iter().all(|row| row.width() <= 80));
    let compact = card
        .widget_rows
        .iter()
        .map(|row| row.to_string().trim_end().to_owned())
        .collect::<Vec<_>>()
        .join("");
    assert!(
        compact.contains("Saved report: session folder"),
        "{compact}"
    );
    assert!(!compact.contains("01900000-"), "{compact}");
    assert!(!compact.contains("/tmp/sessions/"), "{compact}");
    assert!(
        !compact.contains("01900000-0000-7000-8000-000000000009"),
        "{compact}"
    );
}
