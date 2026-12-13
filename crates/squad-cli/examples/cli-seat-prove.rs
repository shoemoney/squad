//! Opt-in admission evidence, using the shipped prover and private homes.
use squad::cli_seats::{CliKind, detect, prove};
use std::{collections::BTreeMap, path::PathBuf};
use tokio_util::sync::CancellationToken;
#[tokio::main]
async fn main() {
    let cancel = CancellationToken::new();
    let signal = cancel.clone();
    tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            signal.cancel();
        }
    });
    if let Err(error) = execute(&cancel).await {
        eprintln!(
            "Proof stopped: {error}\nNext choices:\n1. Inspect without a model prompt (recommended): omit model-proof flags.\n2. Repair the reported installation or settings, then repeat the explicit proof.\n3. Exit: the prover has finished; no further input is needed."
        );
        std::process::exit(1);
    }
}
async fn execute(cancel: &CancellationToken) -> Result<(), String> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() < 4 {
        return Err("Usage: cli-seat-prove KIND BINARY EVIDENCE_DIR [--copy-login] [--benign]; Next: inspect an explicit path (recommended), or exit without changes".into());
    }
    let kind = CliKind::parse(&args[1]).ok_or("Unknown kind")?;
    for flag in &args[4..] {
        if !matches!(
            flag.as_str(),
            "--copy-login"
                | "--benign"
                | "--patch-probe"
                | "--logged-out"
                | "--muse-safety"
                | "--muse-mcp"
        ) {
            return Err(format!(
                "Unknown flag {flag}; Next: inspect without flags (recommended), use a documented proof flag, or exit"
            ));
        }
    }
    if args
        .iter()
        .any(|s| s == "--patch-probe" || s == "--logged-out")
        && kind != CliKind::Codex
    {
        return Err("The patch-feature proof is Codex-only; Next: inspect this kind (recommended), inspect Codex, or exit".into());
    }
    let env: BTreeMap<_, _> = std::env::vars().collect();
    let values = env
        .iter()
        .filter(|(key, _)| key.starts_with("SQUAD_CLI_") || *key == "SQUAD_SEATS_OFF")
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let (_, settings) = squad::cli_seats::configure::parse(&values, &[], Default::default())
        .map_err(|e| format!("Invalid CLI settings: {e:?}"))?;
    let generation = args.iter().any(|s| {
        s == "--benign" || s == "--patch-probe" || s == "--muse-safety" || s == "--muse-mcp"
    });
    println!(
        "Proof inspection: {} model spawn(s), plus quota-free version/help/status probes. Uses your plan quota; $0 OpenRouter. Private login copy is locked through cleanup/write-back; all private proof files are removed. This never admits a CLI or saves PROVEN.",
        usize::from(generation)
    );
    if kind == CliKind::Muse {
        println!(
            "Muse subscriptions default to Contributor mode: Meta may train on prompts, code, context and responses. Squad's proof passes --contributor-mode off for the model call; this is under test and never changes account settings. Subscription login is required; API keys bill separately."
        );
    }
    let pin = detect::confirm_with(
        kind,
        &PathBuf::from(&args[2]),
        &std::env::current_dir().map_err(|e| e.to_string())?,
        &settings,
        &env,
        None,
        detect::ProbeControl {
            cancel,
            budget: std::time::Duration::from_secs(10),
        },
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
    let report = if args.iter().any(|s| s == "--logged-out") {
        prove::logged_out(&pin, &env, &settings, cancel).await
    } else if args.iter().any(|s| s == "--patch-probe") {
        prove::patch_probe(&pin, &env, &settings, cancel).await
    } else {
        prove::inspect(
            kind,
            &pin,
            &env,
            &settings,
            args.iter().any(|s| s == "--copy-login"),
            if args.iter().any(|s| s == "--muse-mcp") {
                prove::Mode::MuseMcp
            } else if args.iter().any(|s| s == "--muse-safety") {
                prove::Mode::MuseSafety
            } else if args.iter().any(|s| s == "--benign") {
                prove::Mode::Benign
            } else {
                prove::Mode::Inspect
            },
            cancel,
        )
        .await
    }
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
    squad::config::write_private(
        &evidence.join(format!("{}-counts.txt", kind.bin_name())),
        &format!("process spawns (including confirmation): {}\nmodel-command spawns: {}\nOpenRouter cost: $0\n", report.process_spawns + 1, report.model_spawns),
    ).map_err(|e| e.to_string())?;
    println!(
        "Model spawns: {}. Inspection does not admit this kind. Next: review the evidence (recommended), run further proofs, or exit.",
        report.model_spawns
    );
    Ok(())
}
