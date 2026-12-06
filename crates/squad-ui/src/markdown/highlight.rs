//! Code fences render as plain, unhighlighted lines (syntax highlighting was dropped to keep builds fast).
use ratatui::text::Line;

#[derive(Default)]
pub(super) struct FenceHighlighter;

impl FenceHighlighter {
    pub fn layout_only() -> Self {
        Self
    }
    pub fn clear(&mut self) {}
    pub fn highlighted_lines(&self) -> usize {
        0
    }
    pub fn render(
        &mut self,
        _offset: (usize, usize),
        _language: &str,
        code: &str,
    ) -> Vec<Line<'static>> {
        code.split_inclusive('\n')
            .map(|line| Line::raw(line.trim_end_matches('\n').to_owned()))
            .collect()
    }
}
