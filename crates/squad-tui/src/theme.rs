//! Stable palette identities and default-foreground prose.
use crate::fx::{ColorTier, Palette, Role, ThemeMode};
use ratatui::{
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
            palette: Palette::with_mode(tier, mode),
        }
    }
    pub fn mode(&self) -> ThemeMode {
        self.palette.mode
    }
    /// No hue anywhere: focus, severity and identity must lean on style and symbols.
    pub fn is_mono(&self) -> bool {
        self.palette.tier == ColorTier::NoColor
    }
    /// Quiet text. Dark and mono dim the default foreground; light themes use a real
    /// grey, because dimmed black on white falls under text contrast.
    pub fn quiet_chrome(&self) -> Style {
        match self.palette.role(Role::Muted) {
            ratatui::style::Color::Reset => {
                if self.mode() == ThemeMode::Light && !self.is_mono() {
                    Style::default()
                } else {
                    Style::default().add_modifier(Modifier::DIM)
                }
            }
            muted => Style::default().fg(muted),
        }
    }
    /// Separators and borders: present, never competing with the text they frame.
    pub fn rule(&self) -> Style {
        match self.palette.role(Role::Rule) {
            ratatui::style::Color::Reset => Style::default().add_modifier(Modifier::DIM),
            rule => Style::default().fg(rule),
        }
    }
    /// The one accent colour at normal weight, for lines that must not also be bold.
    pub fn accent(&self) -> Style {
        Style::default().fg(self.palette.chrome())
    }
    /// A focused panel's label. Colour alone must not say "focused", so mono reverses it.
    pub fn focus_label(&self) -> Style {
        if self.is_mono() {
            self.chrome().add_modifier(Modifier::REVERSED)
        } else {
            self.chrome()
        }
    }
    pub fn event_accent(&self) -> Style {
        Style::default()
            .fg(self.palette.chrome())
            .add_modifier(Modifier::BOLD)
    }
    pub fn chrome(&self) -> Style {
        Style::default()
            .fg(self.palette.chrome())
            .add_modifier(Modifier::BOLD)
    }
    pub fn author(&self, nick: &str, slot: usize) -> Style {
        Style::default()
            .fg(self.palette.member(nick, slot))
            .add_modifier(Modifier::BOLD)
    }
    pub fn body(&self) -> Style {
        Style::default()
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
    /// The highlighted row of a list. Reverse video survives every colour tier.
    pub fn selected(&self) -> Style {
        Style::default().add_modifier(Modifier::REVERSED)
    }
    fn semantic(&self, role: Role, mono: Modifier) -> Style {
        match self.palette.role(role) {
            ratatui::style::Color::Reset => Style::default().add_modifier(mono),
            colour => Style::default().fg(colour).add_modifier(Modifier::BOLD),
        }
    }
    /// A framed surface: rounded quiet border, the title padded away from the corners and
    /// drawn as the focus label, one column of padding inside. An empty title draws no label.
    pub fn panel<'a>(&self, title: &'a str) -> Block<'a> {
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(self.border())
            .padding(Padding::horizontal(1));
        if title.is_empty() {
            block
        } else {
            block.title(Span::styled(format!(" {title} "), self.focus_label()))
        }
    }
}
