//! Dark foundations for optional plan-backed CLI seats. No kind is admitted yet.
pub mod calls;
pub mod configure;
pub mod detect;
pub mod health;
pub mod kinds;
pub mod lock;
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
    pub timeout: Duration,
    pub max_prompt_bytes: usize,
    pub env_pass: Vec<String>,
    pub keep_workspace: bool,
    pub off: bool,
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
            timeout: Duration::from_secs(1800),
            max_prompt_bytes: 16 * 1024 * 1024,
            env_pass: Vec::new(),
            keep_workspace: false,
            off: false,
        }
    }
}
#[derive(Clone, Debug)]
pub struct CliCall {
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
    #[test]
    fn remote_entry_points_wire_the_seat_gate_before_engine_start() {
        // Wiring regression: a pure gate test alone cannot catch a removed entry-point call.
        let mcp = include_str!("../mcp/backend.rs");
        let constructor = mcp
            .split("impl Backend {")
            .nth(1)
            .unwrap()
            .split("let cwd =")
            .next()
            .unwrap();
        assert!(
            constructor
                .contains("crate::cli_seats::gate(&mut cfg.cli, crate::cli_seats::Surface::Mcp)")
        );
        let web = include_str!("../web/mod.rs");
        let start = web
            .split("pub async fn start(")
            .nth(1)
            .unwrap()
            .split("let web =")
            .next()
            .unwrap();
        assert!(
            start.contains("crate::cli_seats::gate(")
                && start.contains("&mut p.config.cli")
                && start.contains("Surface::RemoteWeb")
                && start.contains("Surface::LocalWeb")
        );
    }
}
