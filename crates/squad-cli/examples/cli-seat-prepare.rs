//! Opt-in preparation helper. Model proofs are run by `squad doctor --seats --prove muse`.
use squad::{
    cli_seats::{CliKind, detect},
    config,
};
use std::path::PathBuf;
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let file = PathBuf::from(
        args.next()
            .ok_or("Usage: cli-seat-prepare ENV_FILE MUSE_BINARY")?,
    );
    let bin = PathBuf::from(args.next().ok_or("Missing Muse binary path")?);
    let env = config::process_env();
    let cwd = std::env::current_dir()?;
    let cfg = config::load(
        &config::LoadOptions {
            working_dir: cwd.clone(),
            env_file: Some(file),
        },
        &env,
    )
    .map_err(|e| format!("Configuration refused: {e:?}"))?;
    let pin = detect::confirm(CliKind::Muse, &bin, &cwd, &cfg.cli, &env).await?;
    let mut lines = detect::pin_lines(CliKind::Muse, &pin);
    lines.push(("SQUAD_SEAT_MUSE".into(), "muse".into()));
    let path = cfg.seats_file.ok_or("No seats.env path")?;
    config::save_seat_lines(&path, &lines)?;
    println!(
        "Confirmed {} at {}. Saved {}.\n{}\nNext: run squad --env-file <same file> doctor --seats --prove muse (recommended), inspect doctor --seats, or exit.",
        pin.version,
        pin.bin.display(),
        path.display(),
        squad::cli_seats::prove::COMPLETE_NOTICE
    );
    Ok(())
}
