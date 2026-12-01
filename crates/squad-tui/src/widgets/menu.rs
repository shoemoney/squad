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
                    "{}[{}]{}{}",
                    if i == self.selected { ">" } else { "" },
                    o.key,
                    o.label,
                    o.price
                        .as_ref()
                        .map(|p| format!(" ({p})"))
                        .unwrap_or_default()
                )
            })
            .collect::<Vec<_>>()
            .join("  ")
    }
    pub fn render(&self, area: Rect, buf: &mut Buffer, theme: &Theme, expert: bool) {
        Clear.render(area, buf);
        if expert {
            Paragraph::new(self.compact())
                .style(theme.body())
                .wrap(Wrap { trim: false })
                .render(area, buf);
            return;
        }
        let width = area.width.saturating_sub(2).max(1) as usize;
        let mut lines: Vec<Line> = self.title.iter().cloned().map(Line::from).collect();
        lines.push(Line::from(""));
        for (i, o) in self.options.iter().enumerate() {
            let price = o
                .price
                .as_ref()
                .map(|p| format!(" · {p}"))
                .unwrap_or_default();
            let label = format!(
                "{}{}. [{}] {}{price}",
                if i == self.selected { "> " } else { "  " },
                i + 1,
                o.key,
                o.label
            );
            lines.push(Line::from(Span::styled(
                label,
                if i == self.selected {
                    theme.focus_label()
                } else {
                    theme.body()
                },
            )));
            if !o.description.is_empty()
                && area.height as usize >= self.title.len() + self.options.len() * 2 + 3
            {
                lines.push(Line::from(Span::styled(
                    format!("    {}", o.description),
                    theme.quiet_chrome(),
                )));
            }
        }
        lines.push(Line::from(""));
        lines.push(Line::from(self.hint.clone()));
        // Wrapping preserves every key and option at the supported 80-column minimum.
        let _ = width;
        Paragraph::new(lines)
            .style(theme.body())
            .wrap(Wrap { trim: false })
            .render(area, buf);
    }
}
