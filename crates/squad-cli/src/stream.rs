//! Everything a member's screen shows live: the exact prompt that was sent, then the
//! model's reasoning and answer as they stream in.
//!
//! The text is stored whole. Drawing never walks it: each text keeps its wrapped rows
//! (finished lines are wrapped once and kept, only the unfinished last line is wrapped
//! again), so a frame costs the rows on screen, however long the streams grow.
use ratatui::{
    style::Style,
    text::{Line, Span},
};
use squad_ui::text::display_width;
use std::{cell::Cell, ops::Range};

/// Live counts of one call, kept for the status line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub chars: usize,
    pub thinking_chars: usize,
}

/// A growing text with an incrementally maintained word wrap.
#[derive(Clone, Debug, Default)]
pub struct StreamText {
    text: String,
    /// Bytes searched, wrapped or copied for display (cumulative diagnostics).
    work_bytes: Cell<usize>,
    width: usize,
    /// Wrapped rows of every finished line (a line ends at `\n`).
    rows: Vec<Range<usize>>,
    /// Where the unfinished last line starts.
    scanned: usize,
    /// Wrapped rows of the unfinished last line, rebuilt on each layout.
    tail: Vec<Range<usize>>,
}

impl StreamText {
    pub fn new(text: &str) -> Self {
        let mut s = Self::default();
        s.push(text);
        s
    }
    pub fn push(&mut self, more: &str) {
        self.text.push_str(more);
    }
    pub fn as_str(&self) -> &str {
        &self.text
    }
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// Bring the wrapped rows up to date for `width`; returns the number of rows.
    pub fn layout(&mut self, width: usize) -> usize {
        let width = width.max(1);
        if width != self.width {
            self.width = width;
            self.rows.clear();
            self.scanned = 0;
        }
        self.work_bytes
            .set(self.work_bytes.get() + self.text.len() - self.scanned);
        while let Some(offset) = self.text[self.scanned..].find('\n') {
            let end = self.scanned + offset;
            self.work_bytes
                .set(self.work_bytes.get() + end - self.scanned);
            wrap_line(&self.text, self.scanned..end, width, &mut self.rows);
            self.scanned = end + 1;
        }
        self.tail.clear();
        if self.scanned < self.text.len() {
            self.work_bytes
                .set(self.work_bytes.get() + self.text.len() - self.scanned);
            wrap_line(
                &self.text,
                self.scanned..self.text.len(),
                width,
                &mut self.tail,
            );
        }
        self.rows.len() + self.tail.len()
    }

    /// One wrapped row, as it should be drawn. Only valid after `layout`.
    fn row(&self, index: usize) -> String {
        let range = self
            .rows
            .get(index)
            .or_else(|| self.tail.get(index - self.rows.len()))
            .cloned()
            .unwrap_or(0..0);
        self.work_bytes.set(self.work_bytes.get() + range.len());
        self.text[range]
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect()
    }
}

fn char_width(c: char) -> usize {
    if c.is_ascii() {
        1
    } else {
        display_width(c.encode_utf8(&mut [0; 4])).max(1)
    }
}

/// Greedy word wrap of one line into byte ranges of `text`; a line with no spaces to
/// break at is cut at the edge.
fn wrap_line(text: &str, line: Range<usize>, width: usize, out: &mut Vec<Range<usize>>) {
    let end = if text[line.clone()].ends_with('\r') {
        line.end - 1
    } else {
        line.end
    };
    if line.start >= end {
        out.push(line.start..line.start);
        return;
    }
    let mut row_start = line.start;
    let mut col = 0;
    let mut last_space: Option<usize> = None;
    for (i, c) in text[line.start..end].char_indices() {
        let i = line.start + i;
        let w = char_width(c);
        if col + w > width && col > 0 {
            match last_space.filter(|s| *s > row_start) {
                Some(space) => {
                    out.push(row_start..space);
                    row_start = space + 1;
                }
                None => {
                    out.push(row_start..i);
                    row_start = i;
                }
            }
            col = text[row_start..i].chars().map(char_width).sum();
            last_space = text[row_start..i].rfind(' ').map(|p| row_start + p);
        }
        if c == ' ' {
            last_space = Some(i);
        }
        col += w;
    }
    out.push(row_start..end);
}

/// One thing sent to a model and what came back, in the order it happened.
#[derive(Clone, Debug)]
pub struct Segment {
    /// "Writing the PRD", "Format repair", "Retry"…
    pub label: String,
    pub model: String,
    pub system: Option<StreamText>,
    pub user: StreamText,
    /// "Sent to <model> at 16:05. Only this prompt…" and the idea's first line.
    pub header: StreamText,
    /// First line of the idea this call was for ("" when the message has none).
    pub idea_line: String,
    pub thinking: StreamText,
    pub answer: StreamText,
    /// How the call ended, when it ended badly or with a warning: (is_error, text).
    pub note: Option<(bool, StreamText)>,
}

#[derive(Clone, Debug, Default)]
pub struct Transcript {
    pub segments: Vec<Segment>,
}
impl Transcript {
    /// Cumulative bytes searched, wrapped and copied by transcript rendering.
    /// This measures work independently of CPU speed or scheduler delays.
    pub fn render_work_bytes(&self) -> usize {
        self.segments
            .iter()
            .map(|s| {
                [&s.header, &s.user, &s.thinking, &s.answer]
                    .into_iter()
                    .chain(s.system.iter())
                    .chain(s.note.iter().map(|(_, text)| text))
                    .map(|text| text.work_bytes.get())
                    .sum::<usize>()
            })
            .sum()
    }
    pub fn begin(&mut self, label: &str, model: &str, system: Option<&str>, user: &str) {
        let idea_line = user
            .strip_prefix("USER IDEA:\n")
            .and_then(|rest| rest.lines().find(|l| !l.trim().is_empty()))
            .map(|l| l.trim().chars().take(100).collect::<String>())
            .unwrap_or_default();
        let to = if model.is_empty() {
            "the model".to_owned()
        } else {
            receiver(model)
        };
        let mut header = format!(
            "Sent to {to} at {}. Only this prompt: no earlier conversation is included.",
            chrono::Local::now().format("%H:%M")
        );
        if !idea_line.is_empty() {
            header.push_str(&format!("\nIdea: {idea_line}"));
        }
        self.segments.push(Segment {
            header: StreamText::new(&header),
            idea_line,
            label: label.to_owned(),
            model: model.to_owned(),
            system: system.map(StreamText::new),
            user: StreamText::new(user),
            thinking: StreamText::default(),
            answer: StreamText::default(),
            note: None,
        });
    }
    fn current(&mut self) -> &mut Segment {
        if self.segments.is_empty() {
            self.begin("Answer", "", None, "");
        }
        let last = self.segments.len() - 1;
        &mut self.segments[last]
    }
    pub fn answer(&mut self, text: &str) {
        self.current().answer.push(text);
    }
    pub fn thinking(&mut self, text: &str) {
        self.current().thinking.push(text);
    }
    pub fn note(&mut self, error: bool, text: &str) {
        self.current().note = Some((error, StreamText::new(text)));
    }
    pub fn is_empty(&self) -> bool {
        self.segments.is_empty()
    }
    /// The reasoning of the latest segment, whole.
    pub fn latest_thinking(&self) -> &str {
        self.segments.last().map_or("", |s| s.thinking.as_str())
    }
    /// The answer of the latest segment, whole.
    pub fn latest_answer(&self) -> &str {
        self.segments.last().map_or("", |s| s.answer.as_str())
    }
}

/// Styles the view needs, handed in so this module knows nothing of themes.
#[derive(Clone)]
pub struct ViewStyles {
    pub label: Style,
    pub text: Style,
    pub thinking: Style,
    pub error: Style,
    pub warning: Style,
    /// Faded: what Squad sent, kept visibly apart from the model's answer.
    pub prompt: Style,
    /// Open the sent prompt in full; folded it is one line.
    pub show_prompt: bool,
    /// Show a provider error as the provider sent it; folded it is one plain line.
    pub show_details: bool,
    /// Show the model's reasoning; folded it is one "thinking…" line.
    pub show_thinking: bool,
    /// Whole seconds the call has been running, for the folded line.
    pub thinking_secs: Option<u64>,
}

/// Scroll state of one live view. Following means the newest text stays on screen.
#[derive(Clone, Debug)]
pub struct ViewState {
    pub follow: bool,
    pub top: usize,
    pub total: usize,
    pub height: usize,
    /// Row ranges of wrapped notices: a view never starts inside one, or it would open on half
    /// a sentence ("earlier conversation is included." with the "No" cut off).
    pub notices: Vec<(usize, usize)>,
}
impl Default for ViewState {
    fn default() -> Self {
        Self {
            follow: true,
            top: 0,
            total: 0,
            height: 0,
            notices: Vec::new(),
        }
    }
}
impl ViewState {
    fn max_top(&self) -> usize {
        self.total.saturating_sub(self.height)
    }
    /// Leave following (if on) without moving what the reader sees.
    fn pin(&mut self) {
        if self.follow {
            self.top = self.max_top();
            self.follow = false;
        }
    }
    /// The notice a top row would start inside of (not at its first row), if any.
    fn inside(&self, top: usize) -> Option<(usize, usize)> {
        self.notices
            .iter()
            .copied()
            // A notice taller than the pane cannot be shown whole: snapping would make its
            // middle rows unreachable, so only snap past notices that fit.
            .find(|&(start, end)| top > start && top < end && end - start <= self.height)
    }
    pub fn up(&mut self, rows: usize) {
        self.pin();
        self.top = self.top.saturating_sub(rows);
        if let Some((start, _)) = self.inside(self.top) {
            self.top = start;
        }
    }
    pub fn down(&mut self, rows: usize) {
        self.pin();
        self.top = (self.top + rows).min(self.max_top());
        if let Some((_, end)) = self.inside(self.top) {
            self.top = end.min(self.max_top().max(end));
        }
        // Reaching the bottom picks the live edge back up.
        if self.top >= self.max_top() {
            self.follow = true;
        }
    }
    pub fn home(&mut self) {
        self.pin();
        self.top = 0;
    }
    pub fn end(&mut self) {
        self.follow = true;
    }
    pub fn page(&self) -> usize {
        self.height.saturating_sub(1).max(1)
    }
}

/// A window onto the document: counts every row, collects only the ones in view.
struct Walk {
    row: usize,
    top: usize,
    end: usize,
    width: usize,
    lines: Vec<Line<'static>>,
    notices: Vec<(usize, usize)>,
}
impl Walk {
    /// Like `text`, remembering the rows when the notice wraps onto more than one.
    fn notice(&mut self, text: &mut StreamText, style: Style) {
        let count = text.layout(self.width);
        if count > 1 {
            self.notices.push((self.row, self.row + count));
        }
        self.text(text, style);
    }
    fn visible(&self, row: usize) -> bool {
        row >= self.top && row < self.end
    }
    fn label(&mut self, text: &str, style: Style) {
        if self.visible(self.row) {
            self.lines
                .push(Line::from(Span::styled(text.to_owned(), style)));
        }
        self.row += 1;
    }
    fn blank(&mut self) {
        if self.visible(self.row) {
            self.lines.push(Line::raw(""));
        }
        self.row += 1;
    }
    fn text(&mut self, text: &mut StreamText, style: Style) {
        let count = text.layout(self.width);
        let first = self.top.saturating_sub(self.row);
        let last = self.end.saturating_sub(self.row).min(count);
        for i in first..last {
            self.lines
                .push(Line::from(Span::styled(text.row(i), style)));
        }
        self.row += count;
    }
}

/// `cli:claude` is a seat on a plan, which people know by the plan's name.
fn receiver(model: &str) -> String {
    model
        .strip_prefix("cli:")
        .and_then(crate::cli_seats::CliKind::parse)
        .map_or_else(
            || model.to_owned(),
            |kind| format!("the {} plan", kind.seat_name()),
        )
}

fn walk(transcript: &mut Transcript, styles: &ViewStyles, w: &mut Walk, live: bool) {
    let count = transcript.segments.len();
    for (n, seg) in transcript.segments.iter_mut().enumerate() {
        let head = if seg.model.is_empty() {
            format!("━━ {} ━━", seg.label)
        } else {
            format!("━━ {} · sent to {} ━━", seg.label, receiver(&seg.model))
        };
        w.label(&head, styles.label);
        w.notice(&mut seg.header, styles.thinking);
        let sent = seg.system.is_some() || !seg.user.is_empty();
        if sent && !styles.show_prompt {
            let lines = seg
                .system
                .as_ref()
                .map_or(0, |t| t.as_str().lines().count())
                + seg.user.as_str().lines().count();
            w.label(
                &format!("prompt: {lines} lines sent · p to show"),
                styles.prompt.add_modifier(ratatui::style::Modifier::ITALIC),
            );
            w.blank();
        } else if sent {
            w.label("<prompt>", styles.prompt);
            if let Some(system) = &mut seg.system {
                w.label("system message, exactly as sent:", styles.prompt);
                w.text(system, styles.prompt);
                w.blank();
            }
            if !seg.user.is_empty() {
                w.label("user message, exactly as sent:", styles.prompt);
                w.text(&mut seg.user, styles.prompt);
            }
            w.label("</prompt>", styles.prompt);
            w.blank();
        }
        if !seg.thinking.is_empty() && !styles.show_thinking {
            let line = match styles.thinking_secs {
                Some(s) if seg.answer.is_empty() => {
                    format!("💭 thinking… {s} s · t shows the reasoning")
                }
                _ => "💭 reasoning folded · t shows it".to_owned(),
            };
            w.label(
                &line,
                styles
                    .thinking
                    .add_modifier(ratatui::style::Modifier::ITALIC),
            );
            w.blank();
        } else if !seg.thinking.is_empty() {
            w.label(
                "thinking (the model's reasoning, not the answer):",
                styles.thinking,
            );
            w.text(&mut seg.thinking, styles.thinking);
            w.blank();
        }
        let waiting = seg.answer.is_empty() && seg.note.is_none() && live && n + 1 == count;
        w.label(
            if waiting {
                "answer: waiting for the first words…"
            } else {
                "answer:"
            },
            styles.label,
        );
        w.text(&mut seg.answer, styles.text);
        if let Some((error, note)) = &mut seg.note {
            w.blank();
            let style = if *error { styles.error } else { styles.warning };
            w.label(if *error { "× it failed:" } else { "warning:" }, style);
            if *error && seg.answer.is_empty() && !seg.idea_line.is_empty() {
                // The call died before any answer: keep the idea beside the error.
                w.label(&format!("(for the idea: {})", seg.idea_line), styles.label);
            }
            let plain = if styles.show_details {
                None
            } else {
                crate::plain::summarize(note.as_str())
            };
            match plain {
                Some(line) => {
                    w.notice(&mut StreamText::new(&line), style);
                    w.label(
                        "<details> the provider's own reply is folded · d to show </details>",
                        styles.prompt.add_modifier(ratatui::style::Modifier::ITALIC),
                    );
                }
                None => w.text(note, style),
            }
        }
        w.blank();
    }
}

/// Lay out the transcript for `width`, settle the scroll position, and return the rows
/// to draw. Rows outside the window are counted, never built.
pub fn view(
    transcript: &mut Transcript,
    state: &mut ViewState,
    width: usize,
    height: usize,
    live: bool,
    styles: &ViewStyles,
) -> Vec<Line<'static>> {
    let mut count = Walk {
        row: 0,
        top: 0,
        end: 0,
        width,
        lines: Vec::new(),
        notices: Vec::new(),
    };
    walk(transcript, styles, &mut count, live);
    state.total = count.row;
    state.height = height;
    state.notices = count.notices;
    let max_top = state.max_top();
    if state.follow || state.top >= max_top {
        state.top = max_top;
        state.follow = true;
    }
    // Never open on the tail of a wrapped notice: start after it (following) or at its top.
    if let Some((start, end)) = state.inside(state.top) {
        state.top = if state.follow { end } else { start };
    }
    let mut out = Walk {
        row: 0,
        top: state.top,
        end: state.top + height,
        width,
        lines: Vec::new(),
        notices: Vec::new(),
    };
    walk(transcript, styles, &mut out, live);
    out.lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(text: &mut StreamText, width: usize) -> Vec<String> {
        let n = text.layout(width);
        (0..n).map(|i| text.row(i)).collect()
    }

    #[test]
    fn cli_fallback_takeover_rendering_keeps_seat_outcome_model_and_price() {
        let note = "Squad Leader on muse: plan quota unavailable. vendor/fallback takes over on OpenRouter (up to 3 tries, upper bound $0.18).";
        let mut transcript = Transcript::default();
        transcript.begin("Combining", "cli:muse", None, "idea");
        transcript.note(false, note);
        let mut styles = styles();
        styles.show_details = false;
        let lines = view(
            &mut transcript,
            &mut ViewState::default(),
            160,
            60,
            false,
            &styles,
        );
        let rendered = lines
            .iter()
            .flat_map(|line| line.spans.iter().map(|span| span.content.as_ref()))
            .collect::<String>();
        for expected in [
            "Squad Leader on muse",
            "plan quota unavailable",
            "vendor/fallback",
            "upper bound $0.18",
        ] {
            assert!(rendered.contains(expected), "{rendered}");
        }
        assert!(!rendered.contains("HTTP 0"));
    }

    #[test]
    fn long_words_and_lines_wrap_inside_the_width() {
        let mut t = StreamText::new("alpha beta gamma delta\n\nsupercalifragilistic end\r\nlast");
        let got = rows(&mut t, 11);
        assert_eq!(
            got,
            [
                "alpha beta",
                "gamma delta",
                "",
                "supercalifr",
                "agilistic",
                "end",
                "last"
            ]
        );
        assert!(got.iter().all(|r| r.chars().count() <= 11));
    }

    #[test]
    fn growing_in_small_pieces_wraps_like_the_whole_text_at_once() {
        let whole: String = (0..400)
            .map(|i| format!("word{i} {}\n", "x".repeat(i % 37)))
            .collect();
        let mut at_once = StreamText::new(&whole);
        let expected = rows(&mut at_once, 23);
        let mut grown = StreamText::default();
        let mut seen = Vec::new();
        for piece in whole.as_bytes().chunks(13) {
            grown.push(std::str::from_utf8(piece).unwrap_or(""));
            seen = rows(&mut grown, 23);
        }
        // Chunks that split a multi-byte char cannot occur here (ASCII), so the text matches.
        assert_eq!(grown.as_str(), whole);
        assert_eq!(seen, expected);
    }

    #[test]
    fn a_new_width_rewraps_and_a_finished_line_is_not_wrapped_twice() {
        let mut t = StreamText::new("one two three four five six seven\nsecond line here");
        assert_eq!(rows(&mut t, 10).len(), 6);
        assert_eq!(rows(&mut t, 40).len(), 2);
        let before = t.rows.len();
        t.push(" more");
        t.layout(40);
        assert_eq!(t.rows.len(), before, "only the unfinished line moves");
    }

    fn styles() -> ViewStyles {
        use ratatui::style::Color;
        let fg = |c| Style::default().fg(c);
        ViewStyles {
            label: fg(Color::Yellow),
            text: fg(Color::White),
            thinking: fg(Color::Blue),
            error: fg(Color::Red),
            warning: fg(Color::Magenta),
            prompt: fg(Color::DarkGray),
            show_prompt: true,
            show_details: true,
            show_thinking: true,
            thinking_secs: None,
        }
    }

    #[test]
    fn a_plan_seat_is_named_by_its_plan() {
        let mut t = Transcript::default();
        t.begin("Writing the review", "cli:codex", None, "BODY");
        let lines = view(&mut t, &mut ViewState::default(), 80, 20, false, &styles());
        let text = lines
            .iter()
            .flat_map(|l| l.spans.iter().map(|s| s.content.as_ref()))
            .collect::<String>();
        assert!(
            text.contains("Writing the review · sent to the ChatGPT plan"),
            "{text}"
        );
        assert!(text.contains("Sent to the ChatGPT plan at "), "{text}");
        assert!(!text.contains("cli:"), "{text}");
    }

    #[test]
    fn the_prompt_is_faded_and_marked_and_the_answer_is_not() {
        let mut t = Transcript::default();
        t.begin(
            "Writing",
            "~v/m",
            Some("SYSTEMTEXT"),
            "USER IDEA:\nbees\n\nBODY",
        );
        t.answer("THE ANSWER");
        let mut v = ViewState::default();
        let lines = view(&mut t, &mut v, 80, 60, false, &styles());
        let flat: Vec<(String, Style)> = lines
            .iter()
            .map(|l| {
                (
                    l.spans
                        .iter()
                        .map(|s| s.content.to_string())
                        .collect::<String>(),
                    l.spans.first().map(|s| s.style).unwrap_or_default(),
                )
            })
            .collect();
        let at = |needle: &str| flat.iter().position(|(t, _)| t.contains(needle)).unwrap();
        let (open, close, answer) = (at("<prompt>"), at("</prompt>"), at("THE ANSWER"));
        assert!(
            at("Only this prompt: no earlier") < open,
            "header sits above <prompt>"
        );
        assert!(open < at("SYSTEMTEXT") && at("BODY") < close && close < answer);
        for (row, (text, style)) in flat.iter().enumerate().take(close + 1).skip(open) {
            if !text.is_empty() {
                assert_eq!(*style, styles().prompt, "row {row}: {text}");
            }
        }
        assert_eq!(flat[answer].1, styles().text);
    }

    #[test]
    fn a_folded_prompt_is_one_italic_line() {
        let mut t = Transcript::default();
        t.begin(
            "Writing",
            "~v/m",
            Some("SYSTEMTEXT"),
            "USER IDEA:\nbees\n\nBODY",
        );
        t.answer("THE ANSWER");
        let mut v = ViewState::default();
        let folded = ViewStyles {
            show_prompt: false,
            show_details: true,
            ..styles()
        };
        let lines = view(&mut t, &mut v, 80, 60, false, &folded);
        let text: Vec<String> = lines
            .iter()
            .map(|l| l.spans.iter().map(|s| s.content.to_string()).collect())
            .collect();
        let row = text
            .iter()
            .position(|l| l.contains("prompt: 5 lines sent"))
            .unwrap();
        assert!(text[row].contains("p to show") && !text[row].contains("</prompt>"));
        assert!(
            lines[row].spans[0]
                .style
                .add_modifier
                .contains(ratatui::style::Modifier::ITALIC)
        );
        assert!(
            !text
                .iter()
                .any(|l| l.contains("SYSTEMTEXT") || l.contains("BODY"))
        );
        assert!(text.iter().any(|l| l.contains("THE ANSWER")));
    }

    #[test]
    fn a_failure_before_any_answer_keeps_the_idea_beside_the_error() {
        let mut t = Transcript::default();
        t.begin("Writing", "~v/m", Some("S"), "USER IDEA:\nbees\n\nBODY");
        t.note(true, "HTTP 500 boom");
        let mut v = ViewState::default();
        let lines = view(&mut t, &mut v, 80, 4, false, &styles());
        let text: String = lines
            .iter()
            .flat_map(|l| l.spans.iter().map(|s| s.content.to_string()))
            .collect::<Vec<_>>()
            .join("|");
        assert!(
            text.contains("for the idea: bees") && text.contains("HTTP 500 boom"),
            "{text}"
        );
    }

    #[test]
    fn the_view_follows_until_scrolled_back_and_resumes_at_the_bottom() {
        let mut v = ViewState {
            total: 100,
            height: 10,
            ..ViewState::default()
        };
        v.up(3);
        assert!(!v.follow && v.top == 87);
        v.total = 130;
        assert_eq!(v.top, 87, "growth does not move a pinned view");
        v.down(500);
        assert!(v.follow, "the bottom picks the live edge back up");
        v.home();
        assert!(!v.follow && v.top == 0);
        v.end();
        assert!(v.follow);
    }

    #[test]
    fn a_view_never_opens_inside_a_wrapped_notice() {
        let mut t = Transcript::default();
        t.begin("Writing", "~v/m", Some("S"), "USER IDEA:\nbees\n\nBODY");
        t.answer("one two three four five six seven eight nine ten");
        // Every row of the notice after its first is a continuation.
        let mut all = ViewState::default();
        let rows: Vec<String> = view(&mut t, &mut all, 30, 40, false, &styles())
            .iter()
            .map(|l| l.spans.iter().map(|s| s.content.to_string()).collect())
            .collect();
        let notice = all
            .notices
            .first()
            .copied()
            .expect("the notice wraps at 30");
        let tails: Vec<&String> = rows[notice.0 + 1..notice.1].iter().collect();
        assert!(!tails.is_empty());
        for height in 1..12 {
            let mut v = ViewState::default();
            let lines = view(&mut t, &mut v, 30, height, false, &styles());
            let first: String = lines
                .first()
                .map(|l| l.spans.iter().map(|s| s.content.to_string()).collect())
                .unwrap_or_default();
            // Only a notice that fits the pane is kept whole (a taller one must stay scrollable).
            let fits = height >= notice.1 - notice.0;
            assert!(
                !fits || !tails.contains(&&first),
                "height {height} opened mid-notice on {first:?}"
            );
            // Scrolling up and down never lands inside it either.
            for _ in 0..30 {
                v.up(1);
                assert!(v.inside(v.top).is_none(), "up landed in the notice");
            }
            for _ in 0..30 {
                v.down(1);
                assert!(v.inside(v.top).is_none(), "down landed in the notice");
            }
        }
    }

    #[test]
    fn a_notice_taller_than_the_pane_can_be_scrolled_through_row_by_row() {
        let mut t = Transcript::default();
        t.begin("Writing", "~v/m", Some("S"), "USER IDEA:\nbees\n\nBODY");
        t.answer("one two three four five six seven eight nine ten");
        let mut v = ViewState::default();
        view(&mut t, &mut v, 30, 40, false, &styles());
        let (start, end) = v.notices.first().copied().expect("wraps at 30");
        assert!(end - start >= 2);
        let mut v = ViewState::default();
        view(&mut t, &mut v, 30, 1, false, &styles());
        v.home();
        let mut seen = Vec::new();
        for _ in 0..v.total {
            seen.push(v.top);
            v.down(1);
        }
        for row in start..end {
            assert!(
                seen.contains(&row),
                "row {row} of the notice was skipped: {seen:?}"
            );
        }
    }
}
