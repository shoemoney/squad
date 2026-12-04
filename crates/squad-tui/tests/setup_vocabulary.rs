use ratatui::{buffer::Buffer, layout::Rect};
use squad_core::ping::{
    PingReport, PingResult,
    readiness::{Check, Readiness},
};
use squad_protocol::roster::PickerCandidate;
use squad_tui::{theme::Theme, wizard::Picker};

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

fn check_setup_vocabulary(free: bool, width: u16, height: u16) {
    let picker = picker(free);
    let mut buffer = Buffer::empty(Rect::new(0, 0, width, height));
    picker.render_themed_with_judge(
        &Theme::new(squad_tui::fx::ColorTier::NoColor),
        buffer.area,
        &mut buffer,
        Some(
            "Debate judge: m0 (FREE); full catalog proof incomplete (contest-chain evidence only)",
        ),
    );
    let visible = text(&buffer);
    let plain = visible.replace(['│', '┌', '┐', '└', '┘', '─'], " ");
    let words = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        words.contains("Passed a short ranking check; returned a usable vote for each entry"),
        "{visible}"
    );
    assert!(
        words.contains("Passed the recorded plan contest; the full model check has not finished"),
        "{visible}"
    );
    assert!(!visible.contains("Strict ballot JSON"), "{visible}");
    assert!(!visible.contains("contest-chain evidence"), "{visible}");
    for key in [
        "Space",
        "Enter",
        "Save and open",
        "Esc",
        "F1 Help",
        "recommended",
    ] {
        assert!(visible.contains(key), "missing {key}: {visible}");
    }
    if !free {
        assert!(
            visible.contains("Mid-price") && visible.contains("Premium"),
            "{visible}"
        );
    }
    let checked = picker.checked.clone();
    let mut help = picker.help();
    assert_eq!(
        picker.checked, checked,
        "opening details changed the chosen models"
    );
    let details = help.notice.as_ref().unwrap();
    assert!(details.contains("short ranking check"), "{details}");
    assert!(
        details.contains("full catalog proof incomplete (contest-chain evidence only)"),
        "{details}"
    );
    assert!(
        details.contains("Strict ballot JSON and labels passed"),
        "{details}"
    );
    assert!(
        details.contains("ready: ") && details.contains("catalog-1-proof-1-ballot-1"),
        "{details}"
    );
    assert!(details.contains("cannot guarantee"), "{details}");
    assert!(
        squad_tui::help::topic(squad_tui::help::HelpContext::ModelPicker)
            .summary
            .contains("short ranking check")
    );
    let mut rendered_help = String::new();
    for scroll in (0..100).step_by(5) {
        help.scroll = scroll;
        buffer.reset();
        squad_tui::widgets::help::render(&help, buffer.area, &mut buffer);
        rendered_help.push_str(&text(&buffer));
    }
    assert!(
        rendered_help.contains("Strict ballot JSON and labels passed"),
        "{rendered_help}"
    );
    insta::assert_snapshot!(
        format!(
            "setup_vocabulary_{}_{width}x{height}",
            if free { "free" } else { "paid" }
        ),
        visible
    );

    picker.render(buffer.area, &mut buffer);
    assert!(
        !picker
            .help()
            .notice
            .unwrap()
            .contains("contest-chain evidence only"),
        "cleared judge notice remained in details"
    );
}

#[test]
fn setup_vocabulary_free_80x24() {
    check_setup_vocabulary(true, 80, 24);
}
#[test]
fn setup_vocabulary_free_120x36() {
    check_setup_vocabulary(true, 120, 36);
}
#[test]
fn setup_vocabulary_paid_80x24() {
    check_setup_vocabulary(false, 80, 24);
}
#[test]
fn setup_vocabulary_paid_120x36() {
    check_setup_vocabulary(false, 120, 36);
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
#[test]
fn setup_ready_default_120x36() {
    check_recovery_default(120, 36, 0);
}
#[test]
fn setup_shaky_default_80x24() {
    check_recovery_default(80, 24, 1);
}
#[test]
fn setup_shaky_default_120x36() {
    check_recovery_default(120, 36, 1);
}
#[test]
fn setup_paid_key_default_80x24() {
    check_recovery_default(80, 24, 2);
}
#[test]
fn setup_paid_key_default_120x36() {
    check_recovery_default(120, 36, 2);
}
#[test]
fn setup_no_models_default_80x24() {
    check_recovery_default(80, 24, 3);
}
#[test]
fn setup_no_models_default_120x36() {
    check_recovery_default(120, 36, 3);
}
