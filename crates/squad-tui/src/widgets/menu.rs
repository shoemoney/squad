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
            selected: 0,
            recommended: Some(0),
            exit,
            hint: "↑/↓ j/k · number/letter · Enter choose · Esc leave".into(),
        }
    }
    fn visible_indices(&self) -> Vec<usize> {
        let mut indices = (0..self.options.len()).collect::<Vec<_>>();
        if let Some(primary) = self.folded_primary
            && !self.full_list
            && indices.len() > 4
        {
            indices.retain(|&i| i != primary && i != self.exit);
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
            description_lines
                .len()
                .min(usize::from(body_height.saturating_sub(3))) as u16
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
    fn render_clean(&self, area: Rect, buf: &mut Buffer, theme: &Theme, expert: bool) {
        Clear.render(area, buf);
        if expert && !self.full_list && self.folded_primary.is_none() {
            Paragraph::new(crate::markdown::wrap_chrome_lines(
                &self.expert_lines(Some(theme), area.width),
                usize::from(area.width),
            ))
            .style(theme.body())
            .render(area, buf);

            return;
        }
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
        let selected = rows.iter().position(|r| r.contains("[a]")).unwrap();
        assert!(rows[selected].contains('…'));
        assert!(rows[selected].contains("(recommended)"));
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
