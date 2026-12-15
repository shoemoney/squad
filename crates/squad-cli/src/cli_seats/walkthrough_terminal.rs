use super::{Action, Choice, View};
use std::path::Path;

#[derive(Clone, Debug, Default)]
pub struct TerminalView {
    pub selected: usize,
    pub text: String,
    pub scroll: u16,
    pub menu_focus: bool,
}
impl TerminalView {
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    pub fn paste(&mut self, text: &str) {
        self.text.extend(
            text.chars()
                .filter(|c| !c.is_control() || c.is_whitespace())
                .take(4096),
        );
        self.selected = 0;
        self.menu_focus = false;
    }
    pub(super) fn choices<'a>(&self, view: &'a View) -> Vec<&'a Choice> {
        view.choices
            .iter()
            .filter(|c| {
                !filterable(view)
                    || self.text.is_empty()
                    || c.value == "back"
                    || view.input.is_some() && c.label.contains("(recommended)")
                    || c.label.to_lowercase().contains(&self.text.to_lowercase())
            })
            .collect()
    }
    pub fn key(&mut self, view: &View, key: crossterm::event::KeyEvent) -> Option<Action> {
        use crossterm::event::KeyCode;
        let count = self.choices(view).len();
        match key.code {
            KeyCode::Esc => return Some(Action::Back),
            KeyCode::Up => {
                self.selected = self.selected.saturating_sub(1);
                self.menu_focus = true;
            }
            KeyCode::Down => {
                self.selected = (self.selected + 1).min(count.saturating_sub(1));
                self.menu_focus = true;
            }
            KeyCode::PageDown => self.scroll = self.scroll.saturating_add(5),
            KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(5),
            KeyCode::Tab if view.input.as_deref().is_some_and(|s| s.contains("path")) => {
                if let Some(path) = complete_paths(&self.text).first() {
                    self.text = path.clone();
                }
            }
            KeyCode::Tab if view.input.is_some() => {
                if let Some(model) = view
                    .suggestions
                    .iter()
                    .find(|s| s.to_lowercase().starts_with(&self.text.to_lowercase()))
                {
                    self.text = model.clone();
                }
            }
            KeyCode::Char(c @ '1'..='9') if view.input.is_none() => {
                return self
                    .choices(view)
                    .get(usize::from(c as u8 - b'1'))
                    .and_then(|c| choice_action(c));
            }
            KeyCode::Char(c) if filterable(view) => {
                self.menu_focus = false;
                self.text.push(c);
                self.selected = 0;
            }
            KeyCode::Backspace if filterable(view) => {
                self.menu_focus = false;
                self.text.pop();
                self.selected = 0;
            }
            KeyCode::Enter => {
                if view.input.is_some() && !self.text.is_empty() && !self.menu_focus {
                    return Some(Action::Input(self.text.clone()));
                }
                if view.input.is_none()
                    && !self.text.is_empty()
                    && self.choices(view).iter().all(|c| c.value == "back")
                {
                    return None;
                }
                if let Some(choice) = self.choices(view).get(self.selected) {
                    return choice_action(choice);
                }
            }
            _ => {}
        }
        None
    }
    pub fn render(
        &self,
        view: &View,
        theme: &squad_ui::theme::Theme,
        area: ratatui::layout::Rect,
        buf: &mut ratatui::buffer::Buffer,
    ) {
        use ratatui::{
            layout::{Constraint, Layout},
            text::Line,
            widgets::{Paragraph, Widget, Wrap},
        };
        let typed = view.input.is_some() && !self.text.is_empty() && !self.menu_focus;
        let body = squad_ui::frame::frame(
            theme,
            area,
            buf,
            &view.title,
            &[
                (
                    "↑↓ / Enter",
                    if typed {
                        "Pick row / use typed"
                    } else {
                        "Choose"
                    },
                ),
                ("Esc", "Back"),
                ("PgUp/Dn", "Details"),
            ],
        );
        let choices = self.choices(view);
        let heights = choices
            .iter()
            .map(|c| {
                (squad_ui::text::display_width(&c.label) + 5)
                    .div_ceil(usize::from(body.width.max(1)))
            })
            .collect::<Vec<_>>();
        let rows = Layout::vertical([
            Constraint::Min(2),
            Constraint::Length(2),
            Constraint::Length((heights.iter().sum::<usize>() + 1).min(11) as u16),
        ])
        .split(body);
        let detail_lines = view
            .detail
            .lines()
            .map(|l| {
                squad_ui::text::display_width(l)
                    .div_ceil(usize::from(rows[0].width.max(1)))
                    .max(1)
            })
            .sum::<usize>();
        let detail = if detail_lines > usize::from(rows[0].height) {
            format!(
                "{} lines of details — PgDn/PgUp to review path/digest/model\n{}",
                detail_lines, view.detail
            )
        } else {
            view.detail.clone()
        };
        Paragraph::new(detail)
            .wrap(Wrap { trim: false })
            .scroll((self.scroll, 0))
            .render(rows[0], buf);
        if filterable(view) {
            Paragraph::new(format!(
                "{}{}: {}",
                if typed { "› " } else { "" },
                if view.input.is_none()
                    && !self.text.is_empty()
                    && choices.iter().all(|c| c.value == "back")
                {
                    "No match; Esc goes back"
                } else {
                    view.input.as_deref().unwrap_or("Type to filter")
                },
                self.text
            ))
            .render(rows[1], buf);
        }
        let selected_row = heights.iter().take(self.selected).sum::<usize>();
        let offset = selected_row.saturating_sub(
            usize::from(rows[2].height)
                .saturating_sub(heights.get(self.selected).copied().unwrap_or(1)),
        );
        let lines = choices
            .iter()
            .enumerate()
            .map(|(i, c)| {
                Line::styled(
                    format!(
                        "{} {}{}{}",
                        if i == self.selected && !typed {
                            "›"
                        } else {
                            " "
                        },
                        if view.input.is_some() {
                            String::new()
                        } else {
                            format!("{}. ", i + 1)
                        },
                        c.label,
                        if i == 0 && !choices.iter().any(|c| c.label.contains("(recommended")) {
                            " (recommended)"
                        } else {
                            ""
                        }
                    ),
                    if i == self.selected && !typed {
                        theme.chrome()
                    } else {
                        theme.quiet_chrome()
                    },
                )
            })
            .collect::<Vec<_>>();
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .scroll((offset as u16, 0))
            .render(rows[2], buf);
    }
}

fn choice_action(choice: &Choice) -> Option<Action> {
    Some(match choice.value.as_str() {
        "wait" => return None,
        "back" => Action::Back,
        "save" => Action::Save,
        _ => Action::Choose(choice.value.clone()),
    })
}
pub fn filterable(view: &View) -> bool {
    view.input.is_some() || matches!(view.step.as_str(), "seats" | "backend")
}
/// Filesystem completion shared by terminal and authenticated local web. Never reads file contents.
pub fn complete_paths(text: &str) -> Vec<String> {
    let expanded = expand_home(text);
    let text = expanded.as_str();
    let p = Path::new(text);
    if !p.is_absolute()
        || text.chars().any(char::is_control)
        || p.components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return vec![];
    }
    let parent = if text.ends_with('/') {
        p
    } else {
        p.parent().unwrap_or(Path::new("/"))
    };
    let prefix = if text.ends_with('/') {
        ""
    } else {
        p.file_name().and_then(|p| p.to_str()).unwrap_or("")
    };
    let mut paths = std::fs::read_dir(parent)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            (!e.file_name().to_string_lossy().starts_with('.') || prefix.starts_with('.'))
                && e.file_name().to_string_lossy().starts_with(prefix)
        })
        .map(|e| {
            let p = e.path();
            format!("{}{}", p.display(), if p.is_dir() { "/" } else { "" })
        })
        .collect::<Vec<_>>();
    paths.retain(|p| p != text && !p.chars().any(char::is_control));
    paths.sort();
    paths.truncate(40);
    paths
}

/// Expand only a leading ~/; never evaluate shell syntax or another user's home.
pub fn expand_home(text: &str) -> String {
    if text == "~"
        && let Some(home) = std::env::var_os("HOME")
    {
        return format!("{}/", Path::new(&home).display());
    }
    match (text.strip_prefix("~/"), std::env::var_os("HOME")) {
        (Some(rest), Some(home)) => Path::new(&home).join(rest).display().to_string(),
        _ => text.to_string(),
    }
}
