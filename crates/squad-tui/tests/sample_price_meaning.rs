use ratatui::{buffer::Buffer, layout::Rect};
use squad_core::ping::{
    PingReport, PingResult,
    readiness::{Check, Readiness},
};
use squad_protocol::roster::PickerCandidate;
use squad_tui::{fx::ColorTier, theme::Theme, wizard::Picker};
fn fixture(free: bool) -> Picker {
    let candidates: Vec<_> = (0..3)
        .map(|i| PickerCandidate {
            id: format!("vendor/model-{i}"),
            nick: format!("m{i}"),
            free,
            note: None,
            order: i,
            hidden: false,
        })
        .collect();
    let results = candidates
        .iter()
        .map(|c| PingResult {
            nick: c.nick.clone(),
            model: c.id.clone(),
            free,
            price_known: true,
            ok: true,
            detail: "ok".into(),
            response: None,
            latency_ms: 12,
            cached_age_seconds: None,
            readiness: Some(Check {
                status: Readiness::Ready,
                reason: "Strict ballot JSON and labels passed".into(),
                catalog_version: "catalog-1-proof-1-ballot-1".into(),
                checked_at: 1,
            }),
        })
        .collect();
    let mut picker = Picker::new(
        candidates,
        PingReport {
            models: results,
            notice: None,
        },
        free,
    );
    if !free {
        picker.reply_prices = (0..3)
            .map(|i| (format!("m{i}"), 0.001 * f64::from(i + 1)))
            .collect();
    }
    picker
}

fn screen(buffer: &Buffer) -> String {
    buffer
        .content
        .chunks(usize::from(buffer.area.width))
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
fn sample_estimates(size: (u16, u16)) {
    let mut picker = fixture(false);
    picker.reply_prices = (0..3).map(|index| (format!("m{index}"), 0.011)).collect();
    picker.checked = vec![true, false, false];
    picker.paid_price_range = Some((0.011, 0.021));
    let frozen = picker.reply_prices.clone();
    let mut buffer = Buffer::empty(Rect::new(0, 0, size.0, size.1));
    picker.render_themed_with_judge(
        &Theme::new(ColorTier::NoColor),
        buffer.area,
        &mut buffer,
        None,
    );
    let visible = screen(&buffer);
    assert!(
        visible.contains("about $0.01 per reply"),
        "sample estimate must round Nearest: {visible}"
    );
    assert!(
        visible.contains("Ticked replies: about $0.01;"),
        "sample total must round Nearest: {visible}"
    );
    assert!(
        visible.contains("Sample reply range $0.01–$0.02;"),
        "both estimated endpoints round Nearest: {visible}"
    );
    assert!(
        visible.contains("500 input + 500 output tokens each."),
        "sample workload must remain visible: {visible}"
    );
    for control in ["Space Tick", "Esc Back", "? Help"] {
        assert!(visible.contains(control), "{visible}");
    }
    let help = picker.help();
    let notice = help.notice.as_deref().unwrap();
    assert!(
        notice.contains("Selected member: about $0.01 per reply; 500 input + 500 output tokens."),
        "{notice}"
    );
    assert!(
        notice.contains("Sample reply range $0.01–$0.02;"),
        "{notice}"
    );
    assert!(
        !notice.contains("about $0.02 per reply"),
        "estimate cannot be mislabelled as a rounded ceiling: {notice}"
    );
    assert_eq!(
        picker.reply_prices, frozen,
        "display rounding must not change numeric sample estimates"
    );
    assert_eq!(picker.checked, [true, false, false]);
}
#[test]
fn sample_price_estimates_80x24() {
    sample_estimates((80, 24));
}
#[test]
fn sample_price_estimates_120x36() {
    sample_estimates((120, 36));
}
