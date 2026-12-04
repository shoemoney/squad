use crate::{fx::ColorTier, theme::Theme};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{Clear, Paragraph, Widget, Wrap},
};
/// Where the command palette sits: centred, as wide as 100 columns.
pub fn modal_rect(area: Rect) -> Rect {
    let width = area.width.saturating_sub(4).min(100);
    let height = area.height.saturating_sub(4).min(20);
    Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    )
}
pub fn render(state: &crate::palette::Palette, area: Rect, buffer: &mut Buffer) {
    render_themed(state, area, buffer, &Theme::new(ColorTier::TrueColor));
}
/// Draws only the palette's own rectangle; what is behind it stays, for the caller to quiet.
pub fn render_themed(
    state: &crate::palette::Palette,
    area: Rect,
    buffer: &mut Buffer,
    theme: &Theme,
) {
    let rect = modal_rect(area);
    Clear.render(rect, buffer);
    let block = theme.overlay("Commands");
    let inner = block.inner(rect);
    block.render(rect, buffer);
    let matches = state.matches();
    let rows = usize::from(inner.height.saturating_sub(7)).max(1);
    let top = state.selected.saturating_sub(rows - 1);
    let mut lines = vec![Line::from(vec![
        Span::styled("Filter: ", theme.quiet_chrome()),
        Span::raw(state.query.clone()),
    ])];
    for (position, index) in matches.iter().enumerate().skip(top).take(rows) {
        let e = &state.entries[*index];
        let suffix = format!(
            "{} {}",
            if e.unavailable.is_some() {
                "unavailable"
            } else {
                e.effect.label()
            },
            e.key
        );
        let available = usize::from(inner.width).saturating_sub(suffix.len() + 4);
        let title = super::menu::compact_text(&e.title, available);
        let row = format!(
            "{} {:width$} {suffix}",
            if position == state.selected { ">" } else { " " },
            title,
            width = available
        );
        let mut style = Style::default();
        if e.unavailable.is_some() {
            style = theme.quiet_chrome();
        }
        if position == state.selected {
            style = theme.selected();
        }
        lines.push(Line::from(Span::styled(row, style)));
    }
    while lines.len() < rows + 1 {
        lines.push(Line::raw(""));
    }
    let description = state
        .notice
        .as_deref()
        .or_else(|| {
            state
                .selected_entry()
                .and_then(|e| e.unavailable.as_deref())
        })
        .or_else(|| state.selected_entry().map(|e| e.description.as_str()))
        .unwrap_or("No matches · try an action or key · Ctrl+U clears");
    if matches.is_empty() {
        lines.push(Line::styled(
            format!(
                "{:<width$}",
                "> [Enter] Clear search",
                width = inner.width as usize
            ),
            theme.selected(),
        ));
    }
    let detail_y = inner.y + lines.len() as u16;
    lines.extend((0..3).map(|_| Line::raw("")));
    for line in footer(state).lines() {
        lines.push(Line::styled(line.to_owned(), theme.quiet_chrome()));
    }
    Paragraph::new(lines).render(inner, buffer);
    Paragraph::new(description)
        .wrap(Wrap { trim: true })
        .render(Rect::new(inner.x, detail_y, inner.width, 3), buffer);
}

/// Controls for the selected palette row and current filter results.
pub fn footer(state: &crate::palette::Palette) -> String {
    use crate::help::bindings::{Action, key};
    let matches = state.matches();
    let action = if matches.is_empty() {
        "clear filter"
    } else if state
        .selected_entry()
        .is_some_and(|e| e.unavailable.is_some())
    {
        "why unavailable"
    } else {
        "selected available row"
    };
    let mut text = format!(
        "{} {action} · {} close · {} of {}",
        key(Action::Enter),
        key(Action::Escape),
        if matches.is_empty() {
            0
        } else {
            state.selected + 1
        },
        matches.len()
    );
    if matches.len() > 1 {
        text.push_str(&format!(
            "\n{} / {} move · {} / {} page",
            key(Action::Up),
            key(Action::Down),
            key(Action::PageUp),
            key(Action::PageDown)
        ));
    }
    text
}
