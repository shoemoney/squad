use ratatui::layout::Size;
use squad_tui::{
    accessibility::{Presentation, ascii, without_color_sgr},
    fx::{FxLevel, TerminalCaps},
    plain::Renderer,
};
fn env<'a>(pairs: &'a [(&str, &str)]) -> impl Fn(&str) -> Option<String> + 'a {
    move |key| {
        pairs
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.to_string())
    }
}
#[test]
fn precedence_and_locale_contract() {
    for force in ["FORCE_COLOR", "CLICOLOR_FORCE"] {
        assert!(Presentation::resolve(env(&[(force, "1")]), false).color);
        assert!(!Presentation::resolve(env(&[(force, "1"), ("NO_COLOR", "any")]), true).color);
        assert!(!Presentation::resolve(env(&[(force, "0")]), false).color);
        assert_eq!(
            TerminalCaps::resolve(
                env(&[(force, "1"), ("CLICOLOR", "0")]),
                false,
                Size::new(80, 24)
            )
            .unwrap()
            .color,
            squad_tui::fx::ColorTier::Ansi16
        );
    }
    assert!(Presentation::resolve(env(&[("NO_COLOR", "")]), true).color);
    assert!(!Presentation::resolve(env(&[("TERM", "dumb")]), true).fullscreen);
    assert!(!Presentation::resolve(env(&[]), false).fullscreen);
    assert!(Presentation::resolve(env(&[("LC_ALL", "C"), ("LANG", "en_US.UTF-8")]), true).ascii);
    assert!(!Presentation::resolve(env(&[("LC_ALL", "en_US.UTF-8")]), true).ascii);
    assert!(Presentation::resolve(env(&[("SQUAD_PLAIN", "1")]), true).plain);
}
#[test]
fn forced_colour_depths_follow_force_color_convention() {
    assert!(!Presentation::resolve(env(&[("FORCE_COLOR", "0")]), true).color);
    assert_eq!(
        TerminalCaps::resolve(
            env(&[("FORCE_COLOR", "0"), ("COLORTERM", "truecolor")]),
            true,
            Size::new(80, 24)
        )
        .unwrap()
        .color,
        squad_tui::fx::ColorTier::NoColor
    );
    use squad_tui::fx::ColorTier;
    for (value, tier) in [
        ("1", ColorTier::Ansi16),
        ("2", ColorTier::Indexed256),
        ("3", ColorTier::TrueColor),
    ] {
        assert_eq!(
            TerminalCaps::resolve(
                env(&[("FORCE_COLOR", value), ("TERM", "dumb")]),
                false,
                Size::new(80, 24)
            )
            .unwrap()
            .color,
            tier
        );
        assert_eq!(
            TerminalCaps::resolve(
                env(&[("FORCE_COLOR", value), ("NO_COLOR", "yes")]),
                false,
                Size::new(80, 24)
            )
            .unwrap()
            .color,
            ColorTier::NoColor
        );
    }
}

#[test]
fn reduced_motion_outranks_full_effects() {
    for pairs in [
        vec![("SQUAD_FX", "off")],
        vec![("SQUAD_FX", "full"), ("SQUAD_REDUCED_MOTION", "1")],
        vec![("SQUAD_FX", "full"), ("SQUAD_PLAIN", "1")],
    ] {
        assert_eq!(
            TerminalCaps::resolve(env(&pairs), true, Size::new(80, 24))
                .unwrap()
                .level,
            FxLevel::Off
        );
    }
}
#[test]
fn every_unicode_scalar_has_ascii_fallback_and_color_resets_are_removed() {
    let all: String = (128..=0x10ffff).filter_map(char::from_u32).collect();
    assert!(ascii(&all).is_ascii());
    assert_eq!(ascii("┌─┐│✓✗→"), "+-+|vx>");
    assert_eq!(ascii("●○☑☐✅❌⚠↑↓▱▰"), "*ov_vx!^v.#");
    assert_eq!(ascii("▁▂▃▄▅▆▇█"), "12345678");
    assert_eq!(
        without_color_sgr(b"\x1b[1;31mselected\x1b[7m"),
        b"\x1b[1mselected\x1b[7m"
    );
    assert_eq!(
        without_color_sgr(b"\x1b[38;2;1;2;3mRGB\x1b[48;5;7mIDX"),
        b"RGBIDX"
    );
    assert_eq!(
        without_color_sgr(b"\x1b[31mFAILED\x1b[39m\x1b[49m\x1b[0m\x1b[2J"),
        b"FAILED\x1b[0m\x1b[2J"
    );
}
#[test]
fn linear_menus_and_results_are_labeled_append_only_and_sanitized() {
    let mut renderer = Renderer::default();
    let mut out = Vec::new();
    let options = [("Blow it up", "b"), ("Save", "s")];
    renderer.menu(&mut out, "Next step", &options, 0).unwrap();
    let first = out.clone();
    renderer.menu(&mut out, "Next step", &options, 0).unwrap();
    assert_eq!(out, first);
    renderer.result(&mut out, "PRD", "Saved\x1b[31m").unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("Selected: Blow it up (b)"));
    assert!(text.contains("Option: Save (s)"));
    assert!(text.contains("Result: PRD"));
    assert!(!text.contains('\x1b'));
}

#[test]
fn human_text_writer_converts_symbols_and_utf8_writer_preserves_content() {
    use std::io::Write;
    for ascii in [false, true] {
        let mut writer = squad_tui::accessibility::TextOutput {
            inner: Vec::new(),
            ascii,
        };
        writer.write_all("┌─┐ Thinking ✓ λ\n".as_bytes()).unwrap();
        assert_eq!(
            String::from_utf8(writer.inner).unwrap(),
            if ascii {
                "+-+ Thinking v ?\n"
            } else {
                "┌─┐ Thinking ✓ λ\n"
            }
        );
    }
}
