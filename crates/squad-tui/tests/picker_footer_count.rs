use ratatui::{buffer::Buffer, layout::Rect};
use squad_core::ping::{PingReport, PingResult};
use squad_protocol::roster::PickerCandidate;
use squad_tui::wizard::Picker;

fn picker(total: usize) -> Picker {
    let candidates: Vec<_> = (0..total)
        .map(|i| PickerCandidate {
            id: format!("provider/a-very-long-model-name-with-a-distinctive-suffix-{i}:free"),
            nick: format!("model{i}"),
            free: true,
            note: Some("A long catalog note should not hide the model identity".into()),
            order: i as u32,
            hidden: false,
        })
        .collect();
    let models = candidates
        .iter()
        .map(|c| PingResult {
            nick: c.nick.clone(),
            model: c.id.clone(),
            free: true,
            price_known: true,
            ok: true,
            detail: "ok".into(),
            response: None,
            latency_ms: 0,
            cached_age_seconds: None,
            readiness: None,
        })
        .collect();
    let mut picker = Picker::new(
        candidates,
        PingReport {
            models,
            notice: None,
        },
        false,
    );
    picker.select_free();
    picker
}
fn check(width: u16, height: u16, total: usize) {
    let picker = picker(total);
    assert_eq!(picker.count(), 12);
    let mut buffer = Buffer::empty(Rect::new(0, 0, width, height));
    picker.render(buffer.area, &mut buffer);
    let lines: Vec<_> = buffer
        .content
        .chunks(usize::from(width))
        .map(|row| {
            row.iter()
                .map(|cell| cell.symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect();
    let visible = lines.join("\n");
    let shown = lines
        .iter()
        .filter(|row| row.contains("[x] ") || row.contains("[ ] "))
        .count();
    let hidden = total - shown;
    if width == 80 && total == 17 {
        assert_eq!(
            hidden, 3,
            "preserve protected onramp's fourteen visible model rows: {visible}"
        );
    }
    if hidden > 0 {
        let complete = format!("{hidden} more models below ↓");
        assert!(
            lines.iter().any(|row| row.contains(&complete)),
            "hidden count must be complete on one line at {width}x{height}: {visible}"
        );
    }
    let limit_summary = if width == 80 && total == 50 {
        assert_eq!(hidden, 36, "preserve fourteen model rows: {visible}");
        "12 ticked. Max 12."
    } else {
        "12 ticked. You can tick up to 12."
    };
    assert!(visible.contains(limit_summary), "{visible}");
    assert!(
        visible.contains("Selected 12 free models"),
        "free selection summary clipped at {width}x{height}: {visible}"
    );
    assert!(visible.contains("limited and unreliable"), "{visible}");
    assert_eq!(visible.matches("(recommended)").count(), 1, "{visible}");
    assert!(
        lines
            .iter()
            .any(|row| row.contains("> [x]") && row.contains("model0")),
        "selected row hidden: {visible}"
    );
    for key in [
        "Space Tick",
        "Enter Save and open",
        "Esc Back",
        "? Help",
        "↑/↓ Move",
        "e Expert",
        "f All free",
        "F1 Help",
    ] {
        assert!(visible.contains(key), "lost {key}: {visible}");
    }
    assert!(
        visible.contains("suffix-0:free"),
        "selected ID clipped: {visible}"
    );
    insta::assert_snapshot!(
        format!("picker_footer_count_{total}_{width}x{height}"),
        visible
    );
}
#[test]
fn hidden_model_count_and_selected_free_summary_80x24() {
    check(80, 24, 17);
}
#[test]
fn selected_free_summary_and_recommended_control_120x36() {
    check(120, 36, 17);
}
#[test]
fn hidden_model_count_stays_whole_120x36() {
    check(120, 36, 50);
}

#[test]
fn two_digit_hidden_count_and_selected_free_summary_80x24() {
    check(80, 24, 50);
}
