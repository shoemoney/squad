//! Static inline banners. Font selection and the width-keyed cache belong to core/fx.
use crate::fx::Palette;
pub use crate::fx::banner::BannerCache;
use ratatui::{buffer::Buffer, layout::Rect, style::Style};
use squad_core::banner::{Banner, BannerMode, RenderedBanner};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Debug)]
pub struct BannerView {
    pub kind: Banner,
    pub mode: BannerMode,
}
impl BannerView {
    pub fn new(kind: Banner, mode: BannerMode) -> Self {
        Self { kind, mode }
    }
    /// Recompute after a resize; callers can store this in their transcript row cache.
    pub fn measure(&self, width: u16, cache: &mut BannerCache) -> usize {
        cache.get(&self.kind.text(), self.mode, width).height()
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BannerRects {
    pub area: Rect,
    pub height: usize,
}

pub fn render(view: &BannerView, area: Rect, buf: &mut Buffer, palette: &Palette) -> BannerRects {
    let art = crate::fx::banner::heading(&view.kind.text(), usize::from(area.width), view.mode);
    render_art(&art, area, buf, palette)
}
/// Use a cached core result for frame rendering, without regenerating FIGlet rows.
pub fn render_art(
    art: &RenderedBanner,
    area: Rect,
    buf: &mut Buffer,
    palette: &Palette,
) -> BannerRects {
    let mut canvas = Canvas::new(area, buf, 0);
    let rect = canvas.art(art, Style::default().fg(palette.chrome()));
    BannerRects {
        area: rect,
        height: art.height(),
    }
}

/// Shared widget-local flow layout. Logical row heights include off-screen content;
/// returned rectangles contain only visible cells and are safe effect targets.
pub(crate) struct Canvas<'a> {
    pub area: Rect,
    pub buf: &'a mut Buffer,
    pub row: usize,
    scroll: usize,
}
impl<'a> Canvas<'a> {
    pub fn new(area: Rect, buf: &'a mut Buffer, scroll: usize) -> Self {
        let area = area.intersection(buf.area);
        for y in area.y..area.bottom() {
            for x in area.x..area.right() {
                buf[(x, y)].reset();
            }
        }
        Self {
            area,
            buf,
            row: 0,
            scroll,
        }
    }
    pub fn span(&self, start: usize, end: usize) -> Rect {
        let top = start
            .max(self.scroll)
            .min(self.scroll + usize::from(self.area.height));
        let bottom = end
            .max(top)
            .min(self.scroll + usize::from(self.area.height));
        Rect::new(
            self.area.x,
            self.area.y + (top - self.scroll) as u16,
            self.area.width,
            (bottom - top) as u16,
        )
    }
    pub fn line(&mut self, text: &str, style: Style) -> Rect {
        let start = self.row;
        if self.area.width == 0 {
            return self.span(start, start);
        }
        for line in flow_rows(text, usize::from(self.area.width)) {
            let rect = self.span(self.row, self.row + 1);
            if !rect.is_empty() {
                self.buf
                    .set_stringn(rect.x, rect.y, line, usize::from(rect.width), style);
            }
            self.row += 1;
        }
        self.span(start, self.row)
    }
    pub fn markdown(&mut self, text: &str, complete: bool, no_color: bool) -> Rect {
        let start = self.row;
        let mut renderer = crate::markdown::MarkdownRenderer::new();
        renderer.update("inline", text, complete, usize::from(self.area.width));
        use ratatui::widgets::Widget;
        for mut line in renderer.visible_rows(0..renderer.row_count()).lines {
            if no_color {
                line.style.fg = None;
                line.style.bg = None;
                for span in &mut line.spans {
                    span.style.fg = None;
                    span.style.bg = None;
                }
            }
            let rect = self.span(self.row, self.row + 1);
            if !rect.is_empty() {
                line.render(rect, self.buf);
            }
            self.row += 1;
        }
        self.span(start, self.row)
    }
    /// Paint a heading: the label in `style`, the rule after it as quiet text.
    pub fn art(&mut self, art: &RenderedBanner, style: Style) -> Rect {
        let start = self.row;
        for line in &art.lines {
            let rect = self.span(self.row, self.row + 1);
            if !rect.is_empty() {
                let (label, rule) = crate::fx::banner::split_heading(line);
                let width = usize::from(rect.width);
                let (x, _) = self.buf.set_stringn(rect.x, rect.y, label, width, style);
                if !rule.is_empty() && x < rect.right() {
                    self.buf.set_stringn(
                        x,
                        rect.y,
                        rule,
                        usize::from(rect.right() - x),
                        Style::default().add_modifier(ratatui::style::Modifier::DIM),
                    );
                }
            }
            self.row += 1;
        }
        self.span(start, self.row)
    }
}

// Sanitize with the shared grapheme policy, then prefer word boundaries. Long
// identifiers still wrap by grapheme, so no identity or prose is discarded.
fn flow_rows(text: &str, width: usize) -> Vec<String> {
    let mut output = Vec::new();
    for source in crate::text::wrap(text, usize::MAX) {
        let text: String = source.cells.into_iter().map(|cell| cell.display).collect();
        let mut line = String::new();
        // A run of non-space characters is one word, so a model ID such as
        // `nvidia/nemotron-3-ultra-550b-a55b:free` moves to the next line whole instead of
        // being cut at its first hyphen; only a word wider than the line is split.
        for word in text
            .split_word_bounds()
            .fold(Vec::<String>::new(), |mut words, piece| {
                let space = piece.chars().all(char::is_whitespace);
                match words.last_mut() {
                    Some(last) if !space && !last.chars().all(char::is_whitespace) => {
                        last.push_str(piece)
                    }
                    _ => words.push(piece.to_owned()),
                }
                words
            })
        {
            let word = word.as_str();
            if !line.is_empty() && line.width() + word.width() > width {
                output.push(line.trim_end().to_owned());
                line.clear();
            }
            if line.is_empty() && word.chars().all(char::is_whitespace) {
                continue;
            }
            for grapheme in word.graphemes(true) {
                if !line.is_empty() && line.width() + grapheme.width() > width {
                    output.push(std::mem::take(&mut line));
                }
                line.push_str(grapheme);
            }
        }
        output.push(line.trim_end().to_owned());
    }
    output
}

#[cfg(test)]
mod flow_tests {
    use super::flow_rows;

    #[test]
    fn a_model_id_moves_to_the_next_line_whole() {
        let id = "nvidia/nemotron-3-ultra-550b-a55b:free";
        for width in [40, 58, 60, 76] {
            let rows = flow_rows(
                &format!("Round tally 70 : 70 · Judge {id} because @ernie is debating."),
                width,
            );
            assert!(rows.iter().any(|r| r.contains(id)), "{width}: {rows:?}");
            assert!(
                rows.iter().all(|r| r.chars().count() <= width),
                "{width}: {rows:?}"
            );
        }
    }

    #[test]
    fn a_word_wider_than_the_line_is_still_split_rather_than_dropped() {
        let rows = flow_rows("abcdefghijklmnopqrstuvwxyz", 10);
        assert_eq!(rows.concat(), "abcdefghijklmnopqrstuvwxyz");
        assert!(rows.iter().all(|r| r.chars().count() <= 10));
    }
}
