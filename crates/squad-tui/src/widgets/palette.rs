use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Clear, Paragraph, Widget},
};
pub fn render(state: &crate::palette::Palette, area: Rect, buffer: &mut Buffer) {
    let width = area.width.saturating_sub(4).min(100);
    let height = area.height.saturating_sub(4).min(20);
    let rect = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    );
    Clear.render(area, buffer);
    let block = Block::bordered().title("Commands");
    let inner = block.inner(rect);
    block.render(rect, buffer);
    let matches = state.matches();
    let rows = usize::from(inner.height.saturating_sub(5)).max(1);
    let top = state.selected.saturating_sub(rows - 1);
    let mut lines = vec![Line::raw(format!("Filter: {}", state.query))];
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
            style = style.add_modifier(Modifier::DIM);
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
    lines.push(Line::raw(format!(
        "{} / {} move · {} / {} page",
        key(Action::Up),
        key(Action::Down),
        key(Action::PageUp),
        key(Action::PageDown)
    )));
    lines.push(Line::raw(format!(
        "{} run / insert · {} close · {} of {}",
        key(Action::Enter),
        key(Action::Escape),
        if matches.is_empty() {
            0
        } else {
            state.selected + 1
        },
        matches.len()
    )));
    Paragraph::new(lines).render(inner, buffer);
}
