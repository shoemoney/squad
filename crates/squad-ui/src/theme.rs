pub mod data;
pub mod filter;
pub mod palette;
// Every coloured style owns its foreground and background.
use crate::fx::{ColorTier, Palette, Role, ThemeMode};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    text::Span,
    widgets::{Block, BorderType, Padding},
};
#[derive(Debug, Clone)]
pub struct Theme {
    pub palette: Palette,
}
impl Theme {
    pub fn new(tier: ColorTier) -> Self {
        Self::with_mode(tier, ThemeMode::Dark)
    }
    pub fn with_mode(tier: ColorTier, mode: ThemeMode) -> Self {
        Self {
            palette: if tier == ColorTier::NoColor || mode == ThemeMode::Mono {
                Palette::with_mode(ColorTier::NoColor, ThemeMode::Mono)
            } else {
                let name = if mode == ThemeMode::Light {
                    "light"
                } else {
                    "dark"
                };
                Palette::from_data(tier, data::builtin(name).expect("built-in theme"))
            },
        }
    }
    pub fn named(tier: ColorTier, name: &str, dir: &std::path::Path) -> Result<Self, String> {
        let mode = match name {
            "dark" => Some(ThemeMode::Dark),
            "light" => Some(ThemeMode::Light),
            "mono" => Some(ThemeMode::Mono),
            _ => None,
        };
        if let Some(mode) = mode {
            return Ok(Self::with_mode(tier, mode));
        }
        Ok(Self {
            palette: Palette::from_data(tier, data::load(name, dir)?),
        })
    }
    pub fn name(&self) -> &str {
        self.palette.named().unwrap_or(match self.mode() {
            ThemeMode::Dark => "dark",
            ThemeMode::Light => "light",
            ThemeMode::Mono => "mono",
        })
    }
    pub fn mode(&self) -> ThemeMode {
        self.palette.mode
    }
    /// No hue anywhere: focus, severity and identity must lean on style and symbols.
    pub fn is_mono(&self) -> bool {
        self.palette.tier == ColorTier::NoColor
    }
    /// Readable secondary text: muted colour, or italic inherited pair in mono.
    /// Terminal DIM is reserved for decorative rules.
    pub fn quiet_chrome(&self) -> Style {
        match self.palette.role(Role::Muted) {
            ratatui::style::Color::Reset => self.body().add_modifier(Modifier::ITALIC),
            muted => self.body().fg(muted),
        }
    }
    /// Separators and borders: present, never competing with the text they frame.
    pub fn rule(&self) -> Style {
        match self.palette.role(Role::Rule) {
            ratatui::style::Color::Reset => self.body().add_modifier(Modifier::DIM),
            rule => self.body().fg(rule),
        }
    }
    /// The one accent colour at normal weight, for lines that must not also be bold.
    pub fn accent(&self) -> Style {
        self.body().fg(self.palette.chrome())
    }
    /// Focus labels use bold; reverse video is reserved for selected rows.
    pub fn focus_label(&self) -> Style {
        self.chrome()
    }
    pub fn event_accent(&self) -> Style {
        self.body()
            .fg(self.palette.chrome())
            .add_modifier(Modifier::BOLD)
    }
    pub fn chrome(&self) -> Style {
        self.body()
            .fg(self.palette.chrome())
            .add_modifier(Modifier::BOLD)
    }
    pub fn author(&self, nick: &str, slot: usize) -> Style {
        self.body()
            .fg(self.palette.member(nick, slot))
            .add_modifier(Modifier::BOLD)
    }
    pub fn body(&self) -> Style {
        Style::default()
            .fg(self.palette.text())
            .bg(self.palette.background())
    }
    /// The nine roles every screen draws from: text, quiet, accent, focus, success, warning,
    /// error, border and selected. Panels, strips and cards all go through these, so a colour
    /// means the same thing everywhere and mono carries the same distinctions as symbols and
    /// weight instead.
    pub fn success(&self) -> Style {
        self.semantic(Role::Success, Modifier::BOLD)
    }
    pub fn warning(&self) -> Style {
        self.semantic(Role::Warning, Modifier::BOLD)
    }
    pub fn error(&self) -> Style {
        self.semantic(Role::Error, Modifier::BOLD)
    }
    pub fn border(&self) -> Style {
        self.rule()
    }
    /// Semantic tags, headings and trail text share the active palette.
    pub fn role_style(&self, role: &str) -> Style {
        if role == "selection_text" {
            return self.selected();
        }
        if self.palette.legacy {
            return match role {
                "free" | "diff_added" => self.success(),
                "paid" => self.warning(),
                "diff_removed" => self.error(),
                "dim_text" => self.quiet_chrome(),
                "heading" => self.focus_label(),
                _ => self.accent(),
            };
        }
        self.body().fg(self.palette.semantic(role))
    }
    /// Explicit selection pair in colour; reverse the inherited pair in mono.
    pub fn selected(&self) -> Style {
        if let Some((fg, bg)) = self.palette.selection() {
            // Keep reverse as the shared selection signal for row fillers. Supply
            // the inverse explicit pair so it is readable before final composition too.
            self.body()
                .fg(bg)
                .bg(fg)
                .add_modifier(Modifier::BOLD | Modifier::REVERSED)
        } else {
            self.focus_label().add_modifier(Modifier::REVERSED)
        }
    }
    fn semantic(&self, role: Role, mono: Modifier) -> Style {
        match self.palette.role(role) {
            ratatui::style::Color::Reset => self.body().add_modifier(mono),
            colour => self.body().fg(colour).add_modifier(Modifier::BOLD),
        }
    }
    /// A framed surface: rounded quiet border, the title padded away from the corners in
    /// bold, one column of padding inside. An empty title draws no label. Reverse video is
    /// kept for the one focused element, so a title here is weight, not a bar.
    pub fn panel<'a>(&self, title: &'a str) -> Block<'a> {
        self.framed(
            title,
            self.body()
                .fg(self.palette.text())
                .add_modifier(Modifier::BOLD),
        )
    }
    /// A panel that has the keys: the same frame with the title as the focus label.
    pub fn panel_focused<'a>(&self, title: &'a str) -> Block<'a> {
        self.framed(title, self.focus_label())
    }
    pub fn surface(&self) -> Style {
        if self.palette.legacy {
            self.body()
        } else {
            self.body()
                .fg(self.palette.text())
                .bg(self.palette.data.background("surface", self.palette.tier))
        }
    }
    fn framed<'a>(&self, title: &'a str, title_style: Style) -> Block<'a> {
        let block = Block::bordered()
            .style(self.surface())
            .border_type(BorderType::Rounded)
            .border_style(self.border())
            .padding(Padding::horizontal(1));
        if title.is_empty() {
            block
        } else {
            block.title(Span::styled(format!(" {title} "), title_style))
        }
    }
    /// A surface that owns the screen: plain lines with an accented focus label.
    /// Use the same glyph set as ordinary panels; heavy lines lack font coverage
    /// in some terminals. Mono retains a bold title and edge.
    pub fn overlay<'a>(&self, title: &'a str) -> Block<'a> {
        let edge = if self.is_mono() {
            self.body().add_modifier(Modifier::BOLD)
        } else {
            self.accent().add_modifier(Modifier::BOLD)
        };
        let block = Block::bordered()
            .style(self.surface())
            .border_type(BorderType::Plain)
            .border_style(edge)
            .padding(Padding::horizontal(1));
        if title.is_empty() {
            block
        } else {
            block.title(Span::styled(format!(" {title} "), self.focus_label()))
        }
    }
    /// Quiet everything on screen outside `keep`, so the overlay is the only live thing.
    /// Dark and mono add the terminal's faint; a light theme has no faint (it would be
    /// stripped to a blend), so it flattens colour to the quiet grey instead.
    pub fn dim_outside(&self, buf: &mut Buffer, area: Rect, keep: Rect) {
        let area = area.intersection(buf.area);
        let flatten = self.mode() == ThemeMode::Light && !self.is_mono();
        let quiet = self.palette.role(Role::Muted);
        for y in area.y..area.bottom() {
            for x in area.x..area.right() {
                if keep.contains((x, y).into()) {
                    continue;
                }
                let cell = &mut buf[(x, y)];
                if flatten {
                    cell.fg = quiet;
                    cell.modifier
                        .remove(Modifier::BOLD | Modifier::DIM | Modifier::REVERSED);
                    if quiet == ratatui::style::Color::Reset {
                        cell.modifier.insert(Modifier::ITALIC);
                    }
                } else {
                    let style = self.quiet_chrome();
                    cell.fg = style.fg.unwrap_or(ratatui::style::Color::Reset);
                    // Reversed cells would turn the quiet colour into a solid block.
                    cell.modifier
                        .remove(Modifier::DIM | Modifier::BOLD | Modifier::REVERSED);
                    cell.modifier.insert(style.add_modifier);
                }
            }
        }
    }
}

/// Compatibility swatches for cached markdown and animation input. The final palette
/// pass resolves these onto the selected semantic theme, preserving legacy snapshots.
pub mod legacy {
    use ratatui::style::Color;
    pub const QUIET: Color = Color::DarkGray;
    pub const CODE: Color = Color::Yellow;
    pub const LINK: Color = Color::Cyan;
    pub const TEXT: Color = Color::White;
    pub const SECONDARY: Color = Color::Gray;
    pub const SUCCESS: Color = Color::Green;
    pub const ERROR: Color = Color::Red;
    pub const BLUE: Color = Color::Blue;
    pub const BRIGHT_BLUE: Color = Color::LightBlue;
    pub const MAGENTA: Color = Color::Magenta;
    pub const BRIGHT_RED: Color = Color::LightRed;
    pub const BRIGHT_GREEN: Color = Color::LightGreen;
    pub const BRIGHT_YELLOW: Color = Color::LightYellow;
    pub const BRIGHT_CYAN: Color = Color::LightCyan;
    pub const BRIGHT_MAGENTA: Color = Color::LightMagenta;
    pub const BANNER_BACKGROUND: Color = Color::Rgb(12, 15, 22);
    pub const BANNER_ERROR: Color = Color::Rgb(235, 65, 54);
}

#[cfg(test)]
mod dim_tests {
    use super::*;
    use crate::fx::{ColorTier, ThemeMode};
    use ratatui::style::Modifier;

    #[test]
    fn dimming_drops_reversed_in_dark_and_light() {
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            let theme = Theme::with_mode(ColorTier::TrueColor, mode);
            let area = Rect::new(0, 0, 4, 1);
            let mut buf = Buffer::empty(area);
            buf.set_style(area, Style::default().add_modifier(Modifier::REVERSED));
            theme.dim_outside(&mut buf, area, Rect::default());
            assert!(
                !buf[(1, 0)].modifier.contains(Modifier::REVERSED),
                "{mode:?}"
            );
        }
    }
}
