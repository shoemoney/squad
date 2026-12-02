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
    pub exit: usize,
    pub hint: String,
    pub groups: Vec<(usize, String)>,
    pub unavailable: std::collections::BTreeMap<usize, String>,
    pub trail: Option<String>,
    pub icons: Vec<(char, String)>,
    pub full_list: bool,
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
            selected: 0,
            exit,
            hint: "↑/↓ j/k · number/letter · Enter choose · Esc leave".into(),
        }
    }
    pub fn key(&mut self, key: KeyEvent) -> Choice<A> {
        if key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
        {
            return Choice::Prompt;
        }
        if key.code == KeyCode::Char('?') {
            self.full_list = !self.full_list;
            return Choice::Pending;
        }
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => {
                self.selected = (self.selected + self.options.len() - 1) % self.options.len()
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.selected = (self.selected + 1) % self.options.len()
            }
            KeyCode::Enter => return Choice::Selected(self.options[self.selected].action.clone()),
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
                    return Choice::Selected(self.options[i].action.clone());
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
        use unicode_width::UnicodeWidthStr;
        let selected = i == self.selected;
        let style = if selected {
            if theme.is_mono() || !theme.palette.legacy {
                theme.selected().patch(theme.focus_label())
            } else {
                theme.focus_label()
            }
        } else if self.unavailable.contains_key(&i) {
            theme.quiet_chrome()
        } else {
            theme.body()
        };
        let prefix = format!(
            "{}{} [{}] ",
            if selected { "> " } else { "  " },
            if i < 9 {
                format!("{}.", i + 1)
            } else {
                "  ".into()
            },
            option.key
        );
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
            " ".repeat(2usize.saturating_sub(icon.width()))
        );
        let price = option
            .price
            .as_ref()
            .map(|p| format!(" · {p}"))
            .unwrap_or_default();
        let tail = format!(
            "{}{price}{}",
            option.label,
            if let Some(reason) = self.unavailable.get(&i) {
                format!(": {reason}")
            } else if option.description.is_empty() {
                String::new()
            } else {
                format!(": {}", option.description)
            }
        );
        let tail = compact_text(&tail, width.saturating_sub(prefix.width() + icon.width()));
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
        ])
    }
    fn render_grouped(&self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        let list_only = self.options.iter().all(|o| o.key == '\0');
        let width = usize::from(area.width);
        let hint_height = self.hint.lines().count().min(usize::from(area.height));
        let title_limit = (usize::from(area.height) / 3)
            .min(8)
            .saturating_sub(usize::from(self.trail.is_some()));
        let mut title: Vec<Line> = self
            .title
            .iter()
            .take(title_limit)
            .map(|s| Line::from(compact_text(s, width)))
            .collect();
        if self.title.len() > title_limit && title_limit >= 5 {
            title = self
                .title
                .iter()
                .take(3)
                .map(|s| Line::from(compact_text(s, width)))
                .collect();
            title.push(Line::from("… result details retained"));
            title.extend(
                self.title
                    .iter()
                    .skip(self.title.len() - (title_limit - 4))
                    .map(|s| Line::from(compact_text(s, width))),
            );
        }
        if let Some(trail) = &self.trail {
            title.push(Line::styled(
                compact_text(trail, width),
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
        let minimum_rows = self.options.len()
            + self.groups.len()
            + if list_only {
                0
            } else {
                self.groups.len().saturating_sub(1)
            }
            + usize::from(self.unavailable.contains_key(&self.selected));
        let mut lines = if !list_only && usize::from(body_height) > minimum_rows {
            vec![Line::from("")]
        } else {
            vec![]
        };
        let mut selected_row = 0;
        for (i, o) in self.options.iter().enumerate() {
            if let Some((_, name)) = self.groups.iter().find(|(start, _)| *start == i) {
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
            let mut label = format!(
                "{}{} [{}] {}{price}{}",
                if i == self.selected { "> " } else { "  " },
                if i < 9 {
                    format!("{}.", i + 1)
                } else {
                    "  ".into()
                },
                o.key,
                o.label,
                if let Some(reason) = self.unavailable.get(&i) {
                    format!(": {reason}")
                } else if o.description.is_empty() {
                    String::new()
                } else {
                    format!(": {}", o.description)
                }
            );
            if list_only {
                label = format!(
                    "{}{}",
                    if i == self.selected { "> " } else { "  " },
                    o.label
                );
            }
            if !self.icons.is_empty() {
                lines.push(self.icon_row(i, o, width, theme));
            } else {
                lines.push(Line::from(Span::styled(
                    compact_text(&label, width),
                    if i == self.selected {
                        if theme.is_mono() || !theme.palette.legacy {
                            theme.selected().patch(theme.focus_label())
                        } else {
                            theme.focus_label()
                        }
                    } else if self.unavailable.contains_key(&i) {
                        theme.quiet_chrome()
                    } else {
                        theme.body()
                    },
                )));
            }
            if i == self.selected
                && let Some(reason) = self.unavailable.get(&i)
            {
                lines.push(Line::from(Span::styled(
                    compact_text(&format!("    Unavailable: {reason}"), width),
                    theme.quiet_chrome(),
                )));
                if i == self.selected {
                    selected_row = lines.len() - 1;
                }
            }
        }
        let spare = usize::from(body_height).saturating_sub(lines.len());
        let offset = if lines.len() > usize::from(body_height) {
            selected_row.saturating_sub(usize::from(body_height).saturating_sub(1))
        } else {
            0
        };
        Paragraph::new(lines)
            .style(theme.body())
            .scroll((offset as u16, 0))
            .render(Rect::new(area.x, body_y, area.width, body_height), buf);
        // Details occupy a separate bounded area after the list. Changing selection
        // never inserts rows between actions or moves their keys and names.
        let description = &self.options[self.selected].description;
        if spare > 0 && !description.is_empty() {
            let detail_height = Paragraph::new(description.as_str())
                .wrap(Wrap { trim: true })
                .line_count(area.width.saturating_sub(4).max(1))
                .min(spare)
                .min(3) as u16;
            let detail_y = body_y + body_height - detail_height;
            Paragraph::new(description.as_str())
                .style(theme.quiet_chrome())
                .wrap(Wrap { trim: true })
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
                .map(|s| Line::from(compact_text(s, width)))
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
            use unicode_width::UnicodeWidthStr;
            labels.iter().map(|s| s.width() + 3).sum::<usize>() + labels.len().saturating_sub(1) + 1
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
                    t.focus_label()
                } else {
                    t.body()
                }
            });
            compact.push(Span::styled(label, style));
        }
        if letters {
            compact.push(Span::raw(" ? more"));
        }
        lines.push(Line::from(compact));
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
        Paragraph::new(self.expert_lines(None, width))
            .wrap(Wrap { trim: false })
            .line_count(width.max(1))
            .min(u16::MAX as usize) as u16
    }
    pub fn render(&self, area: Rect, buf: &mut Buffer, theme: &Theme, expert: bool) {
        let mut clean = self.clone();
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
        if expert && !self.full_list {
            Paragraph::new(self.expert_lines(Some(theme), area.width))
                .style(theme.body())
                .wrap(Wrap { trim: false })
                .render(area, buf);
            return;
        }
        if !self.groups.is_empty() {
            self.render_grouped(area, buf, theme);
            return;
        }
        let mut lines: Vec<Line> = self.title.iter().cloned().map(Line::from).collect();
        let spaced = area.height as usize
            >= self.title.len() + self.options.len() + self.hint.lines().count() + 2;
        if spaced {
            lines.push(Line::from(""));
        }
        for (i, o) in self.options.iter().enumerate() {
            let price = o
                .price
                .as_ref()
                .map(|p| format!(" · {p}"))
                .unwrap_or_default();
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
            if o.key == '\0' {
                label = format!(
                    "{}{}",
                    if i == self.selected { "> " } else { "  " },
                    o.label
                );
            }
            let separate_description =
                area.height as usize >= self.title.len() + self.options.len() * 2 + 5;
            if !separate_description && !o.description.is_empty() {
                label.push_str(": ");
                let mut width = unicode_width::UnicodeWidthStr::width(label.as_str());
                for ch in o.description.chars() {
                    let next = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0);
                    if width + next > area.width as usize {
                        break;
                    }
                    label.push(ch);
                    width += next;
                }
            }
            lines.push(Line::from(Span::styled(
                label,
                if i == self.selected {
                    if theme.is_mono() || !theme.palette.legacy {
                        theme.selected().patch(theme.focus_label())
                    } else {
                        theme.focus_label()
                    }
                } else {
                    theme.body()
                },
            )));
            if !o.description.is_empty() && separate_description {
                lines.push(Line::from(Span::styled(
                    format!("    {}", o.description),
                    theme.quiet_chrome(),
                )));
            }
        }
        if spaced {
            lines.push(Line::from(""));
        }
        lines.extend(self.hint.lines().map(|line| Line::from(line.to_owned())));
        // Wrapping preserves every key and option at the supported 80-column minimum.
        Paragraph::new(lines)
            .style(theme.body())
            .wrap(Wrap { trim: false })
            .render(area, buf);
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
                    Line::from("> [Enter] Continue   [Esc] Back   $/@/F1 normal prompt"),
                ])
                .style(theme.body())
                .wrap(Wrap { trim: false })
                .render(area, buf);
            }
        }
    }
}

fn compact_text(text: &str, width: usize) -> String {
    use unicode_segmentation::UnicodeSegmentation;
    use unicode_width::UnicodeWidthStr;
    if text.width() <= width {
        return text.into();
    }
    let mut out = String::new();
    let mut cells = 0;
    for grapheme in text.graphemes(true) {
        if cells + grapheme.width() + 1 > width {
            break;
        }
        cells += grapheme.width();
        out.push_str(grapheme);
    }
    if width > 0 {
        out.push('…');
    }
    out
}
