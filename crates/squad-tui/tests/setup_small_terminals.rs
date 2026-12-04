#[path = "support/human_price.rs"]
mod human_price;
use ratatui::{buffer::Buffer, layout::Rect};
use squad_core::ping::{
    PingReport, PingResult,
    readiness::{Check, Readiness},
};
use squad_protocol::roster::PickerCandidate;
use squad_tui::wizard::{self, Picker};

fn text(buffer: &Buffer) -> String {
    buffer
        .content
        .chunks(usize::from(buffer.area.width))
        .map(|row| {
            row.iter()
                .map(|cell| cell.symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
fn long_picker() -> Picker {
    let candidates: Vec<_> = (0..6)
        .map(|i| PickerCandidate {
            id: format!("vendor/model-{i}"),
            nick: format!("m{i}"),
            free: i < 3,
            note: Some("Selected model note remains readable in full details.".into()),
            order: i,
            hidden: false,
        })
        .collect();
    let results = candidates
        .iter()
        .map(|candidate| PingResult {
            nick: candidate.nick.clone(),
            model: candidate.id.clone(),
            free: candidate.free,
            price_known: true,
            ok: true,
            detail: "ok".into(),
            response: None,
            latency_ms: 12,
            cached_age_seconds: None,
            readiness: Some(Check {
                status: Readiness::Ready,
                reason: "Long selected-model explanation with every detail retained. ".repeat(250)
                    + " END_SELECTED_DETAILS",
                catalog_version: "fixture".into(),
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
        false,
    );
    picker.reply_prices = (0..6).map(|i| (format!("m{i}"), 0.001)).collect();
    picker.checked = picker
        .candidates
        .iter()
        .map(|candidate| !candidate.free)
        .collect();
    picker.selected = picker
        .candidates
        .iter()
        .position(|candidate| !candidate.free)
        .unwrap();
    picker
}
fn picker_at(width: u16, height: u16) {
    let picker = long_picker();
    let mut buffer = Buffer::empty(Rect::new(0, 0, width, height));
    picker.render(buffer.area, &mut buffer);
    let visible = text(&buffer);
    assert!(
        visible
            .lines()
            .any(|row| row.contains("> [") && row.contains("m3")),
        "selected model hidden: {visible}"
    );
    for key in ["Space Tick", "Esc Back", "? Help"] {
        assert!(visible.contains(key), "lost {key}: {visible}");
    }
    assert!(
        human_price::contains(&visible, "$0.0030"),
        "paid total missing: {visible}"
    );
    let mut help = picker.help();
    let details = help.notice.as_ref().unwrap();
    for expected in [
        "Long selected-model explanation",
        "END_SELECTED_DETAILS",
        "vendor/model-3",
        "Selected model note remains readable",
        "$0.0030",
        "$0.0010",
    ] {
        assert!(details.contains(expected), "full details lost {expected}");
    }
    if squad_tui::widgets::help::modal_rect(buffer.area).is_some() {
        let mut reached_end = false;
        for scroll in (0..600).step_by(5) {
            help.scroll = scroll;
            buffer.reset();
            squad_tui::widgets::help::render(&help, buffer.area, &mut buffer);
            if text(&buffer).contains("END_SELECTED_DETAILS") {
                reached_end = true;
                break;
            }
        }
        assert!(
            reached_end,
            "long model details could not be scrolled to their end"
        );
    } else {
        assert!(
            visible.contains("resize to 60×16"),
            "no route to readable details: {visible}"
        );
    }
    assert_eq!(
        visible.matches("(recommended)").count(),
        1,
        "one pinned recommendation: {visible}"
    );
    insta::assert_snapshot!(format!("picker_long_details_{width}x{height}"), visible);
}
fn key_at(width: u16, height: u16) {
    let mut buffer = Buffer::empty(Rect::new(0, 0, width, height));
    wizard::render_key(buffer.area, &mut buffer, 0, "");
    let visible = text(&buffer);
    let plain = visible
        .replace('│', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        plain.contains(wizard::KEY_URL),
        "complete key address missing: {visible}"
    );
    assert!(
        visible.contains("Key: paste it here"),
        "key field missing: {visible}"
    );
    assert!(
        visible.contains("(recommended)"),
        "recommended key action clipped: {visible}"
    );
    assert!(
        plain.contains("Alt+o Open key page") && plain.contains("Esc Quit setup options"),
        "key recovery/footer missing: {visible}"
    );
    insta::assert_snapshot!(format!("key_address_{width}x{height}"), visible);
}
#[test]
fn picker_80x15() {
    picker_at(80, 15);
}
#[test]
fn picker_60x20() {
    picker_at(60, 20);
}
#[test]
fn picker_40x24() {
    picker_at(40, 24);
}
#[test]
fn picker_200x60() {
    picker_at(200, 60);
}
#[test]
fn picker_80x24() {
    picker_at(80, 24);
}
#[test]
fn picker_120x36() {
    picker_at(120, 36);
}
#[test]
fn key_40x24() {
    key_at(40, 24);
}
#[test]
fn key_60x20() {
    key_at(60, 20);
}
#[test]
fn key_80x15() {
    key_at(80, 15);
}
#[test]
fn key_200x60() {
    key_at(200, 60);
}
#[test]
fn key_80x24() {
    key_at(80, 24);
}
#[test]
fn key_120x36() {
    key_at(120, 36);
}
