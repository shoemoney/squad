//! Built only while open; long content is wrapped and scrollable at 80×24.
use crate::help::{
    self, HelpContext,
    bindings::{self, Action},
};
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    text::Line,
    widgets::{Block, Clear, Paragraph, Widget, Wrap},
};
#[derive(Debug)]
pub struct HelpState {
    pub context: HelpContext,
    pub filter: String,
    pub filtering: bool,
    pub selected: usize,
    pub scroll: u16,
    pub notice: Option<String>,
    pub vars: std::collections::BTreeMap<squad_protocol::parser::VariableName, u8>,
}
impl HelpState {
    pub fn new(context: HelpContext) -> Self {
        Self {
            context,
            filter: String::new(),
            filtering: false,
            selected: HelpContext::ALL
                .iter()
                .position(|c| *c == context)
                .unwrap_or(0),
            scroll: 0,
            notice: None,
            vars: Default::default(),
        }
    }
    pub fn topics(&self) -> Vec<HelpContext> {
        HelpContext::ALL
            .iter()
            .copied()
            .filter(|c| {
                let t = help::topic(*c);
                format!("{} {} {}", t.id, t.title, t.summary)
                    .to_lowercase()
                    .contains(&self.filter.to_lowercase())
            })
            .collect()
    }
    /// Pasted text goes into the topic filter, which it opens if needed.
    pub fn paste(&mut self, text: &str) {
        self.filtering = true;
        self.filter.push_str(&super::input::single_line(text));
        self.selected = 0;
        self.scroll = 0;
    }
    /// Returns true when the modal should close.
    pub fn key(&mut self, key: &KeyEvent) -> bool {
        if bindings::matches(key, Action::Escape)
            || (bindings::matches(key, Action::Help)
                && (!self.filtering || key.code == KeyCode::F(1)))
        {
            return true;
        }
        match key.code {
            _ if bindings::matches(key, Action::Filter) && !self.filtering => {
                self.filtering = true;
                self.scroll = 0;
            }
            _ if bindings::matches(key, Action::Up) => {
                self.selected = self.selected.saturating_sub(1);
                self.scroll = self.scroll.saturating_sub(1);
            }
            _ if bindings::matches(key, Action::Down) => {
                self.selected = (self.selected + 1).min(self.topics().len().saturating_sub(1));
                self.scroll = self.scroll.saturating_add(1);
            }
            _ if bindings::matches(key, Action::PageUp) => {
                self.scroll = self.scroll.saturating_sub(10)
            }
            _ if bindings::matches(key, Action::PageDown) => {
                self.scroll = self.scroll.saturating_add(10)
            }
            _ if bindings::matches(key, Action::Enter) => {
                if let Some(ctx) = self.topics().get(self.selected) {
                    self.context = *ctx;
                }
                self.scroll = 0;
                self.filtering = false;
            }
            KeyCode::Backspace if self.filtering => {
                self.filter.pop();
                self.selected = 0;
                self.scroll = 0;
            }
            KeyCode::Char(c) if self.filtering => {
                self.filter.push(c);
                self.selected = 0;
                self.scroll = 0;
            }
            _ => {}
        }
        false
    }
}
pub fn render(state: &HelpState, area: Rect, buf: &mut Buffer) {
    if area.width < 80 || area.height < 24 {
        return;
    }
    let modal = Rect::new(
        area.x + (area.width - area.width.min(100)) / 2,
        area.y + 1,
        area.width.min(100),
        area.height - 2,
    );
    Clear.render(modal, buf);
    let block = Block::bordered()
        .title(if state.filtering {
            " Help · Esc / F1 close "
        } else {
            " Help · Esc / ? / F1 close "
        })
        .title_bottom(" / filter · Up/Down select/scroll · PgUp/PgDn scroll · Enter open ");
    let inner = block.inner(modal);
    block.render(modal, buf);
    let t = help::topic(state.context);
    let mut lines = vec![
        Line::raw(t.title),
        Line::raw(t.summary),
        Line::raw(""),
        Line::raw("Keys"),
    ];
    for (k, d) in t.keys {
        lines.push(Line::raw(format!("{k}: {d}")));
    }
    if let Some(notice) = &state.notice {
        lines.extend(notice.lines().map(|line| Line::raw(line.to_owned())));
    }
    lines.push(Line::raw("Commands"));
    for (k, d) in t.commands {
        // Ratatui Line removes embedded newlines; preserve command separators.
        let display = format!("{k}: {d}");
        lines.extend(display.lines().map(|line| Line::raw(line.to_owned())));
    }
    for tip in t.tips {
        lines.push(Line::raw(format!("Tip: {tip}")));
    }
    lines.extend(
        help::reference(state.context, &state.vars)
            .lines()
            .map(|line| Line::raw(line.to_owned())),
    );
    lines.push(Line::raw("Global keys"));
    for b in bindings::BINDINGS.iter().filter(|b| {
        matches!(
            b.action,
            Action::Help
                | Action::Escape
                | Action::PageUp
                | Action::PageDown
                | Action::End
                | Action::Focus
                | Action::Participants
                | Action::Detail
                | Action::Grid
                | Action::Trace
                | Action::Debug
                | Action::Search
                | Action::Copy
                | Action::Quit
        )
    }) {
        lines.push(Line::raw(format!("{}: {}", b.key, b.description)));
    }
    let index_height = inner.height.min(6);
    let content_area = Rect {
        height: inner.height.saturating_sub(index_height),
        ..inner
    };
    let index_area = Rect::new(inner.x, content_area.bottom(), inner.width, index_height);
    let paragraph = Paragraph::new(lines).wrap(Wrap { trim: false });
    let max = paragraph
        .line_count(content_area.width)
        .saturating_sub(usize::from(content_area.height));
    paragraph
        .scroll((state.scroll.min(max.min(u16::MAX as usize) as u16), 0))
        .render(content_area, buf);
    let mut index = vec![Line::raw(format!(
        "All topics · / filter: {}",
        state.filter
    ))];
    let topics = state.topics();
    let visible = usize::from(index_height.saturating_sub(1));
    let start = state.selected.saturating_sub(visible.saturating_sub(1));
    for (i, c) in topics.iter().enumerate().skip(start).take(visible) {
        index.push(Line::raw(format!(
            "{} {}",
            if i == state.selected { ">" } else { " " },
            help::topic(*c).title
        )));
    }
    if topics.is_empty() {
        index.push(Line::raw("No topics match. Backspace edits the filter."));
    }
    Paragraph::new(index).render(index_area, buf);
}
