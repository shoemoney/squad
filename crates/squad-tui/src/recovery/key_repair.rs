use crate::theme::Theme;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{Paragraph, Widget, Wrap},
};
pub fn render(
    theme: &Theme,
    area: Rect,
    buffer: &mut Buffer,
    length: usize,
    status: &str,
    checking: bool,
) {
    let body = crate::wizard::frame(
        theme,
        area,
        buffer,
        "Change key · return to the same failed reply",
        &[
            ("Enter", "Check key"),
            ("Esc", "Back to reply"),
            ("Alt+o", "Key page"),
            ("F1", "Help"),
        ],
    );
    let shown = length.min(usize::from(body.width.saturating_sub(5)));
    let bullets = "•".repeat(shown);
    let text = format!(
        "Replace only the key for this run. Your team, price class and spending limit stay the same.\nThe input, saved partial output and receipts are kept.\n\nKey (hidden): {bullets}▏\n\n{}\n[Esc] Back to the failed reply\n\n{status}\n\nThe key stays in memory; no key file is written. No generation is sent here.",
        if checking {
            "Checking key… Enter is inactive; Esc cancels."
        } else {
            "> [Enter] Check key (recommended)"
        }
    );
    Paragraph::new(text)
        .wrap(Wrap { trim: false })
        .render(body, buffer);
}
