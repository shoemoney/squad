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
            .join("  ")
    }
    pub fn render(&self, area: Rect, buf: &mut Buffer, theme: &Theme, expert: bool) {
        Clear.render(area, buf);
        if expert {
            let lines = vec![
                Line::from(self.title.first().cloned().unwrap_or_default()),
                Line::from(self.compact()),
                Line::from(format!(
                    "{} · Enter choose · Esc leave · $/@/F1 prompt",
                    self.options[self.selected]
                        .price
                        .as_deref()
                        .unwrap_or("free")
                )),
            ];
            Paragraph::new(lines)
                .style(theme.body())
                .wrap(Wrap { trim: false })
                .render(area, buf);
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
                "{}{}. [{}] {}{price}",
                if i == self.selected { "> " } else { "  " },
                if i < 9 {
                    (i + 1).to_string()
                } else {
                    "-".into()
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
                    theme.focus_label()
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
