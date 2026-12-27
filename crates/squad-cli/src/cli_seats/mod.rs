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
#[derive(Clone, Debug)]
pub struct CliSettings {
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
}
impl CliSettings {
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
