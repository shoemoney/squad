//! Recovery disclosure: preparing and drawing never acknowledge it.
pub mod plain;

use crossterm::event::{Event, KeyCode, KeyEventKind};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{Block, Paragraph, Widget, Wrap},
};
use std::{
    collections::BTreeSet,
    io::Write,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

#[derive(Clone, Debug)]
pub struct Notice {
    pub recovery_copy: PathBuf,
    pub text: String,
}
#[derive(Default)]
pub struct Presentations(Arc<Mutex<BTreeSet<PathBuf>>>);
impl Presentations {
    pub fn take(&mut self, notice: Option<Notice>) -> Option<Screen> {
        notice
            .filter(|n| {
                !self
                    .0
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .contains(&n.recovery_copy)
            })
            .map(|n| {
                let mut screen = Screen::new(n);
                screen.seen = Some(self.0.clone());
                screen
            })
    }
}
pub struct Screen {
    seen: Option<Arc<Mutex<BTreeSet<PathBuf>>>>,
    notice: Notice,
    selected: usize,
    walkthrough: bool,
    scroll: u16,
    max_scroll: std::cell::Cell<u16>,
    feedback: String,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    Stay,
    Continue,
    Leave,
    Copy(PathBuf),
}
impl Screen {
    pub fn new(notice: Notice) -> Self {
        Self {
            seen: None,
            notice,
            selected: 0,
            walkthrough: false,
            scroll: 0,
            max_scroll: std::cell::Cell::new(u16::MAX),
            feedback: String::new(),
        }
    }
    pub fn acknowledge(&self) {
        if let Some(seen) = &self.seen {
            seen.lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .insert(self.notice.recovery_copy.clone());
        }
    }
    pub fn confirm(&mut self, acknowledge: impl FnOnce() -> Result<(), String>) -> bool {
        match acknowledge() {
            Ok(()) => {
                self.acknowledge();
                true
            }
            Err(error) => {
                self.feedback = format!(
                    "Could not save acknowledgment: {error}. Try Continue again, or Esc to leave."
                );
                false
            }
        }
    }
    pub fn copy_completed(&mut self, result: Result<(), String>, confirmed: bool) {
        match result.and_then(|()| recovery_available(&self.notice.recovery_copy)) {
            Ok(()) => {
                self.feedback = if confirmed {
                    "Recovery path copied."
                } else {
                    "Copy requested; clipboard delivery is not confirmed."
                }
                .into();
            }
            Err(error) => self.feedback = format!("Copy failed: {error}"),
        }
    }
    fn copy_text(&self) -> Result<String, String> {
        let text = self.notice.recovery_copy.to_str().map(str::to_owned).ok_or_else(|| "Copy failed: recovery path is not valid UTF-8; use the quoted path in the recovery instructions.".to_owned())?;
        recovery_available(&self.notice.recovery_copy)
            .map_err(|error| format!("Copy failed: {error}"))?;
        Ok(text)
    }
    pub fn event(&mut self, key: crossterm::event::KeyEvent) -> Action {
        if key.kind != KeyEventKind::Press || !key.modifiers.is_empty() {
            return Action::Stay;
        }
        self.key(key.code)
    }
    pub fn key(&mut self, code: KeyCode) -> Action {
        match code {
            KeyCode::Esc if self.walkthrough => {
                self.walkthrough = false;
                self.scroll = 0;
            }
            KeyCode::Esc => return Action::Leave,
            KeyCode::Enter if self.walkthrough => {
                self.walkthrough = false;
                self.scroll = 0;
            }
            KeyCode::Enter => match self.selected {
                0 => return Action::Continue,
                1 => {
                    self.walkthrough = true;
                    self.scroll = 0;
                }
                _ => match self.copy_text() {
                    Ok(_) => return Action::Copy(self.notice.recovery_copy.clone()),
                    Err(error) => {
                        self.feedback = error;
                    }
                },
            },
            KeyCode::Down if !self.walkthrough => self.selected = (self.selected + 1) % 3,
            KeyCode::Up if !self.walkthrough => self.selected = (self.selected + 2) % 3,
            KeyCode::Down => self.scroll = self.scroll.saturating_add(1).min(self.max_scroll.get()),
            KeyCode::Up => self.scroll = self.scroll.saturating_sub(1),
            KeyCode::PageDown => {
                self.scroll = self.scroll.saturating_add(8).min(self.max_scroll.get())
            }
            KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(8),
            KeyCode::Home => self.scroll = 0,
            _ => (),
        }
        Action::Stay
    }
    pub fn render(&self, area: Rect, buffer: &mut Buffer) {
        let block = Block::bordered().title("Saved data upgraded");
        let inner = block.inner(area);
        block.render(area, buffer);
        let footer = if self.walkthrough {
            "1. Back to choices (recommended) · Enter / Esc\nUp/Down/PgUp/PgDn: read every step · Home: top".to_owned()
        } else {
            [
                "Continue (recommended)",
                "Show how to go back",
                "Copy the recovery path",
            ]
            .iter()
            .enumerate()
            .map(|(i, s)| {
                format!(
                    "{} {}. {s}",
                    if self.selected == i {
                        "> selected"
                    } else {
                        "          "
                    },
                    i + 1
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
                + "\nUp/Down: choose · Enter: selected choice\nEsc: leave without starting work\nPgUp/PgDn: read full path · Home: top"
        };
        let footer = Paragraph::new(footer).wrap(Wrap { trim: false });
        let height = (footer.line_count(inner.width) as u16).min(inner.height);
        let body = Rect {
            height: inner.height.saturating_sub(height),
            ..inner
        };
        let headline = self.notice.text.lines().next().unwrap_or_default();
        let text = if self.notice.recovery_copy.as_os_str().is_empty() {
            let facts = if self.walkthrough {
                self.notice.text.as_str()
            } else {
                headline
            };
            if self.feedback.is_empty() {
                facts.to_owned()
            } else {
                format!("{}\n\n{facts}", self.feedback)
            }
        } else if let Err(error) = recovery_available(&self.notice.recovery_copy) {
            let quoted = format!("{:?}", self.notice.recovery_copy.as_os_str());
            let summary = if headline.contains(&quoted) {
                headline.replace(&quoted, "(unavailable)")
            } else {
                "Saved data was upgraded.".into()
            };
            let steps = if self.walkthrough {
                self.notice
                    .text
                    .split_once('\n')
                    .map_or("", |(_, steps)| steps)
            } else {
                ""
            };
            let copy_status = if self.feedback.starts_with("Copy failed") {
                "Copy failed."
            } else {
                "Copy is unavailable."
            };
            format!(
                "{summary}\n\n{error} {copy_status}\nDo not attempt rollback using a missing or unverifiable file.\n{steps}"
            )
        } else if self.walkthrough {
            if self.feedback.is_empty() {
                self.notice.text.clone()
            } else {
                format!("{}\n\n{}", self.feedback, self.notice.text)
            }
        } else if self.feedback.is_empty() {
            headline.to_owned()
        } else {
            format!("{}\n\n{headline}", self.feedback)
        };
        let para = Paragraph::new(crate::markdown::sanitize(&text)).wrap(Wrap { trim: false });
        let max = para
            .line_count(body.width)
            .saturating_sub(usize::from(body.height))
            .min(usize::from(u16::MAX)) as u16;
        self.max_scroll.set(max);
        para.scroll((self.scroll.min(max), 0)).render(body, buffer);
        footer.render(
            Rect {
                y: body.y + body.height,
                height,
                ..inner
            },
            buffer,
        );
    }
}
fn terminal_copy_request(text: &str) -> Result<crate::clipboard::CopyRequest, String> {
    let request = crate::clipboard::request_copy(text, crate::clipboard::CopyTarget::Message, true)
        .map_err(|error| error.feedback().to_owned())?;
    if request.text != text {
        return Err("Terminal clipboard would change this recovery path; copied nothing. Use the quoted recovery instructions.".into());
    }
    Ok(request)
}

fn recovery_available(path: &Path) -> Result<(), String> {
    match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() => Ok(()),
        Ok(_) => {
            Err("Recovery copy is missing: the recorded location is not a regular file.".into())
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Err("Recovery copy is missing.".into())
        }
        Err(error) => Err(format!("Recovery copy cannot be checked: {error}")),
    }
}
pub enum Input<'a> {
    Startup(&'a mut crate::terminal::TerminalGuard),
    Room(&'a mut tokio::sync::mpsc::Receiver<std::io::Result<Event>>),
}
impl Input<'_> {
    async fn next(&mut self) -> std::io::Result<Event> {
        match self {
            Self::Room(input) => input.recv().await.ok_or_else(|| {
                std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "terminal disconnected")
            })?,
            Self::Startup(guard) => loop {
                if crate::terminal::input_disconnected() {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::UnexpectedEof,
                        "terminal disconnected",
                    ));
                }
                if crossterm::event::poll(std::time::Duration::ZERO)? {
                    for event in guard.filter_event(crossterm::event::read()?) {
                        if matches!(event, Event::Key(_) | Event::Resize(..)) {
                            return Ok(event);
                        }
                    }
                }
                tokio::time::sleep(std::time::Duration::from_millis(25)).await;
            },
        }
    }
}
pub async fn show(
    screen: Option<Screen>,
    room: &dyn crate::session::RoomPort,
    terminal: &mut crate::startup::StartupTerminal,
    mut input: Input<'_>,
) -> std::io::Result<bool> {
    let Some(mut screen) = screen else {
        return Ok(true);
    };
    let mut signals = crate::event_loop::ExitSignals::install();
    loop {
        terminal.draw(|f| screen.render(f.area(), f.buffer_mut()))?;
        let event =
            tokio::select! { _=signals.wait()=>return Ok(false), event=input.next()=>event? };
        let Event::Key(key) = event else {
            continue;
        };
        if key.kind != KeyEventKind::Press {
            continue;
        }
        if key.code == KeyCode::Char('c')
            && key
                .modifiers
                .contains(crossterm::event::KeyModifiers::CONTROL)
        {
            return Ok(false);
        }
        if !key.modifiers.is_empty() {
            continue;
        }
        if key.code == KeyCode::Esc {
            if screen.event(key) == Action::Leave {
                return Ok(false);
            }
            continue;
        }
        // Fresh facts must match the frame just shown. A changed notice must be
        // displayed and receive a new keypress before the no-argument ack.
        if key.code == KeyCode::Enter {
            match room.upgrade_notice() {
                Ok(Some(notice))
                    if notice.text != screen.notice.text
                        || notice.recovery_copy != screen.notice.recovery_copy =>
                {
                    screen = Screen::new(notice);
                    continue;
                }
                Err(error) => {
                    screen.feedback = format!(
                        "Could not read upgrade notice: {error}. Try again, or Esc to leave."
                    );
                    continue;
                }
                _ => (),
            }
        }
        match screen.event(key) {
            Action::Continue => {
                if !screen.confirm(|| room.acknowledge_upgrade_notice().map_err(|e| e.to_string()))
                {
                    continue;
                }
                return Ok(true);
            }
            Action::Leave => return Ok(false),
            Action::Stay => (),
            Action::Copy(_path) => {
                let text = match screen.copy_text() {
                    Ok(text) => text,
                    Err(error) => {
                        screen.feedback = error;
                        continue;
                    }
                };

                if let Some(tool) = crate::clipboard::select_local_tool(
                    &|key| std::env::var(key).ok(),
                    std::env::consts::OS,
                ) {
                    let result = tokio::task::spawn_blocking(move || {
                        crate::clipboard::copy_with(&tool, &text, crate::clipboard::TOOL_TIMEOUT)
                    })
                    .await
                    .map_err(|error| error.to_string())
                    .and_then(|result| result);
                    if result.is_ok() {
                        // Clipboard execution is asynchronous: check again before ack.
                        match room.upgrade_notice() {
                            Ok(Some(notice))
                                if notice.text != screen.notice.text
                                    || notice.recovery_copy != screen.notice.recovery_copy =>
                            {
                                screen = Screen::new(notice);
                                continue;
                            }
                            Err(error) => {
                                screen.feedback = format!(
                                    "Path copied; could not reread notice: {error}. Try Continue again."
                                );
                                continue;
                            }
                            _ => (),
                        }
                        if let Err(error) = room.acknowledge_upgrade_notice() {
                            screen.feedback = format!(
                                "Path copied; could not save acknowledgment: {error}. Try Continue again."
                            );
                            continue;
                        }
                        screen.acknowledge();
                    }
                    screen.copy_completed(result, true);
                    continue;
                }
                let request = terminal_copy_request(&text);
                let result = match request {
                    Ok(request) => {
                        let mut stdout = std::io::stdout().lock();
                        stdout
                            .write_all(request.sequence.as_bytes())
                            .and_then(|()| stdout.flush())
                            .map_err(|error| error.to_string())
                    }
                    Err(error) => Err(error),
                };
                // OSC52 cannot confirm clipboard delivery; leave durable notice pending.
                screen.copy_completed(result, false);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn terminal_clipboard_preserves_the_exact_path() {
        let ordinary = "/session with spaces/復旧.db";
        assert_eq!(
            super::terminal_copy_request(ordinary).unwrap().text,
            ordinary
        );
        assert!(
            super::terminal_copy_request("/session/recovery-\u{1}.db").is_err(),
            "never silently strip bytes from a recovery path"
        );
    }
}
