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
    let mut started_at = chrono::Utc::now().to_rfc3339();
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 8 {
        return Err("Usage: cli-seats-run env OUTPUT_DIR baseline|routed|leader-smoke|attack-smoke MUSE_BINARY IDEA_FILE REPO default|small; Next: supply all arguments, or exit".into());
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
        if key == "OPENROUTER_API_KEY"
            || key == "CLAUDE_CODE_OAUTH_TOKEN"
            || key.starts_with("SQUAD_")
        {
            env.insert(key.clone(), value.clone());
        }
    }
    if args[3] == "baseline" {
        env.insert("SQUAD_SEATS_OFF".into(), "1".into());
    }
    let mut cfg = config::from_entries(&[], &env, None).map_err(|e| format!("{e:?}"))?;
    if let Some(spec) = process.get("SQUAD_BENCH_CLI_BUDGETS") {
        let mut limits = BTreeMap::new();
        for entry in spec.split(',') {
            let (kind, count) = entry.split_once('=').ok_or("CLI budgets use kind=count")?;
            limits.insert(
                CliKind::parse(kind).ok_or("Unknown budget kind")?,
                count.parse::<u64>()?,
            );
        }
        cfg.cli.run_call_budget = Some(Arc::new(squad::cli_seats::calls::RunBudget::new(limits)));
    }
    let max_usd = process
        .get("SQUAD_BENCH_MAX_USD")
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(4.);
    cfg.daily_max_usd = max_usd;
    match args[7].as_str() {
        "default" => {}
        "small" => cfg.members.truncate(2),
        _ => return Err("Roster must be default or small".into()),
    }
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
        for m in &cfg.members {
            cfg.seats
                .insert(format!("member:{}", m.nick), CliKind::Muse);
        }
        let leader_kind = if let Some(binary) = process.get("SQUAD_BENCH_CLAUDE_BIN") {
            let pin = detect::confirm(
                CliKind::Claude,
                &PathBuf::from(binary),
                &root,
                &cfg.cli,
                &env,
            )
            .await?;
            cfg.cli.pins.insert(CliKind::Claude, pin);
            cfg.cli.models.insert(CliKind::Claude, "opus".into());
            CliKind::Claude
        } else {
            CliKind::Muse
        };
        cfg.seats.insert("leader".into(), leader_kind);
    } else if args[3] == "mixed" {
        // Mixed vendors: SQUAD_BENCH_MIXED="gemini=gemini,haiku=claude,leader=claude" names the
        // seat (a member nick or `leader`) and its CLI; every other seat stays on OpenRouter.
        let spec = process.get("SQUAD_BENCH_MIXED").ok_or(
            "Set SQUAD_BENCH_MIXED=nick=kind,...,leader=kind; Next: name the seats, or exit",
        )?;
        for entry in spec.split(',') {
            let (seat, name) = entry
                .split_once('=')
                .ok_or("SQUAD_BENCH_MIXED entries look like nick=kind")?;
            let kind = CliKind::parse(name).ok_or("Unknown CLI kind in SQUAD_BENCH_MIXED")?;
            if !cfg.cli.pins.contains_key(&kind) {
                let var = format!("SQUAD_BENCH_{}_BIN", kind.env_name());
                let binary = process
                    .get(&var)
                    .ok_or_else(|| format!("Set {var} to the CLI binary; Next: set it, or exit"))?;
                let pin =
                    detect::confirm(kind, &PathBuf::from(binary), &root, &cfg.cli, &env).await?;
                config::write_private(
                    &root.join(format!("pin-{}.json", kind.bin_name())),
                    &serde_json::to_string_pretty(
                        &serde_json::json!({"bin":pin.bin,"version":pin.version,"sha256":pin.sha256,"runtimeSha256":pin.runtime_sha256,"interp":pin.interp,"interpSha256":pin.interp_sha256}),
                    )?,
                )?;
                cfg.cli.pins.insert(kind, pin);
            }
            let key = if seat == "leader" {
                "leader".to_owned()
            } else {
                format!("member:{seat}")
            };
            cfg.seats.insert(key, kind);
        }
    } else if args[3] != "baseline" {
        return Err("Arm must be baseline, routed or mixed; Next: choose one, or exit".into());
    }
    let mut mixed = false;
    let roster: Vec<_> = cfg
        .members
        .iter()
        .map(|m| serde_json::json!({"nick":m.nick,"model":m.model}))
        .collect();
    let members = cfg.members.len();
    let nicks: Vec<_> = cfg.members.iter().map(|m| m.nick.clone()).collect();
    let idea = std::fs::read_to_string(&args[5])?;
    let resume = process.get("SQUAD_BENCH_RESUME_FOLDER").map(PathBuf::from);
    let mut stages = Vec::new();
    let mut finished = vec![false; members];
    let mut failed = vec![false; members];
    let mut retried = vec![false; members];
    let mut log = Vec::new();
    let restored = if let Some(path) = resume {
        if !path.starts_with(&root) {
            return Err("Resume folder must be inside the evidence arm directory".into());
        }
        let mut saved = load_partial_run(&path, &nicks)?;
        if mode.is_code() && saved.costs.as_ref().and_then(|c| c.code.as_ref()).is_none() {
            // Older measurement saves discarded CodeInfo. Verify the source pack
            // is byte-identical before reconstructing metadata needed by Restore.
            let pack = squad::codepack::build(&PathBuf::from(&args[6]), &Default::default())?;
            let original = std::fs::read_to_string(saved.dir.pack_file())?;
            if pack.text.as_str() != original {
                return Err("The saved and current packs differ; resume refused".into());
            }
            let costs = saved.costs.get_or_insert_with(Default::default);
            costs.code = Some(files::CodeInfo {
                mode: mode.key().into(),
                repo: pack.root.display().to_string(),
                name: pack.name.clone(),
                pack_sha256: pack.hash.clone(),
                files: pack.files.len(),
                skipped: pack.skipped.len(),
                tokens: pack.tokens,
            });
            files::write_costs(&path, costs);
        }
        if let Some(costs) = &saved.costs {
            stages = costs.stages.clone();
            cfg.daily_max_usd = max_usd - costs.total_micros as f64 / 1e6;
        }
        finished.fill(true);
        for (i, plan) in saved.plans.iter().enumerate() {
            failed[i] = plan.is_none();
        }
        let previous = resume_summary(&root)?;
        if let Some(start) = previous["startedAt"].as_str() {
            started_at = start.into();
        }
        log = previous["events"].as_array().cloned().unwrap_or_default();
        log.push(serde_json::json!({"resume":if failed.iter().any(|f| *f) {"retry missing writers with fresh nonces; successful PRDs retained"} else {"retained complete writers and Ultimate; replay attacks"}}));
        let backup = root.join("summary-attempt-1.json");
        if !backup.exists() && root.join("summary.json").exists() {
            std::fs::copy(root.join("summary.json"), backup)?;
        }
        Some(saved)
    } else {
        None
    };
    let ledger = Arc::new(Mutex::new(money::Ledger::in_memory()));
    let (cmd, mut events) = engine::spawn(cfg, root.clone(), ledger)?;
    let mut folder = None;
    if let Some(saved) = restored {
        folder = Some(saved.dir.path.clone());
        let has_ultimate = saved.ultimate.is_some();
        cmd.send(Cmd::Restore(Box::new(engine::Restore {
            idea: saved.idea,
            dir: saved.dir,
            plans: saved.plans.into_iter().map(|p| p.map(|f| f.text)).collect(),
            ultimate: saved.ultimate.map(|f| f.text),
        })))?;
        if let Some(i) = failed.iter().position(|f| *f) {
            retried[i] = true;
            log.push(serde_json::json!({"writerRepair":i,"reason":"saved failed writer"}));
            cmd.send(Cmd::PrepareRetry(i))?;
        } else {
            cmd.send(if has_ultimate {
                Cmd::PrepareBlow
            } else {
                Cmd::PrepareCombine
            })?;
        }
    } else if args[3].ends_with("-smoke") {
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
    let mut raw_attacks = vec![String::new(); members];
    let mut success = false;
    let mut reason = String::new();
    while let Some(ev) = tokio::time::timeout(Duration::from_secs(1900), events.recv()).await? {
        match ev {
            Ev::Quote { kind, quote, .. } => {
                log.push(serde_json::json!({"quote":format!("{kind:?}"),"baseMicros":quote.base_total(),"worstMicros":quote.total()}));
                if quote.base_total() > money::usd_up(max_usd) {
                    reason = "Stage exceeds the approved run ceiling".into();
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
                            code: files::read_code_info(&f),
                            ..Default::default()
                        },
                    );
                }
                folder = Some(f);
            }
            Ev::Member(i, outcome @ (MemberEv::Done { .. } | MemberEv::Failed { .. })) => {
                let cost = match &outcome {
                    MemberEv::Done { cost, .. } | MemberEv::Failed { cost, .. } => *cost,
                    _ => unreachable!(),
                };
                add(&mut stages, format!("writer:{i}"), cost);
                finished[i] = true;
                failed[i] = matches!(outcome, MemberEv::Failed { .. });
                if let MemberEv::Failed {
                    reason: failure, ..
                } = &outcome
                {
                    log.push(serde_json::json!({"writerFailure":i,"reason":failure}));
                    if retried[i] {
                        reason = failure.clone();
                        break;
                    }
                }
                if finished.iter().all(|f| *f) {
                    if let Some(j) = failed.iter().position(|f| *f) {
                        retried[j] = true;
                        log.push(serde_json::json!({"writerRepair":j,"reason":"retry failed writer once with fresh nonce"}));
                        cmd.send(Cmd::PrepareRetry(j))?;
                    } else {
                        cmd.send(Cmd::PrepareCombine)?;
                    }
                }
            }
            Ev::Attack(
                i,
                MemberEv::Prompt {
                    label,
                    model,
                    system,
                    user,
                },
            ) => {
                config::write_private(
                    &root.join(format!("attacker-{i}-prompt.json")),
                    &serde_json::to_string_pretty(
                        &serde_json::json!({"label":label,"model":model,"system":system,"user":user}),
                    )?,
                )?;
            }
            Ev::Attack(i, MemberEv::Text(text)) => {
                // Transport text is already streamed through the production redactor.
                // Preserve markers and all reply text, including failed framing.
                capture_attack(&root, i, &mut raw_attacks[i], &text)?;
            }
            Ev::Attack(i, MemberEv::Done { cost, .. })
            | Ev::Attack(i, MemberEv::Failed { cost, .. }) => {
                add(&mut stages, format!("attack:{i}"), cost)
            }
            Ev::Combine(CombineEv::Done { cost, .. }) => {
                add(&mut stages, "combine".into(), cost);
                if args[3] == "leader-smoke" {
                    success = true;
                    break;
                }
                cmd.send(Cmd::PrepareBlow)?;
            }
            Ev::Combine(CombineEv::Failed { reason: r, cost }) => {
                add(&mut stages, "combine".into(), cost);
                reason = r;
                break;
            }
            Ev::Rule(RuleEv::Done {
                cost,
                v2,
                kept_v1,
                warning,
                ..
            }) => {
                add(&mut stages, "blow".into(), cost);
                log.push(
                    serde_json::json!({"v2Saved":v2.is_some(),"keptV1":kept_v1,"warning":warning}),
                );
                reason.clear();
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
                if !process.contains_key("SQUAD_BENCH_CLAUDE_BIN")
                    && kind == Kind::Members
                    && problems.iter().any(|p| p.leader_capacity_writers.is_some())
                {
                    mixed = true;
                    log.push(serde_json::json!({"leaderCapacityChoice":"Squad Leader and ruling on OpenRouter (recommended)","problems":problems.iter().map(|p| &p.detail).collect::<Vec<_>>()}));
                    cmd.send(Cmd::Seat(engine::SeatCommand::UseOpenRouter {
                        kind,
                        seat: "leader".into(),
                    }))?;
                    continue;
                }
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
    let summary = serde_json::json!({"rosterOption":args[7],"roster":roster,"routing":if mixed {"mixed"} else {args[3].as_str()},"arm":if mixed {"mixed"} else {args[3].as_str()},"success":success,"reason":reason,"actualMicros":total,"maxUsd":max_usd,"folder":folder,"events":log,"startedAt":started_at,"endedAt":chrono::Utc::now().to_rfc3339()});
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
fn resume_summary(root: &std::path::Path) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    match std::fs::read(root.join("summary.json")) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(serde_json::json!({
            "events":[{"interruptedBeforeSummary":true,"reason":"Resume uses saved PRDs/costs; no completed-run summary was written"}]
        })),
        Err(error) => Err(error.into()),
    }
}
fn capture_attack(
    root: &std::path::Path,
    i: usize,
    raw: &mut String,
    delta: &str,
) -> std::io::Result<()> {
    raw.push_str(delta);
    config::write_private(&root.join(format!("raw-attacker-{i}.txt")), raw)
}
// The product's normal open action requires two PRDs. This evidence-only path
// restores an explicitly selected failed writer without inventing a second PRD.
fn load_partial_run(
    path: &std::path::Path,
    nicks: &[String],
) -> Result<files::SavedRun, Box<dyn std::error::Error>> {
    let path = path.canonicalize()?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("Run folder needs a name")?
        .to_owned();
    let dir = files::OutputDir { path, name };
    let read = |path: PathBuf| {
        std::fs::read_to_string(&path)
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(|text| files::SavedFile { text, path })
    };
    let plans = nicks
        .iter()
        .map(|n| read(dir.member_file(n, None)))
        .collect();
    Ok(files::SavedRun {
        idea: std::fs::read_to_string(dir.idea_file())?,
        plans,
        ultimate: read(dir.ultimate_file()),
        v2: read(dir.ultimate_v2_file()),
        findings: read(dir.blow_file()),
        idea_guessed: false,
        costs: std::fs::read(dir.costs_file())
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok()),
        dir,
    })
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
            code: files::read_code_info(folder),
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interrupted_resume_does_not_require_or_fabricate_a_completed_summary() {
        let t = tempfile::tempdir().unwrap();
        let value = resume_summary(t.path()).unwrap();
        assert_eq!(value["events"][0]["interruptedBeforeSummary"], true);
        assert!(value.get("success").is_none());
        assert!(value.get("startedAt").is_none());
        assert!(!t.path().join("summary.json").exists());
        std::fs::write(
            t.path().join("summary.json"),
            r#"{"startedAt":"original","events":[]}"#,
        )
        .unwrap();
        assert_eq!(resume_summary(t.path()).unwrap()["startedAt"], "original");
        std::fs::write(t.path().join("summary.json"), "malformed").unwrap();
        assert!(resume_summary(t.path()).is_err());
    }
    #[test]
    fn raw_attack_evidence_retains_transport_markers_and_split_text() {
        let t = tempfile::tempdir().unwrap();
        let mut raw = String::new();
        for delta in [
            "<<<SQUAD_ANSWER:",
            "0123456789abcdef>>>\n### D1. Test\n",
            "<<<END_SQUAD_ANSWER:0123456789abcdef>>>",
        ] {
            capture_attack(t.path(), 2, &mut raw, delta).unwrap();
        }
        assert_eq!(
            std::fs::read_to_string(t.path().join("raw-attacker-2.txt")).unwrap(),
            raw
        );
        assert_eq!(
            squad::cli_seats::extract::answer(
                &raw,
                "0123456789abcdef",
                squad::cli_seats::extract::Closing::EndMarker
            )
            .unwrap(),
            "### D1. Test"
        );
    }
    #[test]
    fn partial_repair_restores_one_writer_and_costs_without_inventing_a_prd() {
        let t = tempfile::tempdir().unwrap();
        let dir = files::OutputDir::create(t.path(), "partial").unwrap();
        dir.save(&dir.idea_file(), "same original idea").unwrap();
        dir.save(&dir.member_file("gemini", None), "original successful PRD")
            .unwrap();
        files::write_costs(
            &dir.path,
            &RunCosts {
                total_micros: 42,
                ..Default::default()
            },
        );
        let nicks = vec!["gemini".into(), "gpt".into()];
        assert!(files::load_run(&dir.path, &nicks, None).is_err());
        let saved = load_partial_run(&dir.path, &nicks).unwrap();
        assert_eq!(
            saved.plans[0].as_ref().unwrap().text,
            "original successful PRD\n"
        );
        assert!(saved.plans[1].is_none());
        assert_eq!(saved.idea, "same original idea\n");
        assert_eq!(saved.costs.unwrap().total_micros, 42);
    }
    #[test]
    fn measurement_save_preserves_code_metadata_for_real_engine_restore() {
        let t = tempfile::tempdir().unwrap();
        let code = files::CodeInfo {
            mode: "review".into(),
            name: "fixture".into(),
            pack_sha256: "fixture-hash".into(),
            ..Default::default()
        };
        files::write_costs(
            t.path(),
            &RunCosts {
                code: Some(code.clone()),
                ..Default::default()
            },
        );
        save(
            t.path(),
            &[StageCost {
                stage: "writer:0".into(),
                micros: 12,
                unknown: false,
                secs: None,
            }],
        );
        assert_eq!(files::read_code_info(t.path()), Some(code));
    }
}
