//! Pure startup and undersized-terminal presentation; no lifecycle side effects.
use crate::layout::{MIN_HEIGHT, MIN_WIDTH};
use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::{Modifier, Style},
    text::Line,
    widgets::{Clear, Paragraph, Widget, Wrap},
};
use std::path::Path;

fn paragraph(area: Rect, buffer: &mut Buffer, text: &str) {
    // Remove control characters from caller-provided paths/status labels.
    let safe: String = text
        .chars()
        .filter(|c| !c.is_control() || *c == '\n')
        .collect();
    Paragraph::new(safe)
        .wrap(Wrap { trim: false })
        .render(area, buffer);
}

pub fn missing_key(area: Rect, buffer: &mut Buffer, env_path: &Path) {
    Clear.render(area, buffer);
    paragraph(
        area,
        buffer,
        &format!(
            "Squad — missing API key\n\nOPENROUTER_API_KEY is required. Add it to .env or the process environment.\n\nSelected .env: {}\nRun squad doctor to check configuration.\n\n{}",
            crate::startup::path_line(env_path, 48),
            crate::help::next_action_line(crate::help::DeadEnd::MissingKey)
        ),
    );
    if area.height > 0 {
        Paragraph::new(format!(
            "{:<width$}",
            crate::widgets::menu::compact_text(
                "> Run squad doctor to check configuration",
                area.width as usize
            ),
            width = area.width as usize
        ))
        .style(Style::default().add_modifier(Modifier::REVERSED))
        .render(Rect::new(area.x, area.bottom() - 1, area.width, 1), buffer);
    }
}

/// The caller restores the terminal and exits after presenting this diagnostic.
pub fn room_locked(area: Rect, buffer: &mut Buffer, pid: u32) {
    Clear.render(area, buffer);
    paragraph(
        area,
        buffer,
        &format!(
            "Room main is already open in another squad process (pid {pid}).\n\nNext: Close the other process before reopening. Ctrl+C / q: Exit · ? help"
        ),
    );
}

/// One centred sentence: the size the room needs, the size this terminal has, and the way out.
/// A one-row viewport keeps resize and exit first, then accounting if it fits. Spend is
/// already formatted from authoritative state by the budget widget.
pub fn terminal_too_small(area: Rect, buffer: &mut Buffer, spend: &str) {
    terminal_too_small_with_controls(area, buffer, spend, "Quit", false);
}

pub fn terminal_too_small_with_controls(
    area: Rect,
    buffer: &mut Buffer,
    spend: &str,
    action: &str,
    confirm_quit: bool,
) {
    Clear.render(area, buffer);
    if confirm_quit {
        if area.height <= 1 {
            Paragraph::new("Enter keep · y quit · Resize").render(area, buffer);
            return;
        }
        Paragraph::new(vec![
            Line::raw("Discard unsaved draft?"),
            Line::raw("Unsaved text will be lost."),
            Line::styled(
                "> Enter/Esc: Keep editing",
                Style::default().add_modifier(Modifier::REVERSED | Modifier::BOLD),
            ),
            Line::raw("y: Discard and quit"),
            Line::raw("F1 / ?: Help"),
        ])
        .wrap(Wrap { trim: false })
        .render(area, buffer);
        return;
    }
    let clean = |text: &str| -> String { text.chars().filter(|c| !c.is_control()).collect() };
    if area.height <= 1 {
        let control = if action == "Quit" {
            "Ctrl+C exit".to_owned()
        } else {
            format!("Ctrl+C: {action}")
        };
        Paragraph::new(format!("Resize · {control} · {}", clean(spend))).render(area, buffer);
        return;
    }
    let sentence = Paragraph::new(Line::styled(
        format!(
            "Terminal too small: needs {MIN_WIDTH}×{MIN_HEIGHT}, has {}×{}. Resize to continue, or Ctrl+C to quit.",
            area.width, area.height
        ).replace("Ctrl+C to quit", &if action == "Quit" { "Ctrl+C to quit".to_owned() } else { format!("Ctrl+C: {action}") }),
        Style::default().add_modifier(Modifier::BOLD),
    ))
    .alignment(Alignment::Center)
    .wrap(Wrap { trim: true });
    let rows = u16::try_from(sentence.line_count(area.width)).unwrap_or(u16::MAX);
    let rows = rows.min(area.height);
    let top = area.y + (area.height - rows) / 2;
    sentence.render(Rect::new(area.x, top, area.width, rows), buffer);
    if top + rows < area.bottom() {
        Paragraph::new(crate::widgets::menu::compact_text(
            &format!("> Ctrl+C: {action}"),
            area.width as usize,
        ))
        .alignment(Alignment::Center)
        .style(Style::default().add_modifier(Modifier::REVERSED | Modifier::BOLD))
        .render(Rect::new(area.x, top + rows, area.width, 1), buffer);
    }
}
