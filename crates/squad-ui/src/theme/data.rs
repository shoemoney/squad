//! Theme files contain semantic colours, never rendering logic.
use crate::fx::palette::{contrast_ratio, indexed256, map_color, to_rgb};
use crate::fx::{ColorTier, Role, ThemeMode};
use ratatui::style::Color;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

pub const ROLES: &[&str] = &[
    "background",
    "surface",
    "border",
    "text",
    "dim_text",
    "accent",
    "selection",
    "selection_text",
    "success",
    "warning",
    "error",
    "info",
    "free",
    "paid",
    "code",
    "diff_added",
    "diff_removed",
    "heading",
    "link",
    "trail",
];
#[derive(Debug, Clone)]
pub struct ThemeData {
    pub name: String,
    pub light: bool,
    pub colors: BTreeMap<String, Color>,
    pub members: [Color; 12],
}
impl ThemeData {
    pub fn color(&self, role: &str) -> Color {
        self.colors[role]
    }
    pub fn role(&self, role: Role) -> Color {
        self.color(match role {
            Role::Accent => "accent",
            Role::Error => "error",
            Role::Warning => "warning",
            Role::Success => "success",
            Role::Link => "link",
            Role::Code => "code",
            Role::Muted => "dim_text",
            Role::Rule => "border",
        })
    }
    pub fn mode(&self) -> ThemeMode {
        if self.light {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        }
    }
    /// Choose the nearest emitted foreground that also meets contrast. The source palette is
    /// immutable; the role mapping is repaired after quantization, including ANSI terminals.
    pub fn emitted(
        &self,
        color: Color,
        tier: ColorTier,
        backgrounds: &[Color],
        minimum: f64,
    ) -> Color {
        let reduce = |c| {
            if tier == ColorTier::Indexed256 {
                indexed256(c)
            } else {
                map_color(c, tier)
            }
        };
        if tier == ColorTier::NoColor {
            return Color::Reset;
        }
        let reduce_bg = |c| {
            if tier == ColorTier::Ansi16 {
                if self.light {
                    Color::White
                } else {
                    Color::Black
                }
            } else {
                reduce(c)
            }
        };
        let safe = |c| {
            backgrounds.iter().all(|bg| {
                contrast_ratio(to_rgb(c).unwrap(), to_rgb(reduce_bg(*bg)).unwrap()) + 1e-8
                    >= minimum
            })
        };
        let initial = reduce(color);
        if safe(initial) {
            return initial;
        }
        let candidates: Vec<Color> = match tier {
            ColorTier::TrueColor => {
                let (r, g, b) = to_rgb(color).unwrap();
                let lch = crate::fx::palette::Oklch::from_rgb(r, g, b);
                (0..=100)
                    .map(|i| {
                        crate::fx::palette::Oklch {
                            l: f64::from(i) / 100.,
                            ..lch
                        }
                        .color()
                    })
                    .collect()
            }
            ColorTier::Indexed256 => (16..=255).map(Color::Indexed).collect(),
            ColorTier::Ansi16 => (0..16)
                .map(|i| map_color(Color::Indexed(i), tier))
                .collect(),
            ColorTier::NoColor => unreachable!(),
        };
        candidates
            .into_iter()
            .filter(|c| safe(*c))
            .min_by_key(|c| distance(color, *c))
            .unwrap_or_else(|| {
                // Custom palettes may have no safe source swatch. Preserve hue and move toward
                // the appropriate endpoint only in that case.
                (0..=255)
                    .map(|v| reduce(Color::Rgb(v, v, v)))
                    .filter(|c| safe(*c))
                    .min_by_key(|c| distance(color, *c))
                    .unwrap_or(initial)
            })
    }
    pub fn foreground(&self, role: &str, tier: ColorTier) -> Color {
        if tier == ColorTier::Ansi16 && role == "selection_text" {
            return if self.light {
                Color::White
            } else {
                Color::Black
            };
        }
        let bg = if role == "selection_text" {
            vec![self.color("selection")]
        } else {
            vec![self.color("background"), self.color("surface")]
        };
        self.emitted(
            self.color(role),
            tier,
            &bg,
            if role == "border" { 3.0 } else { 4.5 },
        )
    }
    pub fn background(&self, role: &str, tier: ColorTier) -> Color {
        if tier == ColorTier::Ansi16 {
            return if self.light != (role == "selection") {
                Color::White
            } else {
                Color::Black
            };
        }
        if tier == ColorTier::Indexed256 {
            indexed256(self.color(role))
        } else {
            map_color(self.color(role), tier)
        }
    }
}
fn distance(a: Color, b: Color) -> i64 {
    let (a, b) = (to_rgb(a).unwrap(), to_rgb(b).unwrap());
    (i64::from(a.0) - i64::from(b.0)).pow(2)
        + (i64::from(a.1) - i64::from(b.1)).pow(2)
        + (i64::from(a.2) - i64::from(b.2)).pow(2)
}
pub fn hex(value: &str) -> Result<Color, String> {
    let s = value.strip_prefix('#').ok_or("expected #RRGGBB")?;
    if s.len() != 6 || !s.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("expected #RRGGBB".into());
    }
    let n = u32::from_str_radix(s, 16).map_err(|_| "expected #RRGGBB")?;
    Ok(Color::Rgb((n >> 16) as u8, (n >> 8) as u8, n as u8))
}
pub fn config_dir() -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| {
            if cfg!(target_os = "macos") {
                home.join("Library/Application Support")
            } else {
                home.join(".config")
            }
        })
        .join("squad")
}
pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-' || c == b'_')
}
pub fn load(name: &str, dir: &Path) -> Result<ThemeData, String> {
    if name == "auto" {
        return Err(
            "auto selects the terminal background; choose a different custom theme name.".into(),
        );
    }
    if let Some(data) = builtin(name) {
        return Ok(data);
    }
    if !valid_name(name) {
        return Err(format!(
            "Invalid theme name {name:?}; use lowercase letters, digits, - or _."
        ));
    }
    let path = dir.join("themes").join(format!("{name}.toml"));
    let source = std::fs::read_to_string(&path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            format!("no theme named {name:?}")
        } else {
            format!(
                "{}:1: {e}",
                path.file_name().unwrap_or_default().to_string_lossy()
            )
        }
    })?;
    parse(name, &source, &path)
}
fn line_of(source: &str, offset: usize) -> usize {
    source.bytes().take(offset).filter(|b| *b == b'\n').count() + 1
}
pub fn parse(name: &str, source: &str, path: &Path) -> Result<ThemeData, String> {
    let table: BTreeMap<String, toml::Spanned<toml::Value>> =
        toml::from_str(source).map_err(|e: toml::de::Error| {
            // One line: the reason is shown on screen, where line breaks are dropped.
            let offset = e.span().map_or(0, |span| span.start);
            format!(
                "{}:{}: {}",
                path.file_name().unwrap_or_default().to_string_lossy(),
                line_of(source, offset),
                e.message().replace('\n', " ")
            )
        })?;
    let error = |key: &str, why: &str| {
        let offset = table.get(key).map_or(0, |value| value.span().start);
        format!(
            "{}:{}: {key}: {why}",
            path.file_name().unwrap_or_default().to_string_lossy(),
            line_of(source, offset)
        )
    };
    let parent = table
        .get("inherits")
        .map(|v| {
            v.get_ref()
                .as_str()
                .ok_or_else(|| error("inherits", "expected built-in name"))
        })
        .transpose()?;
    let mut data = if let Some(parent) = parent {
        builtin(parent).ok_or_else(|| error("inherits", "unknown built-in theme"))?
    } else {
        ThemeData {
            name: name.into(),
            light: false,
            colors: BTreeMap::new(),
            members: [Color::Reset; 12],
        }
    };
    data.name = name.into();
    for (key, value) in &table {
        let value = value.get_ref();
        match key.as_str() {
            "inherits" => {}
            "light" => {
                data.light = value
                    .as_bool()
                    .ok_or_else(|| error(key, "expected true or false"))?
            }
            "members" => {
                let values = value
                    .as_array()
                    .filter(|v| v.len() == 12)
                    .ok_or_else(|| error(key, "expected exactly 12 hex colours"))?;
                for (slot, v) in values.iter().enumerate() {
                    data.members[slot] = hex(v
                        .as_str()
                        .ok_or_else(|| error(key, "expected hex string"))?)
                    .map_err(|e| error(key, &e))?;
                }
            }
            key if ROLES.contains(&key) => {
                data.colors.insert(
                    key.into(),
                    hex(value
                        .as_str()
                        .ok_or_else(|| error(key, "expected hex string"))?)
                    .map_err(|e| error(key, &e))?,
                );
            }
            _ => return Err(error(key, "unknown theme role")),
        }
    }
    for role in ROLES {
        if !data.colors.contains_key(*role) {
            return Err(error(role, "missing role (or specify inherits)"));
        }
    }
    if !table.contains_key("light") {
        data.light = crate::fx::Background::from_rgb(
            to_rgb(data.color("background")).expect("validated theme colour"),
        ) == crate::fx::Background::Light;
    }
    if data.members.contains(&Color::Reset) {
        return Err(error("members", "missing 12 member colours"));
    }
    // A custom file must have a readable mapping on every surface before it can
    // replace the current theme. Report the role that failed with its source line.
    for (tier, depth) in [
        (ColorTier::TrueColor, "24-bit colour"),
        (ColorTier::Indexed256, "256 colours"),
    ] {
        for role in ROLES
            .iter()
            .copied()
            .filter(|r| !["background", "surface", "selection"].contains(r))
        {
            let fg = data.foreground(role, tier);
            let backgrounds = if role == "selection_text" {
                vec!["selection"]
            } else {
                vec!["background", "surface"]
            };
            for background in backgrounds {
                let bg = data.background(background, tier);
                if contrast_ratio(to_rgb(fg).unwrap(), to_rgb(bg).unwrap()) + 1e-8
                    < if role == "border" { 3.0 } else { 4.5 }
                {
                    return Err(error(
                        role,
                        &format!("no readable foreground on {background} with {depth}"),
                    ));
                }
            }
        }
    }
    Ok(data)
}
pub fn names(dir: &Path) -> Vec<String> {
    let mut names = vec!["dark".into(), "light".into(), "mono".into()];
    names.extend(BUILTINS.iter().map(|(name, _, _)| (*name).into()));
    if let Ok(files) = std::fs::read_dir(dir.join("themes")) {
        let mut custom = files
            .flatten()
            .filter(|f| f.path().extension().is_some_and(|e| e == "toml"))
            .filter_map(|f| {
                f.path()
                    .file_stem()
                    .and_then(|n| n.to_str())
                    .map(str::to_owned)
                    .filter(|n| valid_name(n) && n != "auto" && !names.contains(n))
            })
            .collect::<Vec<_>>();
        custom.sort();
        names.extend(custom);
    }
    names
}
pub fn starter(name: &str, from: &str, dir: &Path) -> Result<PathBuf, String> {
    if !valid_name(name)
        || ["auto", "dark", "light", "mono"].contains(&name)
        || builtin(name).is_some()
    {
        return Err("Choose a new theme name with lowercase letters, digits, - or _.".into());
    }
    let data = builtin(from).ok_or("--from must name a built-in editor theme")?;
    let path = dir.join("themes").join(format!("{name}.toml"));
    std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|e| {
            format!(
                "{}: {e}",
                path.file_name().unwrap_or_default().to_string_lossy()
            )
        })?;
    writeln!(file,"# Edit any role below; omitted roles inherit the original.\ninherits = {from:?}\nlight = {}",data.light).map_err(|e|e.to_string())?;
    for role in ROLES {
        writeln!(file, "{role} = {:?}", format_hex(data.color(role))).map_err(|e| e.to_string())?;
    }
    writeln!(
        file,
        "members = [{}]",
        data.members
            .map(|c| format!("{:?}", format_hex(c)))
            .join(", ")
    )
    .map_err(|e| e.to_string())?;
    Ok(path)
}
fn format_hex(c: Color) -> String {
    let (r, g, b) = to_rgb(c).unwrap();
    format!("#{r:02x}{g:02x}{b:02x}")
}

// Palette values below are checked against the official sources credited in THEMES.md.
include!("builtins.rs");
pub fn builtin(name: &str) -> Option<ThemeData> {
    if let Some(mode) = match name {
        "dark" => Some(ThemeMode::Dark),
        "light" => Some(ThemeMode::Light),
        "mono" => Some(ThemeMode::Mono),
        _ => None,
    } {
        let mut data = (*crate::fx::Palette::with_mode(ColorTier::TrueColor, mode).data).clone();
        let (bg, fg) = if mode == ThemeMode::Light {
            (Color::Rgb(255, 255, 255), Color::Rgb(0, 0, 0))
        } else {
            (Color::Rgb(0, 0, 0), Color::Rgb(255, 255, 255))
        };
        for role in ROLES {
            if data.color(role) == Color::Reset {
                data.colors.insert(
                    (*role).into(),
                    match *role {
                        "background" | "surface" => bg,
                        "selection" => fg,
                        "selection_text" => bg,
                        "border" if mode == ThemeMode::Dark => data.color("dim_text"),
                        _ if mode == ThemeMode::Mono => fg,
                        "diff_added" | "free" => data.color("success"),
                        "diff_removed" => data.color("error"),
                        "paid" => data.color("warning"),
                        "info" => data.color("link"),
                        "heading" | "trail" => data.color("accent"),
                        _ => fg,
                    },
                );
            }
        }
        for color in &mut data.members {
            if *color == Color::Reset {
                *color = fg;
            }
        }
        return Some(data);
    }
    let (_, light, values) = BUILTINS.iter().find(|(n, _, _)| *n == name)?;
    let values: Vec<_> = values
        .split_whitespace()
        .map(|s| hex(s).expect("built-in hex"))
        .collect();
    // background, surface, text, dim, accent, red, yellow, green, blue, purple, cyan, orange
    let indices = [0, 1, 3, 2, 3, 4, 4, 0, 7, 6, 5, 8, 7, 9, 6, 7, 5, 4, 10, 4];
    let colors = ROLES
        .iter()
        .zip(indices)
        .map(|(role, i)| ((*role).into(), values[i]))
        .collect();
    let mut swatches = Vec::new();
    for i in [4, 11, 7, 8, 2, 5, 9, 10, 6, 3] {
        if !swatches.contains(&values[i]) {
            swatches.push(values[i]);
        }
    }
    let base = swatches.clone();
    for color in base.into_iter().cycle().take(12) {
        if swatches.len() == 12 {
            break;
        }
        let (r, g, b) = to_rgb(color).unwrap();
        let lch = crate::fx::palette::Oklch::from_rgb(r, g, b);
        swatches.push(
            crate::fx::palette::Oklch {
                l: (lch.l + if *light { -0.08 } else { 0.08 }).clamp(0., 1.),
                ..lch
            }
            .color(),
        );
    }
    let members = std::array::from_fn(|i| swatches[i]);
    Some(ThemeData {
        name: name.into(),
        light: *light,
        colors,
        members,
    })
}
