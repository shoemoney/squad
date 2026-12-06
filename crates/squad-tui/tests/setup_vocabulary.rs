use ratatui::{buffer::Buffer, layout::Rect};
use squad_core::ping::{
    PingReport, PingResult,
    readiness::{Check, Readiness},
};
use squad_protocol::roster::PickerCandidate;
use squad_tui::wizard::Picker;

fn picker(free: bool) -> Picker {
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

fn text(buffer: &Buffer) -> String {
    buffer
        .content
        .chunks(usize::from(buffer.area.width))
        .map(|row| {
            row.iter()
                .map(|c| c.symbol())
                .collect::<String>()
                .trim()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn check_recovery_default(width: u16, height: u16, kind: usize) {
    let mut picker = if kind == 3 {
        Picker::new(
            vec![],
            PingReport {
                models: vec![],
                notice: None,
            },
            true,
        )
    } else {
        picker(true)
    };
    if kind < 3 {
        for (i, result) in picker.results.iter_mut().enumerate() {
            result.readiness.as_mut().unwrap().status = match kind {
                0 if i == 0 => Readiness::Ready,
                1 => Readiness::Shaky,
                _ => Readiness::NotReady,
            };
        }
        assert_eq!(picker.low_ready_default(), kind);
    }
    let mut buffer = Buffer::empty(Rect::new(0, 0, width, height));
    picker.render(buffer.area, &mut buffer);
    let visible = text(&buffer);
    assert_eq!(visible.matches("(recommended)").count(), 1, "{visible}");
    assert!(
        visible.contains("Enter") && visible.contains("Esc"),
        "{visible}"
    );
    let recommended = visible
        .lines()
        .find(|line| line.contains("(recommended)"))
        .unwrap();
    assert!(
        recommended
            .trim_start_matches('│')
            .trim_start()
            .starts_with('>'),
        "default is not preselected: {visible}"
    );
}
#[test]
fn setup_ready_default_80x24() {
    check_recovery_default(80, 24, 0);
}
