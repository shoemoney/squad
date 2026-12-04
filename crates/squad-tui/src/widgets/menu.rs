//! Reusable guided decision menu. Startup and result flows share this component.
use crate::theme::Theme;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    text::{Line, Span},
    widgets::{Clear, Paragraph, Widget, Wrap},
};

#[derive(Clone, Debug)]
pub struct OptionRow<A> {
    pub key: char,
    pub label: String,
    pub compact_label: Option<String>,
    pub description: String,
    pub price: Option<String>,
    pub action: A,
}
#[derive(Clone, Debug)]
pub struct Menu<A> {
    pub title: Vec<String>,
    pub options: Vec<OptionRow<A>>,
    pub selected: usize,
    /// Stable decision recommendation. Read-only lists explicitly use None.
    pub recommended: Option<usize>,
    pub exit: usize,
    pub hint: String,
    pub groups: Vec<(usize, String)>,
    pub unavailable: std::collections::BTreeMap<usize, String>,
    pub trail: Option<String>,
    pub icons: Vec<(char, String)>,
    pub full_list: bool,
    /// Stable primary and three likely actions; remaining keys stay directly usable.
    pub folded_primary: Option<usize>,
    pub folded_alternatives: Vec<usize>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice<A> {
    Pending,
    Selected(A),
    Prompt,
}
/// Optional nested decision or text input; the caller owns the next transition.
#[derive(Clone, Debug)]
pub enum Step<A> {
    Menu(Menu<A>),
    Input {
        title: String,
        value: String,
        accept: A,
        cancel: A,
    },
}
impl<A: Clone> Menu<A> {
    pub fn new(title: Vec<String>, options: Vec<OptionRow<A>>, exit: usize) -> Self {
        assert!(!options.is_empty() && exit < options.len());
        Self {
            title,
            options,
            groups: vec![],
            unavailable: Default::default(),
            trail: None,
            icons: vec![],
            full_list: false,
            folded_primary: None,
            folded_alternatives: vec![],
            selected: exit,
            recommended: Some(exit),
            exit,
            hint: "↑/↓ j/k · number/letter · Enter choose · Esc leave".into(),
        }
    }
    /// Call once after policy changes the preselection (for example a quote
    /// acknowledgement). Navigation deliberately does not call this.
    pub fn recompute_recommendation(&mut self) {
        self.recommended = self.options.get(self.selected).map(|_| self.selected);
        self.folded_primary = self.recommended;
    }
    fn visible_indices(&self) -> Vec<usize> {
        let mut indices = (0..self.options.len()).collect::<Vec<_>>();
        if let Some(primary) = self.folded_primary
            && !self.full_list
            && indices.len() > 4
        {
            indices.retain(|&i| i != primary && i != self.exit);
            for &alternative in self.folded_alternatives.iter().rev() {
                if let Some(position) = indices.iter().position(|&i| i == alternative) {
                    indices.remove(position);
                    indices.insert(0, alternative);
                }
            }
            indices.truncate(2);
            indices.insert(0, primary);
            if self.exit != primary {
                indices.push(self.exit);
            }
            indices.push(self.options.len()); // More actions, presentation only.
        }
        indices
    }
    pub(crate) fn reveal_selection(&mut self) {
        if !self.visible_indices().contains(&self.selected) {
            self.full_list = true;
        }
    }
    pub fn content_height(&self, width: u16) -> u16 {
        let title = self
            .title
            .iter()
            .map(|s| wrapped_text(s, usize::from(width.max(1))).len())
            .sum::<usize>();
        let details = self.options.get(self.selected).map_or(0, |o| {
            let description = self
                .unavailable
                .get(&self.selected)
                .map(|reason| format!("Unavailable: {reason}"))
                .unwrap_or_else(|| o.description.clone());
            wrapped_description(&description, width.saturating_sub(4).max(1)).len()
        });
        (title
            + self.visible_indices().len()
            + self.groups.len() * 2
            + details
            + 2
            + self.hint.lines().count()
            + usize::from(self.trail.is_some()))
        .min(u16::MAX as usize) as u16
    }
    pub fn key(&mut self, key: KeyEvent) -> Choice<A> {
        if key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
        {
            return Choice::Prompt;
        }
        if key.code == crate::help::bindings::COMPLETE {
            self.full_list = !self.full_list;
            if !self.visible_indices().contains(&self.selected) {
                self.selected = self.folded_primary.unwrap_or(0);
            }
            return Choice::Pending;
        }
        let visible = self.visible_indices();
        let position = visible
            .iter()
            .position(|&i| i == self.selected)
            .unwrap_or(0);
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => {
                self.selected = visible[(position + visible.len() - 1) % visible.len()];
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.selected = visible[(position + 1) % visible.len()];
            }
            KeyCode::Enter if self.selected == self.options.len() => {
                self.full_list = true;
                self.selected = (0..self.options.len())
                    .find(|i| !visible.contains(i))
                    .unwrap_or(0);
            }
            KeyCode::Enter => {
                return if self.unavailable.contains_key(&self.selected) {
                    Choice::Pending
                } else {
                    Choice::Selected(self.options[self.selected].action.clone())
                };
            }
            KeyCode::Esc => return Choice::Selected(self.options[self.exit].action.clone()),
            KeyCode::Char(c) => {
                let index = c
                    .to_digit(10)
                    .and_then(|n| n.checked_sub(1))
                    .map(|n| n as usize)
                    .filter(|n| *n < self.options.len())
                    .or_else(|| {
                        self.options
                            .iter()
                            .position(|o| o.key == c.to_ascii_lowercase())
                    });
                if let Some(i) = index {
                    self.selected = i;
                    self.reveal_selection();
                    return if self.unavailable.contains_key(&i) {
                        Choice::Pending
                    } else {
                        Choice::Selected(self.options[i].action.clone())
                    };
                }
                return Choice::Prompt;
            }
            _ => return Choice::Prompt,
        }
        Choice::Pending
    }
    pub fn compact(&self) -> String {
        self.options
            .iter()
            .enumerate()
            .map(|(i, o)| {
                format!(
                    "{}[{}]{}",
                    if i == self.selected { ">" } else { "" },
                    o.key,
                    o.compact_label.as_deref().unwrap_or(&o.label)
                )
            })
            .collect::<Vec<_>>()
            .join(if self.groups.is_empty() { "  " } else { " " })
    }
    fn icon_row(
        &self,
        i: usize,
        option: &OptionRow<A>,
        width: usize,
        theme: &Theme,
    ) -> Line<'static> {
        let selected = i == self.selected;
        let style = if selected {
            theme.selected().patch(theme.focus_label())
        } else if self.unavailable.contains_key(&i) {
            theme.quiet_chrome()
        } else {
            theme.body()
        };
        let prefix = if self.folded_primary.is_some() && !self.full_list {
            format!("{}[{}] ", if selected { "> " } else { "  " }, option.key)
        } else {
            format!(
                "{}{} [{}] ",
                if selected { "> " } else { "  " },
                if i < 9 {
                    format!("{}.", i + 1)
                } else {
                    "  ".into()
                },
                option.key
            )
        };
        let icon = self
            .icons
            .iter()
            .find(|(key, _)| *key == option.key)
            .map_or("", |(_, icon)| icon.as_str());
        // One code point only: no variation selectors or joined emoji sequences.
        let icon = icon
            .chars()
            .next()
            .map(|ch| ch.to_string())
            .unwrap_or_default();
        let icon = format!(
            "{}{} ",
            icon,
            " ".repeat(2usize.saturating_sub(crate::text::display_width(&icon)))
        );
        let price = if self.unavailable.contains_key(&i) {
            " · unavailable".to_owned()
        } else {
            option
                .price
                .as_ref()
                .map(|p| format!(" · {p}"))
                .unwrap_or_default()
        };
        let available = width.saturating_sub(
            crate::text::display_width(&prefix) + crate::text::display_width(&icon),
        );
        let recommendation = if self.recommended == Some(i) {
            " (recommended)"
        } else {
            ""
        };
        let price = compact_text(&price, available.saturating_sub(recommendation.len()));
        let label = compact_text(
            &option.label,
            available.saturating_sub(crate::text::display_width(&price) + recommendation.len()),
        );
        let tail = format!("{label}{recommendation}{price}");
        let padding = width.saturating_sub(
            crate::text::display_width(&prefix)
                + crate::text::display_width(&icon)
                + crate::text::display_width(&tail),
        );
        Line::from(vec![
            Span::styled(prefix, style),
            Span::styled(
                icon,
                if selected || self.unavailable.contains_key(&i) {
                    style
                } else {
                    theme.role_style("info")
                },
            ),
            Span::styled(tail, style),
            Span::styled(" ".repeat(padding), style),
        ])
    }
    fn render_grouped(&self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        let list_only = self.options.iter().all(|o| o.key == '\0');
        let width = usize::from(area.width);
        let hint_height = self.hint.lines().count().min(usize::from(area.height));
        // Recovery copy wraps into the space left by actions and selected details.
        let description = self
            .unavailable
            .get(&self.selected)
            .map(|reason| format!("Unavailable: {reason}"))
            .unwrap_or_else(|| {
                self.options
                    .get(self.selected)
                    .map(|o| o.description.clone())
                    .unwrap_or_default()
            });
        let description_lines =
            wrapped_description(&description, area.width.saturating_sub(4).max(1));
        let detail_estimate = if description.is_empty() {
            0
        } else {
            description_lines.len() + 1
        };
        let visible = self.visible_indices();
        let folded = visible.contains(&self.options.len());
        let groups = if folded { &[][..] } else { &self.groups[..] };
        let list_rows = visible.len().min(12)
            + groups.len()
            + if list_only {
                0
            } else {
                groups.len().saturating_sub(1)
            };
        let title_limit = usize::from(area.height)
            .saturating_sub(
                hint_height + list_rows + detail_estimate + usize::from(self.trail.is_some()),
            )
            .max(1);
        let mut title: Vec<Line> = self
            .title
            .iter()
            .flat_map(|s| wrapped_text(s, width))
            .take(title_limit)
            .map(Line::from)
            .collect();
        if let Some(trail) = &self.trail {
            title.push(Line::styled(
                compact_prose(trail, width),
                theme.role_style("trail"),
            ));
        }
        let title_height = title.len().min(usize::from(area.height)) as u16;
        Paragraph::new(title)
            .style(theme.body())
            .render(Rect::new(area.x, area.y, area.width, title_height), buf);
        let body_y = area.y + title_height;
        let body_height = area
            .height
            .saturating_sub(title_height + hint_height as u16);
        let detail_rows = if description.is_empty() {
            0
        } else {
            description_lines.len().min(usize::from(
                body_height.saturating_sub(visible.len().min(12) as u16),
            )) as u16
        };
        let list_height = body_height.saturating_sub(detail_rows + u16::from(detail_rows > 0));
        let minimum_rows = visible.len()
            + groups.len()
            + if list_only {
                0
            } else {
                groups.len().saturating_sub(1)
            };
        let mut lines = if !list_only && usize::from(list_height) > minimum_rows {
            vec![Line::from("")]
        } else {
            vec![]
        };
        let mut selected_row = 0;
        let mut recommended_row = None;
        for i in visible {
            if i == self.options.len() {
                if i == self.selected {
                    selected_row = lines.len();
                }
                lines.push(Line::styled(
                    format!(
                        "{:<width$}",
                        format!(
                            "{}More actions · Enter expands · Tab folds",
                            if i == self.selected { "> " } else { "  " }
                        )
                    ),
                    if i == self.selected {
                        theme.selected().patch(theme.focus_label())
                    } else {
                        theme.body()
                    },
                ));
                continue;
            }
            let o = &self.options[i];
            if let Some((_, name)) = groups.iter().find(|(start, _)| *start == i) {
                if i > 0 && !list_only {
                    lines.push(Line::from(""));
                }
                lines.push(Line::from(Span::styled(
                    name.clone(),
                    theme
                        .role_style("heading")
                        .add_modifier(ratatui::style::Modifier::BOLD),
                )));
            }
            if i == self.selected {
                selected_row = lines.len();
            }
            if self.recommended == Some(i) {
                recommended_row = Some(lines.len());
            }
            let price = o
                .price
                .as_ref()
                .map(|p| format!(" · {p}"))
                .unwrap_or_default();
            let price = if self.unavailable.contains_key(&i) {
                " · unavailable".to_owned()
            } else {
                price
            };
            let mut label = format!(
                "{}{} [{}] {}{price}",
                if i == self.selected { "> " } else { "  " },
                if i < 9 {
                    format!("{}.", i + 1)
                } else {
                    "  ".into()
                },
                o.key,
                o.label
            );
            if folded {
                label = format!(
                    "{}[{}] {}{price}",
                    if i == self.selected { "> " } else { "  " },
                    o.key,
                    o.label
                );
            }
            if list_only {
                label = format!(
                    "{}{}",
                    if i == self.selected { "> " } else { "  " },
                    o.label
                );
            }
            if self.recommended == Some(i) {
                label = format!(
                    "{} (recommended)",
                    compact_text(&label, width.saturating_sub(14))
                );
            }
            if !self.icons.is_empty() {
                lines.push(self.icon_row(i, o, width, theme));
            } else {
                lines.push(Line::from(Span::styled(
                    format!("{:<width$}", compact_text(&label, width)),
                    if i == self.selected {
                        theme.selected().patch(theme.focus_label())
                    } else if self.unavailable.contains_key(&i) {
                        theme.quiet_chrome()
                    } else {
                        theme.body()
                    },
                )));
            }
        }

        let spare = usize::from(detail_rows);
        let offset = if lines.len() > usize::from(list_height) {
            selected_row.saturating_sub(usize::from(list_height).saturating_sub(1))
        } else {
            0
        };
        // Keep the actual recommended choice row visible, including its cursor
        // and price, without consuming another row or duplicating its mark.
        if let Some(row) = recommended_row
            && list_height > 0
            && (row < offset || row >= offset + usize::from(list_height))
        {
            lines[offset] = lines[row].clone();
        }
        let used_list_height = lines.len().min(usize::from(list_height)) as u16;
        Paragraph::new(lines)
            .style(theme.body())
            .scroll((offset as u16, 0))
            .render(Rect::new(area.x, body_y, area.width, list_height), buf);
        // Details occupy a separate bounded area after the list. Changing selection
        // never inserts rows between actions or moves their keys and names.
        if spare > 0 && !description.is_empty() {
            let detail_height = description_lines.len().min(spare) as u16;
            let detail_y = body_y + used_list_height + 1;
            Paragraph::new(description_lines)
                .style(theme.quiet_chrome())
                .render(
                    Rect::new(
                        area.x + 4,
                        detail_y,
                        area.width.saturating_sub(4),
                        detail_height,
                    ),
                    buf,
                );
        }
        let hint_y = area.bottom().saturating_sub(hint_height as u16);
        Paragraph::new(
            self.hint
                .lines()
                .map(|s| Line::from(compact_prose(s, width)))
                .collect::<Vec<_>>(),
        )
        .style(theme.body())
        .render(
            Rect::new(area.x, hint_y, area.width, hint_height as u16),
            buf,
        );
    }
    fn expert_lines(&self, theme: Option<&Theme>, width: u16) -> Vec<Line<'static>> {
        let mut lines: Vec<Line> = self.title.iter().cloned().map(Line::from).collect();
        if let Some(trail) = &self.trail {
            lines.push(Line::from(trail.clone()));
        }
        let mut labels = self
            .options
            .iter()
            .map(|o| o.compact_label.as_deref().unwrap_or(&o.label).to_owned())
            .collect::<Vec<_>>();
        let measure = |labels: &[String]| -> usize {
            labels
                .iter()
                .map(|s| crate::text::display_width(s) + 3)
                .sum::<usize>()
                + labels.len().saturating_sub(1)
                + 1
        };
        // Shorten exit/read/save first, then longest labels; preserve action keys.
        let adaptive = self.options.iter().all(|o| o.compact_label.is_some());
        let mut priority = if adaptive {
            (0..labels.len()).collect::<Vec<_>>()
        } else {
            vec![]
        };
        priority.sort_by_key(|&i| {
            (
                if matches!(self.options[i].key, 'q' | 'v' | 's') {
                    0
                } else {
                    1
                },
                std::cmp::Reverse(labels[i].len()),
            )
        });
        for i in priority {
            if measure(&labels) <= usize::from(width) {
                break;
            }
            labels[i] = match labels[i].as_str() {
                "Back to the room" => "Room".into(),
                "Read the result" => "Read".into(),
                "low it up" => "low up".into(),
                "rite PRD" => "PRD".into(),
                "Blow it up again" => "Repeat".into(),
                _ => labels[i].clone(),
            };
        }
        let letters = adaptive && measure(&labels) > usize::from(width);
        let mut compact = vec![];
        for (i, option) in self.options.iter().enumerate() {
            if i > 0 {
                compact.push(Span::raw(" "));
            }
            let label = format!(
                "{}[{}]{}",
                if i == self.selected { ">" } else { "" },
                option.key,
                if letters { "" } else { &labels[i] }
            );
            let style = theme.map_or_else(ratatui::style::Style::default, |t| {
                if self.unavailable.contains_key(&i) {
                    t.quiet_chrome()
                } else if i == self.selected {
                    t.selected()
                } else {
                    t.body()
                }
            });
            compact.push(Span::styled(label, style));
        }
        if letters {
            compact.push(Span::raw(format!(
                " {} more",
                crate::help::bindings::key(crate::help::bindings::Action::Complete)
            )));
        }
        lines.push(Line::from(compact));
        if let Some(i) = self.recommended
            && let Some(option) = self.options.get(i)
        {
            lines.push(Line::from(format!(
                "[{}] {} (recommended)",
                option.key, option.label
            )));
        }
        if let Some(reason) = self
            .unavailable
            .get(&self.selected)
            .or_else(|| self.unavailable.values().next())
        {
            lines.push(Line::from(format!("Unavailable: {reason}")));
        }
        lines.extend(self.hint.lines().map(|line| Line::from(line.to_owned())));
        lines
    }
    pub fn expert_height(&self, width: u16) -> u16 {
        crate::markdown::wrap_chrome_lines(
            &self.expert_lines(None, width),
            usize::from(width.max(1)),
        )
        .len()
        .min(u16::MAX as usize) as u16
    }
    pub fn render(&self, area: Rect, buf: &mut Buffer, theme: &Theme, expert: bool) {
        let mut clean = self.clone();
        // Existing guided callers carry their explicit recommendation in copy.
        // Normalize that legacy form so it never gains a second label.
        if let Some(index) = clean
            .options
            .iter()
            .position(|row| row.label.contains(" (recommended)"))
        {
            clean.recommended = Some(index);
            for row in &mut clean.options {
                row.label = row.label.replace(" (recommended)", "");
                if let Some(label) = &mut row.compact_label {
                    *label = label.replace(" (recommended)", "");
                }
            }
        }
        clean
            .title
            .iter_mut()
            .for_each(|s| *s = crate::markdown::sanitize(s));
        for option in &mut clean.options {
            option.label = crate::markdown::sanitize(&option.label);
            option.description = crate::markdown::sanitize(&option.description);
            option.compact_label = option
                .compact_label
                .as_ref()
                .map(|s| crate::markdown::sanitize(s));
            option.price = option.price.as_ref().map(|s| crate::markdown::sanitize(s));
        }
        clean.hint = crate::markdown::sanitize(&clean.hint);
        clean.trail = clean.trail.as_ref().map(|s| crate::markdown::sanitize(s));
        for (_, text) in &mut clean.groups {
            *text = crate::markdown::sanitize(text);
        }
        for text in clean.unavailable.values_mut() {
            *text = crate::markdown::sanitize(text);
        }
        for (_, icon) in &mut clean.icons {
            *icon = crate::markdown::sanitize(icon);
        }
        clean.render_clean(area, buf, theme, expert);
    }
    fn render_clean(&self, area: Rect, buf: &mut Buffer, theme: &Theme, _expert: bool) {
        Clear.render(area, buf);
        self.render_grouped(area, buf, theme);
    }
}

impl<A: Clone> Step<A> {
    pub fn key(&mut self, key: KeyEvent) -> Choice<A> {
        match self {
            Self::Menu(menu) => menu.key(key),
            Self::Input {
                value,
                accept,
                cancel,
                ..
            } => match key.code {
                KeyCode::Enter => Choice::Selected(accept.clone()),
                KeyCode::Esc => Choice::Selected(cancel.clone()),
                KeyCode::Backspace => {
                    value.pop();
                    Choice::Pending
                }
                KeyCode::Char(c)
                    if !key
                        .modifiers
                        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
                {
                    value.push(c);
                    Choice::Pending
                }
                _ => Choice::Prompt,
            },
        }
    }
    pub fn render(&self, area: Rect, buf: &mut Buffer, theme: &Theme, expert: bool) {
        match self {
            Self::Menu(menu) => menu.render(area, buf, theme, expert),
            Self::Input { title, value, .. } => {
                Clear.render(area, buf);
                Paragraph::new(vec![
                    Line::from(title.clone()),
                    Line::from(format!("> {value}")),
                    Line::from("> [Enter] Continue   [Esc] Back   $/@ prompt · F1 help"),
                ])
                .style(theme.body())
                .wrap(Wrap { trim: false })
                .render(area, buf);
            }
        }
    }
}

fn wrapped_description(text: &str, width: u16) -> Vec<Line<'static>> {
    crate::markdown::wrap_chrome_lines(&ratatui::text::Text::from(text).lines, usize::from(width))
}

pub(crate) fn compact_text(text: &str, width: usize) -> String {
    use unicode_segmentation::UnicodeSegmentation;
    if width == 0 {
        return String::new();
    }
    let text = crate::text::single_line(text);
    if crate::text::display_width(&text) <= width {
        return text.into_owned();
    }
    let mut out = String::new();
    let mut cells = 0;
    for grapheme in text.graphemes(true) {
        if cells + crate::text::grapheme_width(grapheme) > width.saturating_sub(1) {
            break;
        }
        cells += crate::text::grapheme_width(grapheme);
        out.push_str(grapheme);
    }
    out.push('…');
    out
}

/// Shorten prose at a word boundary; identity and option cells keep full cell clipping.
pub(crate) fn compact_prose(text: &str, width: usize) -> String {
    let text = crate::text::single_line(text);
    let mut out = compact_text(&text, width);
    if crate::text::display_width(&text) <= width || width == 0 {
        return out;
    }
    out.pop();
    if !text[out.len()..].starts_with(char::is_whitespace)
        && !out.ends_with(char::is_whitespace)
        && let Some(boundary) = out.rfind(char::is_whitespace)
    {
        out.truncate(boundary);
    }
    out.truncate(out.trim_end().len());
    out.push('…');
    out
}

/// Wrap prose at word boundaries; long indivisible cells advertise shortening.
fn wrapped_text(text: &str, width: usize) -> Vec<String> {
    let mut rows = Vec::new();
    let mut row = String::new();
    for word in text.split_whitespace() {
        if !row.is_empty()
            && crate::text::display_width(&row) + 1 + crate::text::display_width(word) > width
        {
            rows.push(std::mem::take(&mut row));
        }
        if !row.is_empty() {
            row.push(' ');
        }
        row.push_str(&compact_text(word, width));
    }
    rows.push(row);
    rows
}

#[cfg(test)]
mod layout_tests {
    use super::*;
    #[test]
    fn all_menu_callers_tui_draw_one_persistent_recommendation() {
        use crate::{
            app::App,
            fx::TerminalCaps,
            now_what::{Action, ResultPlan},
            session::LifecycleStatus,
        };
        use squad_protocol::*;
        fn app() -> App {
            App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap())
        }
        fn check<A: Clone>(menu: &Menu<A>) {
            assert!(menu.recommended.is_some());
            let mut menu = menu.clone();
            for row in &mut menu.options {
                row.label.push_str(&" Long identity 界".repeat(30));
            }
            menu.full_list = true;
            for cursor in 0..menu.options.len() {
                menu.selected = cursor;
                let area = Rect::new(0, 0, 80, 24);
                let mut buffer = Buffer::empty(area);
                menu.render(
                    area,
                    &mut buffer,
                    &Theme::new(crate::fx::ColorTier::NoColor),
                    false,
                );
                let frame = buffer
                    .content
                    .iter()
                    .map(|c| c.symbol())
                    .collect::<String>();
                assert_eq!(frame.matches("(recommended)").count(), 1, "{frame}");
            }
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let expected = std::collections::BTreeMap::from([
            ("crates/squad-tui/src/theme/picker.rs".to_owned(), 1),
            ("crates/squad-tui/src/followup_recovery.rs".to_owned(), 1),
            ("crates/squad-tui/src/guided.rs".to_owned(), 1),
            ("crates/squad-tui/src/recovery.rs".to_owned(), 1),
            ("crates/squad-tui/src/now_what.rs".to_owned(), 2),
            ("crates/squad-tui/src/plan_chain.rs".to_owned(), 1),
            ("crates/squad-cli/src/wizard.rs".to_owned(), 3),
            (
                "crates/squad-cli/src/wizard/setup_destination.rs".to_owned(),
                1,
            ),
            ("crates/squad-cli/src/wizard/unavailable.rs".to_owned(), 1),
        ]);
        fn walk(
            root: &std::path::Path,
            path: &std::path::Path,
            found: &mut std::collections::BTreeMap<String, usize>,
        ) {
            for entry in std::fs::read_dir(path).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(root, &path, found);
                } else if path.extension().is_some_and(|s| s == "rs") {
                    let source = std::fs::read_to_string(&path).unwrap();
                    struct Calls(usize);
                    impl<'ast> syn::visit::Visit<'ast> for Calls {
                        fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
                            if item.attrs.iter().any(|attr|attr.path().is_ident("cfg") && matches!(&attr.meta,syn::Meta::List(list) if list.tokens.to_string()=="test")) {return;}
                            syn::visit::visit_item_mod(self, item);
                        }
                        fn visit_use_rename(&mut self, item: &'ast syn::UseRename) {
                            assert_ne!(
                                item.ident, "Menu",
                                "Menu aliases must have an explicit caller fixture"
                            );
                            syn::visit::visit_use_rename(self, item);
                        }
                        fn visit_macro(&mut self, item: &'ast syn::Macro) {
                            assert!(
                                !item.tokens.to_string().contains("Menu :: new"),
                                "Macro Menu constructors require an explicit audited factory"
                            );
                            syn::visit::visit_macro(self, item);
                        }
                        fn visit_expr_struct(&mut self, item: &'ast syn::ExprStruct) {
                            assert!(
                                !item.path.segments.last().is_some_and(|s| s.ident == "Menu"),
                                "Menu struct literals must use the audited constructor"
                            );
                            syn::visit::visit_expr_struct(self, item);
                        }
                        fn visit_expr_call(&mut self, item: &'ast syn::ExprCall) {
                            if let syn::Expr::Path(path) = &*item.func {
                                let names = path
                                    .path
                                    .segments
                                    .iter()
                                    .map(|segment| segment.ident.to_string())
                                    .collect::<Vec<_>>();
                                if names.ends_with(&["Menu".to_owned(), "new".to_owned()]) {
                                    self.0 += 1;
                                }
                            }
                            syn::visit::visit_expr_call(self, item);
                        }
                    }
                    let mut calls = Calls(0);
                    syn::visit::Visit::visit_file(&mut calls, &syn::parse_file(&source).unwrap());
                    let count = calls.0;
                    if count > 0 {
                        found.insert(
                            path.strip_prefix(root)
                                .unwrap()
                                .to_string_lossy()
                                .into_owned(),
                            count,
                        );
                    }
                }
            }
        }
        // Mutation proof: an extra plain constructor in a previously empty
        // source tree must change the catalogue, even without a recommendation.
        let scratch = tempfile::tempdir().unwrap();
        std::fs::write(
            scratch.path().join("extra.rs"),
            "fn extra(){ let mut m=Menu::new(vec![],vec![],0); m.recommended=None; }",
        )
        .unwrap();
        let mut mutation = std::collections::BTreeMap::new();
        walk(scratch.path(), scratch.path(), &mut mutation);
        assert_ne!(mutation, std::collections::BTreeMap::new());
        std::fs::write(
            scratch.path().join("extra.rs"),
            "use widget::Menu as OtherMenu; fn extra(){OtherMenu::new(vec![],vec![],0);}",
        )
        .unwrap();
        assert!(
            std::panic::catch_unwind(|| {
                let mut mutation = std::collections::BTreeMap::new();
                walk(scratch.path(), scratch.path(), &mut mutation);
            })
            .is_err()
        );
        let mut found = std::collections::BTreeMap::new();
        walk(root, &root.join("crates/squad-tui/src"), &mut found);
        walk(root, &root.join("crates/squad-cli/src"), &mut found);
        assert_eq!(
            found, expected,
            "New Menu caller needs a runtime fixture in the all_menu_callers contract"
        );
        let mut host = app();
        for kind in [
            ContestKind::Tournament,
            ContestKind::Debate,
            ContestKind::Grill,
            ContestKind::Census,
            ContestKind::Crosscheck,
            ContestKind::Survey,
            ContestKind::Probe,
            ContestKind::Forge,
            ContestKind::Tune,
            ContestKind::BassAckwardsPrd,
            ContestKind::Forecast,
            ContestKind::Decide,
            ContestKind::Negotiate,
            ContestKind::BlowItUp,
            ContestKind::NegativeNancy,
            ContestKind::Readback,
            ContestKind::Debugging,
            ContestKind::Trace,
            ContestKind::Rank,
        ] {
            host.now_what.result = Some(ResultPlan {
                repeat: None,
                chain: None,
                id: ContestId::new(),
                kind,
                question: "Fixture".into(),
                rematch_prompt: "Fixture".into(),
                rematch_command: None,
                plan: Some("Retain the plan".into()),
                action: None,
                champion: None,
                members: vec![],
                saved: None,
                root: None,
                findings: None,
                status: LifecycleStatus::Complete,
                error: None,
                can_save: true,
            });
            host.rebuild_now_what();
            check(host.now_what.menu.as_ref().unwrap());
        }
        host.choose_now_what(Action::BlowUp);
        check(host.now_what.menu.as_ref().unwrap());
        host.show_followup_recovery(Action::BlowUp, "Fixture refusal".into());
        check(host.now_what.menu.as_ref().unwrap());
        host.now_what.chain_error = Some("Unreadable chain".into());
        host.show_chain_recovery();
        check(host.now_what.menu.as_ref().unwrap());
        let theme = Theme::new(crate::fx::ColorTier::NoColor);
        let dir = tempfile::tempdir().unwrap();
        let picker = crate::theme::picker::Picker::new(&theme, dir.path().into());
        let area = Rect::new(0, 0, 80, 24);
        let mut buffer = Buffer::empty(area);
        check(&picker.menu);
        picker.render(area, &mut buffer, &theme);
        assert_eq!(
            buffer
                .content
                .iter()
                .map(|c| c.symbol())
                .collect::<String>()
                .matches("(recommended)")
                .count(),
            1
        );
        for screen in [
            crate::guided::Screen::Start,
            crate::guided::Screen::Modes(crate::guided::Door::Build),
            crate::guided::Screen::Modes(crate::guided::Door::Break),
            crate::guided::Screen::Offer,
        ] {
            let mut host = app();
            host.guided.screen = Some(screen);
            for _ in 0..100 {
                let mut buffer = Buffer::empty(area);
                crate::guided::render(&host, area, &mut buffer);
                assert_eq!(
                    buffer
                        .content
                        .iter()
                        .map(|c| c.symbol())
                        .collect::<String>()
                        .matches("(recommended)")
                        .count(),
                    1
                );
                host.handle(
                    crossterm::event::Event::Key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)),
                    std::time::Duration::ZERO,
                );
            }
        }
        let mut host = app();
        host.session.error_payload=Some(serde_json::from_value(serde_json::json!({"code":"MODEL_UNAVAILABLE","text":"fixture","retryable":false,"recovery":{"options":(0..5).map(|i|serde_json::json!({"key":i.to_string(),"label":format!("Choice {i}"),"selected":i==0,"action":if i==4 {"cancel"} else {"edit"}})).collect::<Vec<_>>(),"details":{}}})).unwrap());
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|frame| crate::recovery::render(&host, frame))
            .unwrap();
        assert_eq!(
            terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect::<String>()
                .matches("(recommended)")
                .count(),
            1
        );
    }
    #[test]
    fn recomputed_recommendation_tracks_policy_not_navigation() {
        for (width, height) in [(80, 24), (120, 36)] {
            let mut menu = Menu::new(
                vec![],
                vec![
                    OptionRow {
                        key: 'r',
                        label: "Run".into(),
                        compact_label: None,
                        description: String::new(),
                        price: None,
                        action: 0,
                    },
                    OptionRow {
                        key: 'q',
                        label: "Back".into(),
                        compact_label: None,
                        description: String::new(),
                        price: None,
                        action: 1,
                    },
                ],
                1,
            );
            menu.selected = 0;
            menu.recommended = Some(0); // pending Wait was row zero
            // Quote owner changes policy selection, then refreshes recommendation once.
            menu.selected = 1;
            menu.recompute_recommendation();
            menu.selected = 0;
            let area = Rect::new(0, 0, width, height);
            let mut buffer = Buffer::empty(area);
            menu.render(
                area,
                &mut buffer,
                &Theme::new(crate::fx::ColorTier::NoColor),
                false,
            );
            let text = buffer
                .content
                .iter()
                .map(|c| c.symbol())
                .collect::<String>();
            assert!(text.contains("Back (recommended)"));
        }
    }
    #[test]
    fn recommended_choice_is_an_actual_option_row() {
        for (width, height) in [(80, 24), (120, 36)] {
            let mut menu = Menu::new(
                vec!["Choose".into()],
                vec![OptionRow {
                    key: 'q',
                    label: "Back".into(),
                    compact_label: None,
                    description: String::new(),
                    price: None,
                    action: 0,
                }],
                0,
            );
            menu.selected = 0;
            let area = Rect::new(0, 0, width, height);
            let mut buffer = Buffer::empty(area);
            menu.render(
                area,
                &mut buffer,
                &Theme::new(crate::fx::ColorTier::NoColor),
                false,
            );
            assert!(buffer.content.chunks(width as usize).any(|row| {
                let row = row.iter().map(|c| c.symbol()).collect::<String>();
                row.contains('>') && row.contains("Back (recommended)")
            }));
        }
    }
    #[test]
    fn long_scrolled_decision_keeps_one_named_recommendation() {
        let mut menu = Menu::new(
            vec!["Choose".into()],
            (0..50)
                .map(|i| OptionRow {
                    key: 'a',
                    label: format!("Option {i} {}", "long identity ".repeat(15)),
                    compact_label: None,
                    description: String::new(),
                    price: None,
                    action: i,
                })
                .collect(),
            49,
        );
        menu.recommended = Some(0);
        menu.selected = 49;
        menu.full_list = true;
        let area = Rect::new(0, 0, 80, 24);
        let mut buffer = Buffer::empty(area);
        menu.render(
            area,
            &mut buffer,
            &Theme::new(crate::fx::ColorTier::NoColor),
            false,
        );
        let screen = buffer
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        assert_eq!(screen.matches("(recommended)").count(), 1, "{screen}");
    }
    #[test]
    fn explicit_and_legacy_recommendations_do_not_duplicate_and_lists_can_opt_out() {
        for (width, height) in [(80, 24), (160, 50)] {
            for icons in [false, true] {
                let mut menu = Menu::new(
                    vec!["Choose".into()],
                    vec![
                        OptionRow {
                            key: 'a',
                            label: "First".into(),
                            compact_label: None,
                            description: String::new(),
                            price: None,
                            action: 0,
                        },
                        OptionRow {
                            key: 'q',
                            label: "Leave (recommended)".into(),
                            compact_label: None,
                            description: String::new(),
                            price: None,
                            action: 1,
                        },
                    ],
                    1,
                );
                if icons {
                    menu.icons = vec![('a', "◆".into()), ('q', "◆".into())];
                }
                let area = Rect::new(0, 0, width, height);
                let mut buffer = Buffer::empty(area);
                menu.render(
                    area,
                    &mut buffer,
                    &Theme::new(crate::fx::ColorTier::NoColor),
                    false,
                );
                let screen = buffer
                    .content
                    .iter()
                    .map(|cell| cell.symbol())
                    .collect::<String>();
                assert_eq!(screen.matches("(recommended)").count(), 1, "{screen}");
                assert!(screen.contains("Leave (recommended)"), "{screen}");
                menu.options[1].label = "Leave".into();
                menu.recommended = None;
                menu.render(
                    area,
                    &mut buffer,
                    &Theme::new(crate::fx::ColorTier::NoColor),
                    false,
                );
                let screen = buffer
                    .content
                    .iter()
                    .map(|cell| cell.symbol())
                    .collect::<String>();
                assert!(!screen.contains("(recommended)"));
            }
        }
    }
    #[test]
    fn recommendation_stays_visible_when_cursor_moves() {
        for (width, height) in [(80, 24), (160, 50)] {
            for expert in [false, true] {
                let mut menu = Menu::new(
                    vec!["Choose".into()],
                    vec![
                        OptionRow {
                            key: 'a',
                            label: "Continue".into(),
                            compact_label: None,
                            description: String::new(),
                            price: None,
                            action: 0,
                        },
                        OptionRow {
                            key: 'q',
                            label: "Leave".into(),
                            compact_label: None,
                            description: String::new(),
                            price: None,
                            action: 1,
                        },
                    ],
                    1,
                );
                menu.selected = 0;
                menu.recommended = Some(0);
                menu.key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
                let area = Rect::new(0, 0, width, height);
                let mut buffer = Buffer::empty(area);
                menu.render(
                    area,
                    &mut buffer,
                    &Theme::new(crate::fx::ColorTier::NoColor),
                    expert,
                );
                let screen = buffer
                    .content
                    .iter()
                    .map(|c| c.symbol())
                    .collect::<String>();
                assert_eq!(screen.matches("(recommended)").count(), 1, "{screen}");
                assert!(screen.contains("Continue (recommended)"));
            }
        }
    }
    #[test]
    fn folded_actions_preserve_default_shortcuts_and_expand_in_place() {
        let mut menu = Menu::new(
            vec!["Result".into()],
            (0..9)
                .map(|i| OptionRow {
                    key: char::from(b'a' + i),
                    label: format!("Action {i}"),
                    compact_label: None,
                    description: String::new(),
                    price: None,
                    action: i,
                })
                .collect(),
            8,
        );
        menu.selected = 6;
        menu.folded_primary = Some(6);
        let key = |code| KeyEvent::new(code, KeyModifiers::NONE);
        assert_eq!(menu.key(key(KeyCode::Enter)), Choice::Selected(6));
        assert_eq!(menu.visible_indices(), vec![6, 0, 1, 8, 9]);
        for _ in 0..4 {
            menu.key(key(KeyCode::Down));
        }
        assert_eq!(menu.key(key(KeyCode::Enter)), Choice::Pending);
        assert!(menu.full_list);
        assert_eq!(menu.selected, 2);
        menu.key(key(KeyCode::Tab));
        assert_eq!(menu.selected, 6);
        assert_eq!(menu.key(key(KeyCode::Char('h'))), Choice::Selected(7));
        assert_eq!(menu.key(key(KeyCode::Esc)), Choice::Selected(8));
    }
    #[test]
    fn shortened_cells_advertise_every_removed_suffix_and_respect_wide_clusters() {
        use unicode_width::UnicodeWidthStr;
        for source in [
            "A long explanation with a final marker",
            "界界界 wide characters",
            "👩‍💻 linked clusters",
        ] {
            for width in 0..40 {
                let shown = compact_text(source, width);
                assert!(shown.width() <= width);
                if source.width() > width && width > 0 {
                    assert!(shown.ends_with('…'));
                }
                if source.width() <= width {
                    assert_eq!(shown, source);
                }
            }
        }
    }
    #[test]
    fn selected_explanation_wraps_in_reserved_rows_and_selection_fills_the_row() {
        let mut menu = Menu::new(
            vec!["Choose".into()],
            vec![OptionRow {
                key: 'a',
                label: "A deliberately long title that cannot fit in this cell".into(),
                compact_label: None,
                description: "The complete explanation wraps across bounded rows with DETAIL_END"
                    .into(),
                price: None,
                action: (),
            }],
            0,
        );
        let area = Rect::new(0, 0, 32, 14);
        let mut b = Buffer::empty(area);
        menu.render(
            area,
            &mut b,
            &Theme::new(crate::fx::ColorTier::NoColor),
            false,
        );
        let rows = b
            .content
            .chunks(32)
            .map(|r| r.iter().map(|c| c.symbol()).collect::<String>())
            .collect::<Vec<_>>();
        let selected = rows
            .iter()
            .position(|r| r.starts_with(">") && r.contains("[a]"))
            .unwrap();
        assert!(rows[selected].contains('…'));
        assert!(rows.join("\n").contains("(recommended)"));
        assert!(
            b[(31, selected as u16)]
                .modifier
                .contains(ratatui::style::Modifier::REVERSED)
        );
        assert!(rows.join("\n").contains("DETAIL_END"));

        // Preserve explicit paragraphs as well as soft wrapping; a single Line
        // would discard these breaks before the safe wrapper sees them.
        menu.options[0].description = "First explanation".into();
        let single_line_height = menu.content_height(area.width);
        menu.options[0].description = "First explanation\n\nSecond explanation".into();
        assert_eq!(menu.content_height(area.width), single_line_height + 2);
        let mut paragraphs = Buffer::empty(area);
        menu.render(
            area,
            &mut paragraphs,
            &Theme::new(crate::fx::ColorTier::NoColor),
            false,
        );
        let rows = paragraphs
            .content
            .chunks(usize::from(area.width))
            .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
            .collect::<Vec<_>>();
        let first = rows
            .iter()
            .position(|row| row.trim() == "First explanation")
            .expect("first paragraph is visible");
        assert!(rows[first + 1].trim().is_empty());
        assert_eq!(rows[first + 2].trim(), "Second explanation");
    }
}

#[cfg(test)]
mod summary_tests {
    #[test]
    fn prose_summary_ends_at_a_word_and_discloses_omission() {
        assert_eq!(
            super::compact_prose("A useful summary of the material", 18),
            "A useful summary…"
        );
        assert_eq!(
            super::compact_prose("A useful summary of the material", 16),
            "A useful…"
        );
        assert_eq!(
            super::compact_prose("A useful summary", 16),
            "A useful summary"
        );
        assert_eq!(super::compact_prose("世界 example words", 9), "世界…");
    }
}
