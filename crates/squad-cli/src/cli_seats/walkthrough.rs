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
    pub fn unavailable(reason: &str) -> Self {
        Self {
            step: "unavailable".into(),
            title: "CLI seats unavailable".into(),
            detail: reason.into(),
            choices: vec![Choice {
                label: "Return to Squad (recommended) / Esc".into(),
                value: "back".into(),
            }],
            input: None,
            suggestions: vec![],
        }
    }
    pub fn waiting() -> Self {
        Self {
            step: "waiting".into(),
            title: "Checking CLI seat".into(),
            detail: concat!(
                "Waiting for the bounded version or health check. Nothing is sent to a model. ",
                "Back cancels the check without saving the draft."
            )
            .into(),
            choices: vec![
                Choice {
                    label: "Keep waiting (recommended)".into(),
                    value: "wait".into(),
                },
                Choice {
                    label: "Back / Esc".into(),
                    value: "back".into(),
                },
            ],
            input: None,
            suggestions: vec![],
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Home,
    Seats,
    Backend,
    Path,
    Interpreter,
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
    login_shown: bool,
    review_from: Step,
    disabling: bool,
    disable_prior: BTreeMap<String, String>,
}
pub struct Context<'a> {
    pub env: &'a BTreeMap<String, String>,
    pub launch: &'a Path,
    pub file: &'a Path,
    pub shadow_file: Option<&'a Path>,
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
            login_shown: false,
            review_from: Step::Backend,
            disabling: false,
            disable_prior: BTreeMap::new(),
        }
    }
    fn stage(&mut self) {
        self.lines.insert(
            seat_key(&self.seat),
            self.kind.map_or("openrouter", CliKind::bin_name).into(),
        );
        if let (Some(kind), Some(pin)) = (self.kind, &self.pin) {
            self.lines.extend(detect::pin_lines(kind, pin));
            self.lines.insert(
                format!("SQUAD_CLI_{}_MODEL", kind.env_name()),
                self.model.clone().unwrap_or_default(),
            );
        }
        // Drop staged pin/model settings once no staged seat uses that backend.
        let used = self
            .lines
            .iter()
            .filter(|(k, _)| k.starts_with("SQUAD_SEAT_") || k.as_str() == "SQUAD_LEADER_SEAT")
            .map(|(_, v)| v.clone())
            .collect::<Vec<_>>();
        for kind in offered() {
            if !used.iter().any(|v| v == kind.bin_name()) {
                let prefix = format!("SQUAD_CLI_{}_", kind.env_name());
                self.lines.retain(|k, _| !k.starts_with(&prefix));
            }
        }
        self.review_from = self.step;
        self.shadow_checked = false;
        self.step = Step::Review;
    }
    /// Returns false only when Back closes the overlay. Only Save writes, at the caller.
    pub async fn apply(&mut self, action: Action, cx: &Context<'_>) -> Result<bool, String> {
        self.apply_with(action, cx, &tokio_util::sync::CancellationToken::new())
            .await
    }
    pub async fn apply_with(
        &mut self,
        action: Action,
        cx: &Context<'_>,
        cancel: &tokio_util::sync::CancellationToken,
    ) -> Result<bool, String> {
        if action == Action::Back {
            self.notice.clear();
            self.api_billing = false;
            self.step = match self.step {
                Step::Home => return Ok(false),
                Step::Seats => Step::Home,
                Step::Backend => Step::Seats,
                Step::Path => Step::Backend,
                Step::Interpreter => Step::Path,
                Step::Model => {
                    if self.pin.as_ref().is_some_and(|p| p.interp.is_some()) {
                        Step::Interpreter
                    } else {
                        Step::Path
                    }
                }
                Step::Check => Step::Model,
                Step::Review => {
                    if self.disabling {
                        self.lines = std::mem::take(&mut self.disable_prior);
                        self.disabling = false;
                    }
                    self.review_from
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
                    self.step = Step::Saved;
                    self.notice = "All seats stay on OpenRouter. Nothing was written.".into();
                    return Ok(true);
                }
                self.disable_prior = self.lines.clone();
                self.disabling = true;
                self.review_from = Step::Home;
                self.lines.clear();
                for seat in self
                    .members
                    .iter()
                    .map(|m| super::member_seat(m))
                    .chain(std::iter::once("leader".into()))
                {
                    let key = seat_key(&seat);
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
                if !super::admitted(kind, &self.settings) {
                    self.notice = format!(
                        "{} is not admitted in this release. Nothing to set up; nothing changed. Choose OpenRouter (recommended), another CLI, or Back.",
                        kind.bin_name()
                    );
                    return Ok(true);
                }
                if kind == CliKind::Qwen {
                    self.notice =
                        "Qwen is not admitted in this release. Nothing to set up; nothing changed."
                            .into();
                    return Ok(true);
                }
                self.api_billing = false;
                self.login_shown = false;
                self.disabling = false;
                self.kind = Some(kind);
                self.step = Step::Path;
            }
            (Step::Path, Action::Choose(v)) if v == "install" => {
                self.notice = install_guidance(self.kind.unwrap());
            }
            (Step::Path, Action::Input(v) | Action::Choose(v)) => {
                let kind = self.kind.unwrap();
                let pin = detect::confirm_with(
                    kind,
                    Path::new(&v),
                    cx.launch,
                    &self.settings,
                    cx.env,
                    None,
                    detect::ProbeControl {
                        cancel,
                        budget: std::time::Duration::from_secs(10),
                    },
                )
                .await?;
                self.notice = format!("Confirmed {} — {}", pin.bin.display(), pin.version);
                let scripted = pin.interp.is_some();
                self.pin = Some(pin);
                self.step = if scripted {
                    Step::Interpreter
                } else {
                    Step::Model
                };
            }
            (Step::Interpreter, Action::Choose(v)) if v == "accept" => self.step = Step::Model,
            (Step::Interpreter, Action::Input(v) | Action::Choose(v)) => {
                let pin = detect::confirm_with(
                    self.kind.unwrap(),
                    &self.pin.as_ref().unwrap().bin,
                    cx.launch,
                    &self.settings,
                    cx.env,
                    Some(Path::new(&v)),
                    detect::ProbeControl {
                        cancel,
                        budget: std::time::Duration::from_secs(10),
                    },
                )
                .await?;
                self.pin = Some(pin);
                self.step = Step::Model;
            }
            (Step::Model, Action::Choose(v) | Action::Input(v)) => {
                if !v.is_empty() && !super::kinds::valid_model(&v) {
                    return Err("Model must not start with a dash or contain whitespace/control characters. Choose CLI default (recommended), type a model, or Back.".into());
                }
                self.api_billing = false;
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
                    health::check_with(kind, self.pin.as_ref().unwrap(), cx.env, &settings, cancel)
                        .await;
                self.api_billing = health.auth == health::Auth::ApiKey
                    || health.outcome == Some(health::CliOutcome::ApiBilling);
                self.notice = match health.auth {
                    health::Auth::Plan => "Signed in with a plan.",
                    health::Auth::ApiKey => {
                        "API billing detected. Sign in with your plan before checking again."
                    }
                    _ => "Plan login is not ready.",
                }
                .into();
                if health.auth != health::Auth::Plan {
                    self.api_billing = true;
                }
                if !health.detail.is_empty() {
                    self.notice.push_str(&format!(" {}", health.detail));
                }
                let version_ok = kind
                    .admitted_versions()
                    .contains(&self.pin.as_ref().unwrap().version.as_str());
                if !version_ok {
                    self.notice = format!(
                        "This version still needs the isolation proof. Admitted versions: {}. Use OpenRouter (recommended), confirm an admitted version via Back, or Back without saving.",
                        kind.admitted_versions().join(", ")
                    );
                    return Ok(true);
                }
                if health.flags_ok && health.auth == health::Auth::Plan && health.outcome.is_none()
                {
                    self.stage();
                } else {
                    self.notice.push_str(" No generation was started. Sign in with your plan, check again, choose OpenRouter, or Back.");
                }
            }
            (Step::Check, Action::Choose(v)) if v == "login" => {
                self.login_shown = true;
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
                    cx.shadow_file
                        .map_or(String::new(), |p| p.display().to_string()),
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
        if self.step == Step::Saved {
            return Ok(None);
        }
        if self.step != Step::Review {
            return Err(
                "Finish the walkthrough before Save; Back leaves the file unchanged.".into(),
            );
        }
        if !self.shadow_checked {
            let source = match cx.shadow_file {
                Some(path) => match std::fs::read_to_string(path) {
                    Ok(text) => text,
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
                    Err(e) => {
                        return Err(format!(
                            "Cannot inspect {}: {e}. Try Save again (recommended), or Back without saving.",
                            path.display()
                        ));
                    }
                },
                None => String::new(),
            };
            self.shadow = source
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
            .map(|(key, value)| {
                if key == "SQUAD_LEADER_SEAT" {
                    return format!("Squad Leader → {value}");
                }
                if let Some(nick) = key.strip_prefix("SQUAD_SEAT_") {
                    return format!("{} → {value}", nick.to_ascii_lowercase());
                }
                let Some(cli) = key.strip_prefix("SQUAD_CLI_") else {
                    return format!("{key}: {value}");
                };
                for (suffix, label) in [
                    ("_RUNTIME_SHA256", "runtime digest"),
                    ("_INTERP_SHA256", "interpreter digest"),
                    ("_SHA256", "binary digest"),
                    ("_MODEL", "model"),
                    ("_BIN", "binary"),
                    ("_VERSION", "version"),
                    ("_INTERP", "interpreter"),
                ] {
                    if let Some(kind) = cli.strip_suffix(suffix) {
                        return format!(
                            "{} {label}: {}",
                            kind.to_ascii_lowercase(),
                            if value.is_empty() {
                                "CLI default".into()
                            } else if suffix.ends_with("SHA256") && value.len() > 12 {
                                format!("{}…", &value[..12])
                            } else {
                                value.clone()
                            }
                        );
                    }
                }
                format!("{key}: {value}")
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
    pub fn saved(&mut self, file: &Path) {
        self.step = Step::Saved;
        self.notice = format!(
            "Saved {} atomically (private to you). The next quote uses the effective settings; exported process settings take precedence. OpenRouter prices still require approval.",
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
                if self.seats.is_empty() {
                    add("Keep every seat on OpenRouter (recommended)".into(), "keep");
                    if !self.settings.off {
                        add("Assign seats".into(), "assign");
                    }
                } else {
                    add("Review current seats (recommended)".into(), "assign");
                    add("Disable all CLI seats and use OpenRouter".into(), "keep");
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
                    format!(
                        "{}\n{STEPS}\nCurrent backends:\n{current}",
                        if self.settings.off {
                            "CLI seats are off on this surface. Keep OpenRouter (recommended) or Back."
                        } else {
                            ""
                        }
                    ),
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
                        .get(&seat_key(&seat))
                        .map(String::as_str)
                        .unwrap_or_else(|| {
                            self.seats.get(&seat).map_or("openrouter", |k| k.bin_name())
                        });
                    add(
                        format!(
                            "{} — {}{}",
                            super::seat_display_name(&seat),
                            backend,
                            if is_recommended_seat(&seat, &self.members) {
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
                for kind in offered().into_iter().filter(|k| {
                    self.seat != "leader" || !matches!(k, CliKind::Gemini | CliKind::Antigravity)
                }) {
                    add(backend_label(kind).into(), kind.bin_name());
                }
                (
                    "2. Pick a CLI",
                    "A CLI seat is opt-in. Prompts go directly to that provider under its plan and data terms; OpenRouter remains required for paid stages. Muse Contributor mode may share data. Never pool accounts.".into(), None, vec![])
            }
            Step::Path => {
                let kind = self.kind.unwrap();
                let mut paths: Vec<_> = detect::candidates(kind, cx.env, cx.launch)
                    .into_iter()
                    .map(|c| c.bin.display().to_string())
                    .collect();
                if let Some(pin) = self.settings.pins.get(&kind)
                    && let Ok(path) = detect::check_path(&pin.bin, cx.launch)
                {
                    let path = path.display().to_string();
                    paths.retain(|p| p != &path);
                    paths.insert(0, path);
                }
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
                        "{}\nType a path outside the launch folder and its git root. Version is checked only after confirmation, in a private home.",
                        description(kind)
                    ),
                    Some("Type a path".into()),
                    paths,
                )
            }
            Step::Interpreter => {
                let path = self
                    .pin
                    .as_ref()
                    .unwrap()
                    .interp
                    .as_ref()
                    .unwrap()
                    .display()
                    .to_string();
                add(format!("Accept {path} (recommended)"), "accept");
                (
                    "3. Confirm the interpreter",
                    "Accept the detected interpreter or type an absolute replacement outside the project. Nothing is saved.".into(), Some("Type an interpreter path".into()), vec![path])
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
                        "Confirmed {} — {}. Type a model from this CLI's help/docs, not an OpenRouter id. No extra arguments. If no model names are listed, type a model from this CLI’s help or keep CLI default (recommended).",
                        self.pin.as_ref().unwrap().bin.display(),
                        self.pin.as_ref().unwrap().version
                    ),
                    Some("Type a model".into()),
                    models,
                )
            }
            Step::Check => {
                let unadmitted = self.pin.as_ref().is_some_and(|p| {
                    !self
                        .kind
                        .unwrap()
                        .admitted_versions()
                        .contains(&p.version.as_str())
                });
                if unadmitted {
                    add(
                        "Use this seat's OpenRouter model (recommended; priced at the next quote)"
                            .into(),
                        "openrouter",
                    );
                    add("Check the login".into(), "check");
                } else if self.api_billing && !self.login_shown {
                    add(
                        "Sign in with your plan (shows the command) (recommended)".into(),
                        "login",
                    );
                    add("Check again after signing in".into(), "check");
                    add(
                        "Use this seat's OpenRouter model (priced at the next quote)".into(),
                        "openrouter",
                    );
                } else {
                    add(
                        if self.login_shown {
                            "Check again (recommended)"
                        } else {
                            "Check the login (recommended)"
                        }
                        .into(),
                        "check",
                    );
                    add("Sign in with your plan (shows the command)".into(), "login");
                    add(
                        "Use this seat's OpenRouter model (priced at the next quote)".into(),
                        "openrouter",
                    );
                }
                (
                    "5. Check the login",
                    "Quota-free health checks only. No generation or login command runs automatically. Save is available after a ready plan login.".into(), None, vec![])
            }
            Step::Review => {
                if self.disabling {
                    add("Back to current seats (recommended)".into(), "back");
                }
                add(
                    if self.disabling {
                        "Disable listed CLI seats and Save"
                    } else {
                        "Save (recommended)"
                    }
                    .into(),
                    "save",
                );
                add("Assign another seat".into(), "another");
                (
                    "6. Save",
                    format!(
                        "Will write to: {}\n{}\nBack returns one step and keeps this draft. Nothing is written until Save.",
                        cx.file.display(),
                        self.summary()
                    ),
                    None,
                    vec![],
                )
            }
            Step::Shadow => {
                if self.shadow_checked {
                    add(
                        "Return to Save with this draft (recommended)".into(),
                        "keep",
                    );
                }
                add(
                    if self.shadow_checked {
                        "Show me the line to remove"
                    } else {
                        "Show me the line to remove (recommended)"
                    }
                    .into(),
                    "show",
                );
                add("Keep it".into(), "keep");
                (
                    "Selected configuration contains a shadowed seat line",
                    "Squad never edits .env. seats.env overrides these lines in the selected trusted configuration. Show the exact line and remove it yourself, Keep it, or Back to the Save review without writing.".into(), None, vec![])
            }
            Step::Saved => {
                add("Return to Squad (recommended)".into(), "done");
                (
                    if self.lines.is_empty() {
                        "OpenRouter unchanged"
                    } else {
                        "Seats saved"
                    },
                    STEPS.into(),
                    None,
                    vec![],
                )
            }
        };
        add("Back / Esc".into(), "back");
        View {
            step: match self.step {
                Step::Home => "home",
                Step::Seats => "seats",
                Step::Backend => "backend",
                Step::Path => "path",
                Step::Interpreter => "interpreter",
                Step::Model => "model",
                Step::Check => "check",
                Step::Review => "review",
                Step::Shadow => "shadow",
                Step::Saved => "saved",
            }
            .into(),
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
fn seat_key(seat: &str) -> String {
    if seat == "leader" {
        "SQUAD_LEADER_SEAT".into()
    } else {
        format!(
            "SQUAD_SEAT_{}",
            seat.trim_start_matches("member:").to_ascii_uppercase()
        )
    }
}
fn is_recommended_seat(seat: &str, members: &[String]) -> bool {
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
        CliKind::Qwen => {
            "qwen — not admitted in this release; a Token Plan key does not qualify it"
        }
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
        CliKind::Qwen => {
            "not admitted in this release; live isolation/account admission is incomplete; a Token Plan key does not qualify it; keep OpenRouter"
        }
        CliKind::Antigravity => {
            "personal Google plan via agy login; writers only; Workspace unsupported; requires an admitted Linux pin"
        }
        _ => "not admitted",
    }
}
fn install_guidance(kind: CliKind) -> String {
    let versions = kind.admitted_versions().join(", ");
    let guide = match kind {
        CliKind::Antigravity => super::antigravity::reinstall_guidance(),
        CliKind::Claude => format!("Install the qualified Linux native Claude Code {versions} from the official Claude Code distribution. {}", super::recovery::GUIDE),
        CliKind::Muse => format!("Install Muse Code from https://dev.meta.ai/docs/muse-code/ and keep the Meta launcher with its adjacent versioned payloads. Admitted: {versions}."),
        CliKind::Gemini => format!("Install the qualified Gemini CLI {versions} package from https://github.com/google-gemini/gemini-cli/releases outside this project. A Workspace Code Assist Standard/Enterprise login is required."),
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
        // Admission records: docs/cli-seats.md (Muse) and the checked-in
        // Gemini 0.73.0 list-models transcript. These are CLI-native ids.
        CliKind::Muse => vec!["muse-wonder-1.0"],
        CliKind::Gemini => vec![
            "auto",
            "gemini-3.1-pro-preview",
            "gemini-3.8-flash",
            "gemini-2.5-pro",
            "gemini-3.1-flash-lite",
        ],
        CliKind::Claude => vec!["opus", "sonnet", "haiku"],
        CliKind::Antigravity => vec!["gemini-4-hydrogen-medium"],
        _ => vec![],
    }
    .into_iter()
    .map(str::to_owned)
    .collect()
}

/// Terminal-only cursor/input; all decisions and disk operations stay in Draft.
#[path = "walkthrough_terminal.rs"]
mod terminal;
pub use terminal::{TerminalView, complete_paths, filterable};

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
    #[test]
    fn completion_sorts_before_limit_and_rejects_odd_paths() {
        let t = workspace::test_dir();
        for n in (0..60).rev() {
            std::fs::write(t.path().join(format!("bin-{n:02}")), "").unwrap();
        }
        let paths = complete_paths(&format!("{}/", t.path().display()));
        assert_eq!(paths.len(), 40);
        assert!(paths[0].ends_with("bin-00"));
        assert!(paths[39].ends_with("bin-39"));
        assert!(complete_paths("/tmp/../etc/").is_empty());
        assert!(complete_paths("/tmp/\n").is_empty());
        assert!(complete_paths(&format!("{}/bin-00/", t.path().display())).is_empty());
    }
    #[tokio::test]
    async fn first_enter_keeps_openrouter_and_configured_default_reviews() {
        let t = workspace::test_dir();
        let env = fakecli::env(t.path());
        let file = t.path().join("seats.env");
        let cx = Context {
            env: &env,
            launch: t.path(),
            file: &file,
            shadow_file: None,
        };
        let mut d = draft();
        let mut cursor = TerminalView::default();
        let action = cursor
            .key(&d.view(&cx), key(crossterm::event::KeyCode::Enter))
            .unwrap();
        d.apply(action, &cx).await.unwrap();
        assert!(d.view(&cx).detail.contains("Nothing was written"));
        assert!(!file.exists());
        let d = Draft::new(
            vec!["gpt".into()],
            SeatMap::from([("member:gpt".into(), CliKind::Muse)]),
            CliSettings::default(),
        );
        assert_eq!(d.view(&cx).choices[0].value, "assign");
    }
    #[tokio::test]
    async fn unadmitted_version_never_reaches_save_and_double_save_is_noop() {
        let t = workspace::test_dir();
        let env = fakecli::env(t.path());
        let launch = t.path().join("launch");
        std::fs::create_dir(&launch).unwrap();
        let bin = fakecli::write(&t.path().join("outside"), "muse-ok");
        let file = t.path().join("seats.env");
        let cx = Context {
            env: &env,
            launch: &launch,
            file: &file,
            shadow_file: None,
        };
        let mut d = draft();
        for a in [
            choose("assign"),
            choose("member:gpt"),
            choose("muse"),
            Action::Input(bin.display().to_string()),
            choose("accept"),
            choose(""),
            choose("check"),
        ] {
            d.apply(a, &cx).await.unwrap();
        }
        assert_eq!(d.step, Step::Check);
        assert!(d.notice.contains("still needs the isolation proof"));
        assert_eq!(d.view(&cx).choices[0].value, "openrouter");
        assert!(d.save_lines(&cx).is_err());
        d.apply(choose("openrouter"), &cx).await.unwrap();
        assert!(d.save_lines(&cx).unwrap().is_some());
        d.saved(&file);
        let notice = d.notice.clone();
        assert!(d.save_lines(&cx).unwrap().is_none());
        assert_eq!(d.notice, notice);
    }
    #[tokio::test]
    async fn qwen_cannot_advance_and_saved_custom_pin_is_discovered() {
        let t = workspace::test_dir();
        let env = fakecli::env(t.path());
        let launch = t.path().join("launch");
        std::fs::create_dir(&launch).unwrap();
        let file = t.path().join("seats.env");
        let cx = Context {
            env: &env,
            launch: &launch,
            file: &file,
            shadow_file: None,
        };
        let mut d = draft();
        for a in [choose("assign"), choose("leader"), choose("qwen")] {
            d.apply(a, &cx).await.unwrap();
        }
        assert_eq!(d.step, Step::Backend);
        assert!(d.notice.contains("not admitted"));
        let bin = fakecli::write(&t.path().join("custom"), "claude-ok");
        let pin = detect::confirm(CliKind::Claude, &bin, &launch, &d.settings, &env)
            .await
            .unwrap();
        d.settings.pins.insert(CliKind::Claude, pin.clone());
        d.apply(choose("claude"), &cx).await.unwrap();
        assert!(
            d.view(&cx)
                .choices
                .iter()
                .any(|c| c.value == pin.bin.display().to_string())
        );
    }
    #[tokio::test]
    async fn setup_case36_confirm_health_escape_and_atomic_save_model_restart() {
        let t = workspace::test_dir();
        let launch = t.path().join("launch");
        std::fs::create_dir(&launch).unwrap();
        let launch_source = "# preserved project file\nSQUAD_SEAT_GPT=qwen\n";
        std::fs::write(launch.join(".env"), launch_source).unwrap();
        let bin = fakecli::write(&t.path().join("outside"), "claude-ok");
        let mut env = fakecli::env(t.path());
        env.insert(
            "CLAUDE_CODE_OAUTH_TOKEN".into(),
            "synthetic-walkthrough-token".into(),
        );
        let file = crate::config::seats_file(&env).unwrap();
        let cx = Context {
            env: &env,
            launch: &launch,
            file: &file,
            shadow_file: None,
        };
        let mut d = draft();
        assert_eq!(d.view(&cx).choices[0].value, "keep");
        for action in [
            choose("assign"),
            choose("member:gpt"),
            choose("claude"),
            Action::Input(bin.display().to_string()),
            choose("accept"),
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
        d.apply(Action::Back, &cx).await.unwrap();
        d.apply(Action::Back, &cx).await.unwrap();
        d.apply(Action::Back, &cx).await.unwrap();
        d.apply(Action::Back, &cx).await.unwrap();
        d.apply(Action::Back, &cx).await.unwrap();
        // Repeat and save all three pieces in a single atomic operation.
        for action in [
            choose("member:gpt"),
            choose("claude"),
            Action::Input(bin.display().to_string()),
            choose("accept"),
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
        assert_eq!(
            std::fs::read_to_string(launch.join(".env")).unwrap(),
            launch_source
        );
        env.insert("OPENROUTER_API_KEY".into(), "synthetic-config-key".into());
        let loaded = crate::config::load(
            &crate::config::LoadOptions {
                env_file: None,
                working_dir: launch.clone(),
            },
            &env,
        )
        .unwrap();
        assert_eq!(loaded.seats["member:gpt"], CliKind::Claude);
        assert!(
            loaded
                .seat_notes
                .iter()
                .any(|n| n.contains("Ignored SQUAD_SEAT_GPT"))
        );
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
        let shadow_file = crate::config::default_env_file(&env).unwrap();
        std::fs::create_dir_all(shadow_file.parent().unwrap()).unwrap();
        let cx = Context {
            env: &env,
            launch: &launch,
            file: &file,
            shadow_file: Some(&shadow_file),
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
        std::fs::write(&shadow_file, shadow).unwrap();
        assert!(d.save_lines(&cx).unwrap().is_none());
        assert_eq!(
            d.view(&cx).choices[0].label,
            "Show me the line to remove (recommended)"
        );
        d.apply(choose("show"), &cx).await.unwrap();
        assert!(d.view(&cx).detail.contains(shadow.trim()));
        d.apply(choose("keep"), &cx).await.unwrap();
        crate::config::save_seat_lines(&file, &d.save_lines(&cx).unwrap().unwrap()).unwrap();
        assert_eq!(std::fs::read_to_string(&shadow_file).unwrap(), shadow);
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
            shadow_file: None,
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
            shadow_file: None,
        };
        let mut d = draft();
        d.apply(choose("assign"), &cx).await.unwrap();
        d.apply(choose("leader"), &cx).await.unwrap();
        let v = d.view(&cx);
        assert_eq!(v.choices[0].label, "OpenRouter (recommended)");
        assert!(
            v.choices
                .iter()
                .all(|c| !matches!(c.value.as_str(), "agy" | "gemini"))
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
        assert_eq!(cursor.choices(&v)[0].value, "claude");
        let mut cursor = cursor;
        assert_eq!(
            cursor.key(&v, key(crossterm::event::KeyCode::Enter)),
            Some(choose("claude"))
        );
    }
    fn key(code: crossterm::event::KeyCode) -> crossterm::event::KeyEvent {
        crossterm::event::KeyEvent::new(code, crossterm::event::KeyModifiers::NONE)
    }
    #[test]
    fn terminal_keys_filter_complete_and_honor_highlight_over_typed_input() {
        use crossterm::event::KeyCode::*;
        for input in ["Type a model", "Type a path"] {
            let v = View {
                step: "model".into(),
                title: "test".into(),
                detail: String::new(),
                input: Some(input.into()),
                suggestions: vec!["sonnet".into()],
                choices: vec![
                    Choice {
                        label: "CLI default (recommended)".into(),
                        value: "".into(),
                    },
                    Choice {
                        label: "sonnet".into(),
                        value: "sonnet".into(),
                    },
                    Choice {
                        label: "opus".into(),
                        value: "opus".into(),
                    },
                    Choice {
                        label: "Back / Esc".into(),
                        value: "back".into(),
                    },
                ],
            };
            let mut c = TerminalView::default();
            c.paste("son");
            assert_eq!(
                c.choices(&v)
                    .iter()
                    .map(|c| c.value.as_str())
                    .collect::<Vec<_>>(),
                vec!["sonnet", "back"]
            );
            c.key(&v, key(Down));
            assert_eq!(c.key(&v, key(Enter)), Some(Action::Back));
            c.key(&v, key(Up));
            assert_eq!(c.key(&v, key(Enter)), Some(choose("sonnet")));
            c.reset();
            assert_eq!(c.key(&v, key(Char('1'))), None);
            assert_eq!(c.text, "1");
            c.reset();
            c.paste("custom-model");
            assert_eq!(
                c.key(&v, key(Enter)),
                Some(Action::Input("custom-model".into()))
            );
            assert_eq!(c.key(&v, key(Esc)), Some(Action::Back));
        }
        let v = View {
            step: "model".into(),
            title: String::new(),
            detail: String::new(),
            input: Some("Type a model".into()),
            suggestions: models(CliKind::Claude),
            choices: vec![],
        };
        let mut c = TerminalView::default();
        c.paste("son");
        c.key(&v, key(Tab));
        assert_eq!(c.text, "sonnet");
        let t = workspace::test_dir();
        let prefix = t.path().join("cli");
        std::fs::write(t.path().join("cli-bin"), "").unwrap();
        let v = View {
            input: Some("Type a path".into()),
            ..v
        };
        c.reset();
        c.paste(prefix.to_str().unwrap());
        c.key(&v, key(Tab));
        assert!(c.text.ends_with("cli-bin"));
    }
    #[test]
    fn terminal_number_keys_and_escape_work_on_every_menu_screen() {
        for step in [
            "home", "seats", "backend", "check", "review", "shadow", "saved", "waiting",
        ] {
            let v = View {
                step: step.into(),
                title: String::new(),
                detail: String::new(),
                input: None,
                suggestions: vec![],
                choices: vec![
                    Choice {
                        label: "One (recommended)".into(),
                        value: "one".into(),
                    },
                    Choice {
                        label: "Back".into(),
                        value: "back".into(),
                    },
                ],
            };
            let mut c = TerminalView::default();
            assert_eq!(
                c.key(&v, key(crossterm::event::KeyCode::Char('1'))),
                Some(choose("one"))
            );
            assert_eq!(
                c.key(&v, key(crossterm::event::KeyCode::Char('2'))),
                Some(Action::Back)
            );
            assert_eq!(
                c.key(&v, key(crossterm::event::KeyCode::Esc)),
                Some(Action::Back)
            );
            assert!(c.text.is_empty());
            if !filterable(&v) {
                c.key(&v, key(crossterm::event::KeyCode::Char('z')));
                assert!(c.text.is_empty());
                c.paste("unrelated");
                assert_eq!(c.choices(&v).len(), 2, "hidden text must not filter {step}");
            }
        }
        assert_eq!(models(CliKind::Muse), vec!["muse-wonder-1.0"]);
        assert!(models(CliKind::Gemini).contains(&"gemini-2.5-pro".into()));
        assert!(models(CliKind::Qwen).is_empty());
    }
    #[tokio::test]
    async fn api_billing_and_failed_login_can_recheck_to_plan_without_writing() {
        let t = workspace::test_dir();
        let launch = t.path().join("launch");
        std::fs::create_dir(&launch).unwrap();
        let bin = fakecli::write(&t.path().join("outside"), "muse-ok");
        let script = std::fs::read_to_string(&bin)
            .unwrap()
            .replace("synthetic-1", CliKind::Muse.admitted_versions()[0]);
        std::fs::write(&bin, script).unwrap();
        let env = fakecli::env(t.path());
        let home = std::path::PathBuf::from(&env["HOME"]);
        let auth = home.join(".config/muse/auth.json");
        std::fs::create_dir_all(auth.parent().unwrap()).unwrap();
        let file = t.path().join("seats.env");
        let cx = Context {
            env: &env,
            launch: &launch,
            file: &file,
            shadow_file: None,
        };
        for mechanism in ["api_key", "missing"] {
            std::fs::write(
                &auth,
                format!(r#"{{"providers":{{"meta":{{"mechanism":"{mechanism}"}}}}}}"#),
            )
            .unwrap();
            let mut d = draft();
            for a in [
                choose("assign"),
                choose("member:gpt"),
                choose("muse"),
                Action::Input(bin.display().to_string()),
                choose("accept"),
                choose(""),
                choose("check"),
            ] {
                d.apply(a, &cx).await.unwrap();
            }
            assert_eq!(d.step, Step::Check);
            assert!(d.view(&cx).choices.iter().any(|c| c.value == "check"));
            d.apply(choose("login"), &cx).await.unwrap();
            assert!(d.notice.contains("muse login"));
            std::fs::write(&auth, r#"{"providers":{"meta":{"mechanism":"oauth"}}}"#).unwrap();
            d.apply(choose("check"), &cx).await.unwrap();
            assert_eq!(d.step, Step::Review, "{}", d.notice);
            assert!(d.notice.contains("Signed in with a plan"));
            assert!(!d.notice.contains("synthetic"));
            assert!(!file.exists());
        }
    }
}
