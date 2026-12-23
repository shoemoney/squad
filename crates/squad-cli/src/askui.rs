//! Ask me first: the Squad Leader's questions before the combine, one per page, then a review.
//! A plain state machine like the rest of the app: keys in, an `Act` out, `draw` into a buffer.
use crate::{
    ask::{Answer, CUSTOM_CHARS, Question},
    money::{Cost, Quote},
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};
use squad_ui::{frame::frame, text, theme::Theme};
use std::time::Duration;

/// Start of the engine's reason when the user dropped the combine at the questions.
pub const CANCELLED: &str = "Cancelled before the combine";

/// True when the price covers the question call too: it then has a line of its own. Without one
/// the engine fell back to a plain combine.
pub fn has_question_line(quote: &Quote) -> bool {
    quote
        .lines
        .iter()
        .any(|l| l.label == crate::ask::QUOTE_LABEL)
}

/// Where asking stands.
#[derive(Debug, Default)]
pub enum Phase {
    #[default]
    Off,
    /// Approved, but the price showed no question call: nothing changes on screen unless the
    /// engine says it is asking after all.
    Expected,
    /// The leader is finding where the writers disagreed.
    Finding {
        since: Duration,
        note: Option<String>,
    },
    /// Questions are waiting for the user.
    Waiting(Box<AskView>),
    /// The answers are sent and the combine has not started yet.
    Sent,
}

#[derive(Debug, Default)]
pub struct Ask {
    /// The last combine price was asked for with questions.
    pub requested: bool,
    pub phase: Phase,
    /// What the question call cost: stage `ask` in run.json.
    pub cost: Option<Cost>,
    /// The questions arrived while another screen was open; they open when it is left.
    pub pending_open: bool,
    /// Time the combine from when it starts, not from when its price was approved.
    pub restart_clock: bool,
    /// Cancelled mid-call: the cost of that call is still to arrive.
    pub cost_due: bool,
}

impl Ask {
    /// The combine is approved and waits on the questions.
    pub fn active(&self) -> bool {
        matches!(
            self.phase,
            Phase::Finding { .. } | Phase::Waiting(_) | Phase::Sent
        )
    }

    pub fn view(&self) -> Option<&AskView> {
        match &self.phase {
            Phase::Waiting(view) => Some(view),
            _ => None,
        }
    }

    /// The engine may still be running the question call.
    pub fn listening(&self) -> bool {
        matches!(self.phase, Phase::Expected | Phase::Finding { .. })
    }
}

/// What a key on the question screens asks the app to do.
#[derive(Debug, PartialEq, Eq)]
pub enum AskAct {
    None,
    /// Back to the results; nothing is lost.
    StepOut,
    Send(Vec<Answer>),
}

#[derive(Debug)]
pub struct AskView {
    pub questions: Vec<Question>,
    /// How many writers' plans were read.
    writers: usize,
    answers: Vec<Option<Answer>>,
    /// Typed text per question, kept while the user moves around.
    drafts: Vec<String>,
    /// The question on screen; `questions.len()` is the review page.
    page: usize,
    selected: usize,
    /// Cursor (byte) in the draft while typing.
    typing: Option<usize>,
    empty_typed: bool,
    /// This question was opened from the review page, so confirming goes back there.
    from_review: bool,
    scroll: usize,
    /// The last frame had no room for the question, so keys must not answer it.
    cramped: bool,
}

impl AskView {
    pub fn new(questions: Vec<Question>, writers: usize) -> Self {
        let n = questions.len();
        Self {
            questions,
            writers,
            answers: vec![None; n],
            drafts: vec![String::new(); n],
            page: 0,
            selected: 0,
            typing: None,
            empty_typed: false,
            from_review: false,
            scroll: 0,
            cramped: false,
        }
    }

    pub fn answered(&self) -> usize {
        self.answers.iter().flatten().count()
    }

    fn on_review(&self) -> bool {
        self.page >= self.questions.len()
    }

    /// Options, then "Something else", then "Let the Squad Leader decide".
    fn rows(&self) -> usize {
        self.questions[self.page].options.len() + 2
    }

    fn go(&mut self, page: usize) {
        self.page = page;
        self.scroll = 0;
        self.typing = None;
        let Some(q) = self.questions.get(page) else {
            return;
        };
        let options = q.options.len();
        self.selected = match self.answers[page] {
            Some(Answer::Option { index }) => index,
            Some(Answer::Custom { .. }) => options,
            Some(Answer::Leader) => options + 1,
            None => 0,
        };
    }

    fn confirm(&mut self, answer: Answer) {
        self.answers[self.page] = Some(answer);
        let next = if std::mem::take(&mut self.from_review) {
            self.questions.len()
        } else {
            self.page + 1
        };
        self.go(next);
    }

    pub fn key(&mut self, key: KeyEvent) -> AskAct {
        if self.cramped {
            return match key.code {
                KeyCode::Esc => AskAct::StepOut,
                _ => AskAct::None,
            };
        }
        if self.typing.is_some() {
            self.key_typing(key);
            return AskAct::None;
        }
        if self.on_review() {
            return self.key_review(key);
        }
        let options = self.questions[self.page].options.len();
        match key.code {
            KeyCode::Up => {
                self.selected = (self.selected + self.rows() - 1) % self.rows();
                self.scroll = 0;
            }
            KeyCode::Down => {
                self.selected = (self.selected + 1) % self.rows();
                self.scroll = 0;
            }
            KeyCode::Char(d @ '1'..='9') => {
                let n = usize::from(d as u8 - b'1');
                if n < self.rows() {
                    self.selected = n;
                    self.scroll = 0;
                }
            }
            KeyCode::Enter => {
                if self.selected < options {
                    self.confirm(Answer::Option {
                        index: self.selected,
                    });
                } else if self.selected == options {
                    self.typing = Some(self.drafts[self.page].len());
                    self.empty_typed = false;
                } else {
                    self.confirm(Answer::Leader);
                }
            }
            KeyCode::Left if self.page > 0 => {
                self.from_review = false;
                self.go(self.page - 1);
            }
            KeyCode::Char('a') => {
                for answer in &mut self.answers {
                    answer.get_or_insert(Answer::Option { index: 0 });
                }
                self.from_review = false;
                self.go(self.questions.len());
            }
            KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(3),
            KeyCode::PageDown => self.scroll += 3,
            KeyCode::Esc => return AskAct::StepOut,
            _ => {}
        }
        AskAct::None
    }

    fn key_review(&mut self, key: KeyEvent) -> AskAct {
        let n = self.questions.len();
        match key.code {
            KeyCode::Enter => {
                return AskAct::Send(
                    self.answers
                        .iter()
                        .map(|a| a.clone().unwrap_or(Answer::Leader))
                        .collect(),
                );
            }
            KeyCode::Left => self.go(n - 1),
            KeyCode::Char(d @ '1'..='9') => {
                let at = usize::from(d as u8 - b'1');
                if at < n {
                    self.from_review = true;
                    self.go(at);
                }
            }
            KeyCode::Up => self.scroll = self.scroll.saturating_sub(1),
            KeyCode::Down => self.scroll += 1,
            KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(8),
            KeyCode::PageDown => self.scroll += 8,
            KeyCode::Esc => return AskAct::StepOut,
            _ => {}
        }
        AskAct::None
    }

    fn key_typing(&mut self, key: KeyEvent) {
        let Some(mut cursor) = self.typing else {
            return;
        };
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let draft = &mut self.drafts[self.page];
        let before = text::boundaries(&draft[..cursor]).into_iter().rev().nth(1);
        let after = text::boundaries(&draft[cursor..]).get(1).copied();
        match key.code {
            KeyCode::Esc => {
                self.typing = None;
                return;
            }
            KeyCode::Enter => {
                let text = draft.trim().to_owned();
                if text.is_empty() {
                    self.empty_typed = true;
                } else {
                    self.confirm(Answer::Custom { text });
                }
                return;
            }
            KeyCode::Char('u') if ctrl => {
                draft.clear();
                cursor = 0;
            }
            KeyCode::Char(c) if !ctrl && !c.is_control() => {
                if draft.chars().count() < CUSTOM_CHARS {
                    draft.insert(cursor, c);
                    cursor += c.len_utf8();
                }
            }
            KeyCode::Backspace => {
                if let Some(at) = before {
                    draft.replace_range(at..cursor, "");
                    cursor = at;
                }
            }
            KeyCode::Delete => {
                if let Some(len) = after {
                    draft.replace_range(cursor..cursor + len, "");
                }
            }
            KeyCode::Left => cursor = before.unwrap_or(cursor),
            KeyCode::Right => cursor += after.unwrap_or(0),
            KeyCode::Home => cursor = 0,
            KeyCode::End => cursor = draft.len(),
            _ => {}
        }
        self.typing = Some(cursor);
    }

    /// Pasted text goes into the typed answer as one line, up to the limit.
    pub fn paste(&mut self, pasted: &str) {
        let Some(cursor) = self.typing else { return };
        let draft = &mut self.drafts[self.page];
        let room = CUSTOM_CHARS.saturating_sub(draft.chars().count());
        let clean: String = pasted
            .replace("\r\n", " ")
            .chars()
            .map(|c| {
                if matches!(c, '\n' | '\r' | '\t') {
                    ' '
                } else {
                    c
                }
            })
            .filter(|c| !c.is_control())
            .take(room)
            .collect();
        draft.insert_str(cursor, &clean);
        self.typing = Some(cursor + clean.len());
    }

    // ---- drawing ----

    pub fn draw(&mut self, theme: &Theme, area: Rect, buf: &mut Buffer) {
        let keys: &[(&str, &str)] = if self.typing.is_some() {
            &[
                ("Enter", "Save"),
                ("Esc", "Back to the choices"),
                ("Ctrl+U", "Clear"),
            ]
        } else if self.on_review() {
            &[
                ("Enter", "Combine"),
                ("←", "Change one"),
                ("↑/↓", "Scroll"),
                ("Esc", "Step out"),
            ]
        } else {
            &[
                ("Enter", "Choose"),
                ("↑/↓", "Move"),
                ("←", "Back"),
                ("a", "All recommended"),
                ("PgDn", "More"),
                ("Esc", "Step out"),
            ]
        };
        let body = frame(
            theme,
            area,
            buf,
            "Squad · Your call before the combine",
            keys,
        );
        // A question page needs its count, two rows of the question and a choice.
        let least = if self.on_review() { 3 } else { 4 };
        self.cramped = body.height < least || body.width < 8;
        if self.cramped {
            Paragraph::new("Make the window taller to answer. Esc steps out.")
                .wrap(ratatui::widgets::Wrap { trim: true })
                .render(body, buf);
            return;
        }
        if let Some(cursor) = self.typing {
            self.draw_typing(theme, body, buf, cursor);
        } else if self.on_review() {
            self.draw_review(theme, body, buf);
        } else {
            self.draw_question(theme, body, buf);
        }
    }

    fn progress(&self) -> String {
        format!("Question {} of {}", self.page + 1, self.questions.len())
    }

    /// The choices as drawn rows, each option on one row, or two when `tall` and it needs them.
    /// Also says whether the highlighted label had to be cut.
    fn choice_rows(&self, theme: &Theme, width: usize, tall: bool) -> (Vec<Line<'static>>, bool) {
        let q = &self.questions[self.page];
        let mut out = Vec::new();
        let mut cut = false;
        for i in 0..self.rows() {
            let on = i == self.selected;
            let lead = format!("{} {}  ", if on { "▸" } else { " " }, i + 1);
            let room = width.saturating_sub(text::display_width(&lead)).max(1);
            let rows = if let Some(option) = q.options.get(i) {
                let mut meta = Vec::new();
                if i == 0 {
                    meta.push("(recommended)".to_owned());
                }
                if option.votes > 0 {
                    meta.push(format!(
                        "{} of {} writers",
                        option.votes.min(self.writers),
                        self.writers
                    ));
                }
                let rows = option_rows(&option.label, &meta.join(" · "), room, tall);
                cut |= on && rows.iter().any(|r| r.contains('…'));
                rows
            } else if i == q.options.len() {
                let label = match &self.answers[self.page] {
                    Some(Answer::Custom { text }) => format!("Something else: {text}"),
                    _ => "Something else (type it)".to_owned(),
                };
                vec![cut_to(&label, room)]
            } else {
                vec![cut_to("Let the Squad Leader decide", room)]
            };
            let style = if on { theme.selected() } else { theme.body() };
            let indent = " ".repeat(text::display_width(&lead));
            for (n, row) in rows.into_iter().enumerate() {
                let mut line = format!("{}{row}", if n == 0 { &lead } else { &indent });
                if on {
                    line.push_str(&" ".repeat(width.saturating_sub(text::display_width(&line))));
                }
                out.push(Line::styled(line, style));
            }
        }
        (out, cut)
    }

    fn draw_question(&mut self, theme: &Theme, body: Rect, buf: &mut Buffer) {
        let width = usize::from(body.width);
        let height = usize::from(body.height);
        let (mut choices, mut cut) = self.choice_rows(theme, width, true);
        // A short screen keeps every choice by giving each one row.
        if choices.len() + 5 > height {
            (choices, cut) = self.choice_rows(theme, width, false);
        }
        let q = &self.questions[self.page];
        let mut detail: Vec<Line<'static>> = Vec::new();
        push(&mut detail, &q.question, width, theme.chrome());
        detail.push(Line::raw(""));
        let why = (!q.why_first.is_empty()).then_some(q.why_first.as_str());
        if let Some(option) = q.options.get(self.selected) {
            if cut {
                push(&mut detail, &option.label, width, theme.body());
            }
            if !option.means.is_empty() {
                push(
                    &mut detail,
                    &format!("What it means: {}", option.means),
                    width,
                    theme.body(),
                );
            }
            if let Some(why) = why {
                let head = if self.selected == 0 {
                    "Why the leader recommends it"
                } else {
                    "Why the leader recommends 1"
                };
                push(
                    &mut detail,
                    &format!("{head}: {why}"),
                    width,
                    theme.quiet_chrome(),
                );
            }
        } else if self.selected == q.options.len() {
            push(
                &mut detail,
                &format!("Write your own answer, up to {CUSTOM_CHARS} characters."),
                width,
                theme.body(),
            );
        } else {
            push(
                &mut detail,
                "The Squad Leader settles this one from the plans.",
                width,
                theme.body(),
            );
        }
        // The question keeps two rows; the choices scroll around the highlighted one.
        let choices_h = (choices.len() as u16).min(body.height - 3);
        let top = body.bottom() - choices_h;
        let hidden = choices.len() - usize::from(choices_h);
        let on = choices
            .iter()
            .rposition(|l| l.style == theme.selected())
            .unwrap_or(0);
        let from = (on + 1).saturating_sub(usize::from(choices_h)).min(hidden);
        // A blank row separates details and choices when there is room for one.
        let gap = u16::from(top > body.y + 3);
        let view = Rect::new(body.x, body.y + 1, body.width, top - body.y - 1 - gap);
        let max = detail.len().saturating_sub(usize::from(view.height));
        self.scroll = self.scroll.min(max);
        let mut head = self.progress();
        if max > 0 {
            head.push_str(match (self.scroll, self.scroll < max) {
                (0, _) => " · PgDn: read more ↓",
                (_, true) => " · PgUp/PgDn: read more ↑↓",
                _ => " · PgUp: back to the top ↑",
            });
        }
        if hidden > 0 {
            head.push_str(" · ↑/↓: more choices");
        }
        row(
            buf,
            body,
            body.y,
            Line::styled(cut_to(&head, width), theme.accent()),
        );
        for (y, line) in detail
            .into_iter()
            .skip(self.scroll)
            .take(usize::from(view.height))
            .enumerate()
        {
            row(buf, body, view.y + y as u16, line);
        }
        for (y, line) in choices
            .into_iter()
            .skip(from)
            .take(usize::from(choices_h))
            .enumerate()
        {
            row(buf, body, top + y as u16, line);
        }
    }

    fn draw_typing(&self, theme: &Theme, body: Rect, buf: &mut Buffer, cursor: usize) {
        let width = usize::from(body.width);
        let draft = &self.drafts[self.page];
        row(
            buf,
            body,
            body.y,
            Line::styled(
                format!("{} · your own answer", self.progress()),
                theme.accent(),
            ),
        );
        let mut question = Vec::new();
        push(
            &mut question,
            &self.questions[self.page].question,
            width,
            theme.chrome(),
        );
        // The box keeps at least three lines of text; the question gives way to it.
        let question_h = (question.len() as u16).min(body.height.saturating_sub(8).max(1));
        for (y, line) in question
            .into_iter()
            .take(usize::from(question_h))
            .enumerate()
        {
            row(buf, body, body.y + 1 + y as u16, line);
        }
        let top = body.y + 1 + question_h;
        let box_h = body.bottom().saturating_sub(top + 1).min(12);
        let rect = Rect::new(body.x, top, body.width, box_h);
        let block = theme.panel_focused("Type your answer");
        let inner = block.inner(rect);
        block.render(rect, buf);
        if inner.height > 0 && inner.width > 1 {
            let rows = text::wrap(draft, usize::from(inner.width));
            let (at_row, _) = text::cursor_position(&rows, cursor);
            let from = (at_row + 1).saturating_sub(usize::from(inner.height));
            for (y, visual) in rows
                .iter()
                .skip(from)
                .take(usize::from(inner.height))
                .enumerate()
            {
                let mut spans = Vec::new();
                for cell in &visual.cells {
                    let style = if cell.source.start == cursor {
                        theme.body().add_modifier(Modifier::REVERSED)
                    } else {
                        theme.body()
                    };
                    spans.push(Span::styled(cell.display.clone(), style));
                }
                if from + y == at_row && cursor >= visual.source_end {
                    spans.push(Span::styled("▏", theme.accent()));
                }
                row(buf, inner, inner.y + y as u16, Line::from(spans));
            }
        }
        let count = format!("{} of {CUSTOM_CHARS} characters", draft.chars().count());
        let (note, style) = if self.empty_typed && draft.trim().is_empty() {
            (
                "Type something first, or press Esc.".to_owned(),
                theme.warning(),
            )
        } else {
            (count, theme.quiet_chrome())
        };
        if top + box_h < body.bottom() {
            row(buf, body, top + box_h, Line::styled(note, style));
        }
    }

    fn draw_review(&mut self, theme: &Theme, body: Rect, buf: &mut Buffer) {
        let width = usize::from(body.width);
        let n = self.questions.len();
        let jump = if n > 1 {
            format!("1-{n}")
        } else {
            "1".to_owned()
        };
        let mut choices = vec![Line::styled(
            cut_to("▸ [Enter] Combine with these answers (recommended)", width),
            theme.selected(),
        )];
        choices.push(Line::raw(cut_to(
            &format!("  [←]     Go back and change one (or press {jump})"),
            width,
        )));
        choices.push(Line::raw(cut_to(
            "  [Esc]   Step out; your answers are kept",
            width,
        )));
        let mut list = Vec::new();
        for (i, q) in self.questions.iter().enumerate() {
            list.push(Line::styled(
                cut_to(&format!("{}. {}", i + 1, q.question), width),
                theme.quiet_chrome(),
            ));
            let answer = match &self.answers[i] {
                Some(Answer::Option { index }) => q
                    .options
                    .get(*index)
                    .map_or_else(String::new, |o| o.label.clone()),
                Some(Answer::Custom { text }) => format!("\"{text}\""),
                _ => "The Squad Leader decides".to_owned(),
            };
            let rows = wrap(&answer, width.saturating_sub(5).max(1));
            for (n, line) in rows.into_iter().enumerate() {
                let mark = if n == 0 { "→" } else { " " };
                list.push(Line::styled(format!("   {mark} {line}"), theme.chrome()));
            }
        }
        row(
            buf,
            body,
            body.y,
            Line::styled("Review your answers", theme.accent()),
        );
        let choices_h = (choices.len() as u16).min(body.height - 1);
        let top = body.bottom() - choices_h;
        let view_h = usize::from(top.saturating_sub(body.y + 2));
        let max = list.len().saturating_sub(view_h);
        self.scroll = self.scroll.min(max);
        for (y, line) in list.into_iter().skip(self.scroll).take(view_h).enumerate() {
            row(buf, body, body.y + 1 + y as u16, line);
        }
        if max > 0 && top > body.y + 1 {
            let hint = if self.scroll < max {
                "↓ scrolls to the rest"
            } else {
                "↑ scrolls back"
            };
            row(buf, body, top - 1, Line::styled(hint, theme.quiet_chrome()));
        }
        for (y, line) in choices.into_iter().take(usize::from(choices_h)).enumerate() {
            row(buf, body, top + y as u16, line);
        }
    }
}

fn row(buf: &mut Buffer, body: Rect, y: u16, line: Line<'static>) {
    if y < body.bottom() {
        Paragraph::new(line).render(Rect::new(body.x, y, body.width, 1), buf);
    }
}

fn push(out: &mut Vec<Line<'static>>, text: &str, width: usize, style: Style) {
    out.extend(
        wrap(text, width)
            .into_iter()
            .map(|l| Line::styled(l, style)),
    );
}

/// Word wrap by screen columns; a word wider than the line (or unspaced CJK) is split.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut rows = vec![String::new()];
    let mut used = 0;
    for word in text.split_whitespace() {
        let w = text::display_width(word);
        if used > 0 && used + 1 + w <= width {
            used += 1 + w;
            let last = rows.last_mut().expect("one row");
            last.push(' ');
            last.push_str(word);
            continue;
        }
        // Text without spaces fills the row it is on before it starts a new one.
        if used > 0 && used + 2 <= width && !word.is_ascii() && w > width {
            rows.last_mut().expect("one row").push(' ');
            used += 1;
        } else if used > 0 {
            rows.push(String::new());
            used = 0;
        }
        for g in graphemes(word) {
            let gw = text::display_width(g);
            if used > 0 && used + gw > width {
                rows.push(String::new());
                used = 0;
            }
            rows.last_mut().expect("one row").push_str(g);
            used += gw;
        }
    }
    rows
}

fn graphemes(text: &str) -> impl Iterator<Item = &str> {
    let at = text::boundaries(text);
    (1..at.len()).map(move |i| &text[at[i - 1]..at[i]])
}

/// `text` on one line of `width` columns, ending in `…` when cut.
fn cut_to(text: &str, width: usize) -> String {
    if text::display_width(text) <= width {
        return text.to_owned();
    }
    let mut out = String::new();
    let mut used = 1;
    for g in graphemes(text) {
        used += text::display_width(g);
        if used > width {
            break;
        }
        out.push_str(g);
    }
    out.push('…');
    out
}

/// An option's label with what is known about it, on one row or two. The label is cut before
/// `meta` is.
fn option_rows(label: &str, meta: &str, room: usize, tall: bool) -> Vec<String> {
    let tail = if meta.is_empty() {
        String::new()
    } else if meta.starts_with('(') {
        format!(" {meta}")
    } else {
        format!(" · {meta}")
    };
    let tail_w = text::display_width(&tail);
    if text::display_width(label) + tail_w <= room {
        return vec![format!("{label}{tail}")];
    }
    if !tall {
        // Short of rows: "(recommended)" stays, the vote count gives way.
        let tail = if meta.starts_with("(recommended)") {
            " (recommended)"
        } else {
            ""
        };
        let keep = room.saturating_sub(tail.len()).max(1);
        return vec![format!("{}{tail}", cut_to(label, keep))];
    }
    let mut rows = wrap(label, room);
    if rows.len() > 2 {
        let rest = rows.split_off(1).join(" ");
        rows.push(cut_to(&rest, room));
    }
    if rows.len() == 1 {
        rows.push(cut_to(meta, room));
    } else {
        let keep = room.saturating_sub(tail_w);
        if keep >= 8 {
            rows[1] = format!("{}{tail}", cut_to(&rows[1], keep));
        } else {
            rows.push(cut_to(meta, room));
        }
    }
    rows
}
