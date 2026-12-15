//! One Save-only guided draft for setup, terminal and local web.
use super::{CliKind, CliSettings, Pin, SeatMap, detect, health};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};

pub const STEPS: &str = "1. Pick a seat. 2. Pick a CLI. 3. Confirm the path. 4. Pick a model. 5. Check the login. 6. Save.";
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "action", content = "value", rename_all = "snake_case")]
pub enum Action {
    Open,
    Choose(String),
    Input(String),
    Back,
    Save,
}
#[derive(Clone, Debug, Serialize)]
pub struct Choice {
    pub label: String,
    pub value: String,
}
#[derive(Clone, Debug, Serialize)]
pub struct View {
    pub step: String,
    pub title: String,
    pub detail: String,
    pub choices: Vec<Choice>,
    pub input: Option<String>,
    pub suggestions: Vec<String>,
}
impl View {
    pub fn waiting() -> Self {
        Self {step:"waiting".into(),title:"Checking CLI seat".into(),detail:"Waiting for the bounded version or health check. Nothing is sent to a model. Back returns after the check without saving the draft.".into(),choices:vec![Choice{label:"Keep waiting (recommended)".into(),value:"wait".into()},Choice{label:"Back / Esc".into(),value:"back".into()}],input:None,suggestions:vec![]}
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Home,
    Seats,
    Backend,
    Path,
    Model,
    Check,
    Review,
    Shadow,
    Saved,
}
pub struct Draft {
    step: Step,
    members: Vec<String>,
    seats: SeatMap,
    settings: CliSettings,
    seat: String,
    kind: Option<CliKind>,
    pin: Option<Pin>,
    model: Option<String>,
    lines: BTreeMap<String, String>,
    notice: String,
    shadow: Vec<String>,
    shadow_checked: bool,
    api_billing: bool,
}
pub struct Context<'a> {
    pub env: &'a BTreeMap<String, String>,
    pub launch: &'a Path,
    pub file: &'a Path,
}
impl Draft {
    pub fn new(members: Vec<String>, seats: SeatMap, settings: CliSettings) -> Self {
        Self {
            step: Step::Home,
            members,
            seats,
            settings,
            seat: String::new(),
            kind: None,
            pin: None,
            model: None,
            lines: BTreeMap::new(),
            notice: String::new(),
            shadow: vec![],
            shadow_checked: false,
            api_billing: false,
        }
    }
    fn seat_key(&self) -> String {
        if self.seat == "leader" {
            "SQUAD_LEADER_SEAT".into()
        } else {
            format!(
                "SQUAD_SEAT_{}",
                self.seat.trim_start_matches("member:").to_ascii_uppercase()
            )
        }
    }
    fn stage(&mut self) {
        self.lines.insert(
            self.seat_key(),
            self.kind.map_or("openrouter", CliKind::bin_name).into(),
        );
        if let (Some(kind), Some(pin)) = (self.kind, &self.pin) {
            self.lines.extend(detect::pin_lines(kind, pin));
            self.lines.insert(
                format!("SQUAD_CLI_{}_MODEL", kind.env_name()),
                self.model.clone().unwrap_or_default(),
            );
        }
        self.shadow_checked = false;
        self.step = Step::Review;
    }
    /// Returns false only when Back closes the overlay. Only Save writes, at the caller.
    pub async fn apply(&mut self, action: Action, cx: &Context<'_>) -> Result<bool, String> {
        if action == Action::Back {
            self.notice.clear();
            self.step = match self.step {
                Step::Home => return Ok(false),
                Step::Seats => Step::Home,
                Step::Backend => Step::Seats,
                Step::Path => Step::Backend,
                Step::Model => Step::Path,
                Step::Check => Step::Model,
                Step::Review => {
                    self.lines.clear();
                    Step::Seats
                }
                Step::Shadow => Step::Review,
                Step::Saved => return Ok(false),
            };
            return Ok(true);
        }
        self.notice.clear();
        match (self.step, action) {
            (Step::Home, Action::Choose(v)) if v == "assign" => {
                if self.settings.off {
                    return Err("CLI seats are off on this surface. Keep OpenRouter (recommended), or Back.".into());
                }
                self.step = Step::Seats;
            }
            (Step::Home, Action::Choose(v)) if v == "keep" => {
                if self.settings.off || self.seats.is_empty() {
                    return Ok(false);
                }
                self.lines.clear();
                for seat in self
                    .members
                    .iter()
                    .map(|m| super::member_seat(m))
                    .chain(std::iter::once("leader".into()))
                {
                    let key = if seat == "leader" {
                        "SQUAD_LEADER_SEAT".into()
                    } else {
                        format!(
                            "SQUAD_SEAT_{}",
                            seat.trim_start_matches("member:").to_ascii_uppercase()
                        )
                    };
                    self.lines.insert(key, "openrouter".into());
                }
                self.step = Step::Review;
                self.notice="OpenRouter selected for every writer and the Squad Leader. Review and Save, or Back without changing the file.".into();
            }
            (Step::Seats, Action::Choose(v))
                if v == "leader" || self.members.iter().any(|m| super::member_seat(m) == v) =>
            {
                self.seat = v;
                self.kind = None;
                self.pin = None;
                self.model = None;
                self.api_billing = false;
                self.step = Step::Backend;
            }
            (Step::Backend, Action::Choose(v)) if v == "openrouter" => {
                self.kind = None;
                self.stage();
            }
            (Step::Backend, Action::Choose(v)) => {
                let kind = CliKind::parse(&v).ok_or("Unknown CLI choice")?;
                if !offered().contains(&kind) {
                    return Err("That CLI is not offered here".into());
                }
                if matches!(kind, CliKind::Gemini | CliKind::Antigravity) && self.seat == "leader" {
                    return Err("This CLI is writers only. Choose OpenRouter (recommended), another CLI, or Back.".into());
                }
                self.kind = Some(kind);
                self.step = Step::Path;
            }
            (Step::Path, Action::Choose(v)) if v == "install" => {
                self.notice = install_guidance(self.kind.unwrap());
            }
            (Step::Path, Action::Input(v) | Action::Choose(v)) => {
                let kind = self.kind.unwrap();
                let pin =
                    detect::confirm(kind, Path::new(&v), cx.launch, &self.settings, cx.env).await?;
                self.notice = format!("Confirmed {} — {}", pin.bin.display(), pin.version);
                self.pin = Some(pin);
                self.step = Step::Model;
            }
            (Step::Model, Action::Choose(v) | Action::Input(v)) => {
                if !v.is_empty() && !super::kinds::valid_model(&v) {
                    return Err("Model must not start with a dash or contain whitespace/control characters. Choose CLI default (recommended), type a model, or Back.".into());
                }
                self.model = (!v.is_empty()).then_some(v);
                self.step = Step::Check;
            }
            (Step::Check, Action::Choose(v)) if v == "check" => {
                let kind = self.kind.unwrap();
                let mut settings = self.settings.clone();
                settings.models.remove(&kind);
                if let Some(model) = &self.model {
                    settings.models.insert(kind, model.clone());
                }
                let health =
                    health::check(kind, self.pin.as_ref().unwrap(), cx.env, &settings).await;
                self.api_billing = health.auth == health::Auth::ApiKey
                    || health.outcome == Some(health::CliOutcome::ApiBilling);
                self.notice = format!("{}: {:?}. {}", health.version, health.auth, health.detail);
                if health.flags_ok && health.auth == health::Auth::Plan && health.outcome.is_none()
                {
                    self.stage();
                } else {
                    self.notice.push_str(" No generation was started. Sign in with your plan, check again, choose OpenRouter, or Back.");
                }
            }
            (Step::Check, Action::Choose(v)) if v == "login" => {
                self.notice = self.kind.unwrap().login_guidance()
            }
            (Step::Check, Action::Choose(v)) if v == "openrouter" => {
                self.kind = None;
                self.pin = None;
                self.stage();
            }
            (Step::Review, Action::Choose(v)) if v == "another" => self.step = Step::Seats,
            (Step::Shadow, Action::Choose(v)) if v == "show" => {
                self.notice = format!(
                    "{}\n{}",
                    cx.launch.join(".env").display(),
                    self.shadow.join("\n")
                );
                self.shadow_checked = true;
            }
            (Step::Shadow, Action::Choose(v)) if v == "keep" => {
                self.shadow_checked = true;
                self.step = Step::Review;
            }
            (Step::Saved, Action::Choose(_)) => return Ok(false),
            _ => return Err("Choose a listed option or Back; nothing changed.".into()),
        }
        Ok(true)
    }
    /// Validate the complete draft before touching disk. A launch-file shadow requires a choice.
    pub fn save_lines(
        &mut self,
        cx: &Context<'_>,
    ) -> Result<Option<Vec<(String, String)>>, String> {
        if self.settings.off {
            return Err(
                "CLI seats are off; no file was changed. Keep OpenRouter (recommended), or Back."
                    .into(),
            );
        }
        if self.step != Step::Review {
            return Err(
                "Finish the walkthrough before Save; Back leaves the file unchanged.".into(),
            );
        }
        if !self.shadow_checked {
            self.shadow = std::fs::read_to_string(cx.launch.join(".env"))
                .unwrap_or_default()
                .lines()
                .filter(|line| {
                    crate::config::parse_env(line, Path::new(".env"))
                        .ok()
                        .is_some_and(|entries| {
                            entries.iter().any(|(k, _)| self.lines.contains_key(k))
                        })
                })
                .map(str::to_owned)
                .collect();
            if !self.shadow.is_empty() {
                self.step = Step::Shadow;
                return Ok(None);
            }
        }
        let lines: Vec<_> = self
            .lines
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let mut values: BTreeMap<_, _> = std::fs::read_to_string(cx.file)
            .ok()
            .and_then(|s| crate::config::parse_env(&s, cx.file).ok())
            .unwrap_or_default()
            .into_iter()
            .collect();
        values.extend(lines.clone());
        let members = self
            .members
            .iter()
            .map(|nick| crate::config::Member {
                nick: nick.clone(),
                model: String::new(),
            })
            .collect::<Vec<_>>();
        super::configure::parse(&values, &members, Default::default()).map_err(|e| {
            e.iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; ")
        })?;
        Ok(Some(lines))
    }
    fn summary(&self) -> String {
        self.lines
            .iter()
            .filter_map(|(key, value)| {
                if key == "SQUAD_LEADER_SEAT" {
                    return Some(format!("Squad Leader → {value}"));
                }
                if let Some(nick) = key.strip_prefix("SQUAD_SEAT_") {
                    return Some(format!("{} → {value}", nick.to_ascii_lowercase()));
                }
                let cli = key.strip_prefix("SQUAD_CLI_")?;
                for (suffix, label) in [
                    ("_MODEL", "model"),
                    ("_BIN", "binary"),
                    ("_VERSION", "version"),
                    ("_INTERP", "interpreter"),
                ] {
                    if let Some(kind) = cli.strip_suffix(suffix) {
                        return Some(format!(
                            "{} {label}: {}",
                            kind.to_ascii_lowercase(),
                            if value.is_empty() {
                                "CLI default"
                            } else {
                                value
                            }
                        ));
                    }
                }
                None
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
    pub fn saved(&mut self, file: &Path) {
        self.step = Step::Saved;
        self.notice = format!(
            "Saved {} atomically (private to you). The next quote uses these seats. OpenRouter prices still require approval.",
            file.display()
        );
    }
    pub fn problem(&mut self, error: String) {
        self.notice = error;
    }
    pub fn view(&self, cx: &Context<'_>) -> View {
        let mut choices = vec![];
        let mut add = |label: String, value: &str| {
            choices.push(Choice {
                label,
                value: value.into(),
            })
        };
        let (title, detail, input, suggestions) = match self.step {
            Step::Home => {
                add("Keep every seat on OpenRouter (recommended)".into(), "keep");
                if !self.settings.off {
                    add("Assign seats".into(), "assign");
                }
                let current = self
                    .members
                    .iter()
                    .map(|m| super::member_seat(m))
                    .chain(std::iter::once("leader".into()))
                    .map(|seat| {
                        format!(
                            "{}: {}",
                            super::seat_display_name(&seat),
                            self.seats.get(&seat).map_or("openrouter", |k| k.bin_name())
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                (
                    "Optional CLI seats",
                    format!("{STEPS}\nCurrent backends:\n{current}"),
                    None,
                    vec![],
                )
            }
            Step::Seats => {
                for seat in self
                    .members
                    .iter()
                    .map(|m| super::member_seat(m))
                    .chain(std::iter::once("leader".into()))
                {
                    let backend = self
                        .lines
                        .get(&if seat == "leader" {
                            "SQUAD_LEADER_SEAT".into()
                        } else {
                            format!(
                                "SQUAD_SEAT_{}",
                                seat.trim_start_matches("member:").to_ascii_uppercase()
                            )
                        })
                        .map(String::as_str)
                        .unwrap_or_else(|| {
                            self.seats.get(&seat).map_or("openrouter", |k| k.bin_name())
                        });
                    add(
                        format!(
                            "{} — {}{}",
                            super::seat_display_name(&seat),
                            backend,
                            if choices_empty_label(&seat, &self.members) {
                                " (recommended)"
                            } else {
                                ""
                            }
                        ),
                        &seat,
                    );
                }
                ("1. Pick a seat", STEPS.into(), None, vec![])
            }
            Step::Backend => {
                add("OpenRouter (recommended)".into(), "openrouter");
                for kind in offered() {
                    add(backend_label(kind).into(), kind.bin_name());
                }
                ("2. Pick a CLI", "A CLI seat is opt-in. Prompts go directly to that provider under its plan and data terms; OpenRouter remains required for paid stages. Muse Contributor mode may share data. Never pool accounts.".into(), None, vec![])
            }
            Step::Path => {
                let kind = self.kind.unwrap();
                let paths: Vec<_> = detect::candidates(kind, cx.env, cx.launch)
                    .into_iter()
                    .map(|c| c.bin.display().to_string())
                    .collect();
                for (i, path) in paths.iter().enumerate() {
                    add(
                        format!(
                            "Confirm {path}{}",
                            if i == 0 { " (recommended)" } else { "" }
                        ),
                        path,
                    );
                }
                add(
                    format!(
                        "{}show how to install it, or type its path{}",
                        if paths.is_empty() {
                            "Not found: "
                        } else {
                            "Install: "
                        },
                        if paths.is_empty() {
                            " (recommended)"
                        } else {
                            ""
                        }
                    ),
                    "install",
                );
                (
                    "3. Confirm the path",
                    format!(
                        "{}\nType a path outside the launch folder and its git root. Confirmation runs --version in a private home. {}",
                        description(kind),
                        kind.login_guidance()
                    ),
                    Some("Type a path".into()),
                    paths,
                )
            }
            Step::Model => {
                add("CLI default (recommended)".into(), "");
                let models = models(self.kind.unwrap());
                for model in &models {
                    add(model.clone(), model);
                }
                (
                    "4. Pick a model",
                    format!(
                        "Confirmed {} — {}. Type a model from this CLI's help/docs, not an OpenRouter id. No extra arguments.",
                        self.pin.as_ref().unwrap().bin.display(),
                        self.pin.as_ref().unwrap().version
                    ),
                    Some("Type a model".into()),
                    models,
                )
            }
            Step::Check => {
                if self.api_billing {
                    add(
                        "Sign in with your plan (shows the command) (recommended)".into(),
                        "login",
                    );
                } else {
                    add("Check the login (recommended)".into(), "check");
                    add("Sign in with your plan (shows the command)".into(), "login");
                }
                add(
                    "Use this seat's OpenRouter model (price shown next)".into(),
                    "openrouter",
                );
                ("5. Check the login", "Quota-free health checks only. No generation or login command runs automatically. Save is available after a ready plan login.".into(), None, vec![])
            }
            Step::Review => {
                add("Save (recommended)".into(), "save");
                add("Assign another seat".into(), "another");
                (
                    "6. Save",
                    format!(
                        "{}\n{}\nBack discards this draft. Nothing is written until Save.",
                        cx.file.display(),
                        self.summary()
                    ),
                    None,
                    vec![],
                )
            }
            Step::Shadow => {
                add("Show me the line to remove (recommended)".into(), "show");
                add("Keep it".into(), "keep");
                ("Launch .env contains a shadowed seat line", "Squad never edits .env. seats.env takes precedence. Show the exact line and remove it yourself, or Keep it to return to Save.".into(), None, vec![])
            }
            Step::Saved => {
                add("Return to Squad (recommended)".into(), "done");
                ("Seats saved", STEPS.into(), None, vec![])
            }
        };
        add("Back / Esc".into(), "back");
        View {
            step: format!("{:?}", self.step).to_ascii_lowercase(),
            title: title.into(),
            detail: if self.notice.is_empty() {
                detail
            } else {
                format!("{}\n{}", self.notice, detail)
            },
            choices,
            input,
            suggestions,
        }
    }
}
fn choices_empty_label(seat: &str, members: &[String]) -> bool {
    members
        .first()
        .is_some_and(|m| super::member_seat(m) == seat)
        || members.is_empty() && seat == "leader"
}
pub fn offered() -> [CliKind; 5] {
    [
        CliKind::Muse,
        CliKind::Claude,
        CliKind::Gemini,
        CliKind::Qwen,
        CliKind::Antigravity,
    ]
}
fn backend_label(kind: CliKind) -> &'static str {
    match kind {
        CliKind::Muse => "muse — Meta Power plan; Contributor data-sharing terms",
        CliKind::Claude => "claude — Claude Code plan token; Linux writers and leader",
        CliKind::Gemini => "gemini — Workspace Code Assist only; writers only",
        CliKind::Qwen => "qwen — not admitted; requires a Token Plan key",
        CliKind::Antigravity => {
            "agy — personal Google plan via agy login; writers only; Workspace unsupported"
        }
        _ => "Not offered",
    }
}
fn description(kind: CliKind) -> &'static str {
    match kind {
        CliKind::Muse => "Meta plan; Contributor data-sharing terms apply",
        CliKind::Claude => "Claude Code plan login; admitted leader and writer",
        CliKind::Gemini => "Workspace Code Assist Standard/Enterprise only; writers only",
        CliKind::Qwen => "not admitted; requires a token-plan key; keep OpenRouter",
        CliKind::Antigravity => {
            "personal Google plan via agy login; writers only; Workspace unsupported; pinned Linux 1.5.30"
        }
        _ => "not admitted",
    }
}
fn install_guidance(kind: CliKind) -> String {
    let guide = match kind {
        CliKind::Antigravity => super::antigravity::reinstall_guidance(),
        CliKind::Claude => format!("Install the qualified Linux native Claude Code 2.1.346 from the official Claude Code distribution. {}", super::recovery::GUIDE),
        CliKind::Muse => "Install Muse Code from https://dev.meta.ai/docs/muse-code/ and keep the Meta launcher with its adjacent versioned payloads. The admitted version is Muse Code 1.4.28 (1.4.28-R10562.1).".into(),
        CliKind::Gemini => "Install the qualified Gemini CLI 0.73.0 package from https://github.com/google-gemini/gemini-cli/releases/tag/v0.73.0 outside this project. A Workspace Code Assist Standard/Enterprise login is required.".into(),
        CliKind::Qwen => "Qwen remains not admitted. Installation or a Token Plan key does not qualify it. Keep OpenRouter until live admission is recorded.".into(),
        _ => "This CLI is not offered.".into(),
    };
    format!(
        "{guide}\n{}\nNext: confirm an installed path (recommended), choose OpenRouter via Back, or Back / Esc.",
        kind.login_guidance()
    )
}
fn models(kind: CliKind) -> Vec<String> {
    match kind {
        CliKind::Claude => vec!["opus", "sonnet", "haiku"],
        CliKind::Antigravity => vec!["gemini-4-hydrogen-medium"],
        _ => vec![],
    }
    .into_iter()
    .map(str::to_owned)
    .collect()
}

/// Terminal-only cursor/input; all decisions and disk operations stay in Draft.
#[derive(Default)]
pub struct TerminalView {
    pub selected: usize,
    pub text: String,
    pub scroll: u16,
}
impl TerminalView {
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    pub fn paste(&mut self, text: &str) {
        self.text.extend(
            text.chars()
                .filter(|c| !c.is_control() || c.is_whitespace())
                .take(4096),
        );
        self.selected = 0;
    }
    fn choices<'a>(&self, view: &'a View) -> Vec<&'a Choice> {
        view.choices
            .iter()
            .filter(|c| {
                view.input.is_some()
                    || self.text.is_empty()
                    || c.value == "back"
                    || c.label.contains("(recommended)")
                    || c.label.to_lowercase().contains(&self.text.to_lowercase())
            })
            .collect()
    }
    pub fn key(&mut self, view: &View, key: crossterm::event::KeyEvent) -> Option<Action> {
        use crossterm::event::KeyCode;
        let count = self.choices(view).len();
        match key.code {
            KeyCode::Esc => return Some(Action::Back),
            KeyCode::Up => self.selected = self.selected.saturating_sub(1),
            KeyCode::Down => self.selected = (self.selected + 1).min(count.saturating_sub(1)),
            KeyCode::PageDown => self.scroll = self.scroll.saturating_add(5),
            KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(5),
            KeyCode::Tab if view.input.as_deref() == Some("Type a path") => {
                if let Some(path) = complete_paths(&self.text).first() {
                    self.text = path.clone();
                }
            }
            KeyCode::Char(c) => {
                self.text.push(c);
                self.selected = 0;
            }
            KeyCode::Backspace => {
                self.text.pop();
                self.selected = 0;
            }
            KeyCode::Enter => {
                if view.input.is_some() && !self.text.is_empty() {
                    return Some(Action::Input(self.text.clone()));
                }
                if let Some(choice) = self.choices(view).get(self.selected) {
                    return Some(match choice.value.as_str() {
                        "wait" => return None,
                        "back" => Action::Back,
                        "save" => Action::Save,
                        _ => Action::Choose(choice.value.clone()),
                    });
                }
            }
            _ => {}
        }
        None
    }
    pub fn render(
        &self,
        view: &View,
        theme: &squad_ui::theme::Theme,
        area: ratatui::layout::Rect,
        buf: &mut ratatui::buffer::Buffer,
    ) {
        use ratatui::{
            layout::{Constraint, Layout},
            text::Line,
            widgets::{Paragraph, Widget, Wrap},
        };
        let body = squad_ui::frame::frame(
            theme,
            area,
            buf,
            &view.title,
            &[
                ("↑↓ / Enter", "Choose"),
                ("Esc", "Back"),
                ("PgUp/Dn", "Details"),
            ],
        );
        let choices = self.choices(view);
        let heights = choices
            .iter()
            .map(|c| {
                (squad_ui::text::display_width(&c.label) + 5)
                    .div_ceil(usize::from(body.width.max(1)))
            })
            .collect::<Vec<_>>();
        let rows = Layout::vertical([
            Constraint::Min(2),
            Constraint::Length(2),
            Constraint::Length((heights.iter().sum::<usize>() + 1).min(11) as u16),
        ])
        .split(body);
        Paragraph::new(view.detail.clone())
            .wrap(Wrap { trim: false })
            .scroll((self.scroll, 0))
            .render(rows[0], buf);
        Paragraph::new(format!(
            "{}: {}",
            view.input.as_deref().unwrap_or("Type to filter"),
            self.text
        ))
        .render(rows[1], buf);
        let selected_row = heights.iter().take(self.selected).sum::<usize>();
        let offset = selected_row.saturating_sub(
            usize::from(rows[2].height)
                .saturating_sub(heights.get(self.selected).copied().unwrap_or(1)),
        );
        let lines = choices
            .iter()
            .enumerate()
            .map(|(i, c)| {
                Line::styled(
                    format!(
                        "{} {}. {}",
                        if i == self.selected { "›" } else { " " },
                        i + 1,
                        c.label
                    ),
                    if i == self.selected {
                        theme.chrome()
                    } else {
                        theme.quiet_chrome()
                    },
                )
            })
            .collect::<Vec<_>>();
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .scroll((offset as u16, 0))
            .render(rows[2], buf);
    }
}

/// Filesystem completion shared by terminal and authenticated local web. Never reads file contents.
pub fn complete_paths(text: &str) -> Vec<String> {
    let p = Path::new(text);
    if !p.is_absolute() {
        return vec![];
    }
    let parent = if text.ends_with('/') {
        p
    } else {
        p.parent().unwrap_or(Path::new("/"))
    };
    let prefix = if text.ends_with('/') {
        ""
    } else {
        p.file_name().and_then(|p| p.to_str()).unwrap_or("")
    };
    let mut paths = std::fs::read_dir(parent)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with(prefix))
        .map(|e| {
            let p = e.path();
            format!("{}{}", p.display(), if p.is_dir() { "/" } else { "" })
        })
        .take(40)
        .collect::<Vec<_>>();
    paths.retain(|p| p != text);
    paths.sort();
    paths
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::cli_seats::{fakecli, workspace};
    fn draft() -> Draft {
        Draft::new(
            vec!["gpt".into()],
            SeatMap::new(),
            CliSettings {
                fake: true,
                ..Default::default()
            },
        )
    }
    fn choose(s: &str) -> Action {
        Action::Choose(s.into())
    }
    #[tokio::test]
    async fn setup_case36_confirm_health_escape_and_atomic_save_model_restart() {
        let t = workspace::test_dir();
        let launch = t.path().join("launch");
        std::fs::create_dir(&launch).unwrap();
        let bin = fakecli::write(&t.path().join("outside"), "claude-ok");
        let mut env = fakecli::env(t.path());
        env.insert(
            "CLAUDE_CODE_OAUTH_TOKEN".into(),
            "synthetic-walkthrough-token".into(),
        );
        let file = t.path().join("config/squad/seats.env");
        let cx = Context {
            env: &env,
            launch: &launch,
            file: &file,
        };
        let mut d = draft();
        assert_eq!(d.view(&cx).choices[0].value, "keep");
        for action in [
            choose("assign"),
            choose("member:gpt"),
            choose("claude"),
            Action::Input(bin.display().to_string()),
        ] {
            d.apply(action, &cx).await.unwrap();
        }
        assert_eq!(d.step, Step::Model);
        for bad in ["-danger", "a b", "a\tb"] {
            assert!(d.apply(Action::Input(bad.into()), &cx).await.is_err());
            assert!(!file.exists());
        }
        d.apply(choose("sonnet"), &cx).await.unwrap();
        d.apply(choose("check"), &cx).await.unwrap();
        assert_eq!(d.step, Step::Review, "{}", d.notice);
        assert!(!file.exists(), "health must never save");
        d.apply(Action::Back, &cx).await.unwrap();
        assert!(!file.exists());
        // Repeat and save all three pieces in a single atomic operation.
        for action in [
            choose("member:gpt"),
            choose("claude"),
            Action::Input(bin.display().to_string()),
            choose("sonnet"),
            choose("check"),
        ] {
            d.apply(action, &cx).await.unwrap();
        }
        let lines = d.save_lines(&cx).unwrap().unwrap();
        crate::config::save_seat_lines(&file, &lines).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        let values = crate::config::parse_env(&text, &file)
            .unwrap()
            .into_iter()
            .collect();
        let (seats, settings) = super::super::configure::parse(
            &values,
            &[crate::config::Member {
                nick: "gpt".into(),
                model: "vendor/own".into(),
            }],
            Default::default(),
        )
        .unwrap();
        assert_eq!(seats["member:gpt"], CliKind::Claude);
        assert_eq!(settings.models[&CliKind::Claude], "sonnet");
        assert_eq!(
            settings.pins[&CliKind::Claude].bin,
            std::fs::canonicalize(bin).unwrap()
        );
        let before = std::fs::read(&file).unwrap();
        d.apply(Action::Back, &cx).await.unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), before);
        assert!(!launch.join(".env").exists());
    }
    #[tokio::test]
    async fn walkthrough_case36_path_rejection_shadow_exact_line_and_back_never_writes() {
        let t = workspace::test_dir();
        let env = fakecli::env(t.path());
        let launch = t.path().join("repo/sub");
        std::fs::create_dir_all(&launch).unwrap();
        std::fs::create_dir(t.path().join("repo/.git")).unwrap();
        let local = fakecli::write(&t.path().join("repo/bin"), "claude-ok");
        let file = t.path().join("seats.env");
        let cx = Context {
            env: &env,
            launch: &launch,
            file: &file,
        };
        let mut d = draft();
        for action in [choose("assign"), choose("member:gpt"), choose("claude")] {
            d.apply(action, &cx).await.unwrap();
        }
        assert!(
            d.apply(Action::Input(local.display().to_string()), &cx)
                .await
                .unwrap_err()
                .contains("git root")
        );
        d.apply(Action::Back, &cx).await.unwrap();
        d.apply(choose("openrouter"), &cx).await.unwrap();
        let shadow = "export SQUAD_SEAT_GPT=claude # mine\n";
        std::fs::write(launch.join(".env"), shadow).unwrap();
        assert!(d.save_lines(&cx).unwrap().is_none());
        assert_eq!(
            d.view(&cx).choices[0].label,
            "Show me the line to remove (recommended)"
        );
        d.apply(choose("show"), &cx).await.unwrap();
        assert!(d.view(&cx).detail.contains(shadow.trim()));
        d.apply(choose("keep"), &cx).await.unwrap();
        crate::config::save_seat_lines(&file, &d.save_lines(&cx).unwrap().unwrap()).unwrap();
        assert_eq!(
            std::fs::read_to_string(launch.join(".env")).unwrap(),
            shadow
        );
    }
    #[tokio::test]
    async fn existing_seats_keep_openrouter_stages_disable_and_requires_explicit_save() {
        let t = workspace::test_dir();
        let env = fakecli::env(t.path());
        let file = t.path().join("seats.env");
        let before = "SQUAD_SEAT_GPT=muse\n";
        std::fs::write(&file, before).unwrap();
        let cx = Context {
            env: &env,
            launch: t.path(),
            file: &file,
        };
        let mut d = Draft::new(
            vec!["gpt".into()],
            SeatMap::from([("member:gpt".into(), CliKind::Muse)]),
            CliSettings::default(),
        );
        assert!(d.view(&cx).detail.contains("gpt: muse"));
        d.apply(choose("keep"), &cx).await.unwrap();
        assert_eq!(d.step, Step::Review);
        assert_eq!(std::fs::read_to_string(&file).unwrap(), before);
        let lines = d.save_lines(&cx).unwrap().unwrap();
        assert!(lines.contains(&("SQUAD_SEAT_GPT".into(), "openrouter".into())));
        assert!(lines.contains(&("SQUAD_LEADER_SEAT".into(), "openrouter".into())));
        d.apply(Action::Back, &cx).await.unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), before);
    }
    #[tokio::test]
    async fn walkthrough_known_choices_typeahead_and_writer_only_account_text() {
        let t = workspace::test_dir();
        let env = fakecli::env(t.path());
        let file = t.path().join("seats.env");
        let cx = Context {
            env: &env,
            launch: t.path(),
            file: &file,
        };
        let mut d = draft();
        d.apply(choose("assign"), &cx).await.unwrap();
        d.apply(choose("leader"), &cx).await.unwrap();
        let v = d.view(&cx);
        assert_eq!(v.choices[0].label, "OpenRouter (recommended)");
        assert!(
            v.choices
                .iter()
                .any(|c| c.label.contains("agy") && c.label.contains("Workspace unsupported"))
        );
        assert!(
            v.choices
                .iter()
                .any(|c| c.label.contains("qwen") && c.label.contains("not admitted"))
        );
        assert!(d.apply(choose("agy"), &cx).await.is_err());
        let cursor = TerminalView {
            text: "clau".into(),
            ..Default::default()
        };
        assert_eq!(cursor.choices(&v)[0].value, "openrouter");
        assert_eq!(cursor.choices(&v)[1].value, "claude");
    }
}
