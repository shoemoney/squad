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
    if std::env::args().any(|arg| arg == "--e2e-identity") {
        println!(
            "{}",
            serde_json::json!({"role":"fixture", "version":env!("CARGO_PKG_VERSION"), "sourceCommit":env!("SQUAD_BUILD_COMMIT")})
        );
        return Ok(());
    }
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
