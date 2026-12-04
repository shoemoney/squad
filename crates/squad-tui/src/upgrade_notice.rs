//! First-screen recovery disclosure, consumed locally before model work is offered.
use crossterm::event::{Event, KeyCode, KeyEventKind};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{Block, Paragraph, Widget, Wrap},
};
use std::{collections::BTreeSet, io::Write, path::PathBuf};

#[derive(Clone, Debug)]
pub struct Notice {
    pub recovery_copy: PathBuf,
    pub text: String,
}
#[derive(Default)]
pub struct Presentations(BTreeSet<PathBuf>);
impl Presentations {
    pub fn take(&mut self, notice: Option<Notice>) -> Option<Screen> {
        notice
            .filter(|n| self.0.insert(n.recovery_copy.clone()))
            .map(Screen::new)
    }
}
pub struct Screen {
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
            notice,
            selected: 0,
            walkthrough: false,
            scroll: 0,
            max_scroll: std::cell::Cell::new(u16::MAX),
            feedback: String::new(),
        }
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
                _ => return Action::Copy(self.notice.recovery_copy.clone()),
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
        let text = if self.walkthrough {
            self.notice.text.clone()
        } else {
            self.notice
                .text
                .lines()
                .next()
                .unwrap_or_default()
                .to_owned()
                + "\n\n"
                + &self.feedback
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
        match screen.key(key.code) {
            Action::Continue => return Ok(true),
            Action::Leave => return Ok(false),
            Action::Stay => (),
            Action::Copy(path) => {
                if let Some(tool) = crate::clipboard::select_local_tool(
                    &|key| std::env::var(key).ok(),
                    std::env::consts::OS,
                ) {
                    let text = path.to_string_lossy().into_owned();
                    screen.feedback = match tokio::task::spawn_blocking(move || {
                        crate::clipboard::copy_with(&tool, &text, crate::clipboard::TOOL_TIMEOUT)
                    })
                    .await
                    {
                        Ok(Ok(())) => "Recovery path copied.".into(),
                        _ => "Copy failed. The full recovery path remains above.".into(),
                    };
                    continue;
                }
                let request = crate::clipboard::request_copy(
                    &path.to_string_lossy(),
                    crate::clipboard::CopyTarget::Message,
                    true,
                );
                screen.feedback = match request {
                    Ok(request) => {
                        let mut stdout = std::io::stdout().lock();
                        match stdout
                            .write_all(request.sequence.as_bytes())
                            .and_then(|()| stdout.flush())
                        {
                            Ok(()) => "Copy requested; clipboard delivery is not confirmed.".into(),
                            Err(_) => "Copy failed. The full recovery path remains above.".into(),
                        }
                    }
                    Err(_) => "Copy unavailable. The full recovery path remains above.".into(),
                };
            }
        }
    }
}
