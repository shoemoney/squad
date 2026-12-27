//! Shared frame and key-hint widgets: the overlay frame, quiet labels, one accent for keys.
use crate::{
    fx::{Background, ColorTier, TerminalCaps, ThemeMode},
    theme::Theme,
};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};

/// The theme every first-run screen draws with, resolved like the room's: the environment
/// first, then the terminal's own background answer when it has given one.
pub fn setup_theme(background: Option<Background>) -> Theme {
    match TerminalCaps::detect(false) {
        Ok(caps) => theme_for(caps, background),
        Err(_) => Theme::with_mode(ColorTier::NoColor, ThemeMode::Mono),
    }
}

/// The theme for already-resolved capabilities.
pub fn theme_for(caps: TerminalCaps, background: Option<Background>) -> Theme {
    theme_in(caps, background, &crate::theme::data::config_dir())
}

/// [`theme_for`] with the folder that holds `themes/`. A chosen theme that cannot be loaded
/// gives the default one, with the reason in `notice`.
pub fn theme_in(
    mut caps: TerminalCaps,
    background: Option<Background>,
    dir: &std::path::Path,
) -> Theme {
    caps.apply_background(background);
    let mut default = Theme::with_mode(caps.color, caps.theme);
    let Some(name) = caps.theme_name.as_deref() else {
        return default;
    };
    Theme::named(caps.color, name, dir).unwrap_or_else(|why| {
        let used = default.name().to_owned();
        default.notice = Some(format!(
            "Theme not loaded: {}. Using {used}. Fix it and start Squad again (recommended), \
             or keep {used}. Names: squad theme list",
            why.trim_end_matches('.')
        ));
        default
    })
}

/// One line of keys: each key in the accent, what it does beside it, dots between.
pub fn hint_line(theme: &Theme, pairs: &[(&str, &str)]) -> Line<'static> {
    let mut spans = Vec::new();
    for (i, (key, label)) in pairs.iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled(" · ", theme.quiet_chrome()));
        }
        spans.push(Span::styled((*key).to_owned(), theme.chrome()));
        spans.push(Span::raw(format!(" {label}")));
    }
    Line::from(spans)
}

/// Wrap labelled controls without hiding a choice, its default or the exit.
pub fn hint_lines(theme: &Theme, pairs: &[(&str, &str)], width: usize) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    let mut row = Vec::new();
    for &pair in pairs {
        row.push(pair);
        if row.len() > 1 && hint_line(theme, &row).width() > width {
            row.pop();
            lines.push(hint_line(theme, &row));
            row.clear();
            row.push(pair);
        }
    }
    if !row.is_empty() {
        lines.push(hint_line(theme, &row));
    }
    lines
}

/// Body geometry shared by drawing and paid-disclosure measurement.
pub fn frame_body(theme: &Theme, area: Rect, footer: &[(&str, &str)]) -> Rect {
    let inner = if area.width >= 30 && area.height >= 10 {
        theme.overlay("").inner(area)
    } else {
        area
    };
    let rows = (hint_lines(theme, footer, usize::from(inner.width)).len() as u16)
        .min(inner.height.saturating_sub(1));
    let gap = u16::from(inner.height > rows + 8);
    Rect::new(
        inner.x,
        inner.y,
        inner.width,
        inner.height.saturating_sub(rows + gap),
    )
}

/// Paint the shared frame and controls, returning the measured body rectangle.
pub fn frame(
    theme: &Theme,
    area: Rect,
    buf: &mut Buffer,
    title: &str,
    footer: &[(&str, &str)],
) -> Rect {
    let roomy = area.width >= 30 && area.height >= 10;
    let inner = if roomy {
        let block = theme.overlay(title);
        let inner = block.inner(area);
        block.render(area, buf);
        inner
    } else {
        area
    };
    let lines = hint_lines(theme, footer, usize::from(inner.width));
    let rows = (lines.len() as u16).min(inner.height.saturating_sub(1));
    let top = inner.bottom() - rows;
    for (i, line) in lines.into_iter().take(usize::from(rows)).enumerate() {
        Paragraph::new(line).render(Rect::new(inner.x, top + i as u16, inner.width, 1), buf);
    }
    frame_body(theme, area, footer)
}
