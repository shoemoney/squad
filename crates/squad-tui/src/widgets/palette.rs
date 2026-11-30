use crate::{fx::ColorTier, theme::Theme};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Clear, Paragraph, Widget},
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
    let rows = usize::from(inner.height.saturating_sub(5)).max(1);
    let top = state.selected.saturating_sub(rows - 1);
    let mut lines = vec![Line::from(vec![
        Span::styled("Filter: ", theme.quiet_chrome()),
        Span::raw(state.query.clone()),
    ])];
    for (position, index) in matches.iter().enumerate().skip(top).take(rows) {
        let e = &state.entries[*index];
        let suffix = format!(
            "{} {}",
            if e.key == "Enter" && e.unavailable.is_some() {
                "unavailable"
            } else {
                e.effect.label()
            },
            e.key
        );
        let available = usize::from(inner.width).saturating_sub(suffix.len() + 4);
        let title: String = e.title.chars().take(available).collect();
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
            style = style.add_modifier(Modifier::REVERSED);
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
    lines.push(Line::raw(
        description
            .chars()
            .take(usize::from(inner.width))
            .collect::<String>(),
    ));
    use crate::help::bindings::{Action, key};
    lines.push(Line::styled(
        format!(
            "{} / {} move · {} / {} page",
            key(Action::Up),
            key(Action::Down),
            key(Action::PageUp),
            key(Action::PageDown)
        ),
        theme.quiet_chrome(),
    ));
    lines.push(Line::styled(
        format!(
            "{} run / insert · {} close · {} of {}",
            key(Action::Enter),
            key(Action::Escape),
            if matches.is_empty() {
                0
            } else {
                state.selected + 1
            },
            matches.len()
        ),
        theme.quiet_chrome(),
    ));
    Paragraph::new(lines).render(inner, buffer);
}
