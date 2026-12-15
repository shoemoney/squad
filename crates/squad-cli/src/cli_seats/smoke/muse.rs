//! Re-run the shared complete proof against a disposable source login copy.
//! The invoker's login is read only, including when the CLI rewrites metadata.
use super::super::{CliKind, CliSettings, detect, prove};
use std::{collections::BTreeMap, path::Path};
use tokio_util::sync::CancellationToken;

pub(super) async fn run(
    binary: &Path,
    output: &Path,
    confirm_only: bool,
    inherited: &BTreeMap<String, String>,
) -> Result<(), String> {
    let err = |e: std::io::Error| e.to_string();
    std::fs::create_dir_all(output).map_err(err)?;
    let outer = tempfile::tempdir().map_err(err)?;
    let mut env = inherited.clone();
    // All home selectors belong to the harness, even if the invoking shell has
    // custom paths. The production Workspace copies only the login below.
    for (key, dir) in [
        ("HOME", "home"),
        ("XDG_RUNTIME_DIR", "runtime"),
        ("XDG_CONFIG_HOME", "config"),
        ("XDG_DATA_HOME", "data"),
        ("XDG_CACHE_HOME", "cache"),
    ] {
        let path = outer.path().join(dir);
        std::fs::create_dir(&path).map_err(err)?;
        super::set_mode(&path, 0o700)?;
        env.insert(key.into(), path.display().to_string());
    }
    env.insert(
        "SQUAD_DATA_DIR".into(),
        output.join("data").display().to_string(),
    );
    let source = inherited.get("XDG_CONFIG_HOME").map(std::path::PathBuf::from)
        .or_else(|| inherited.get("HOME").map(|p| Path::new(p).join(".config")))
        .ok_or("No Muse login source. Next: keep OpenRouter (recommended), inspect the Muse login, or exit.")?
        .join("muse/auth.json");
    let original = std::fs::read(&source).map_err(err)?;
    let target = Path::new(&env["XDG_CONFIG_HOME"]).join("muse/auth.json");
    std::fs::create_dir(target.parent().ok_or("Missing login parent")?).map_err(err)?;
    super::set_mode(target.parent().ok_or("Missing login parent")?, 0o700)?;
    // write_private is text-only; retain the exact login bytes with owner-only
    // permissions before the CLI can see the disposable copy.
    std::fs::write(&target, &original).map_err(err)?;
    super::set_mode(&target, 0o600)?;
    let settings = CliSettings::default();
    let cancel = CancellationToken::new();
    let stop = cancel.clone();
    let signal = tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            stop.cancel();
        }
    });
    let result = async {
        let pin = detect::confirm(CliKind::Muse, binary, output, &settings, &env).await?;
        println!("{}", prove::COMPLETE_NOTICE.replace("Pass alone atomically saves the four-field PROVEN value to seats.env.", "This smoke records the full binding without saving PROVEN or seats.env."));
        crate::config::write_private(&output.join("confirm.json"), &serde_json::json!({
            "version":pin.version,"binary_sha256":pin.sha256,
            "runtime_sha256":pin.runtime_sha256,"interp":pin.interp,
            "interp_sha256":pin.interp_sha256
        }).to_string()).map_err(err)?;
        if confirm_only { return Ok(()); }
        let proof = prove::complete(CliKind::Muse, &pin, &env, &settings, &cancel)
            .await.map_err(|e| e.message)?;
        crate::config::write_private(&output.join("smoke.json"), &serde_json::json!({
            "checks":proof.checks,"model_spawns":proof.model_spawns,
            "binding":proof.binding(),"source_login_unchanged":std::fs::read(&source).map_err(err)? == original,
            "private_login_copy":true,"saved_proven":false
        }).to_string()).map_err(err)?;
        println!("PASS: private plan login, file input, immediate tool denial, customization isolation and group cleanup. Next: inspect smoke.json (recommended), keep the configured seat, or exit.");
        Ok(())
    }.await;
    signal.abort();
    if std::fs::read(&source).map_err(err)? != original {
        return Err("Source Muse login changed during smoke; qualification stopped. Next: inspect the source login (recommended), keep OpenRouter, or exit.".into());
    }
    result
}
