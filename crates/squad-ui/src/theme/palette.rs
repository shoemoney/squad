//! Broadcast-night colour identity. Interpolation is perceptual, never RGB rainbow mixing.
use crate::fx::caps::{ColorTier, ThemeMode};
use ratatui::{
    buffer::Buffer,
    style::{Color, Modifier, Style},
};
use std::{collections::HashMap, hash::Hash};

/// Most adjacent terminal cells use the same colour. Avoid hashing each cell,
/// while retaining a frame-local map for the less common alternating colours.
#[derive(Default)]
struct FrameColorCache<K, V> {
    last: Option<(K, V)>,
    values: HashMap<K, V>,
}
impl<K: Copy + Eq + Hash, V: Copy> FrameColorCache<K, V> {
    fn get_or_insert_with(&mut self, key: K, value: impl FnOnce() -> V) -> V {
        if let Some((previous, value)) = self.last
            && previous == key
        {
            return value;
        }
        let value = *self.values.entry(key).or_insert_with(value);
        self.last = Some((key, value));
        value
    }
}

/// The main accent and chrome colour: a mid blue, #4A9EF5 (7.5:1 on the dark background).
pub const ACCENT: Color = Color::Rgb(74, 158, 245);
/// Old name kept for the banner effect, which still calls its chrome colour "gold".
pub const GOLD: Color = ACCENT;
pub const MEMBERS: [&str; 7] = [
    "claude",
    "fable",
    "openai",
    "gemini",
    "grok",
    "muse",
    "perplexity",
];
pub const SIGNATURES: [Color; 7] = [
    Color::Rgb(224, 130, 90),
    Color::Rgb(167, 139, 250),
    Color::Rgb(25, 195, 154),
    Color::Rgb(91, 155, 255),
    Color::Rgb(230, 233, 239),
    Color::Rgb(255, 79, 163),
    Color::Rgb(172, 214, 76),
];
static INDEXED_SIGNATURES: std::sync::LazyLock<[Color; 7]> =
    std::sync::LazyLock::new(|| SIGNATURES.map(cube256));

pub const ANSI_MEMBERS: [Color; 12] = [
    Color::Yellow,
    Color::Magenta,
    Color::Green,
    Color::Cyan,
    Color::Blue,
    Color::LightMagenta,
    Color::LightRed,
    Color::LightGreen,
    Color::LightYellow,
    Color::LightBlue,
    Color::LightCyan,
    Color::White,
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oklch {
    pub l: f64,
    pub c: f64,
    pub h: f64,
}
impl Oklch {
    pub fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        fn linear(v: u8) -> f64 {
            let v = f64::from(v) / 255.;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        }
        let (r, g, b) = (linear(r), linear(g), linear(b));
        let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
        let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
        let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
        let a = 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s;
        let b = 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s;
        Self {
            l: 0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
            c: a.hypot(b),
            h: b.atan2(a).to_degrees().rem_euclid(360.),
        }
    }
    fn linear_rgb(self) -> [f64; 3] {
        let (a, b) = (
            self.c * self.h.to_radians().cos(),
            self.c * self.h.to_radians().sin(),
        );
        let l = (self.l + 0.3963377774 * a + 0.2158037573 * b).powi(3);
        let m = (self.l - 0.1055613458 * a - 0.0638541728 * b).powi(3);
        let s = (self.l - 0.0894841775 * a - 1.2914855480 * b).powi(3);
        [
            4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
            -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
            -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s,
        ]
    }
    /// Reduce chroma at fixed hue/lightness to fit sRGB, avoiding clipped gradient bands.
    pub fn color(self) -> Color {
        let mut mapped = Self {
            l: self.l.clamp(0., 1.),
            c: self.c.max(0.),
            ..self
        };
        let (mut lo, mut hi) = (0., mapped.c);
        // In-gamut colours need no chroma search. The old loop repeatedly
        // tested the identical value sixteen times in this common case.
        let in_gamut = mapped.linear_rgb().iter().all(|v| (0. ..=1.).contains(v));
        if in_gamut {
            lo = mapped.c;
        }
        for _ in 0..if in_gamut { 0 } else { 16 } {
            if mapped.linear_rgb().iter().all(|v| (0. ..=1.).contains(v)) {
                lo = mapped.c;
            } else {
                hi = mapped.c;
            }
            mapped.c = (lo + hi) * 0.5;
        }
        mapped.c = lo;
        let rgb = mapped.linear_rgb().map(|v| {
            let v = v.clamp(0., 1.);
            let encoded = if v <= 0.0031308 {
                12.92 * v
            } else {
                1.055 * v.powf(1. / 2.4) - 0.055
            };
            (encoded * 255.).round() as u8
        });
        Color::Rgb(rgb[0], rgb[1], rgb[2])
    }
    pub fn mix(self, other: Self, t: f64) -> Self {
        let t = t.clamp(0., 1.);
        let mut a = self;
        let mut b = other;
        if a.c < 0.0001 {
            a.h = b.h;
        }
        if b.c < 0.0001 {
            b.h = a.h;
        }
        let arc = (b.h - a.h + 180.).rem_euclid(360.) - 180.;
        Self {
            l: a.l + (b.l - a.l) * t,
            c: a.c + (b.c - a.c) * t,
            h: (a.h + arc * t).rem_euclid(360.),
        }
    }
}
pub fn interpolate(a: Color, b: Color, t: f64) -> Color {
    match (a, b) {
        (Color::Rgb(r, g, b), Color::Rgb(r2, g2, b2)) => Oklch::from_rgb(r, g, b)
            .mix(Oklch::from_rgb(r2, g2, b2), t)
            .color(),
        _ => {
            if t < 0.5 {
                a
            } else {
                b
            }
        }
    }
}
/// Nearest xterm cube entry; deliberately independent of emulator-specific ANSI slots.
pub fn cube256(color: Color) -> Color {
    fn nearest(v: u8) -> u8 {
        [0u8, 95, 135, 175, 215, 255]
            .iter()
            .enumerate()
            .min_by_key(|(_, n)| (i16::from(v) - i16::from(**n)).abs())
            .map(|(i, _)| i as u8)
            .unwrap_or(0)
    }
    match color {
        Color::Rgb(r, g, b) => Color::Indexed(16 + 36 * nearest(r) + 6 * nearest(g) + nearest(b)),
        _ => color,
    }
}
/// Light-terminal member colours for the ANSI-16 tier. xterm's own table makes green, cyan
/// and yellow nearly invisible on white (about 2:1), so only red, blue and magenta are used,
/// and the rest repeat and lean on the nick text.
pub const ANSI_MEMBERS_LIGHT: [Color; 12] = [
    Color::Red,
    Color::Blue,
    Color::Magenta,
    Color::Reset,
    Color::Red,
    Color::Blue,
    Color::Magenta,
    Color::Reset,
    Color::Red,
    Color::Blue,
    Color::Magenta,
    Color::Reset,
];
/// Foreground of an ordinary glyph on a light background.
pub const LIGHT_BACKGROUND: (u8, u8, u8) = (255, 255, 255);
pub const DARK_BACKGROUND: (u8, u8, u8) = (0, 0, 0);
/// Text needs 4.5:1 (WCAG AA); borders and glyphs need 3:1.
pub const TEXT_CONTRAST: f64 = 4.5;
pub const GLYPH_CONTRAST: f64 = 3.0;

/// Semantic colours beyond member identity. Every one has a dark and a light value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    Accent,
    Error,
    Warning,
    Success,
    Link,
    Code,
    /// Quiet text. `Color::Reset` means "default foreground, dimmed".
    Muted,
    /// Separators and borders. `Color::Reset` means "default foreground, dimmed".
    Rule,
}
impl Role {
    pub const ALL: [Self; 8] = [
        Self::Accent,
        Self::Error,
        Self::Warning,
        Self::Success,
        Self::Link,
        Self::Code,
        Self::Muted,
        Self::Rule,
    ];
    pub fn min_contrast(self) -> f64 {
        if self == Self::Rule {
            GLYPH_CONTRAST
        } else {
            TEXT_CONTRAST
        }
    }
}

fn role_rgb(mode: ThemeMode, role: Role) -> Option<(u8, u8, u8)> {
    match (mode, role) {
        (ThemeMode::Mono, _) => None,
        (ThemeMode::Dark, Role::Accent) => Some((74, 158, 245)),
        (ThemeMode::Dark, Role::Error) => Some((255, 95, 95)),
        (ThemeMode::Dark, Role::Warning) => Some((255, 196, 0)),
        (ThemeMode::Dark, Role::Success) => Some((80, 220, 140)),
        (ThemeMode::Dark, Role::Link) => Some((110, 200, 255)),
        (ThemeMode::Dark, Role::Code) => Some((230, 200, 120)),
        (ThemeMode::Dark, Role::Muted) => Some((145, 149, 157)),
        (ThemeMode::Dark, Role::Rule) => None,
        (ThemeMode::Light, Role::Accent) => Some((0, 84, 184)),
        (ThemeMode::Light, Role::Error) => Some((176, 32, 32)),
        (ThemeMode::Light, Role::Warning) => Some((130, 90, 0)),
        (ThemeMode::Light, Role::Success) => Some((0, 104, 52)),
        (ThemeMode::Light, Role::Link) => Some((0, 84, 166)),
        (ThemeMode::Light, Role::Code) => Some((120, 50, 130)),
        (ThemeMode::Light, Role::Muted) => Some((89, 89, 89)),
        (ThemeMode::Light, Role::Rule) => Some((118, 118, 118)),
    }
}
fn role_ansi(mode: ThemeMode, role: Role) -> Color {
    match (mode, role) {
        (ThemeMode::Mono, _) => Color::Reset,
        (ThemeMode::Dark, Role::Accent) => Color::LightCyan,
        (ThemeMode::Dark, Role::Error) => Color::LightRed,
        (ThemeMode::Dark, Role::Warning) => Color::Yellow,
        (ThemeMode::Dark, Role::Success) => Color::LightGreen,
        (ThemeMode::Dark, Role::Link) => Color::LightCyan,
        (ThemeMode::Dark, Role::Code) => Color::Yellow,
        (ThemeMode::Dark, Role::Muted) => Color::Gray,
        (ThemeMode::Dark, Role::Rule) => Color::Reset,
        (ThemeMode::Light, Role::Accent) => Color::Blue,
        (ThemeMode::Light, Role::Error) => Color::Red,
        (ThemeMode::Light, Role::Warning) => Color::Magenta,
        (ThemeMode::Light, Role::Success) => Color::Reset,
        (ThemeMode::Light, Role::Link) => Color::Blue,
        (ThemeMode::Light, Role::Code) => Color::Magenta,
        (ThemeMode::Light, Role::Muted) => Color::Reset,
        (ThemeMode::Light, Role::Rule) => Color::DarkGray,
    }
}

static LIGHT_SIGNATURES: std::sync::LazyLock<[Color; 7]> = std::sync::LazyLock::new(|| {
    SIGNATURES.map(|c| match c {
        Color::Rgb(r, g, b) => {
            let dark = Oklch::from_rgb(r, g, b);
            Oklch {
                l: LIGHT_LIGHTNESS,
                c: dark.c.min(0.15),
                h: dark.h,
            }
            .color()
        }
        other => other,
    })
});
static LIGHT_INDEXED_SIGNATURES: std::sync::LazyLock<[Color; 7]> =
    std::sync::LazyLock::new(|| LIGHT_SIGNATURES.map(indexed256));
/// Oklab lightness of every light-theme member colour: about 6:1 against white.
const LIGHT_LIGHTNESS: f64 = 0.5;

#[derive(Debug, Clone)]
pub struct Palette {
    pub tier: ColorTier,
    pub mode: ThemeMode,
    slots: [Color; 12],
    pub data: std::sync::Arc<crate::theme::data::ThemeData>,
    pub legacy: bool,
    mapped_roles: std::sync::Arc<std::collections::BTreeMap<&'static str, Color>>,
}
impl Palette {
    /// The dark palette; the tier alone decides how it degrades.
    pub fn new(tier: ColorTier) -> Self {
        Self::with_mode(tier, ThemeMode::Dark)
    }
    pub fn with_mode(tier: ColorTier, mode: ThemeMode) -> Self {
        let (tier, mode) = match (tier, mode) {
            (ColorTier::NoColor, _) | (_, ThemeMode::Mono) => (ColorTier::NoColor, ThemeMode::Mono),
            other => other,
        };
        let light = mode == ThemeMode::Light;
        let mut slots = [Color::Reset; 12];
        if light {
            slots[..7].copy_from_slice(&*LIGHT_SIGNATURES);
        } else {
            slots[..7].copy_from_slice(&SIGNATURES);
        }
        let mut hues: Vec<f64> = SIGNATURES
            .iter()
            .map(|c| match *c {
                Color::Rgb(r, g, b) => Oklch::from_rgb(r, g, b).h,
                _ => unreachable!(),
            })
            .collect();
        for slot in &mut slots[7..] {
            let distance = |h: f64| {
                hues.iter()
                    .map(|used| {
                        let d = (h - used).abs();
                        d.min(360. - d)
                    })
                    .fold(360., f64::min)
            };
            let hue = (0..360)
                .max_by(|a, b| distance(f64::from(*a)).total_cmp(&distance(f64::from(*b))))
                .unwrap_or(0) as f64;
            *slot = Oklch {
                l: if light { LIGHT_LIGHTNESS } else { 0.74 },
                c: 0.15,
                h: hue,
            }
            .color();
            hues.push(hue);
        }
        let mut colors = std::collections::BTreeMap::new();
        for role in crate::theme::data::ROLES {
            colors.insert((*role).into(), Color::Reset);
        }
        for role in Role::ALL {
            colors.insert(
                role_key(role).into(),
                role_rgb(mode, role).map_or(Color::Reset, |(r, g, b)| Color::Rgb(r, g, b)),
            );
        }
        let data = crate::theme::data::ThemeData {
            name: match mode {
                ThemeMode::Dark => "dark",
                ThemeMode::Light => "light",
                ThemeMode::Mono => "mono",
            }
            .into(),
            light,
            colors,
            members: slots,
        };
        Self {
            tier,
            mode,
            slots,
            data: std::sync::Arc::new(data),
            legacy: true,
            mapped_roles: std::sync::Arc::new(Default::default()),
        }
    }
    pub fn from_data(tier: ColorTier, data: crate::theme::data::ThemeData) -> Self {
        let mut palette = Self::with_mode(tier, data.mode());
        if tier == ColorTier::Ansi16 {
            palette.use_sixteen(&data);
            palette.data = std::sync::Arc::new(data);
            palette.legacy = false;
        } else if tier != ColorTier::NoColor {
            palette.slots = data.members.map(|c| {
                data.emitted(
                    c,
                    tier,
                    &[data.color("background"), data.color("surface")],
                    TEXT_CONTRAST,
                )
            });
            palette.mapped_roles = std::sync::Arc::new(
                crate::theme::data::ROLES
                    .iter()
                    .copied()
                    .filter(|r| !["background", "surface", "selection"].contains(r))
                    .map(|r| (r, data.foreground(r, tier)))
                    .collect(),
            );
            palette.data = std::sync::Arc::new(data);
            palette.legacy = false;
        }
        palette
    }
    /// Soft theme colours round to the same few of 16, so this tier takes hand-picked ones.
    /// Pure black or white in a theme stays plain, so a mono-based theme gets no hues.
    fn use_sixteen(&mut self, data: &crate::theme::data::ThemeData) {
        let light = data.light;
        let plain = if light { Color::Black } else { Color::White };
        let hueless = |c| matches!(c, Color::Rgb(0, 0, 0) | Color::Rgb(255, 255, 255));
        let members = if light {
            ANSI_MEMBERS_LIGHT
        } else {
            ANSI_MEMBERS
        };
        self.slots = std::array::from_fn(|i| match members[i] {
            _ if hueless(data.members[i]) => plain,
            Color::Reset => plain,
            // xterm's two blues and its plain magenta are under 4.5:1 on black.
            Color::Blue | Color::LightBlue if !light => Color::LightCyan,
            Color::Magenta if !light => Color::LightMagenta,
            colour => colour,
        });
        let pick = |name: &str| {
            let role = match name {
                "accent" | "heading" | "trail" => Role::Accent,
                "error" | "diff_removed" => Role::Error,
                "warning" | "paid" => Role::Warning,
                "success" | "diff_added" | "free" => Role::Success,
                "link" | "info" => Role::Link,
                "code" => Role::Code,
                "dim_text" => Role::Muted,
                "border" => Role::Rule,
                "selection_text" => return data.foreground(name, ColorTier::Ansi16),
                _ => return plain,
            };
            match role_ansi(data.mode(), role) {
                _ if hueless(data.color(name)) => plain,
                Color::Reset => plain,
                colour => colour,
            }
        };
        self.mapped_roles = std::sync::Arc::new(
            crate::theme::data::ROLES
                .iter()
                .copied()
                .filter(|r| !["background", "surface", "selection"].contains(r))
                .map(|r| (r, pick(r)))
                .collect(),
        );
    }
    pub fn semantic(&self, role: &str) -> Color {
        self.mapped_roles.get(role).copied().unwrap_or(Color::Reset)
    }
    pub fn named(&self) -> Option<&str> {
        (!self.legacy).then_some(self.data.name.as_str())
    }
    pub fn background(&self) -> Color {
        if self.legacy {
            Color::Reset
        } else {
            self.data.background("background", self.tier)
        }
    }
    pub fn text(&self) -> Color {
        if self.legacy {
            Color::Reset
        } else {
            self.semantic("text")
        }
    }
    pub fn selection(&self) -> Option<(Color, Color)> {
        (!self.legacy).then(|| {
            (
                self.semantic("selection_text"),
                self.data.background("selection", self.tier),
            )
        })
    }
    fn slot_index(nick: &str, roster_slot: usize) -> usize {
        // Default-lineup nicknames keep a signature colour of their own family.
        let nick = match nick {
            "haiku" | "opus" => "claude",
            other => other,
        };
        MEMBERS
            .iter()
            .position(|member| *member == nick)
            .unwrap_or(roster_slot.min(11))
    }
    pub fn member(&self, nick: &str, roster_slot: usize) -> Color {
        if nick == "me" {
            return self.text();
        }
        let slot = Self::slot_index(nick, roster_slot);
        if !self.legacy {
            return self.slots[slot];
        }
        let light = self.mode == ThemeMode::Light;
        match self.tier {
            ColorTier::TrueColor => self.slots[slot],
            ColorTier::Indexed256 if light => indexed256(self.slots[slot]),
            ColorTier::Indexed256 => cube256(self.slots[slot]),
            ColorTier::Ansi16 if light => ANSI_MEMBERS_LIGHT[slot],
            ColorTier::Ansi16 => ANSI_MEMBERS[slot],
            ColorTier::NoColor => Color::Reset,
        }
    }
    /// Startup sweep colours obey the same terminal tier as roster identities.
    pub fn signatures(&self) -> &[Color] {
        if !self.legacy {
            return &self.slots[..7];
        }
        let light = self.mode == ThemeMode::Light;
        match self.tier {
            ColorTier::TrueColor if light => &*LIGHT_SIGNATURES,
            ColorTier::TrueColor => &SIGNATURES,
            ColorTier::Indexed256 if light => &*LIGHT_INDEXED_SIGNATURES,
            ColorTier::Indexed256 => &*INDEXED_SIGNATURES,
            ColorTier::Ansi16 if light => &ANSI_MEMBERS_LIGHT[..7],
            ColorTier::Ansi16 => &ANSI_MEMBERS[..7],
            ColorTier::NoColor => &[],
        }
    }
    /// One semantic colour, already reduced to the terminal tier. `Reset` for the
    /// quiet roles in dark themes and for every role in mono: callers dim instead.
    pub fn role(&self, role: Role) -> Color {
        if !self.legacy {
            let key = match role {
                Role::Accent => "accent",
                Role::Error => "error",
                Role::Warning => "warning",
                Role::Success => "success",
                Role::Link => "link",
                Role::Code => "code",
                Role::Muted => "dim_text",
                Role::Rule => "border",
            };
            return self.semantic(key);
        }
        match self.tier {
            ColorTier::NoColor => Color::Reset,
            ColorTier::Ansi16 => role_ansi(self.mode, role),
            ColorTier::TrueColor => self.data.role(role),
            ColorTier::Indexed256 => match self.data.role(role) {
                Color::Rgb(r, g, b) => {
                    if self.mode == ThemeMode::Light {
                        indexed256(Color::Rgb(r, g, b))
                    } else {
                        cube256(Color::Rgb(r, g, b))
                    }
                }
                other => other,
            },
        }
    }
    pub fn chrome(&self) -> Color {
        if !self.legacy {
            return self.role(Role::Accent);
        }
        match self.tier {
            ColorTier::TrueColor if self.mode == ThemeMode::Dark => GOLD,
            ColorTier::Indexed256 if self.mode == ThemeMode::Dark => cube256(GOLD),
            _ => self.role(Role::Accent),
        }
    }
    /// Bring a colour produced elsewhere (markdown, syntax themes, effects) onto this
    /// palette: reduce it to the terminal tier, and keep it readable on a light background.
    pub fn adapt(&self, color: Color) -> Color {
        if !self.legacy {
            let data = &self.data;
            if color == Color::Reset {
                return self.text();
            }
            if self.slots.contains(&color) || self.mapped_roles.values().any(|c| *c == color) {
                return color;
            }
            let semantic = match color {
                crate::theme::legacy::QUIET | crate::theme::legacy::SECONDARY => Some("dim_text"),
                crate::theme::legacy::CODE => Some("code"),
                crate::theme::legacy::LINK => Some("link"),
                crate::theme::legacy::ERROR => Some("error"),
                crate::theme::legacy::SUCCESS => Some("success"),
                _ => None,
            };
            if let Some(role) = semantic {
                return self.semantic(role);
            }
            // Syntax and effect output is mapped to the nearest semantic swatch.
            let swatch = data
                .colors
                .iter()
                .filter(|(key, _)| !["background", "surface", "selection"].contains(&key.as_str()))
                .map(|(_, c)| *c)
                .chain(data.members)
                .min_by_key(|c| {
                    let a = to_rgb(color).unwrap_or((0, 0, 0));
                    let b = to_rgb(*c).unwrap();
                    (i32::from(a.0) - i32::from(b.0)).pow(2)
                        + (i32::from(a.1) - i32::from(b.1)).pow(2)
                        + (i32::from(a.2) - i32::from(b.2)).pow(2)
                })
                .unwrap_or(data.color("text"));
            return data.emitted(
                swatch,
                self.tier,
                &[data.color("background"), data.color("surface")],
                TEXT_CONTRAST,
            );
        }
        match (self.tier, self.mode) {
            (ColorTier::NoColor, _) => Color::Reset,
            (ColorTier::TrueColor, ThemeMode::Dark) => color,
            (tier, ThemeMode::Dark) => map_color(color, tier),
            (tier, _) => adapt_light(color, tier),
        }
    }
    /// The monochrome equivalent of a style: no colour, but what the colour meant survives
    /// as a modifier (quiet grey stays dim, inline code stays emphasised).
    pub fn mono_style(&self, mut style: Style) -> Style {
        match style.fg {
            Some(Color::DarkGray | Color::Gray | Color::Indexed(8)) => {
                style.add_modifier.insert(Modifier::DIM);
            }
            Some(Color::Yellow | Color::LightYellow) => {
                style.add_modifier.insert(Modifier::BOLD);
            }
            _ => {}
        }
        style.fg = None;
        style.bg = None;
        style
    }
    /// The theme's version of a style the markdown reader stored.
    pub fn reader_style(&self, style: Style) -> Style {
        if self.tier == ColorTier::NoColor {
            return self.mono_style(style);
        }
        let role = match style.fg {
            Some(crate::theme::legacy::QUIET) => Role::Muted,
            Some(crate::theme::legacy::CODE) => Role::Code,
            Some(crate::theme::legacy::LINK) => Role::Link,
            _ => return style,
        };
        style.fg(self.role(role))
    }
    /// Final pass over a finished frame: nothing leaves it that this terminal cannot
    /// show or that disappears into the background.
    pub fn finish_buffer(&self, buffer: &mut Buffer) {
        if !self.legacy {
            let data = &self.data;
            let bg = self.background();
            let surface = data.background("surface", self.tier);
            let quiet = self.semantic("dim_text");
            let selection = self.selection().unwrap();
            let mut cache = FrameColorCache::default();
            let mut text_cache = FrameColorCache::default();
            for cell in &mut buffer.content {
                // Explicit selection colours are already mapped. Reverse styles must also
                // retain a readable pair when their foreground becomes the background.
                if cell.modifier.contains(Modifier::REVERSED) {
                    let (fg, bg) = selection;
                    cell.fg = fg;
                    cell.bg = bg;
                    cell.modifier.remove(Modifier::REVERSED | Modifier::DIM);
                } else {
                    if cell.bg != surface {
                        cell.bg = bg;
                    }
                    cell.fg = cache.get_or_insert_with(cell.fg, || self.adapt(cell.fg));
                    // A border swatch is allowed 3:1; if cached syntax or a custom
                    // role shares that swatch, ordinary letters still need 4.5:1.
                    if cell.symbol().chars().any(char::is_alphanumeric) {
                        let pair = (cell.fg, cell.bg);
                        cell.fg = text_cache.get_or_insert_with(pair, || {
                            if contrast_ratio(to_rgb(pair.0).unwrap(), to_rgb(pair.1).unwrap())
                                + 1e-8
                                < TEXT_CONTRAST
                            {
                                data.emitted(
                                    pair.0,
                                    self.tier,
                                    &[data.color("background"), data.color("surface")],
                                    TEXT_CONTRAST,
                                )
                            } else {
                                pair.0
                            }
                        });
                    }
                }
                if cell.modifier.contains(Modifier::DIM) {
                    cell.modifier.remove(Modifier::DIM);
                    cell.fg = quiet;
                }
            }
            return;
        }
        if self.tier == ColorTier::TrueColor && self.mode == ThemeMode::Dark {
            return;
        }
        if self.tier == ColorTier::NoColor {
            for cell in &mut buffer.content {
                if matches!(cell.fg, Color::DarkGray | Color::Gray | Color::Indexed(8)) {
                    cell.modifier.insert(Modifier::DIM);
                }
                cell.fg = Color::Reset;
                cell.bg = Color::Reset;
            }
            return;
        }
        let mut cache = FrameColorCache::default();
        let mut map = |color: Color| {
            if color == Color::Reset {
                return color;
            }
            cache.get_or_insert_with(color, || self.adapt(color))
        };
        let light = self.mode == ThemeMode::Light;
        let quiet = self.role(Role::Muted);
        for cell in &mut buffer.content {
            cell.fg = map(cell.fg);
            cell.bg = if light && self.tier != ColorTier::NoColor {
                map_color(cell.bg, self.tier)
            } else {
                map(cell.bg)
            };
            if light && cell.modifier.contains(Modifier::DIM) {
                // Faint is the terminal's own blend of the foreground into the background: dark
                // text on white fades to about 1.6:1 in kitty. Quiet text gets a real grey instead.
                cell.modifier.remove(Modifier::DIM);
                if cell.fg == Color::Reset {
                    cell.fg = quiet;
                    // The 16-colour light tier has no grey that meets text contrast, so quiet
                    // text is set apart by slant instead of being the same as body text.
                    if quiet == Color::Reset {
                        cell.modifier.insert(Modifier::ITALIC);
                    }
                }
            }
            // xterm's blue (#0000ee) is 2.2:1 on black; the bright blue is the readable one.
            if self.tier == ColorTier::Ansi16 && !light && cell.fg == Color::Blue {
                cell.fg = Color::LightBlue;
            }
        }
    }
    pub fn body(&self) -> Color {
        Color::Reset
    }
    pub fn gradient(&self, from: Color, to: Color, t: f64) -> Style {
        match self.tier {
            ColorTier::TrueColor => Style::default().fg(interpolate(from, to, t)),
            ColorTier::Indexed256 => Style::default().fg(cube256(interpolate(from, to, t))),
            ColorTier::Ansi16 => Style::default()
                .fg(if t < 0.5 { from } else { to })
                .add_modifier(if t < 0.5 {
                    Modifier::DIM
                } else {
                    Modifier::BOLD
                }),
            ColorTier::NoColor => Style::default().add_modifier(if t < 0.5 {
                Modifier::DIM
            } else {
                Modifier::BOLD
            }),
        }
    }
}

/// Foreground colours that stay legible on a white background in the ANSI-16 tier.
const LIGHT_ANSI_SAFE: [Color; 5] = [
    Color::Red,
    Color::Blue,
    Color::Magenta,
    Color::Black,
    Color::DarkGray,
];

pub fn relative_luminance(rgb: (u8, u8, u8)) -> f64 {
    let linear = |v: u8| {
        let v = f64::from(v) / 255.;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(rgb.0) + 0.7152 * linear(rgb.1) + 0.0722 * linear(rgb.2)
}
/// WCAG 2.x contrast ratio, 1.0 (identical) to 21.0 (black on white).
pub fn contrast_ratio(a: (u8, u8, u8), b: (u8, u8, u8)) -> f64 {
    let (a, b) = (relative_luminance(a), relative_luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
/// The RGB a colour stands for under the standard xterm tables; `None` for the default colour.
pub fn to_rgb(color: Color) -> Option<(u8, u8, u8)> {
    match color {
        Color::Reset => None,
        other => Some(rgb(other)),
    }
}
/// Nearest 256-colour entry, including the grey ramp that `cube256` ignores.
pub fn indexed256(color: Color) -> Color {
    let Color::Rgb(r, g, b) = color else {
        return color;
    };
    let distance = |c: (u8, u8, u8)| {
        (i32::from(r) - i32::from(c.0)).pow(2)
            + (i32::from(g) - i32::from(c.1)).pow(2)
            + (i32::from(b) - i32::from(c.2)).pow(2)
    };
    let cube = cube256(color);
    let ramp = (232u8..=255)
        .map(Color::Indexed)
        .min_by_key(|c| distance(rgb(*c)))
        .unwrap_or(cube);
    if distance(rgb(ramp)) < distance(rgb(cube)) {
        ramp
    } else {
        cube
    }
}
fn adapt_light(color: Color, tier: ColorTier) -> Color {
    let Some(base) = to_rgb(color) else {
        return color;
    };
    if tier == ColorTier::Ansi16 {
        if LIGHT_ANSI_SAFE.contains(&color) || color == Color::Reset {
            return color;
        }
        let rgb = darken_until_readable(base, tier);
        return LIGHT_ANSI_SAFE
            .iter()
            .copied()
            .min_by_key(|c| {
                let v = self::rgb(*c);
                (i32::from(rgb.0) - i32::from(v.0)).pow(2)
                    + (i32::from(rgb.1) - i32::from(v.1)).pow(2)
                    + (i32::from(rgb.2) - i32::from(v.2)).pow(2)
            })
            .unwrap_or(Color::Black);
    }
    let rgb = darken_until_readable(base, tier);
    let color = Color::Rgb(rgb.0, rgb.1, rgb.2);
    if tier == ColorTier::Indexed256 {
        indexed256(color)
    } else {
        color
    }
}
/// Lower Oklab lightness at fixed hue until the colour, as the tier will emit it,
/// reaches text contrast against white.
fn darken_until_readable(base: (u8, u8, u8), tier: ColorTier) -> (u8, u8, u8) {
    let emitted = |c: Color| match tier {
        ColorTier::Indexed256 => rgb(indexed256(c)),
        _ => rgb(c),
    };
    let readable = |c: Color| contrast_ratio(emitted(c), LIGHT_BACKGROUND) >= TEXT_CONTRAST;
    let start = Color::Rgb(base.0, base.1, base.2);
    if readable(start) {
        return base;
    }
    let lch = Oklch::from_rgb(base.0, base.1, base.2);
    let mut l = lch.l;
    while l > 0. {
        l -= 0.01;
        let candidate = Oklch {
            l: l.max(0.),
            ..lch
        }
        .color();
        if readable(candidate)
            && let Color::Rgb(r, g, b) = candidate
        {
            return (r, g, b);
        }
    }
    (0, 0, 0)
}

/// What a standard xterm shows for the 16 basic colours.
const ANSI: [(u8, u8, u8); 16] = [
    (0, 0, 0),
    (205, 0, 0),
    (0, 205, 0),
    (205, 205, 0),
    (0, 0, 238),
    (205, 0, 205),
    (0, 205, 205),
    (229, 229, 229),
    (127, 127, 127),
    (255, 0, 0),
    (0, 255, 0),
    (255, 255, 0),
    (92, 92, 255),
    (255, 0, 255),
    (0, 255, 255),
    (255, 255, 255),
];
const COLORS: [Color; 16] = [
    Color::Black,
    Color::Red,
    Color::Green,
    Color::Yellow,
    Color::Blue,
    Color::Magenta,
    Color::Cyan,
    Color::Gray,
    Color::DarkGray,
    Color::LightRed,
    Color::LightGreen,
    Color::LightYellow,
    Color::LightBlue,
    Color::LightMagenta,
    Color::LightCyan,
    Color::White,
];
fn rgb(c: Color) -> (u8, u8, u8) {
    match c {
        Color::Rgb(r, g, b) => (r, g, b),
        Color::Indexed(i) if i < 16 => ANSI[usize::from(i)],
        Color::Indexed(i) if i >= 232 => {
            let v = 8 + (i - 232) * 10;
            (v, v, v)
        }
        Color::Indexed(i) => {
            let n = i - 16;
            let v = |x: u8| if x == 0 { 0 } else { 55 + 40 * x };
            (v(n / 36), v(n / 6 % 6), v(n % 6))
        }
        _ => COLORS
            .iter()
            .position(|v| *v == c)
            .map(|i| ANSI[i])
            .unwrap_or((255, 255, 255)),
    }
}
fn nearest_ansi16(c: Color) -> Color {
    if COLORS.contains(&c) || c == Color::Reset {
        return c;
    }
    let c = rgb(c);
    let index = ANSI
        .iter()
        .enumerate()
        .min_by_key(|(_, v)| {
            (i32::from(c.0) - i32::from(v.0)).pow(2)
                + (i32::from(c.1) - i32::from(v.1)).pow(2)
                + (i32::from(c.2) - i32::from(v.2)).pow(2)
        })
        .map(|(i, _)| i)
        .unwrap_or(15);
    COLORS[index]
}

/// Map any catalogue colour to the startup terminal tier.
pub fn map_color(color: Color, tier: ColorTier) -> Color {
    match tier {
        ColorTier::TrueColor => color,
        ColorTier::Indexed256 => cube256(color),
        ColorTier::Ansi16 => nearest_ansi16(color),
        ColorTier::NoColor => Color::Reset,
    }
}

pub fn role_key(role: Role) -> &'static str {
    match role {
        Role::Accent => "accent",
        Role::Error => "error",
        Role::Warning => "warning",
        Role::Success => "success",
        Role::Link => "link",
        Role::Code => "code",
        Role::Muted => "dim_text",
        Role::Rule => "border",
    }
}
