//! Live preview is a transaction: only Enter persists; Escape restores the whole palette.
use super::{Theme, data};
use crate::{
    app::App,
    widgets::menu::{Choice, Menu, OptionRow},
};
use crossterm::event::{Event, KeyCode, KeyEventKind};
use std::path::PathBuf;
#[derive(Debug, Clone)]
pub struct Picker {
    pub menu: Menu<String>,
    previous: Theme,
    previous_manual: bool,
    pub dir: PathBuf,
    pub notice: Option<String>,
}
impl Picker {
    pub fn new(theme: &Theme, dir: PathBuf) -> Self {
        let mut entries = data::names(&dir)
            .into_iter()
            .map(|name| {
                let light = data::load(&name, &dir).is_ok_and(|t| t.light);
                (
                    if name == "mono" {
                        2
                    } else if light {
                        1
                    } else {
                        0
                    },
                    name,
                )
            })
            .collect::<Vec<_>>();
        entries.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut groups = Vec::new();
        for (index, (group, _)) in entries.iter().enumerate() {
            let label = match group {
                0 => "Dark",
                1 => "Light",
                _ => "Mono",
            };
            if index == 0 || entries[index - 1].0 != *group {
                groups.push((index, label.to_owned()));
            }
        }
        let options = entries
            .into_iter()
            .map(|(_, name)| OptionRow {
                key: '\0',
                label: name.clone(),
                compact_label: None,
                description: String::new(),
                price: None,
                action: name,
            })
            .collect();
        let mut menu = Menu::new(vec!["Themes · live preview".into()], options, 0);
        menu.groups = groups;
        menu.selected = menu
            .options
            .iter()
            .position(|o| o.action == theme.name())
            .unwrap_or(0);
        menu.recommended = Some(menu.selected);
        menu.hint =
            "Ctrl+C cancels work or plan; otherwise quits (draft: confirm)\n↑/↓ preview · Enter keep · Esc/q restore previous · F1 help".into();
        Self {
            menu,
            previous: theme.clone(),
            previous_manual: true,
            dir,
            notice: None,
        }
    }
    pub fn render(
        &self,
        area: ratatui::layout::Rect,
        buf: &mut ratatui::buffer::Buffer,
        theme: &Theme,
    ) {
        use ratatui::{
            layout::Rect,
            widgets::{Clear, Widget},
        };
        let side = crate::layout::drawer_width(area.width);
        let panel = if side > 0 {
            Rect::new(
                area.right() - side,
                area.y + 2.min(area.height),
                side,
                area.height.saturating_sub(5),
            )
        } else {
            let height = area.height.saturating_sub(5).min(11);
            Rect::new(
                area.x,
                area.bottom().saturating_sub(height + 3),
                area.width,
                height,
            )
        };
        theme.dim_outside(buf, area, panel);
        Clear.render(panel, buf);
        let block = theme.panel_focused("Themes");
        let inner = block.inner(panel);
        block.render(panel, buf);
        let mut menu = self.menu.clone();
        menu.title = vec!["Live preview".into()];
        if let Some(notice) = &self.notice {
            menu.title.push(notice.clone());
        }
        menu.hint =
            "Ctrl+C cancels work or plan; otherwise quits (draft: confirm)\n↑/↓ preview · Enter keep · Esc/q restore previous · F1 help".into();
        menu.render(inner, buf, theme, false);
    }
}
impl App {
    /// Invalidate the terminal's diff buffer on every palette transaction step.
    /// The existing redraw path clears and paints the whole next frame.
    fn apply_theme_switch(&mut self, theme: Theme) {
        self.theme = theme;
        self.composed.invalidate_theme();
        self.redraw = true;
        self.dirty = true;
    }
    pub fn open_themes(&mut self) {
        self.theme_picker = Some(Picker::new(&self.theme, data::config_dir()));
        if let Some(picker) = &mut self.theme_picker {
            picker.previous_manual = self.theme_manual;
        }
        self.theme_manual = true;
        self.dirty = true;
    }
    pub(crate) fn theme_event(&mut self, event: Event) {
        let Some(mut picker) = self.theme_picker.take() else {
            return;
        };
        if let Event::Key(key) = event {
            if key.kind == KeyEventKind::Release {
                self.theme_picker = Some(picker);
                return;
            }
            if key.code == KeyCode::F(1) {
                self.theme_picker = Some(picker);
                self.help = Some(crate::widgets::help::HelpState::from_app(
                    self,
                    crate::help::HelpContext::ThemePicker,
                ));
            } else if key.code == crate::help::bindings::ESCAPE
                || (key.code == crate::help::bindings::QUIT_LETTER && key.modifiers.is_empty())
            {
                self.theme_manual = picker.previous_manual;
                self.apply_theme_switch(picker.previous);
                self.notice = Some("Previous theme restored · /theme opens the picker.".into());
            } else if crate::help::bindings::matches(&key, crate::help::bindings::Action::Quit) {
                self.theme_manual = picker.previous_manual;
                self.apply_theme_switch(picker.previous);
                self.quit = true;
            } else if key.code == KeyCode::Enter {
                let name = &picker.menu.options[picker.menu.selected].action;
                match Theme::named(self.fx.caps().available_color, name, &picker.dir) {
                    Ok(theme) => {
                        self.apply_theme_switch(theme);
                        let result = std::fs::create_dir_all(&picker.dir).and_then(|_| {
                            std::fs::write(picker.dir.join("theme"), format!("{name}\n"))
                        });
                        self.notice = Some(if result.is_ok() {
                            format!("Theme {name} saved · /theme changes it.")
                        } else {
                            format!(
                                "Theme {name} kept for this room; preference could not be saved. /theme retries; Esc returns."
                            )
                        });
                    }
                    Err(error) => {
                        self.notice = Some(format!(
                            "{error} · Using {}. ↑/↓ chooses another; Esc restores.",
                            self.theme.name()
                        ));
                        picker.notice = self.notice.clone();
                        self.theme_picker = Some(picker);
                    }
                }
            } else {
                if !matches!(picker.menu.key(key), Choice::Prompt) {
                    let name = &picker.menu.options[picker.menu.selected].action;
                    match Theme::named(self.fx.caps().available_color, name, &picker.dir) {
                        Ok(theme) => {
                            self.apply_theme_switch(theme);
                            self.notice = None;
                            picker.notice = None;
                        }
                        Err(error) => {
                            self.notice = Some(format!(
                                "{error} · Using {}. ↑/↓ chooses another; Esc restores.",
                                self.theme.name()
                            ));
                            picker.notice = self.notice.clone();
                        }
                    }
                }
                self.theme_picker = Some(picker);
            }
        } else {
            self.theme_picker = Some(picker);
        }
        self.dirty = true;
    }
}
