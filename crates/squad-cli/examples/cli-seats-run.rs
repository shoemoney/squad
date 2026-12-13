//! Opt-in full-pipeline runner; keys and approved settings enter through the environment.
use squad::{
    cli_seats::{CliKind, detect},
    config,
    engine::{self, Cmd, CombineEv, Ev, Kind, MemberEv, RuleEv},
    files::{self, RunCosts, StageCost},
    money::{self, Cost},
};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let started_at = chrono::Utc::now().to_rfc3339();
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 7 {
        return Err("Usage: cli-seats-run env OUTPUT_DIR baseline|routed|leader-smoke|attack-smoke MUSE_BINARY IDEA_FILE REPO; Next: supply all arguments, or exit".into());
    }
    let mut env = BTreeMap::new();
    let process = config::process_env();
    for key in [
        "HOME",
        "PATH",
        "XDG_CONFIG_HOME",
        "XDG_RUNTIME_DIR",
        "TMPDIR",
    ] {
        if let Some(v) = process.get(key) {
            env.insert(key.into(), v.clone());
        }
    }
    let root = PathBuf::from(&args[2]);
    std::fs::create_dir_all(&root)?;
    env.insert(
        "SQUAD_DATA_DIR".into(),
        root.join("data").display().to_string(),
    );
    env.insert("SQUAD_DAILY_MAX_USD".into(), "8".into());
    env.insert("SQUAD_CLI_DAILY_MAX_CALLS".into(), "140".into());
    // Keys and approved settings enter only through the environment.
    for (key, value) in &process {
        if key == "OPENROUTER_API_KEY" || key.starts_with("SQUAD_") {
            env.insert(key.clone(), value.clone());
        }
    }
    let mut cfg = config::from_entries(&[], &env, None).map_err(|e| format!("{e:?}"))?;
    cfg.daily_max_usd = 8.;
    cfg.members.truncate(2);
    let mode = squad::modes::Mode::from_key(
        process
            .get("SQUAD_BENCH_MODE")
            .map(String::as_str)
            .unwrap_or("feature"),
    );
    if args[3] == "routed" || args[3].ends_with("-smoke") {
        let pin = detect::confirm(
            CliKind::Muse,
            &PathBuf::from(&args[4]),
            &root,
            &cfg.cli,
            &env,
        )
        .await?;
        cfg.cli.pins.insert(CliKind::Muse, pin);
        if args[3].ends_with("-smoke") {
            cfg.members.truncate(2);
        }
        for m in &cfg.members {
            cfg.seats
                .insert(format!("member:{}", m.nick), CliKind::Muse);
        }
        cfg.seats.insert("leader".into(), CliKind::Muse);
    } else if args[3] != "baseline" {
        return Err("Arm must be baseline or routed; Next: choose one, or exit".into());
    }
    let members = cfg.members.len();
    let idea = std::fs::read_to_string(&args[5])?;
    let ledger = Arc::new(Mutex::new(money::Ledger::in_memory()));
    let (cmd, mut events) = engine::spawn(cfg, root.clone(), ledger)?;
    let mut folder = None;
    if args[3].ends_with("-smoke") {
        let f = files::OutputDir::create(&root, "leader-smoke")?;
        let seed = squad::prompts::SECTIONS.iter().enumerate().map(|(i,(name,_))| format!("## {}. {name}\n\nAn offline command toggles one Boolean habit status in a local JSON file. Keep data atomic and reject unknown names.\n", i+1)).collect::<Vec<_>>().join("\n");
        files::write_costs(
            &f.path,
            &RunCosts {
                cli: Some(Default::default()),
                ..Default::default()
            },
        );
        folder = Some(f.path.clone());
        f.save(&f.idea_file(), &idea)?;
        let initial_ultimate = (args[3] == "attack-smoke").then(smoke_seed);
        if let Some(text) = &initial_ultimate {
            f.save(&f.ultimate_file(), text)?;
        }
        cmd.send(Cmd::Restore(Box::new(engine::Restore {
            idea,
            dir: f,
            plans: vec![Some(seed.clone()), Some(seed)],
            ultimate: initial_ultimate,
        })))?;
        cmd.send(if args[3] == "attack-smoke" {
            Cmd::PrepareBlow
        } else {
            Cmd::PrepareCombine
        })?;
    } else {
        if mode == squad::modes::Mode::Plan {
            cmd.send(Cmd::Submit(idea))?;
        } else {
            cmd.send(Cmd::SubmitCode(engine::CodeJob {
                mode,
                repo: PathBuf::from(&args[6]),
                opts: Default::default(),
                feature: idea,
                context: None,
            }))?;
        }
    }
    let mut stages = Vec::new();
    let mut done = 0;
    let mut success = false;
    let mut reason = String::new();
    let mut log = Vec::new();
    while let Some(ev) = tokio::time::timeout(Duration::from_secs(1900), events.recv()).await? {
        match ev {
            Ev::Quote { kind, quote, .. } => {
                log.push(serde_json::json!({"quote":format!("{kind:?}"),"baseMicros":quote.base_total(),"worstMicros":quote.total()}));
                if quote.base_total() > 8_000_000 {
                    reason = "Stage exceeds the $8 run ceiling".into();
                    break;
                }
                cmd.send(Cmd::Approve)?;
            }
            Ev::Started { folder: f } => {
                if args[3] == "baseline" {
                    files::write_costs(
                        &f,
                        &RunCosts {
                            cli: Some(Default::default()),
                            ..Default::default()
                        },
                    );
                }
                folder = Some(f);
            }
            Ev::Member(i, MemberEv::Done { cost, .. })
            | Ev::Member(i, MemberEv::Failed { cost, .. }) => {
                add(&mut stages, format!("writer:{i}"), cost);
                done += 1;
                if done == members {
                    cmd.send(Cmd::PrepareCombine)?;
                }
            }
            Ev::Attack(i, MemberEv::Done { cost, .. })
            | Ev::Attack(i, MemberEv::Failed { cost, .. }) => {
                add(&mut stages, format!("attack:{i}"), cost)
            }
            Ev::Combine(CombineEv::Done { cost, .. }) => {
                add(&mut stages, "combine".into(), cost);
                cmd.send(Cmd::PrepareBlow)?;
            }
            Ev::Combine(CombineEv::Failed { reason: r, cost }) => {
                add(&mut stages, "combine".into(), cost);
                reason = r;
                break;
            }
            Ev::Rule(RuleEv::Done { cost, .. }) => {
                add(&mut stages, "blow".into(), cost);
                success = true;
                break;
            }
            Ev::Rule(RuleEv::Failed {
                reason: r, cost, ..
            }) => {
                add(&mut stages, "blow".into(), cost);
                reason = r;
                break;
            }
            Ev::Failed { message, .. } => {
                reason = message;
                break;
            }
            Ev::SeatIssue { kind, problems } => {
                reason = problems
                    .iter()
                    .map(|p| format!("{}: {}: {}", p.who, p.outcome.label(), p.detail))
                    .collect::<Vec<_>>()
                    .join("; ");
                log.push(serde_json::json!({"seatIssue":format!("{kind:?}"),"reason":reason}));
                // A writer can fail while peers are still running; let all peers settle.
                if !matches!(kind, Kind::Retry(_)) {
                    break;
                }
            }
            _ => {}
        }
        if let Some(f) = &folder {
            save(f, &stages);
        }
    }
    if let Some(f) = &folder {
        save(f, &stages);
    }
    let total: u64 = stages.iter().map(|s| s.micros).sum();
    let summary = serde_json::json!({"arm":args[3],"success":success,"reason":reason,"actualMicros":total,"maxUsd":8,"folder":folder,"events":log,"startedAt":started_at,"endedAt":chrono::Utc::now().to_rfc3339()});
    config::write_private(
        &root.join("summary.json"),
        &serde_json::to_string_pretty(&summary)?,
    )?;
    println!(
        "{}; cost ${:.6}; Next: inspect summary.json (recommended), compare the paired arm, or exit",
        if success { "Complete" } else { "Stopped" },
        total as f64 / 1e6
    );
    Ok(())
}
fn add(stages: &mut Vec<StageCost>, stage: String, cost: Cost) {
    stages.push(StageCost {
        stage,
        micros: cost.micros,
        unknown: cost.unknown,
        secs: None,
    });
}
fn save(folder: &std::path::Path, stages: &[StageCost]) {
    files::write_costs(
        folder,
        &RunCosts {
            stages: stages.to_vec(),
            total_micros: stages.iter().map(|s| s.micros).sum(),
            ..Default::default()
        },
    );
}

fn smoke_seed() -> String {
    let bodies = [
        "One local Python CLI stores one Boolean flag, initially false, in a JSON file. Commands: status, on, off. No dates, accounts, networking or other features.",
        "Python 3 standard library only. One process at a time; concurrency and multiuser access are out of scope. The file path is a required argument. Never execute file contents.",
        "Ship status, on and off. Do not add a habit catalogue, dates, history, sync or automation. status is read-only. on/off are idempotent.",
        "An adult terminal user runs flag --file state.json status, then on or off. Missing file reads false. The CLI prints true/false and exits zero on success.",
        "Accept exactly one command and one path. Parse JSON as an object with exactly enabled:boolean. Reject malformed JSON, extra keys and wrong types without writing; exit 2 with a useful message. on sets true; off sets false. Parent directories must already exist.",
        "Any write failure must preserve the prior file exactly. Print the cause without file contents; exit 1. No telemetry. File permissions are owner-only. Runtime is O(file size); refuse files larger than 1 KiB before parsing.",
        "Implement parse_args, load_state and save_state. Read at most 1025 bytes, validate the schema, and compute the next state before saving. save_state opens the existing file in truncation mode, writes JSON, flushes and closes it. Preserve all other files.",
        "One milestone: parser/load/save/commands/tests/docs. Build load and parsing first, then saving, then command integration. No additional phases or dependencies.",
        "Done when every command matches the syntax above, all listed tests pass, all error paths leave prior bytes unchanged, and a fresh temporary directory smoke passes.",
        "Use temporary directories. Cover missing file, true/false, idempotent on/off, malformed JSON, extra keys, wrong types, oversized input, unknown commands, invalid argument count, permission errors and injected write failures preserving old bytes. Never test against user data.",
        "Ship a Python module and documented python -m flag examples. No installer service. Existing enabled:boolean files need no migration. Rollback restores the previous module; data remains compatible. State and errors are local only.",
        "Disk-full, permission and serialization failures are handled by the preservation requirement. Single-process use is explicit; concurrent use is unsupported. Invalid input is never treated as executable code.",
        "Implement argument validation; implement bounded loading; validate schema; implement state update; implement save; add tests; run temporary-directory smoke; document errors and rollback. Each task is done when its relevant tests pass.",
    ];
    squad::prompts::SECTIONS
        .iter()
        .zip(bodies)
        .enumerate()
        .map(|(i, ((name, _), body))| format!("## {}. {name}\n\n{body}\n", i + 1))
        .collect::<Vec<_>>()
        .join("\n")
}
