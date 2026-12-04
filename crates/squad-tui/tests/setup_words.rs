use ratatui::{buffer::Buffer, layout::Rect};
use squad_tui::wizard;

#[test]
fn key_screen_explains_product_key_requirement_and_no_key_boundary() {
    for (width, height) in [(80, 24), (120, 36)] {
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        wizard::render_key(area, &mut buffer, 0, "");
        let text = buffer
            .content
            .chunks(width as usize)
            .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        let normalized = text.split_whitespace().collect::<Vec<_>>().join(" ");
        for expected in [
            "Squad compares model answers, has models review them, and saves the result.",
            "Your first contest with free models costs $0. An OpenRouter key is required.",
            "Without a key: read help and quit setup; no offline demo is included.",
            "Check this key (recommended)",
            "Saved only when you finish setup",
            "~/.config/squad/.env",
            "Esc Quit setup options",
            "F1 Help",
        ] {
            assert!(
                normalized.contains(expected),
                "{width}x{height}: missing {expected}:\n{text}"
            );
        }
        insta::assert_snapshot!(format!("key_words_{width}x{height}"), text);
    }
}
