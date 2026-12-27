//! Optional plan-backed CLI seats: Muse, Claude, Codex, Gemini, Qwen and Antigravity on qualified OSes.
mod admission;
pub mod antigravity;
pub mod calls;
pub mod codex;
pub mod configure;
pub mod detect;
pub mod events;
pub mod extract;
mod gemini_account;
pub mod health;
pub mod kinds;
pub mod lock;
pub mod plan;
pub mod prove;
pub mod recovery;
pub mod run;
pub mod workspace;

use crate::modes::Mode;
pub use kinds::CliKind;
use std::{collections::BTreeMap, path::PathBuf, time::Duration};
pub const LEADER: &str = "leader";
pub const DEBATE_A: &str = "debate_a";
pub const DEBATE_B: &str = "debate_b";
pub const DEBATE_JUDGE: &str = "debate_judge";
pub fn member_seat(nick: &str) -> String {
    format!("member:{nick}")
}
/// Human-readable seat identity for quotes, recovery and runtime events.
pub fn seat_display_name(seat: &str) -> &str {
    match seat {
        LEADER => "Squad Leader",
        DEBATE_A => "Debater A",
        DEBATE_B => "Debater B",
        DEBATE_JUDGE => "Debate judge",
        _ => seat.strip_prefix("member:").unwrap_or(seat),
    }
}
pub type SeatMap = BTreeMap<String, CliKind>;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FailurePolicy {
    #[default]
    Ask,
    Fail,
    OpenRouter,
    Fallbacks,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pin {
    pub bin: PathBuf,
    pub sha256: String,
    pub version: String,
    pub runtime_sha256: Option<String>,
    pub interp: Option<PathBuf>,
    pub interp_sha256: Option<String>,
}
/// The efforts Code Review may ask a seat for. Higher ones are not offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effort {
    Low,
    Medium,
    High,
}
impl Effort {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "low" => Some(Self::Low),
            "medium" => Some(Self::Medium),
            "high" => Some(Self::High),
            _ => None,
        }
    }
    /// Medium and high widen agy's time limits; low and unset keep them.
    pub fn raised(effort: Option<Self>) -> bool {
        matches!(effort, Some(Self::Medium | Self::High))
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }
}
/// Splits an agy model name into its base and effort suffix.
fn agy_suffix(model: &str) -> Option<(&str, &str)> {
    model
        .rsplit_once('-')
        .filter(|(_, s)| matches!(*s, "low" | "medium" | "high" | "xhigh" | "max"))
}
/// The configured Code Review effort for this seat, whether or not its kind can use it.
fn review_setting(settings: &CliSettings, mode: Mode, seat: &str) -> Option<Effort> {
    if mode != Mode::Review {
        None
    } else if seat == LEADER {
        settings.review_leader_effort
    } else if seat.starts_with("member:") {
        settings.review_effort
    } else {
        // Debate seats are never part of a review.
        None
    }
}
/// The model and effort override for one seat call. No override keeps the
/// kind's own default: the argv is then the same as without these settings.
pub fn seat_effort(
    settings: &CliSettings,
    mode: Mode,
    seat: &str,
    kind: CliKind,
) -> (Option<String>, Option<Effort>) {
    let model = settings.models.get(&kind).cloned();
    let Some(effort) = review_setting(settings, mode, seat) else {
        return (model, None);
    };
    match kind {
        CliKind::Claude | CliKind::Codex => (model, Some(effort)),
        // agy takes its effort from the model name.
        CliKind::Antigravity => {
            match agy_suffix(model.as_deref().unwrap_or(antigravity::DEFAULT_MODEL)) {
                Some((base, _)) => (Some(format!("{base}-{}", effort.as_str())), Some(effort)),
                None => (model, None),
            }
        }
        _ => (model, None),
    }
}
/// The effort a call really sends, for the kinds that have one.
pub fn sent_effort(kind: CliKind, model: Option<&str>, effort: Option<Effort>) -> Option<&str> {
    match kind {
        CliKind::Claude | CliKind::Codex => Some(effort.unwrap_or(Effort::Low).as_str()),
        CliKind::Muse => Some("low"),
        CliKind::Antigravity => {
            agy_suffix(model.unwrap_or(antigravity::DEFAULT_MODEL)).map(|(_, s)| s)
        }
        _ => None,
    }
}
/// The one rule for whether a member seat may attack: every kind but these can.
/// Gemini seats write only; their attacks, combine and ruling go to OpenRouter.
/// The quote, dispatch, the MCP skip note and doctor all ask here.
pub fn writer_only(kind: CliKind) -> bool {
    kind == CliKind::Gemini
}
/// Whether the Squad Leader stays on this kind of seat. The others are sent to OpenRouter.
pub fn can_lead(settings: &CliSettings, kind: CliKind) -> bool {
    !writer_only(kind) && kind != CliKind::Antigravity && !settings.member_only(kind)
}
/// Doctor's Code Review effort, for the stages this seat can really run.
/// None for seats that take no part in a Code Review.
pub fn review_stages(settings: &CliSettings, seat: &str, kind: CliKind) -> Option<String> {
    let label = || effort_label(settings, Mode::Review, seat, kind);
    if seat == LEADER {
        Some(if !can_lead(settings, kind) {
            "no CLI stage (combine and ruling use OpenRouter)".into()
        } else {
            format!("{} (combine and ruling)", label())
        })
    } else if !seat.starts_with("member:") {
        None
    } else if writer_only(kind) {
        Some(format!("{} (writer only; attacks use OpenRouter)", label()))
    } else {
        Some(format!("{} (writer and attacks)", label()))
    }
}
/// What the price screen and doctor say about one seat's effort.
pub fn effort_label(settings: &CliSettings, mode: Mode, seat: &str, kind: CliKind) -> String {
    let (model, effort) = seat_effort(settings, mode, seat, kind);
    if let Some(effort) = effort {
        return effort.as_str().into();
    }
    let fixed =
        sent_effort(kind, model.as_deref(), None).unwrap_or(if kind == CliKind::Antigravity {
            "set by the model"
        } else {
            "CLI default"
        });
    if review_setting(settings, mode, seat).is_some() {
        format!("{fixed} (fixed; the review effort setting does not apply)")
    } else {
        fixed.into()
    }
}
/// By seat, the sizes that were compared when it was refused as too small.
pub(crate) type RefusedSizes =
    std::sync::Arc<std::sync::Mutex<std::collections::HashMap<String, crate::engine::SeatSize>>>;
#[derive(Clone, Debug)]
pub struct CliSettings {
    /// Code Review effort for writers and attackers.
    pub review_effort: Option<Effort>,
    /// Code Review effort for the leader's combine and ruling.
    pub review_leader_effort: Option<Effort>,
    pub pins: BTreeMap<CliKind, Pin>,
    pub proven: BTreeMap<CliKind, String>,
    pub models: BTreeMap<CliKind, String>,
    pub concurrency: BTreeMap<CliKind, u8>,
    pub token_limits: BTreeMap<CliKind, u64>,
    pub on_failure: FailurePolicy,
    pub daily_max_calls: u64,
    // Qualification-only raw stream inspection. Never serialized or configured from env.
    pub(crate) raw_audit: Option<std::sync::Arc<antigravity::RawAudit>>,
    // This non-configurable guard is injected by the opt-in benchmark runner.
    // It must live through production dispatch so retries claim the same budget
    // before counting/spawning; a runner-side stage counter cannot enforce it.
    pub run_call_budget: Option<std::sync::Arc<calls::RunBudget>>,
    pub timeout: Duration,
    pub max_prompt_bytes: usize,
    pub env_pass: Vec<String>,
    pub keep_workspace: bool,
    pub off: bool,
    /// Set only by the MCP server for a call without paid fallback consent: a seat that cannot
    /// attack sits out of Blow it up instead of stopping it. Never configured from env.
    pub(crate) skip_paid_attackers: bool,
    /// Set only by the MCP server, which has no screen to show refusals on one at a time: the
    /// engine leaves the sizes of too-small seats here and also names the other seats that
    /// cannot run.
    pub(crate) refused_sizes: Option<RefusedSizes>,
    #[cfg(test)]
    pub fake: bool,
    #[cfg(test)]
    pub fake_stop: Option<tokio_util::sync::CancellationToken>,
    #[cfg(test)]
    pub fake_require_proof: bool,
    #[cfg(test)]
    pub fake_claude_preflight: bool,
    #[cfg(test)]
    pub fake_gemini_endpoints: Option<String>,
    #[cfg(test)]
    pub fake_env: BTreeMap<String, String>,
    #[cfg(test)]
    pub fake_shape: Option<events::EventShape>,
    #[cfg(test)]
    pub fake_idle: Option<Duration>,
    /// Tests use the Codex kind as a generic fake unless one asks for its real rules.
    #[cfg(test)]
    pub fake_real_codex: bool,
    /// Fake seats send generic arguments unless a test asks for Claude's real ones.
    #[cfg(test)]
    pub fake_real_claude: bool,
}
impl CliSettings {
    /// Member seats write and attack, but never lead, debate or design.
    pub(crate) fn member_only(&self, kind: CliKind) -> bool {
        kind == CliKind::Codex && self.codex_rules()
    }
    /// Codex's member-only, pinned-release, catalog and private-login rules.
    pub(crate) fn codex_rules(&self) -> bool {
        #[cfg(test)]
        {
            self.fake_real_codex
        }
        #[cfg(not(test))]
        {
            true
        }
    }
}
impl Default for CliSettings {
    fn default() -> Self {
        Self {
            review_effort: None,
            review_leader_effort: None,
            pins: BTreeMap::new(),
            proven: BTreeMap::new(),
            models: BTreeMap::new(),
            concurrency: BTreeMap::new(),
            token_limits: BTreeMap::new(),
            on_failure: FailurePolicy::Ask,
            daily_max_calls: 200,
            raw_audit: None,
            run_call_budget: None,
            timeout: Duration::from_secs(1800),
            max_prompt_bytes: 16 * 1024 * 1024,
            env_pass: Vec::new(),
            keep_workspace: false,
            off: false,
            skip_paid_attackers: false,
            refused_sizes: None,
            #[cfg(test)]
            fake: false,
            #[cfg(test)]
            fake_stop: None,
            #[cfg(test)]
            fake_require_proof: false,
            #[cfg(test)]
            fake_claude_preflight: false,
            #[cfg(test)]
            fake_gemini_endpoints: None,
            #[cfg(test)]
            fake_env: BTreeMap::new(),
            #[cfg(test)]
            fake_shape: None,
            #[cfg(test)]
            fake_idle: None,
            #[cfg(test)]
            fake_real_codex: false,
            #[cfg(test)]
            fake_real_claude: false,
        }
    }
}
#[derive(Clone, Debug)]
pub struct CliCall {
    pub flags_ok: bool,
    pub auth: health::Auth,
    pub on_failure: FailurePolicy,
    pub openrouter_model: String,
    pub kind: CliKind,
    pub seat: String,
    pub bin: PathBuf,
    pub pin: Pin,
    pub model: Option<String>,
    /// A Code Review effort override; None keeps the kind's default.
    pub effort: Option<Effort>,
    pub budget: Duration,
}
#[derive(Clone, Debug)]
pub struct SeatRouter {
    pub seats: SeatMap,
    pub settings: CliSettings,
}
impl SeatRouter {
    pub fn route(&self, seat: &str) -> Option<CliKind> {
        if self.settings.off {
            None
        } else {
            self.seats.get(seat).copied()
        }
    }
}
#[derive(Clone, Debug)]
pub struct SeatState {
    pub router: SeatRouter,
    pub settings: CliSettings,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Tui,
    LocalWeb,
    RemoteWeb,
    Mcp,
}
pub fn gate(settings: &mut CliSettings, surface: Surface) {
    settings.off |= matches!(surface, Surface::RemoteWeb | Surface::Mcp);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn effort_labels_name_the_seats_the_setting_cannot_change() {
        let mut s = CliSettings {
            review_effort: Some(Effort::High),
            ..Default::default()
        };
        let label = |s: &CliSettings, mode, kind| effort_label(s, mode, "member:a", kind);
        assert_eq!(label(&s, Mode::Review, CliKind::Claude), "high");
        assert_eq!(label(&s, Mode::Plan, CliKind::Claude), "low");
        assert_eq!(label(&s, Mode::Plan, CliKind::Antigravity), "medium");
        assert_eq!(
            label(&s, Mode::Review, CliKind::Muse),
            "low (fixed; the review effort setting does not apply)"
        );
        assert!(label(&s, Mode::Review, CliKind::Gemini).contains("does not apply"));
        // The leader setting is separate and unset here.
        assert_eq!(
            seat_effort(&s, Mode::Review, LEADER, CliKind::Claude).1,
            None
        );
        // An agy model without an effort suffix is left alone.
        s.models
            .insert(CliKind::Antigravity, "claude-opus-4-6-thinking".into());
        assert_eq!(
            seat_effort(&s, Mode::Review, "member:a", CliKind::Antigravity),
            (Some("claude-opus-4-6-thinking".into()), None)
        );
    }
    #[test]
    fn review_stages_follow_what_each_seat_can_run() {
        let s = CliSettings {
            review_effort: Some(Effort::High),
            review_leader_effort: Some(Effort::Medium),
            fake_real_codex: true,
            ..Default::default()
        };
        let stages = |seat, kind| review_stages(&s, seat, kind);
        assert_eq!(
            stages("member:a", CliKind::Codex).unwrap(),
            "high (writer and attacks)"
        );
        assert_eq!(
            stages(LEADER, CliKind::Claude).unwrap(),
            "medium (combine and ruling)"
        );
        for kind in [CliKind::Codex, CliKind::Gemini, CliKind::Antigravity] {
            assert!(stages(LEADER, kind).unwrap().starts_with("no CLI stage"));
        }
        assert_eq!(stages(DEBATE_A, CliKind::Claude), None);
        for seat in [DEBATE_A, DEBATE_B, DEBATE_JUDGE] {
            assert_eq!(seat_effort(&s, Mode::Review, seat, CliKind::Claude).1, None);
        }
    }
    #[test]
    fn surface_gates() {
        for surface in [
            Surface::Tui,
            Surface::LocalWeb,
            Surface::RemoteWeb,
            Surface::Mcp,
        ] {
            let mut s = CliSettings::default();
            gate(&mut s, surface);
            assert_eq!(s.off, matches!(surface, Surface::RemoteWeb | Surface::Mcp));
        }
    }
}

impl CliSettings {
    /// The prompt cap for one call. A configured Antigravity value can only lower the
    /// proven cap, and attacks and writers each have their own.
    pub(crate) fn token_limit(&self, kind: CliKind, attack: bool) -> u64 {
        let proven = if attack {
            kind.attack_token_limit()
        } else {
            kind.prompt_token_limit()
        };
        self.token_limits.get(&kind).map_or(proven, |n| {
            if kind == CliKind::Antigravity {
                (*n).min(proven)
            } else {
                *n
            }
        })
    }
}

/// Production admission always comes from the kind. Synthetic admission is compiled only in unit tests.
pub(crate) fn admitted(kind: CliKind, settings: &CliSettings) -> bool {
    #[cfg(test)]
    if settings.fake {
        return true;
    }
    let _ = settings;
    kind.admitted()
}
#[cfg(all(test, unix))]
#[path = "../../tests/support/fakecli.rs"]
pub(crate) mod fakecli;

pub mod record;

pub mod smoke;

/// Stage policy shown wherever Gemini seats are configured or priced.
pub const GEMINI_ATTACK_POLICY: &str = "Gemini CLI is offered for writers only. Gemini-configured attacks, combine and ruling use OpenRouter with the seat's failure policy and prices shown even in YOLO. Gemini long stages did not qualify reliably inside the 240-second cap.";

/// Google stopped serving consumer Gemini CLI accounts on June 18, 2026.
pub const GEMINI_ACCOUNT_SCOPE: &str = "Gemini seats support Gemini Code Assist Standard/Enterprise (Workspace) logins. Personal Google AI Pro/Ultra and free individual accounts need Antigravity CLI (agy), whose Squad admission is qualified separately. Paid Gemini API keys are not admitted as plan-billed seats.";
pub const GEMINI_PERSONAL_ACCOUNT_RECOVERY: &str = "Google no longer serves this personal tier in Gemini CLI (since June 18, 2026). Personal Google AI Pro/Ultra and free individual accounts need Antigravity CLI (agy), whose Squad admission is qualified separately. No model was started. Gemini seats require a Gemini Code Assist Standard/Enterprise (Workspace) login.";

pub const ANTIGRAVITY_STAGE_POLICY: &str = "Antigravity (agy) seats write PRDs and attack in Blow it up. Gemini CLI seats write only. Combine, ruling and Gemini CLI attacks use the configured OpenRouter models under the seat failure policy, with price approval even in YOLO.";

pub mod walkthrough;

/// Browser integration host exists only in the Rust test executable. The shipped
/// binary cannot load test records or enter this host.
#[cfg(test)]
#[test]
#[ignore = "explicit Playwright host; blocks until the browser harness stops it"]
fn browser_admission_test_host() {
    use clap::Parser;
    let Ok(args) = std::env::var("SQUAD_TEST_WEB_ARGS") else {
        return;
    };
    let args: Vec<String> = serde_json::from_str(&args).unwrap();
    let cli = crate::cli::Cli::parse_from(args);
    let env = crate::config::process_env();
    let options = crate::config::LoadOptions {
        working_dir: std::env::current_dir().unwrap(),
        env_file: cli.env_file.clone(),
    };
    let merged = crate::web::web_env(&options, &env);
    let validated = crate::web::validate_options(&cli.web_options(), &merged).unwrap();
    let cfg = crate::config::load(&options, &env).unwrap();
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(crate::web::run(cfg, validated, cli.open.clone()))
        .unwrap();
}
