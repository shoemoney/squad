//! Opt-in admission evidence, using the shipped prover and private homes.
use squad::cli_seats::{CliKind, detect, prove};
use std::{collections::BTreeMap, path::PathBuf};
use tokio_util::sync::CancellationToken;
#[tokio::main]
async fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() < 4 {
        return Err("Usage: cli-seat-prove KIND BINARY EVIDENCE_DIR [--copy-login] [--benign]; Next: inspect an explicit path (recommended), or exit without changes".into());
    }
    let kind = CliKind::parse(&args[1]).ok_or("Unknown kind")?;
    let env: BTreeMap<_, _> = std::env::vars().collect();
    let values = env
        .iter()
        .filter(|(key, _)| key.starts_with("SQUAD_CLI_") || *key == "SQUAD_SEATS_OFF")
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let (_, settings) = squad::cli_seats::configure::parse(&values, &[], Default::default())
        .map_err(|e| format!("Invalid CLI settings: {e:?}"))?;
    let pin = detect::confirm(
        kind,
        &PathBuf::from(&args[2]),
        &std::env::current_dir().map_err(|e| e.to_string())?,
        &settings,
        &env,
    )
    .await?;
    println!(
        "Pinned {} {} binary {} runtime {} interpreter {}",
        kind.bin_name(),
        pin.version,
        pin.sha256,
        pin.runtime_sha256.as_deref().unwrap_or(""),
        pin.interp_sha256.as_deref().unwrap_or("")
    );
    let report = prove::inspect(
        kind,
        &pin,
        &env,
        &settings,
        args.iter().any(|s| s == "--copy-login"),
        args.iter().any(|s| s == "--benign"),
        &CancellationToken::new(),
    )
    .await
    .map_err(|e| e.message)?;
    let evidence = PathBuf::from(&args[3]);
    std::fs::create_dir_all(&evidence).map_err(|e| e.to_string())?;
    for (name, capture) in report.captures {
        squad::config::write_private(
            &evidence.join(format!("{}-{name}.txt", kind.bin_name())),
            &capture,
        )
        .map_err(|e| e.to_string())?;
    }
    squad::config::write_private(
        &evidence.join(format!("{}-pin.txt", kind.bin_name())),
        &format!("{pin:?}\n"),
    )
    .map_err(|e| e.to_string())?;
    println!(
        "Model spawns: {}. Inspection does not admit this kind. Next: review the evidence (recommended), run further proofs, or exit.",
        report.model_spawns
    );
    Ok(())
}
