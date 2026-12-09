//! A saved debate reopened from the start menu: the log and the summary in a reader, with a short
//! list of what to do next. State, keys and drawing; the money steps stay in [`super::Debate`].
use super::view;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Modifier,
    text::{Line, Span},
    widgets::{Paragraph, Widget, Wrap},
};
use squad_ui::{frame::frame, markdown::MarkdownRenderer, theme::Theme};
use std::path::PathBuf;

/// What the option list can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SavedAct {
    Summarize,
    Again,
    Back,
}

/// A saved debate folder, read.
pub struct SavedView {
    pub dir: PathBuf,
    /// The log's file name without `-debate-log.md`; the summary is `<stem>-debate-summary.md`.
    pub stem: String,
    pub question: String,
    pub log: String,
    pub summary: Option<String>,
    /// 0 is the log, 1 the summary.
    pub tab: usize,
    pub scroll: usize,
    pub selected: usize,
    renderer: MarkdownRenderer,
    drawn: (usize, usize),
    height: usize,
    rows: usize,
}

impl std::fmt::Debug for SavedView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SavedView")
            .field("dir", &self.dir)
            .field("tab", &self.tab)
            .finish()
    }
}

impl SavedView {
    /// Reads `dir` (absolute) and its log and summary, if the summary exists.
    pub fn load(dir: PathBuf) -> Result<Self, String> {
        let dir = std::path::absolute(&dir).unwrap_or(dir);
        let mut log: Option<(String, String)> = None;
        let read = std::fs::read_dir(&dir)
            .map_err(|e| format!("Squad cannot open {}: {e}", dir.display()))?;
        let mut names: Vec<String> = read
            .flatten()
            .map(|f| f.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        for file in &names {
            if let Some(stem) = file.strip_suffix("-debate-log.md") {
                let path = dir.join(file);
                let text = std::fs::read_to_string(&path)
                    .map_err(|e| format!("Squad cannot read {}: {e}", path.display()))?;
                log = Some((stem.to_owned(), text));
            }
        }
        let (stem, log) =
            log.ok_or_else(|| format!("No debate log found in {}.", dir.display()))?;
        // Only the summary that carries this log's own name belongs to it.
        let summary = std::fs::read_to_string(dir.join(format!("{stem}-debate-summary.md"))).ok();
        let question = super::rules::log_question(&log).unwrap_or_else(|| stem.clone());
        Ok(Self {
            dir,
            stem,
            question,
            log,
            summary,
            tab: 0,
            scroll: 0,
            selected: 0,
            renderer: MarkdownRenderer::new(),
            drawn: (usize::MAX, usize::MAX),
            height: 1,
            rows: 0,
        })
    }

    pub fn summary_path(&self) -> PathBuf {
        self.dir.join(format!("{}-debate-summary.md", self.stem))
    }

    /// The choices under the reader; the first is the recommended one.
    pub fn options(&self) -> Vec<(&'static str, SavedAct)> {
        let mut out = Vec::new();
        if self.summary.is_none() {
            out.push(("📝 Summarize and save (recommended)", SavedAct::Summarize));
            out.push((
                "🥊 Start a new debate on the same question",
                SavedAct::Again,
            ));
        } else {
            out.push((
                "🥊 Start a new debate on the same question (recommended)",
                SavedAct::Again,
            ));
        }
        out.push(("← Back", SavedAct::Back));
        out
    }

    /// The summary just written: show it.
    pub fn set_summary(&mut self, text: String) {
        self.summary = Some(text);
        self.tab = 1;
        self.scroll = 0;
        self.selected = 0;
        self.drawn = (usize::MAX, usize::MAX);
    }

    pub fn key(&mut self, key: KeyEvent) -> Option<SavedAct> {
        let options = self.options();
        let page = self.height.saturating_sub(2).max(1);
        let max = self.rows.saturating_sub(self.height.max(1));
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => return Some(SavedAct::Back),
            KeyCode::Tab if self.summary.is_some() => {
                self.tab = 1 - self.tab;
                self.scroll = 0;
            }
            KeyCode::Left => self.selected = self.selected.saturating_sub(1),
            KeyCode::Right => self.selected = (self.selected + 1).min(options.len() - 1),
            KeyCode::Char(c @ '1'..='9') => {
                return options.get(c as usize - '1' as usize).map(|o| o.1);
            }
            KeyCode::Enter => return options.get(self.selected).map(|o| o.1),
            KeyCode::Down | KeyCode::Char('j') => self.scroll = (self.scroll + 1).min(max),
            KeyCode::Up | KeyCode::Char('k') => self.scroll = self.scroll.saturating_sub(1),
            KeyCode::PageDown | KeyCode::Char(' ') => self.scroll = (self.scroll + page).min(max),
            KeyCode::PageUp | KeyCode::Char('b') => self.scroll = self.scroll.saturating_sub(page),
            KeyCode::Home | KeyCode::Char('g') => self.scroll = 0,
            KeyCode::End | KeyCode::Char('G') => self.scroll = max,
            _ => {}
        }
        None
    }
}

pub fn draw(d: &mut super::Debate, theme: &Theme, area: Rect, buf: &mut Buffer) {
    let title = view::title(d, "Squad · Saved debate");
    let notice = d.notice.clone();
    let Some(v) = d.saved_view.as_mut() else {
        return;
    };
    let has_summary = v.summary.is_some();
    let mut hints = vec![("↑/↓", "Scroll"), ("PgUp/PgDn", "Page")];
    if has_summary {
        hints.push(("Tab", "Log / summary"));
    }
    hints.extend([("←/→", "Option"), ("Enter", "Choose"), ("Esc", "Back")]);
    let body = frame(theme, area, buf, &title, &hints);
    if body.height < 8 {
        Paragraph::new("Saved debate").render(body, buf);
        return;
    }
    // Tabs row.
    let tab = |on: bool, text: &str| {
        let style = if on {
            theme
                .chrome()
                .add_modifier(Modifier::REVERSED | Modifier::BOLD)
        } else {
            theme.quiet_chrome()
        };
        Span::styled(format!(" {text} "), style)
    };
    let mut spans = vec![tab(v.tab == 0, "📜 Log")];
    if has_summary {
        spans.push(Span::raw(" "));
        spans.push(tab(v.tab == 1, "📝 Summary"));
    } else {
        spans.push(Span::styled("  no summary yet", theme.quiet_chrome()));
    }
    Paragraph::new(Line::from(spans)).render(Rect::new(body.x, body.y, body.width, 1), buf);
    // Bottom block: notice (paths), then the options.
    let options = v.options();
    let room = usize::from(body.width.saturating_sub(2));
    let notice_lines: Vec<String> = notice
        .as_deref()
        .map(|n| n.lines().flat_map(|l| view::wrap_path(l, room)).collect())
        .unwrap_or_default();
    let notice_h = (notice_lines.len() as u16).min(4);
    let bottom_h = options.len() as u16 + notice_h;
    // The reader keeps at least four rows.
    let fixed = 1 + 1 + bottom_h;
    let text_h = body.height.saturating_sub(fixed).max(1);
    let text_area = Rect::new(body.x, body.y + 1, body.width, text_h);
    let source = if v.tab == 1 {
        v.summary.clone().unwrap_or_default()
    } else {
        v.log.clone()
    };
    let width = usize::from(body.width.saturating_sub(1)).max(10);
    if v.drawn != (v.tab, width) {
        v.renderer
            .update(&format!("saved-{}", v.tab), &source, true, width);
        v.drawn = (v.tab, width);
    }
    v.height = usize::from(text_h);
    v.rows = v.renderer.reader_row_count();
    let max = v.rows.saturating_sub(v.height.max(1));
    v.scroll = v.scroll.min(max);
    let end = (v.scroll + v.height).min(v.rows);
    let text = v
        .renderer
        .visible_rows_themed(v.scroll..end, &theme.palette);
    Paragraph::new(text).render(text_area, buf);
    let percent = (v.scroll * 100).checked_div(max).unwrap_or(100);
    let status_y = text_area.bottom();
    let more = end < v.rows;
    let status = format!(
        "{}{} · lines {}-{} of {} · {percent}%",
        if more {
            "↓ more below · ↑/↓ scroll · "
        } else {
            ""
        },
        if v.tab == 1 { "summary" } else { "log" },
        v.scroll + 1,
        end.max(v.scroll + 1),
        v.rows
    );
    Paragraph::new(Line::styled(
        crate::plain::ellipsize(&status, usize::from(body.width)),
        if more {
            theme.warning()
        } else {
            theme.quiet_chrome()
        },
    ))
    .render(Rect::new(body.x, status_y, body.width, 1), buf);
    let mut y = status_y + 1;
    if notice_h > 0 {
        let style = if notice.as_deref().is_some_and(|n| n.starts_with("Saved")) {
            theme.success()
        } else {
            theme.warning()
        };
        let lines: Vec<Line> = notice_lines
            .iter()
            .take(usize::from(notice_h))
            .map(|l| Line::styled(l.clone(), style))
            .collect();
        Paragraph::new(lines).wrap(Wrap { trim: false }).render(
            Rect::new(body.x + 1, y, body.width.saturating_sub(2), notice_h),
            buf,
        );
        y += notice_h;
    }
    let labels: Vec<&str> = options.iter().map(|o| o.0).collect();
    crate::start::draw_options(theme, body, buf, y, &labels, v.selected);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_summary_with_the_logs_own_name_belongs_to_it() {
        let dir = tempfile::tempdir().unwrap();
        let md =
            "# Model Debate: Q?\n\n- Rounds: 1\n\n## Round 1\n\n### Debater A (x) opens\n\nHi\n";
        std::fs::write(dir.path().join("q-debate-log.md"), md).unwrap();
        std::fs::write(dir.path().join("other-debate-summary.md"), "# Not mine").unwrap();
        let v = SavedView::load(dir.path().to_path_buf()).unwrap();
        assert!(v.summary.is_none());
        std::fs::write(dir.path().join("q-debate-summary.md"), "# Mine").unwrap();
        let v = SavedView::load(dir.path().to_path_buf()).unwrap();
        assert_eq!(v.summary.as_deref(), Some("# Mine"));
    }
}
