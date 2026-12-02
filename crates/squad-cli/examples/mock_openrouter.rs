//! Launch the development-only provider fixture; never links into `squad`.
#[path = "../../squad-agents/tests/support/offline/mod.rs"]
mod offline;
use clap::Parser;
#[derive(Parser)]
struct Args {
    #[arg(long, default_value = "happy")]
    scenario: String,
    #[arg(long, default_value_t = 0)]
    port: u16,
    #[arg(long, default_value_t = 1000)]
    delay_ms: u64,
    /// Concrete member models to publish, 1 to 12 (member0 ..).
    #[arg(long, default_value_t = 6)]
    members: usize,
    #[arg(long)]
    list: bool,
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    if args.list {
        println!("{}", scenario_list());
        return Ok(());
    }
    let server =
        offline::OfflineServer::start_sized(&args.scenario, args.port, args.delay_ms, args.members)
            .await?;
    print!("{}", server.environment());
    tokio::signal::ctrl_c().await?;
    Ok(())
}

fn scenario_list() -> String {
    offline::SCENARIOS.join("\n")
}
#[test]
fn list_cli_names_every_scenario() {
    let args = Args::try_parse_from(["mock_openrouter", "--list"]).unwrap();
    assert!(args.list);
    assert_eq!(
        scenario_list().lines().collect::<Vec<_>>(),
        [
            "happy",
            "chaos-chain",
            "nancy-all-format",
            "singleton-429",
            "patch-champion-429",
            "patch-format",
            "patch-length",
            "judge-429",
            "patch-all-429",
            "attack-degraded",
            "attack-unusable",
            "attack-single",
            "attack-fallback",
            "attack-unruled",
            "mcp-free",
            "ping-all-pass",
            "ready-shaky",
            "proof-cheap",
            "ready-repair",
            "ready-unusable",
            "ping-member-failed",
            "ping-rate-limited",
            "ping-timeout",
            "ping-timeout-response",
            "wizard-free",
            "wizard-recording-compact",
            "wizard-paid",
            "wizard-bad-key",
            "wizard-all-fail",
            "ping-free",
            "ping-mixed",
            "slow",
            "auth-401",
            "rate-429",
            "server-500",
            "malformed",
            "partial-stream",
            "stream-barrier",
            "catalog-down",
            "accounting-timeout",
            "one-member-offline",
            "human-steps",
            "fail-once-429",
            "fail-once-500",
            "soak",
            "large-plans",
            "peer-jury",
            "peer-showcase",
            "recording-showcase",
            "recording-compact",
        ]
    );
}
