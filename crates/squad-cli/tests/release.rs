#![allow(dead_code)]
use std::{
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;
use fake_openrouter::{FakeOpenRouter, MODEL};
use squad_protocol::*;

// Concurrent forks can briefly inherit a writer for another test's private binary.
// ETXTBSY means exec never started; retry only this transient launch error.
fn executable_ready<T>(mut run: impl FnMut() -> std::io::Result<T>) -> std::io::Result<T> {
    let deadline = squad_test_support::Deadline::new(
        std::time::Duration::from_secs(1),
        "release.rs executable launch",
    );
    loop {
        match run() {
            Err(error) if cfg!(unix) && error.raw_os_error() == Some(26) && !deadline.expired() => {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            result => return result,
        }
    }
}
trait CommandReady {
    fn output_when_ready(&mut self) -> std::io::Result<Output>;
    fn spawn_when_ready(&mut self) -> std::io::Result<std::process::Child>;
}
impl CommandReady for Command {
    fn output_when_ready(&mut self) -> std::io::Result<Output> {
        executable_ready(|| self.output())
    }
    fn spawn_when_ready(&mut self) -> std::io::Result<std::process::Child> {
        executable_ready(|| self.spawn())
    }
}

// Local runners can wrap every nested Cargo command to yield to an active CI job.
// Cargo sets CARGO itself for test processes, so an explicit test-only override
// is needed; ordinary CI runs keep their existing Cargo executable.
fn cargo_program() -> std::ffi::OsString {
    std::env::var_os("SQUAD_TEST_CARGO")
        .or_else(|| std::env::var_os("CARGO"))
        .unwrap_or_else(|| "cargo".into())
}

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

/// The optimized binary users actually receive, built once per test thread.
fn release_binary() -> PathBuf {
    thread_local! {
        // A thread-local owner drops the snapshot when the test thread exits;
        // a static OnceLock<TempDir> would leak a binary per Nextest process.
        static BINARY: std::cell::OnceCell<(tempfile::TempDir, PathBuf)> = const {
            std::cell::OnceCell::new()
        };
    }
    BINARY.with(|binary| {
        binary
            .get_or_init(|| {
                let cargo = cargo_program();
                // Ask Cargo so config-file and relative target directories work too.
                let metadata = Command::new(&cargo)
                    .args([
                        "metadata",
                        "--no-deps",
                        "--format-version",
                        "1",
                        "--offline",
                    ])
                    .current_dir(workspace())
                    .output_when_ready()
                    .unwrap();
                assert!(metadata.status.success(), "{}", stderr(&metadata));
                let metadata: serde_json::Value = serde_json::from_slice(&metadata.stdout).unwrap();
                let target = PathBuf::from(metadata["target_directory"].as_str().unwrap());
                std::fs::create_dir_all(&target).unwrap();

                // Nextest runs each test in its own process: a local cache does not
                // serialize these builds. On macOS Cargo unlinks and copies even a
                // fresh target/release/squad (rather than hard-linking). Lock the copy,
                // then execute only the private snapshot, never Cargo's mutable path.
                let lock = std::fs::File::options()
                    .create(true)
                    .truncate(false)
                    .read(true)
                    .write(true)
                    .open(target.join(".squad-release-test.lock"))
                    .unwrap();
                lock.lock().unwrap();
                let status = Command::new(&cargo)
                    .args(["build", "--release", "--locked", "-p", "squad-cli"])
                    .current_dir(workspace())
                    .status()
                    .unwrap();
                assert!(status.success(), "release build failed");
                snapshot_binary(&target.join("release/squad"))
            })
            .1
            .clone()
    })
}

fn snapshot_binary(source: &Path) -> (tempfile::TempDir, PathBuf) {
    let directory = tempfile::tempdir().unwrap();
    let binary = directory.path().join("squad");
    // Copy, rather than hard-link, so later writes cannot change our executable.
    std::fs::copy(source, &binary).unwrap();
    (directory, binary)
}

fn squad(root: &Path) -> Command {
    let mut command = Command::new(release_binary());
    command
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("SQUAD_PING", "off")
        .env("HOME", root)
        .env("HTTPS_PROXY", "http://127.0.0.1:9")
        .env("HTTP_PROXY", "http://127.0.0.1:9")
        .current_dir(root)
        .stdin(Stdio::null());
    command
}

fn big_catalog() -> serde_json::Value {
    serde_json::json!({"data": [{"id": MODEL, "name": "Fixture reasoner", "context_length": 2000000,
        "top_provider": {"max_completion_tokens": 100000},
        "supported_parameters": ["reasoning", "response_format", "structured_outputs"],
        "pricing": {"prompt": "0.000001", "completion": "0.000002"}}]})
}

async fn provider() -> FakeOpenRouter {
    provider_with(vec![fake_openrouter::streaming("x", "stop"); 400]).await
}

async fn provider_with(responses: Vec<wiremock::ResponseTemplate>) -> FakeOpenRouter {
    let server = FakeOpenRouter::start().await;
    server.catalog(big_catalog()).await;
    server.completions(responses).await;
    server
        .generation(
            fake_openrouter::GENERATION,
            serde_json::json!({"total_cost": 0.000045}),
        )
        .await;
    server
}

async fn run_env(
    root: &Path,
    args: &[&str],
    server: &FakeOpenRouter,
    roster: usize,
    env: &[(&str, &str)],
    seconds: u64,
) -> (Output, bool) {
    // One-shot invocations require an existing session.
    session_dir(root);
    let mut command = squad(root);
    command.envs(env.iter().copied());
    command
        .env(
            "OPENROUTER_API_KEY",
            "offline-test-authorization-credential",
        )
        .env("OPENROUTER_BASE_URL", server.base_url())
        .env("SQUAD_JUDGE_MODEL", MODEL)
        .env_remove("HTTPS_PROXY")
        .env_remove("HTTP_PROXY");
    for nick in ["a", "b", "c", "d", "e", "f"].iter().take(roster) {
        command.env(format!("SQUAD_MODEL_{}", nick.to_uppercase()), MODEL);
    }
    let (output, timed_out) = spawn_and_collect(command.args(args), seconds).await;
    (output, timed_out)
}

/// Drains both pipes on threads: contest records are large and a child blocked on
/// a full stdout pipe would look like a hang.
async fn spawn_and_collect(command: &mut Command, seconds: u64) -> (Output, bool) {
    use std::io::Read;
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn_when_ready()
        .unwrap();
    let mut out = child.stdout.take().unwrap();
    let mut err = child.stderr.take().unwrap();
    let out = std::thread::spawn(move || {
        let mut buffer = Vec::new();
        let _ = out.read_to_end(&mut buffer);
        buffer
    });
    let err = std::thread::spawn(move || {
        let mut buffer = Vec::new();
        let _ = err.read_to_end(&mut buffer);
        buffer
    });
    let deadline = squad_test_support::Deadline::new(
        std::time::Duration::from_secs(seconds),
        "release.rs completion",
    );
    let mut timed_out = false;
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if deadline.expired() {
            child.kill().unwrap();
            eprintln!("{}; state: child still running", deadline.error());
            timed_out = true;
            break child.wait().unwrap();
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    };
    (
        Output {
            status,
            stdout: out.join().unwrap(),
            stderr: err.join().unwrap(),
        },
        timed_out,
    )
}

const CONFIRM_ALWAYS: &[(&str, &str)] = &[("SQUAD_DEBATE_CONFIRM_USD", "0")];

fn text(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn json_records(output: &Output) -> Vec<serde_json::Value> {
    text(output)
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn session_dir(root: &Path) -> PathBuf {
    let data = root.join("data");
    squad_cli::sessions::select(&data, Some(""), false)
        .or_else(|error| {
            if error.code == ErrorCode::SESSION_NOT_FOUND {
                squad_cli::sessions::select(&data, None, true)
            } else {
                Err(error)
            }
        })
        .unwrap()
        .data_dir
}

// ---------------------------------------------------------------------------
// M7.P2.L1.T3: reported versions and packaged crate compatibility
// ---------------------------------------------------------------------------

#[test]
fn every_crate_packages_without_secrets_and_the_cli_ships_its_sources() {
    let cargo = cargo_program();
    for krate in [
        "squad-protocol",
        "squad-store",
        "squad-agents",
        "squad-core",
        "squad-tui",
        "squad-cli",
    ] {
        let output = Command::new(&cargo)
            .args([
                "package",
                "-p",
                krate,
                "--list",
                "--allow-dirty",
                "--offline",
            ])
            .current_dir(workspace())
            .output_when_ready()
            .unwrap();
        assert!(output.status.success(), "{krate}: {}", stderr(&output));
        let files = text(&output);
        assert!(files.lines().any(|line| line == "Cargo.toml"), "{krate}");
        assert!(
            files.lines().any(|line| line.starts_with("src/")),
            "{krate}"
        );
        for line in files.lines() {
            assert!(
                !line.starts_with(".env") && !line.contains("/.env") && !line.ends_with(".db"),
                "{krate} packages {line}"
            );
        }
        if krate == "squad-cli" {
            for file in [
                "src/main.rs",
                "src/args.rs",
                "src/export.rs",
                "src/doctor.rs",
                "README.md",
            ] {
                assert!(files.lines().any(|line| line == file), "missing {file}");
            }
        }
    }
}

/// Regression: the embedded prompt pack must live inside the squad-core crate
/// (`crates/squad-core/prompts/`), or a packaged squad-core and a crates.io
/// `cargo install squad-cli` cannot compile.
#[test]
fn packaged_squad_core_contains_every_embedded_prompt() {
    let output = Command::new(cargo_program())
        .args([
            "package",
            "-p",
            "squad-core",
            "--list",
            "--allow-dirty",
            "--offline",
        ])
        .current_dir(workspace())
        .output_when_ready()
        .unwrap();
    let files = text(&output);
    let embedded =
        std::fs::read_to_string(workspace().join("crates/squad-core/src/prompts/embedded.rs"))
            .unwrap();
    for line in embedded
        .lines()
        .filter(|line| line.contains("include_str!(\"../../prompts/"))
    {
        let name = line
            .split("../../prompts/")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        assert!(
            files.lines().any(|file| file.ends_with(name)),
            "{name} is embedded but not packaged"
        );
    }
}

// ---------------------------------------------------------------------------
// M7.P1.L2.T4: commands, JSON output, exit codes, pre-confirmation, export
// ---------------------------------------------------------------------------

#[tokio::test]
async fn every_contest_requires_pre_confirmation_without_yes_and_admits_with_yes() {
    let server = provider().await;
    let cases = [
        ("census", "@all $census Release plan: ship on Friday"),
        (
            "crosscheck",
            "@all $crosscheck Release plan: ship on Friday",
        ),
        ("survey", "@all $survey Which database?"),
        (
            "probe",
            "@all $probe Noise when charging, fan ruled out, inspect the indicator only",
        ),
        ("debate", "@a @b $debate Which database?"),
        ("tournament", "@all $tournament Name a database"),
    ];
    for (kind, message) in cases {
        let root = tempfile::tempdir().unwrap();
        let before = server.captured_bodies().await.len();
        let refused = run_env(
            root.path(),
            &["send", message, "--json", "--data-dir", "data"],
            &server,
            6,
            CONFIRM_ALWAYS,
            20,
        )
        .await
        .0;
        assert_eq!(refused.status.code(), Some(8), "{kind}: {refused:?}");
        let records = json_records(&refused);
        if kind == "tournament" {
            let quote = &records[0];
            assert_eq!(quote["type"], "cost.quote");
            assert_eq!(quote["kind"], kind);
            let max = quote["maximumMicros"].as_u64().unwrap();
            assert!(max > 0);
            assert_eq!(quote["worstCaseUsd"], max as f64 / 1_000_000.0);
            assert!(
                quote["receiptId"]
                    .as_str()
                    .unwrap()
                    .parse::<squad_protocol::EventId>()
                    .is_ok()
            );
            assert_eq!(
                quote["participants"],
                serde_json::json!(["a", "b", "c", "d", "e", "f"]),
                "{quote}"
            );
        } else {
            assert_eq!(records[0]["type"], format!("{kind}.preflight"), "{kind}");
            assert_eq!(records[0]["confirmationRequired"], true, "{kind}");
            assert!(
                records[0]["estimate"]["modelCalls"].as_u64().unwrap() > 0,
                "{kind}"
            );
            assert!(
                records[0]["estimate"]["estimatedUsd"].as_f64().unwrap() > 0.0,
                "{kind}"
            );
        }
        let error = &records.last().unwrap()["error"];
        assert_eq!(error["code"], "COST_EXCEEDED_APPROVAL", "{kind}");
        assert_eq!(error["cause"], "approval_required", "{kind}");
        let guidance = error["message"].as_str().unwrap();
        if kind == "tournament" {
            assert!(
                guidance.contains("Run the printed command (recommended)"),
                "{guidance}"
            );
            assert!(
                guidance.contains("Cancel: keep the draft without running the contest"),
                "{guidance}"
            );
            let draft = records
                .iter()
                .find(|record| record["type"] == "contest.draft.saved")
                .expect("the refused Tournament retains a replayable draft");
            let replay = draft["resumeCommand"].as_str().unwrap();
            let ceiling = replay
                .split_ascii_whitespace()
                .skip_while(|word| *word != "--max-usd")
                .nth(1)
                .unwrap()
                .parse::<f64>()
                .unwrap();
            assert!(replay.contains(" --yes "), "{replay}");
            assert_eq!(
                squad_core::admission::ceiling_from_usd(ceiling).unwrap(),
                records[0]["maximumMicros"].as_u64().unwrap()
            );
        } else {
            for choice in [
                "Review the quoted ceiling and run with --max-usd (recommended)",
                "explicitly approve with --yes-paid",
                "Use free models: squad setup",
                "Cancel: no work was approved",
            ] {
                assert!(guidance.contains(choice), "{kind}: {guidance}");
            }
        }
        assert!(
            !records.iter().any(|r| r["type"] == "ack"),
            "{kind} admitted without --yes"
        );
        assert_eq!(
            server.captured_bodies().await.len(),
            before,
            "{kind} called the provider"
        );

        // --yes with --no-wait commits the admission and leaves the work unrun.
        let root = tempfile::tempdir().unwrap();
        let admitted = run_env(
            root.path(),
            &[
                "send",
                message,
                "--json",
                "--yes",
                "--no-wait",
                "--data-dir",
                "data",
            ],
            &server,
            6,
            CONFIRM_ALWAYS,
            20,
        )
        .await
        .0;
        assert_eq!(admitted.status.code(), Some(0), "{kind}: {admitted:?}");
        let records = json_records(&admitted);
        assert!(records.iter().any(|r| r["type"] == "ack"), "{kind}");
        assert!(
            records.last().unwrap()["cursor"].is_string()
                || records.iter().any(|r| r["cursor"].is_string()),
            "{kind}"
        );
        assert_eq!(
            server.captured_bodies().await.len(),
            before,
            "{kind} --no-wait dispatched work"
        );
    }
}

#[tokio::test]
async fn human_preflight_is_printed_and_not_confirmed_when_noninteractive() {
    let server = provider().await;
    let root = tempfile::tempdir().unwrap();
    let output = run_env(
        root.path(),
        &[
            "send",
            "@all $census Release plan: ship on Friday",
            "--data-dir",
            "data",
        ],
        &server,
        6,
        CONFIRM_ALWAYS,
        20,
    )
    .await
    .0;
    assert_eq!(output.status.code(), Some(8));
    let out = text(&output);
    let guidance = stderr(&output);
    for choice in [
        "Review the quoted ceiling and run with --max-usd (recommended)",
        "explicitly approve with --yes-paid",
        "Use free models: squad setup",
        "Cancel: no work was approved",
    ] {
        assert!(guidance.contains(choice), "{guidance}");
    }
    assert!(out.starts_with("census preflight:"), "{out}");
    assert_eq!(
        out.lines().next().unwrap(),
        "census preflight: 28 model calls; estimate $0.92; reserved $2.83; remaining $150.00"
    );
    // The physical request carries a second schema copy under response_format.
    // Reconstruct quote money from the frozen Census stages and the mock catalog
    // rates, without using the production price or reservation functions.
    let db = rusqlite::Connection::open(session_dir(root.path()).join("squad.db")).unwrap();
    let (setup_json, plan_json): (String, String) = db
        .query_row(
            "SELECT setup_json, (SELECT payload FROM events WHERE kind='contest.preflight' ORDER BY seq DESC LIMIT 1)
         FROM census_runs",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    let setup: squad_protocol::census::CensusSetup = serde_json::from_str(&setup_json).unwrap();
    let plan: squad_protocol::ContestPreflight = serde_json::from_str(&plan_json).unwrap();
    assert_eq!(
        (
            setup.participants.len(),
            setup.passes,
            plan.estimate.model_calls
        ),
        (6, 2, 28)
    );
    assert_eq!(setup.plan.text.as_str(), "Release plan: ship on Friday");
    let pack = squad_core::prompts::PromptPack::from_override_dir(None).unwrap();
    let templates = ["census.hunt", "census.merge", "census.rate", "census.final"].map(|name| {
        let (system, user) = pack
            .composition_source(name, true)
            .or_else(|_| pack.composition_source(name, false))
            .unwrap();
        (system.len() + user.len()) as u64
    });
    let steps = squad_core::router::census::steps(
        &setup.participants,
        2,
        setup.plan.text.as_str(),
        &templates,
        (setup.room_words, setup.plan_words),
    );
    assert_eq!(
        steps
            .iter()
            .map(|step| step.calls * step.attempts)
            .sum::<u32>(),
        60
    );
    let calculate = |wire_schema: bool| {
        let mut forecast = 0_u64;
        let mut ceiling = 0_u64;
        for step in &steps {
            let reasoning = match setup.models[&step.target].effort {
                squad_protocol::ReasoningEffort::Low => 1024,
                squad_protocol::ReasoningEffort::Medium => 4096,
                squad_protocol::ReasoningEffort::High => 8192,
            };
            let output = u64::from(step.visible) + reasoning;
            let extra_schema = if wire_schema {
                3 * step.schema + 256
            } else {
                0
            };
            let input = step.template + 160 + step.schema + step.data + extra_schema;
            let repair = 4 * u64::from(step.visible) + 256 + 2048;
            // The loopback catalog charges $1/$2 per million input/output
            // tokens. Round each worst-case slot up before multiplying it.
            forecast += u64::from(step.calls) * (input + output * 2);
            let share = (((input + repair) as f64 * 0.000001 + output as f64 * 0.000002)
                * 1_000_000.0)
                .ceil() as u64;
            ceiling += u64::from(step.calls * step.attempts) * share;
        }
        (forecast, ceiling)
    };
    let (forecast, ceiling) = calculate(true);
    assert_eq!(
        (plan.estimate.estimated_usd * 1_000_000.0).round() as u64,
        forecast
    );
    assert_eq!(
        (plan.estimate.reserved_usd * 1_000_000.0).round() as u64,
        ceiling
    );
    let (old_forecast, old_ceiling) = calculate(false);
    eprintln!(
        "Census quote in microdollars: before wire schema {old_forecast}/{old_ceiling}; with wire schema {forecast}/{ceiling}"
    );
    assert_eq!(db.query_row(
        "SELECT COALESCE(SUM(spent_micros),0),COALESCE(SUM(reserved_micros),0),COALESCE(SUM(unknown_calls),0) FROM spend_daily",
        [],
        |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?, row.get::<_, i64>(2)?)),
    ).unwrap(), (0, 0, 0));
    assert_eq!((old_forecast + 5000) / 10000, 85);
    assert_eq!(old_ceiling.div_ceil(10000), 267);
    assert!(!out.contains("Accepted"));
    assert!(server.captured_bodies().await.is_empty());
}
