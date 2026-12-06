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
use std::ops::Range;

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
        while let Some(offset) = self.text[self.scanned..].find('\n') {
            let end = self.scanned + offset;
            wrap_line(&self.text, self.scanned..end, width, &mut self.rows);
            self.scanned = end + 1;
        }
        self.tail.clear();
        if self.scanned < self.text.len() {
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
    pub fn begin(&mut self, label: &str, model: &str, system: Option<&str>, user: &str) {
        self.segments.push(Segment {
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
    /// The answer of the latest segment, whole.
    pub fn latest_answer(&self) -> &str {
        self.segments.last().map_or("", |s| s.answer.as_str())
    }
}

/// Styles the view needs, handed in so this module knows nothing of themes.
pub struct ViewStyles {
    pub label: Style,
    pub text: Style,
    pub thinking: Style,
    pub error: Style,
    pub warning: Style,
}

/// Scroll state of one live view. Following means the newest text stays on screen.
#[derive(Clone, Debug)]
pub struct ViewState {
    pub follow: bool,
    pub top: usize,
    pub total: usize,
    pub height: usize,
}
impl Default for ViewState {
    fn default() -> Self {
        Self {
            follow: true,
            top: 0,
            total: 0,
            height: 0,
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
    pub fn up(&mut self, rows: usize) {
        self.pin();
        self.top = self.top.saturating_sub(rows);
    }
    pub fn down(&mut self, rows: usize) {
        self.pin();
        self.top = (self.top + rows).min(self.max_top());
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
}
impl Walk {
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

fn walk(transcript: &mut Transcript, styles: &ViewStyles, w: &mut Walk, live: bool) {
    let count = transcript.segments.len();
    for (n, seg) in transcript.segments.iter_mut().enumerate() {
        let head = if seg.model.is_empty() {
            format!("━━ {} ━━", seg.label)
        } else {
            format!("━━ {} · sent to {} ━━", seg.label, seg.model)
        };
        w.label(&head, styles.label);
        if let Some(system) = &mut seg.system {
            w.label("system message, exactly as sent:", styles.label);
            w.text(system, styles.text);
            w.blank();
        }
        if !seg.user.is_empty() {
            w.label("user message, exactly as sent:", styles.label);
            w.text(&mut seg.user, styles.text);
            w.blank();
        }
        if !seg.thinking.is_empty() {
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
            w.text(note, style);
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
    };
    walk(transcript, styles, &mut count, live);
    state.total = count.row;
    state.height = height;
    let max_top = state.max_top();
    if state.follow || state.top >= max_top {
        state.top = max_top;
        state.follow = true;
    }
    let mut out = Walk {
        row: 0,
        top: state.top,
        end: state.top + height,
        width,
        lines: Vec::new(),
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
}
