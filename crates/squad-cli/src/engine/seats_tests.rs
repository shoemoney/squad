use super::*;
use crate::cli_seats::{FailurePolicy, Pin, fakecli, workspace};
use crate::files;
fn config(t: &std::path::Path, base: &str, mode: &str) -> Config {
    let bin = fakecli::write(&t.join("fixture"), mode);
    let interp = fakecli::interpreter();
    let env = fakecli::env(t);
    let mut config_env = env.clone();
    config_env.insert("OPENROUTER_API_KEY".into(), "synthetic-key".into());
    let mut cfg = crate::config::from_entries(&[], &config_env, None).unwrap();
    cfg.base_url = base.into();
    cfg.members = vec![Member {
        nick: "fake".into(),
        model: "vendor/own".into(),
    }];
    cfg.format_model = "vendor/repair".into();
    cfg.fallback_models = vec!["vendor/fallback".into()];
    cfg.seats.insert("member:fake".into(), CliKind::Codex);
    cfg.cli.fake = true;
    config_env.insert("SQUAD_MODEL_FAKE".into(), "vendor/own".into());
    config_env.insert("SQUAD_FORMAT_MODEL".into(), "vendor/repair".into());
    cfg.cli.fake_env = config_env;
    cfg.cli.token_limits.insert(CliKind::Codex, 1_000_000);
    cfg.cli.pins.insert(
        CliKind::Codex,
        Pin {
            bin: bin.clone(),
            sha256: cli_seats::detect::hash(&bin).unwrap(),
            version: "synthetic-1".into(),
            runtime_sha256: cli_seats::detect::runtime_hash(CliKind::Muse, &bin),
            interp_sha256: cli_seats::detect::hash(&interp),
            interp: Some(interp),
        },
    );
    cfg
}
async fn event(rx: &mut UnboundedReceiver<Ev>) -> Ev {
    tokio::time::timeout(Duration::from_secs(15), rx.recv())
        .await
        .unwrap()
        .unwrap()
}
fn shared_fixture(cfg: Config, root: &std::path::Path) -> (Arc<Shared>, UnboundedReceiver<Ev>) {
    let (tx, rx) = unbounded_channel();
    (
        make_shared(
            cfg,
            root.into(),
            Arc::new(Mutex::new(money::Ledger::in_memory())),
            Tuning {
                retry_wait: Duration::ZERO,
            },
            tx,
        )
        .unwrap(),
        rx,
    )
}
#[tokio::test]
async fn proof_failure_and_cancel_keep_the_member_and_queue_other_commands() {
    for cancel_midway in [false, true] {
        let t = workspace::test_dir();
        let mut cfg = config(
            t.path(),
            "http://localhost/",
            if cancel_midway {
                "muse-proof"
            } else {
                "muse-proof-fail"
            },
        );
        let pin = cfg.cli.pins.remove(&CliKind::Codex).unwrap();
        cfg.cli.pins.insert(CliKind::Muse, pin);
        cfg.seats.insert("member:fake".into(), CliKind::Muse);
        let home = PathBuf::from(&cfg.cli.fake_env["HOME"]);
        std::fs::create_dir_all(home.join(".config/muse")).unwrap();
        std::fs::write(
            home.join(".config/muse/auth.json"),
            r#"{"providers":{"meta":{"mechanism":"oauth"}}}"#,
        )
        .unwrap();
        let (s, mut events) = shared_fixture(cfg, t.path());
        let (tx, mut commands) = unbounded_channel();
        tx.send((
            Cmd::Seat(crate::engine::SeatCommand::Recheck {
                kind: Kind::Members,
            }),
            tokio_util::sync::CancellationToken::new(),
        ))
        .unwrap();
        let spawns = t.path().join("fixture/spawns");
        let cancel_task = tokio::spawn(async move {
            if cancel_midway {
                while !spawns.exists() {
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
                tx.send((Cmd::Cancel, tokio_util::sync::CancellationToken::new()))
                    .unwrap();
            } else {
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        });
        let (mut pending, mut retry, mut fit) = (None, None, None);
        let mut queue = std::collections::VecDeque::new();
        s.handle_seat_command(
            crate::engine::SeatCommand::Prove {
                kind: Kind::Retry(0),
                cli: CliKind::Muse,
                seat: "member:fake".into(),
            },
            "idea",
            true,
            &mut pending,
            &mut retry,
            &mut fit,
            &mut commands,
            &mut queue,
        )
        .await;
        cancel_task.abort();
        let Ev::SeatIssue { kind, problems } = events.try_recv().unwrap() else {
            panic!("expected proof issue")
        };
        assert_eq!(kind, Kind::Retry(0));
        let p = &problems[0];
        assert!(p.proof);
        assert_eq!(p.who, "fake");
        assert_eq!(p.seat, "member:fake");
        assert_eq!(p.kind, CliKind::Muse);
        assert_eq!(p.openrouter_model, "vendor/own");
        assert!(p.options(false)[0].contains("OpenRouter"));
        assert!(
            !p.options(false)
                .iter()
                .any(|c| c.contains("Prove again") || c.contains("Retry the proof"))
        );
        assert!(matches!(
            queue.pop_front(),
            Some((Cmd::Seat(crate::engine::SeatCommand::Recheck { .. }), _))
        ));
        assert!(queue.is_empty());
        assert!(!s.cfg.seats_file.as_ref().unwrap().exists());
        let root = PathBuf::from(&s.seat_env()["XDG_RUNTIME_DIR"]).join("squad-cli");
        assert!(std::fs::read_dir(root).unwrap().next().is_none());
    }
}
#[tokio::test]
async fn admitted_kind_terminal_outcomes_never_automatically_retry() {
    for mode in ["muse-quota", "muse-logout", "muse-malformed", "muse-schema"] {
        let t = workspace::test_dir();
        let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
        let mut cfg = config(t.path(), &server.base_url, mode);
        let pin = cfg.cli.pins.remove(&CliKind::Codex).unwrap();
        cfg.cli.pins.insert(CliKind::Muse, pin);
        cfg.seats.insert("member:fake".into(), CliKind::Muse);
        let home = PathBuf::from(&cfg.cli.fake_env["HOME"]);
        std::fs::create_dir_all(home.join(".config/muse")).unwrap();
        std::fs::write(
            home.join(".config/muse/auth.json"),
            r#"{"providers":{"meta":{"mechanism":"oauth"}}}"#,
        )
        .unwrap();
        let (cmd, mut rx) = spawn_tuned(
            cfg,
            t.path().into(),
            Arc::new(Mutex::new(money::Ledger::in_memory())),
            Tuning {
                retry_wait: Duration::ZERO,
            },
        )
        .unwrap();
        cmd.send(Cmd::Submit("idea".into())).unwrap();
        while !matches!(event(&mut rx).await, Ev::Quote { .. }) {}
        cmd.send(Cmd::Approve).unwrap();
        loop {
            match event(&mut rx).await {
                Ev::Member(_, MemberEv::Retrying(_)) => {
                    panic!("terminal outcome retried: {mode}")
                }
                Ev::SeatIssue { problems, .. } => {
                    assert!(!cli_seats::health::retryable(&problems[0].outcome));
                    assert!(
                        !problems[0].detail.contains("cli:muse attempt"),
                        "{}",
                        problems[0].detail
                    );
                    break;
                }
                _ => {}
            }
        }
        assert_eq!(
            std::fs::read_to_string(t.path().join("fixture/spawns"))
                .unwrap()
                .lines()
                .count(),
            1
        );
        assert!(server.chat_bodies().is_empty());
    }
}
#[tokio::test]
async fn case_13_design_ignores_seats_and_preserves_image_pricing() {
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let mut entry = support::price_entry("vendor/own", "0.000001", "0.000004");
    entry["pricing"]["image"] = serde_json::json!("0.01");
    entry["architecture"] = serde_json::json!({"input_modalities":["text","image"]});
    server.set_listing(serde_json::json!({"data":[entry,support::price_entry("vendor/repair","0.000001","0.000004")]}));
    let cfg = config(t.path(), &server.base_url, "success");
    let (s, mut rx) = shared_fixture(cfg, t.path());
    let pack = Arc::new(codepack::Pack::from_saved(
        "design",
        t.path(),
        "image evidence".into(),
    ));
    *s.code.lock().unwrap() = Some(Arc::new(CodeCtx {
        job: CodeJob {
            mode: Mode::Design,
            repo: t.path().into(),
            opts: Default::default(),
            feature: "https://example.test".into(),
            context: None,
        },
        text: pack.text.clone(),
        tokens: pack.tokens,
        est_tokens: pack.est_tokens,
        chars: pack.chars(),
        pack,
        idea: "design".into(),
        evidence: None,
        images: Arc::new(vec![
            "data:image/png;base64,AA==".into(),
            "data:image/png;base64,AQ==".into(),
        ]),
    }));
    let (quote, _, pending) = s.quote_members("design").await.unwrap();
    assert_eq!(quote.lines.len(), 1);
    let plan = &pending.runs[0].plan;
    assert!(plan.cli.is_none());
    assert_eq!(plan.images.as_ref().unwrap().len(), 2);
    assert!(plan.max_micros >= 20_000);
    assert_eq!(plan.image_price, 0.01);
    while let Ok(ev) = rx.try_recv() {
        assert!(!matches!(ev, Ev::Seats(_) | Ev::SeatIssue { .. }));
    }
    assert!(!t.path().join("fixture/spawns").exists());
}
#[tokio::test]
async fn new_run_forgets_every_seat_choice_and_overflow() {
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    server.behave(
        "vendor/own",
        support::Reply::Text(support::full_prd("Fallback choice", 2600)),
        0,
        Some(0.001),
    );
    let cfg = config(t.path(), &server.base_url, "overflow");
    let (cmd, mut rx) = spawn(
        cfg,
        t.path().into(),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
    )
    .unwrap();
    cmd.send(Cmd::Submit("idea".into())).unwrap();
    loop {
        if matches!(event(&mut rx).await, Ev::Quote { .. }) {
            break;
        }
    }
    cmd.send(Cmd::Approve).unwrap();
    loop {
        if let Ev::SeatIssue { problems, .. } = event(&mut rx).await {
            assert_eq!(problems[0].outcome, CliOutcome::Overflow);
            break;
        }
    }
    cmd.send(Cmd::Seat(SeatCommand::Recheck {
        kind: Kind::Retry(0),
    }))
    .unwrap();
    loop {
        if let Ev::SeatIssue { problems, .. } = event(&mut rx).await {
            assert_eq!(problems[0].outcome, CliOutcome::TooBig);
            break;
        }
    }
    cmd.send(Cmd::Seat(SeatCommand::UseOpenRouter {
        kind: Kind::Retry(0),
        seat: "member:fake".into(),
    }))
    .unwrap();
    loop {
        if let Ev::Quote { quote, .. } = event(&mut rx).await {
            assert_eq!(quote.lines[0].model, "vendor/own");
            break;
        }
    }
    cmd.send(Cmd::Approve).unwrap();
    loop {
        if matches!(event(&mut rx).await, Ev::Saved { .. }) {
            break;
        }
    }
    cmd.send(Cmd::Submit("idea".into())).unwrap();
    let mut routed = false;
    loop {
        match event(&mut rx).await {
            Ev::Seats(_) => routed = true,
            Ev::Quote { quote, skipped, .. } => {
                assert!(routed);
                assert!(quote.lines.is_empty());
                assert!(skipped.is_empty());
                break;
            }
            Ev::SeatIssue { problems, .. } => panic!("stale overflow: {problems:?}"),
            _ => {}
        }
    }
}
#[tokio::test]
async fn reload_and_saved_pin_or_proof_rebuild_changed_concurrency() {
    let t = workspace::test_dir();
    let cfg = config(t.path(), "http://localhost/", "success");
    let pin = cfg.cli.pins[&CliKind::Codex].clone();
    let (s, _) = shared_fixture(cfg, t.path());
    for n in [2, 3, 1] {
        s.seats
            .write()
            .unwrap()
            .settings
            .fake_env
            .insert("SQUAD_CLI_MUSE_CONCURRENCY".into(), n.to_string());
        match n {
            2 => s.reload_seats().unwrap(),
            3 => s.persist_pin(CliKind::Muse, &pin).unwrap(),
            _ => s
                .persist_seat_lines(&[(
                    "SQUAD_CLI_MUSE_PROVEN".into(),
                    cli_seats::prove::binding(&pin),
                )])
                .unwrap(),
        }
        assert_eq!(
            s.cli_permits.lock().unwrap()[&CliKind::Muse].available_permits(),
            n
        );
    }
}
#[tokio::test]
async fn case_34_engine_seat_skip_accepts_only_a_member_before_start() {
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    server.behave(
        "vendor/own",
        support::Reply::Text(support::full_prd("Other", 2600)),
        0,
        Some(0.001),
    );
    let mut cfg = config(t.path(), &server.base_url, "success");
    cfg.members.push(Member {
        nick: "other".into(),
        model: "vendor/own".into(),
    });
    let (cmd, mut rx) = spawn(
        cfg,
        t.path().into(),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
    )
    .unwrap();
    cmd.send(Cmd::Submit("idea".into())).unwrap();
    loop {
        if matches!(event(&mut rx).await, Ev::Quote { .. }) {
            break;
        }
    }
    for (kind, seat) in [
        (Kind::Members, "leader"),
        (Kind::Retry(0), "member:fake"),
        (Kind::Combine, "member:fake"),
    ] {
        cmd.send(Cmd::Seat(SeatCommand::Skip {
            kind,
            seat: seat.into(),
        }))
        .unwrap();
        assert!(matches!(event(&mut rx).await, Ev::Failed { .. }));
    }
    cmd.send(Cmd::Seat(SeatCommand::Skip {
        kind: Kind::Members,
        seat: "member:fake".into(),
    }))
    .unwrap();
    loop {
        if let Ev::Quote { quote, skipped, .. } = event(&mut rx).await {
            assert_eq!(quote.lines.len(), 1);
            assert_eq!(quote.lines[0].label, "other");
            assert_eq!(skipped[0].0, "fake");
            break;
        }
    }
    assert!(server.chat_bodies().is_empty());
    cmd.send(Cmd::Approve).unwrap();
    loop {
        if matches!(event(&mut rx).await, Ev::Saved { .. }) {
            break;
        }
    }
    cmd.send(Cmd::Seat(SeatCommand::Skip {
        kind: Kind::Members,
        seat: "member:fake".into(),
    }))
    .unwrap();
    loop {
        if let Ev::Failed { message, .. } = event(&mut rx).await {
            assert!(message.contains("before writers start"));
            break;
        }
    }
}
#[tokio::test]
async fn case_8_mixed_quote_and_ledger_hold_only_openrouter_and_repairs() {
    for muse in [false, true] {
        let t = workspace::test_dir();
        let server =
            support::OfflineServer::start(&["vendor/own", "vendor/paid", "vendor/repair"]).await;
        let mut cfg = config(
            t.path(),
            &server.base_url,
            if muse { "muse-success" } else { "success" },
        );
        if muse {
            cfg.seats.insert("member:fake".into(), CliKind::Muse);
            let pin = cfg.cli.pins.remove(&CliKind::Codex).unwrap();
            cfg.cli.pins.insert(CliKind::Muse, pin);
        }
        cfg.members.push(Member {
            nick: "paid".into(),
            model: "vendor/paid".into(),
        });
        cfg.fallback_models.clear();
        let (s, _) = shared_fixture(cfg, t.path());
        let (quote, _, pending) = s.quote_members("idea").await.unwrap();
        assert_eq!(quote.lines.len(), 1);
        assert_eq!(quote.lines[0].label, "paid");
        assert_eq!(quote.contingent.len(), 2);
        let base = quote
            .lines
            .iter()
            .chain(&quote.contingent)
            .map(|l| l.micros)
            .sum::<u64>();
        assert_eq!(base, pending.total);
        let extra = quote.extra.as_ref().map_or(0, |l| l.micros);
        assert_eq!(quote.total(), base + extra);
        let mut ledger = s.ledger.lock().unwrap();
        ledger.reserve(pending.total, s.cap()).unwrap();
        assert_eq!(ledger.held(), base);
        assert_eq!(ledger.spent(), base);
        ledger.settle(base, 123);
        assert_eq!(ledger.held(), 0);
        assert_eq!(ledger.spent(), 123);
    }
}
#[tokio::test]
async fn case_12_quote_at_198_calls_warns_three_seats_have_two_left() {
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let cfg = config(t.path(), &server.base_url, "success");
    std::fs::create_dir_all(&cfg.data_dir).unwrap();
    std::fs::write(
        cfg.data_dir.join("cli-calls.json"),
        format!(
            r#"{{"day":"{}","calls":198}}"#,
            chrono::Local::now().format("%Y-%m-%d")
        ),
    )
    .unwrap();
    let (s, mut rx) = shared_fixture(cfg, t.path());
    let _ = s.quote_members("idea").await.unwrap();
    let mut seat_quote = None;
    while let Ok(ev) = rx.try_recv() {
        if let Ev::Seats(q) = ev {
            seat_quote = Some(q);
        }
    }
    let mut lines = seat_quote.unwrap().cli;
    lines.extend([lines[0].clone(), lines[0].clone()]);
    s.baseline_notes(Kind::Members, lines, Some(1), 0, Some(1))
        .await;
    let mut found = false;
    while let Ok(ev) = rx.try_recv() {
        if let Ev::QuoteNote(notes) = ev {
            assert!(notes[0].contains("198 of 200"));
            assert!(notes[0].contains("2 left"));
            assert!(notes[0].contains("Warning"));
            found = true;
        }
    }
    assert!(found);
}
#[tokio::test]
async fn skipping_a_running_cli_writer_reports_only_a_skip() {
    for (muse, skip_at) in [
        (false, 0),
        (true, 0),
        (false, 1),
        (true, 1),
        (false, 2),
        (true, 2),
    ] {
        let after_retry = skip_at > 0;
        let t = workspace::test_dir();
        let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
        let mut cfg = config(
            t.path(),
            &server.base_url,
            match (muse, after_retry) {
                (true, true) => "muse-retry-hang",
                (true, false) => "muse-hang",
                (false, true) => "retry-hang",
                _ => "hang",
            },
        );
        if muse {
            cfg.seats.insert("member:fake".into(), CliKind::Muse);
            let pin = cfg.cli.pins.remove(&CliKind::Codex).unwrap();
            cfg.cli.pins.insert(CliKind::Muse, pin);
            let home = PathBuf::from(&cfg.cli.fake_env["HOME"]);
            std::fs::create_dir_all(home.join(".config/muse")).unwrap();
            std::fs::write(
                home.join(".config/muse/auth.json"),
                r#"{"providers":{"meta":{"mechanism":"oauth"}}}"#,
            )
            .unwrap();
        }
        let (cmd, mut rx) = spawn_tuned(
            cfg,
            t.path().into(),
            Arc::new(Mutex::new(money::Ledger::in_memory())),
            Tuning {
                retry_wait: if skip_at == 2 {
                    Duration::from_secs(2)
                } else {
                    Duration::ZERO
                },
            },
        )
        .unwrap();
        cmd.send(Cmd::Submit("idea".into())).unwrap();
        while !matches!(event(&mut rx).await, Ev::Quote { .. }) {}
        cmd.send(Cmd::Approve).unwrap();
        if skip_at == 2 {
            while !matches!(event(&mut rx).await, Ev::Member(0, MemberEv::Retrying(_))) {}
        } else {
            tokio::time::timeout(Duration::from_secs(5), async {
                while std::fs::read_to_string(t.path().join("fixture/spawns"))
                    .unwrap_or_default()
                    .lines()
                    .count()
                    < if after_retry { 2 } else { 1 }
                {
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
            })
            .await
            .unwrap();
        }
        cmd.send(Cmd::SkipMember(0)).unwrap();
        loop {
            match event(&mut rx).await {
                Ev::SeatIssue { .. } => panic!("skip is not a CLI failure"),
                Ev::Member(0, MemberEv::Failed { reason, cost }) => {
                    assert_eq!(reason, SKIPPED);
                    assert_eq!(cost.micros, 0);
                    break;
                }
                _ => {}
            }
        }
        // The engine has emitted all synchronous notifications before handling this reprice.
        cmd.send(Cmd::Seat(crate::engine::SeatCommand::Recheck {
            kind: Kind::Members,
        }))
        .unwrap();
        loop {
            match event(&mut rx).await {
                Ev::SeatIssue { .. } => panic!("skip emitted a failure screen"),
                Ev::Quote { .. } => break,
                _ => {}
            }
        }
        assert!(server.chat_bodies().is_empty());
    }
}
#[tokio::test]
async fn case_26c_engine_retry_rechecks_all_three_pins_and_muse_enterprise_inventory() {
    for index in 0..4 {
        let t = workspace::test_dir();
        let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
        let mut cfg = config(t.path(), &server.base_url, "success");
        let (c, mut settings, env, paths) =
            cli_seats::run::writer_tests::three_pin_fixture(t.path(), "muse-unknown");
        settings.fake_env = env;
        settings.pins.insert(CliKind::Muse, c.pin);
        cfg.cli = settings;
        cfg.seats.insert("member:fake".into(), CliKind::Muse);
        let (cmd, mut rx) = spawn_tuned(
            cfg,
            t.path().to_path_buf(),
            Arc::new(Mutex::new(money::Ledger::in_memory())),
            Tuning {
                retry_wait: Duration::from_millis(500),
            },
        )
        .unwrap();
        cmd.send(Cmd::Submit("a tracker".into())).unwrap();
        loop {
            match event(&mut rx).await {
                Ev::Quote { .. } => break,
                Ev::SeatIssue { problems, .. } => panic!("{problems:?}"),
                _ => {}
            }
        }
        cmd.send(Cmd::Approve).unwrap();
        loop {
            if matches!(event(&mut rx).await, Ev::Member(0, MemberEv::Retrying(_))) {
                break;
            }
        }
        if index < 3 {
            use std::io::Write;
            std::fs::OpenOptions::new()
                .append(true)
                .open(&paths[index])
                .unwrap()
                .write_all(b"\nchanged")
                .unwrap();
        } else {
            std::fs::write(t.path().join("fixture/deny-preflight"), "deny").unwrap();
        }
        loop {
            match event(&mut rx).await {
                Ev::SeatIssue { problems, .. } => {
                    assert_eq!(
                        problems[0].outcome,
                        if index < 3 {
                            CliOutcome::Unconfirmed
                        } else {
                            CliOutcome::UnsafeRoot
                        }
                    );
                    break;
                }
                Ev::Member(_, MemberEv::Done { .. }) => panic!("changed attempt must not run"),
                _ => {}
            }
        }
        assert_eq!(
            std::fs::read_to_string(t.path().join("fixture/spawns"))
                .unwrap()
                .lines()
                .count(),
            1
        );
        assert_eq!(
            std::fs::read_to_string(t.path().join("fixture/preflights"))
                .unwrap()
                .lines()
                .count(),
            if index < 3 { 1 } else { 2 }
        );
        assert!(server.chat_bodies().is_empty());
    }
}
#[tokio::test]
async fn case_26a_all_three_pins_swapped_after_quote_refuse_before_execution() {
    for index in 0..3 {
        let t = workspace::test_dir();
        let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
        let mut cfg = config(t.path(), &server.base_url, "success");
        let (c, mut settings, env, paths) =
            cli_seats::run::writer_tests::three_pin_fixture(t.path(), "muse-success");
        settings.fake_env = env;
        settings.pins.insert(CliKind::Muse, c.pin);
        cfg.cli = settings;
        cfg.seats.insert("member:fake".into(), CliKind::Muse);
        let (cmd, mut rx) = spawn_tuned(
            cfg,
            t.path().to_path_buf(),
            Arc::new(Mutex::new(money::Ledger::in_memory())),
            Tuning {
                retry_wait: Duration::ZERO,
            },
        )
        .unwrap();
        cmd.send(Cmd::Submit("a tracker".into())).unwrap();
        loop {
            match event(&mut rx).await {
                Ev::Quote { .. } => break,
                Ev::SeatIssue { problems, .. } => panic!("{problems:?}"),
                _ => {}
            }
        }
        use std::io::Write;
        std::fs::OpenOptions::new()
            .append(true)
            .open(&paths[index])
            .unwrap()
            .write_all(b"\nchanged")
            .unwrap();
        cmd.send(Cmd::Approve).unwrap();
        loop {
            match event(&mut rx).await {
                Ev::SeatIssue { problems, .. } => {
                    assert_eq!(problems[0].outcome, CliOutcome::Unconfirmed);
                    break;
                }
                Ev::Member(_, MemberEv::Done { .. }) => panic!("changed pin must never run"),
                _ => {}
            }
        }
        assert!(!t.path().join("fixture/spawns").exists());
        assert!(server.chat_bodies().is_empty());
    }
}
#[tokio::test]
async fn case_27_complete_reproof_updates_live_state_without_restart() {
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let mut cfg = config(t.path(), &server.base_url, "muse-proof");
    let pin = cfg.cli.pins.remove(&CliKind::Codex).unwrap();
    cfg.cli.pins.insert(CliKind::Muse, pin.clone());
    cfg.cli.fake_require_proof = true;
    cfg.seats.insert("member:fake".into(), CliKind::Muse);
    cfg.cli
        .fake_env
        .insert("SQUAD_SEAT_FAKE".into(), "muse".into());
    let home = PathBuf::from(&cfg.cli.fake_env["HOME"]);
    std::fs::create_dir_all(home.join(".config/muse")).unwrap();
    std::fs::write(
        home.join(".config/muse/auth.json"),
        r#"{"providers":{"meta":{"mechanism":"oauth"}}}"#,
    )
    .unwrap();
    let seat_file = cfg.seats_file.clone().unwrap();
    crate::config::save_seat_lines(
        &seat_file,
        &cli_seats::detect::pin_lines(CliKind::Muse, &pin),
    )
    .unwrap();
    let (cmd, mut rx) = spawn_tuned(
        cfg,
        t.path().join("output"),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
        Tuning {
            retry_wait: Duration::ZERO,
        },
    )
    .unwrap();
    cmd.send(Cmd::Submit("a tracker".into())).unwrap();
    loop {
        if let Ev::SeatIssue { problems, .. } = event(&mut rx).await {
            assert_eq!(problems[0].outcome, CliOutcome::Unproven);
            break;
        }
    }
    cmd.send(Cmd::Seat(crate::engine::SeatCommand::Prove {
        seat: "member:fake".into(),
        kind: Kind::Members,
        cli: CliKind::Muse,
    }))
    .unwrap();
    loop {
        match event(&mut rx).await {
            Ev::Quote { .. } => break,
            Ev::SeatIssue { problems, .. } => panic!("{problems:?}"),
            Ev::Failed { message, .. } => panic!("{message}"),
            _ => {}
        }
    }
    assert!(
        std::fs::read_to_string(&seat_file)
            .unwrap()
            .contains(&format!(
                "SQUAD_CLI_MUSE_PROVEN=\"{}\"",
                cli_seats::prove::binding(&pin)
            ))
    );
    // The next generation executes on the newly proven live state.
    std::fs::write(
        t.path().join("fixture/answer"),
        support::full_prd("Proven", 2600),
    )
    .unwrap();
    cmd.send(Cmd::Approve).unwrap();
    loop {
        match event(&mut rx).await {
            Ev::Member(0, MemberEv::Done { .. }) => break,
            Ev::Member(0, MemberEv::Failed { reason, .. }) => panic!("{reason}"),
            _ => {}
        }
    }
    assert_eq!(
        std::fs::read_to_string(t.path().join("fixture/spawns"))
            .unwrap()
            .lines()
            .count(),
        5
    );
    // Reconfirmation binds a new hash, so the old successful proof cannot
    // authorize it. A subsequent failed smoke leaves the file unchanged.
    use std::io::Write;
    std::fs::OpenOptions::new()
        .append(true)
        .open(&pin.bin)
        .unwrap()
        .write_all(b"\n# upgraded\n")
        .unwrap();
    cmd.send(Cmd::Seat(crate::engine::SeatCommand::Pin {
        kind: Kind::Retry(0),
        cli: CliKind::Muse,
        path: pin.bin.clone(),
    }))
    .unwrap();
    loop {
        match event(&mut rx).await {
            Ev::SeatIssue { problems, .. } => {
                assert_eq!(problems[0].outcome, CliOutcome::Unproven);
                break;
            }
            Ev::Failed { message, .. } => panic!("{message}"),
            _ => {}
        }
    }
    let before_failed = std::fs::read(&seat_file).unwrap();
    cmd.send(Cmd::Seat(crate::engine::SeatCommand::Prove {
        seat: "member:fake".into(),
        kind: Kind::Retry(0),
        cli: CliKind::Muse,
    }))
    .unwrap();
    loop {
        if let Ev::SeatIssue { problems, .. } = event(&mut rx).await {
            assert!(problems[0].detail.contains("Proof stage 0 failed"));
            break;
        }
    }
    assert_eq!(before_failed, std::fs::read(&seat_file).unwrap());
    assert!(server.chat_bodies().is_empty());
}
#[tokio::test]
async fn fake_writer_streams_saves_and_never_uses_openrouter_for_generation() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/repair", "vendor/fallback"]).await;
    let cfg = config(t.path(), &server.base_url, "success");
    std::fs::write(
        t.path().join("fixture/answer"),
        support::full_prd("Synthetic", 2600),
    )
    .unwrap();
    let (cmd, mut rx) = spawn_tuned(
        cfg,
        t.path().join("output"),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
        Tuning {
            retry_wait: Duration::ZERO,
        },
    )
    .unwrap();
    std::fs::create_dir_all(t.path().join("output")).unwrap();
    cmd.send(Cmd::Submit("build a tracker".into())).unwrap();
    let mut baseline = false;
    loop {
        match event(&mut rx).await {
            Ev::Seats(q) => {
                assert!(q.savings.baseline_typical.unwrap() > 0);
                baseline = true;
            }
            Ev::Quote { quote, .. } => {
                assert!(quote.lines.is_empty());
                break;
            }
            Ev::SeatIssue { problems, .. } => panic!("{problems:?}"),
            _ => {}
        }
    }
    assert!(baseline);
    cmd.send(Cmd::Approve).unwrap();
    let mut transcript = None;
    let mut streamed = false;
    let mut saved = None;
    loop {
        match event(&mut rx).await {
            Ev::Member(0, MemberEv::Text(t)) => {
                streamed |= t.contains("Synthetic");
            }
            Ev::Saved { path, .. } => saved = Some(path),
            Ev::Member(0, MemberEv::Prompt { user, .. }) => transcript = Some(user),
            Ev::Member(0, MemberEv::Failed { reason, .. }) => panic!("{reason}"),
            Ev::Member(0, MemberEv::Done { .. }) => break,
            _ => {}
        }
    }
    assert!(streamed);
    let record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(t.path().join("fixture/assert.json")).unwrap())
            .unwrap();
    assert!(
        record["stdin"]
            .as_str()
            .unwrap()
            .ends_with(&cli_seats::codex::input(&transcript.unwrap()))
    );
    assert!(
        std::fs::read_to_string(saved.unwrap())
            .unwrap()
            .contains("Synthetic")
    );
    assert!(server.chat_bodies().is_empty());
}
#[tokio::test]
async fn ask_and_fail_quota_pause_without_a_paid_chain() {
    for (policy, mode, expected, count) in [
        (FailurePolicy::Ask, "quota", CliOutcome::Quota, 1),
        (FailurePolicy::Fail, "quota", CliOutcome::Quota, 1),
        (FailurePolicy::Ask, "unknown", CliOutcome::Failed(17), 3),
        (FailurePolicy::Ask, "empty", CliOutcome::NoText, 1),
        (FailurePolicy::Ask, "logout", CliOutcome::LoggedOut, 1),
        (FailurePolicy::Ask, "protocol", CliOutcome::Protocol, 1),
    ] {
        let t = workspace::test_dir();
        let server =
            support::OfflineServer::start(&["vendor/own", "vendor/repair", "vendor/fallback"])
                .await;
        let mut cfg = config(t.path(), &server.base_url, mode);
        cfg.cli.on_failure = policy;
        let (cmd, mut rx) = spawn_tuned(
            cfg,
            t.path().to_path_buf(),
            Arc::new(Mutex::new(money::Ledger::in_memory())),
            Tuning {
                retry_wait: Duration::ZERO,
            },
        )
        .unwrap();
        cmd.send(Cmd::Submit("idea".into())).unwrap();
        loop {
            if matches!(event(&mut rx).await, Ev::Quote { .. }) {
                break;
            }
        }
        cmd.send(Cmd::Approve).unwrap();
        loop {
            if let Ev::SeatIssue { kind, problems } = event(&mut rx).await {
                assert_eq!(kind, Kind::Retry(0));
                assert_eq!(problems[0].outcome, expected);
                break;
            }
        }
        assert_eq!(
            std::fs::read_to_string(t.path().join("fixture/spawns"))
                .unwrap()
                .lines()
                .count(),
            count
        );
        assert!(server.chat_bodies().is_empty());
    }
}
#[tokio::test]
async fn routed_quote_ignores_catalogue_window_and_unknown_baseline() {
    for unlisted in [true, false] {
        let t = workspace::test_dir();
        let server = support::OfflineServer::start(&["vendor/repair"]).await;
        if !unlisted {
            let mut entry = support::price_entry("vendor/own", "0.000001", "0.000004");
            entry["context_length"] = serde_json::json!(1);
            server.set_listing(serde_json::json!({"data":[entry,support::price_entry("vendor/repair","0.000001","0.000004")]}));
        }
        let cfg = config(t.path(), &server.base_url, "success");
        let (cmd, mut rx) = spawn(
            cfg,
            t.path().to_path_buf(),
            Arc::new(Mutex::new(money::Ledger::in_memory())),
        )
        .unwrap();
        cmd.send(Cmd::Submit("idea".into())).unwrap();
        let mut seen = false;
        loop {
            match event(&mut rx).await {
                Ev::Seats(q) => {
                    seen = true;
                    assert!(
                        q.savings.baseline_typical.is_none(),
                        "An unlisted or too-small counterfactual cannot be priced as a usable OpenRouter call"
                    );
                }
                Ev::Quote { quote, .. } => {
                    assert!(quote.lines.is_empty());
                    break;
                }
                Ev::Fit(_) => panic!("CLI baseline cannot force an OpenRouter fit"),
                Ev::Failed { message, .. } => panic!("{message}"),
                _ => {}
            }
        }
        assert!(seen);
        assert!(!t.path().join("fixture/spawns").exists());
    }
}
#[tokio::test]
async fn muse_proven_token_cap_accepts_small_prompts_and_refuses_large_ones() {
    let t = workspace::test_dir();
    let mut cfg = config(t.path(), "http://localhost/", "muse-success");
    let mut pin = cfg.cli.pins.remove(&CliKind::Codex).unwrap();
    pin.version = CliKind::Muse.admitted_versions()[0].into();
    cfg.cli.fake_require_proof = true;
    cfg.cli
        .proven
        .insert(CliKind::Muse, cli_seats::prove::binding(&pin));
    cfg.cli.pins.insert(CliKind::Muse, pin);
    cfg.seats.insert("member:fake".into(), CliKind::Muse);
    let (shared, _) = shared_fixture(cfg, t.path());
    let size = shared.seat_size(
        CliKind::Muse,
        "system",
        "user",
        openrouter::MAX_OUTPUT_TOKENS,
    );
    assert_eq!(size.limit_tokens, 60_000);
    assert!(size.est_tokens > 4096 && size.est_tokens < 8192);
    assert!(
        shared
            .plan_seat("member:fake", "vendor/own", None, "system", "user")
            .await
            .is_ok()
    );
    match shared
        .plan_seat(
            "member:fake",
            "vendor/own",
            None,
            "system",
            &"x".repeat(240000),
        )
        .await
    {
        Err(QuoteErr::Seat(problems)) => assert_eq!(problems[0].outcome, CliOutcome::TooBig),
        _ => panic!("large prompt must be refused"),
    }
    assert!(!t.path().join("fixture/spawns").exists());
}
#[tokio::test]
async fn byte_and_token_limits_refuse_before_spawning() {
    for bytes in [true, false] {
        let t = workspace::test_dir();
        let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
        let mut cfg = config(t.path(), &server.base_url, "success");
        if bytes {
            cfg.cli.max_prompt_bytes = 1;
        } else {
            cfg.cli.token_limits.insert(CliKind::Codex, 1);
        }
        let (cmd, mut rx) = spawn(
            cfg,
            t.path().to_path_buf(),
            Arc::new(Mutex::new(money::Ledger::in_memory())),
        )
        .unwrap();
        cmd.send(Cmd::Submit("Unicode 界".into())).unwrap();
        loop {
            if let Ev::SeatIssue { problems, .. } = event(&mut rx).await {
                assert_eq!(problems[0].outcome, CliOutcome::TooBig);
                let detail = &problems[0].detail;
                assert!(
                    detail.starts_with("CLI prompt: ") && !detail.starts_with("CLI prompt: 0 ")
                );
                // Only the limit that was hit is shown.
                if bytes {
                    assert!(detail.ends_with(" bytes (cap 1)"), "{detail}");
                } else {
                    assert!(
                        detail.contains(" tokens including answer (limit ")
                            && !detail.contains("about 0 tokens")
                            && !detail.contains("bytes"),
                        "{detail}"
                    );
                }
                break;
            }
        }
        assert!(!t.path().join("fixture/spawns").exists());
        assert!(server.chat_bodies().is_empty());
    }
}
#[tokio::test]
async fn reload_changes_the_next_quote_without_restarting() {
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let cfg = config(t.path(), &server.base_url, "success");
    let seat_file = cfg.seats_file.clone().unwrap();
    let (cmd, mut rx) = spawn(
        cfg,
        t.path().to_path_buf(),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
    )
    .unwrap();
    cmd.send(Cmd::Submit("idea".into())).unwrap();
    loop {
        if let Ev::Quote { quote, .. } = event(&mut rx).await {
            assert!(quote.lines.is_empty());
            break;
        }
    }
    crate::config::save_seat_lines(
        &seat_file,
        &[("SQUAD_SEAT_FAKE".into(), "openrouter".into())],
    )
    .unwrap();
    cmd.send(Cmd::Seat(crate::engine::SeatCommand::Reload))
        .unwrap();
    // The first screen's plan limits follow the seats without a restart.
    let mut rooms = None;
    loop {
        match event(&mut rx).await {
            Ev::PlanRooms(sent) => rooms = Some(sent),
            Ev::Quote { quote, .. } => {
                assert_eq!(quote.lines.len(), 1);
                assert_eq!(quote.lines[0].model, "vendor/own");
                assert_eq!(rooms, Some(vec![]));
                break;
            }
            Ev::Failed { message, .. } => panic!("{message}"),
            _ => {}
        }
    }
    assert!(server.chat_bodies().is_empty());
}
#[tokio::test]
async fn seat_pin_persists_full_pin_and_reprices_with_clamped_held_kind_cap() {
    let t = workspace::test_dir();
    let launch = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let mut cfg = config(t.path(), &server.base_url, "success");
    cfg.seats.insert("member:fake".into(), CliKind::Grok);
    let pin = cfg.cli.pins.remove(&CliKind::Codex).unwrap();
    cfg.cli.pins.insert(CliKind::Grok, pin);
    let file = cfg.seats_file.clone().unwrap();
    crate::config::save_seat_lines(
        &file,
        &[
            ("SQUAD_SEAT_FAKE".into(), "grok".into()),
            ("SQUAD_CLI_GROK_MAX_PROMPT_TOKENS".into(), "1000000".into()),
        ],
    )
    .unwrap();
    let path = cfg.cli.pins[&CliKind::Grok].bin.clone();
    cfg.cli.pins.clear();
    let (cmd, mut rx) = spawn(
        cfg,
        launch.path().to_path_buf(),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
    )
    .unwrap();
    cmd.send(Cmd::Submit("idea".into())).unwrap();
    loop {
        if let Ev::SeatIssue { problems, .. } = event(&mut rx).await {
            assert_eq!(problems[0].outcome, CliOutcome::Unconfirmed);
            break;
        }
    }
    cmd.send(Cmd::Seat(crate::engine::SeatCommand::Pin {
        kind: Kind::Members,
        cli: CliKind::Grok,
        path,
    }))
    .unwrap();
    loop {
        match event(&mut rx).await {
            Ev::Quote { .. } => panic!("held-kind zero cap must refuse repricing"),
            Ev::Failed { message, .. } => panic!("{message}"),
            Ev::SeatIssue { problems, .. } => {
                assert_eq!(problems[0].outcome, CliOutcome::TooBig);
                assert!(problems[0].detail.contains("limit 0"));
                break;
            }
            _ => {}
        }
    }
    let text = std::fs::read_to_string(file).unwrap();
    for key in ["BIN", "SHA256", "VERSION", "INTERP", "INTERP_SHA256"] {
        assert!(text.contains(&format!("SQUAD_CLI_GROK_{key}=")));
    }
    assert!(!t.path().join("fixture/spawns").exists());
}
#[tokio::test]
async fn hidden_gemini_binary_shows_the_missing_cli_options_and_never_spawns() {
    // Gemini is admitted on Linux only; elsewhere it is refused before the pin is read.
    if !CliKind::Gemini.admitted() {
        return;
    }
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let mut cfg = config(t.path(), &server.base_url, "success");
    cfg.seats.insert("member:fake".into(), CliKind::Gemini);
    // A real Gemini install that is hidden or removed: the pin points nowhere.
    let mut pin = cfg.cli.pins.remove(&CliKind::Codex).unwrap();
    pin.bin = t.path().join("hidden/gemini");
    pin.version = "0.73.0".into();
    cfg.cli.pins.insert(CliKind::Gemini, pin);
    cfg.cli.fake = false;
    let (cmd, mut rx) = spawn(
        cfg,
        t.path().to_path_buf(),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
    )
    .unwrap();
    cmd.send(Cmd::Submit("idea".into())).unwrap();
    loop {
        match event(&mut rx).await {
            Ev::SeatIssue { problems, .. } => {
                let p = &problems[0];
                assert_eq!(p.kind, CliKind::Gemini);
                // A hidden pinned binary must use the Missing recovery state.
                assert_eq!(p.outcome, CliOutcome::Missing);
                assert!(p.detail.contains("hidden/gemini"));
                assert!(
                    p.detail.contains("Keep OpenRouter (recommended)"),
                    "{}",
                    p.detail
                );
                let options = p.stage_options(Kind::Members, true);
                // A way forward (OpenRouter, priced next), a way to fix it, and a way out.
                assert!(options[0].contains("OpenRouter") && options[0].contains("(recommended)"));
                assert!(options.iter().any(|o| o == "Enter the path to the binary"));
                assert!(
                    options
                        .iter()
                        .any(|o| o.contains("OpenRouter") && o.contains("price shown next"))
                );
                assert!(options.last().unwrap().starts_with("Back"));
                break;
            }
            Ev::Quote { .. } => panic!("a hidden CLI must not quote as routed"),
            Ev::Failed { message, .. } => panic!("{message}"),
            _ => {}
        }
    }
    assert!(!t.path().join("fixture/spawns").exists());
    assert!(server.chat_bodies().is_empty());
}
#[tokio::test]
async fn seats_off_refuses_pin_recheck_and_prove_without_a_write() {
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let mut cfg = config(t.path(), &server.base_url, "success");
    cfg.cli.off = true;
    let file = cfg.seats_file.clone().unwrap();
    let path = cfg.cli.pins[&CliKind::Codex].bin.clone();
    let (cmd, mut rx) = spawn(
        cfg,
        t.path().to_path_buf(),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
    )
    .unwrap();
    cmd.send(Cmd::Seat(crate::engine::SeatCommand::Pin {
        kind: Kind::Members,
        cli: CliKind::Codex,
        path,
    }))
    .unwrap();
    assert!(matches!(event(&mut rx).await, Ev::Failed { .. }));
    cmd.send(Cmd::Seat(crate::engine::SeatCommand::Recheck {
        kind: Kind::Members,
    }))
    .unwrap();
    assert!(matches!(event(&mut rx).await, Ev::Failed { .. }));
    cmd.send(Cmd::Seat(crate::engine::SeatCommand::Prove {
        seat: "member:fake".into(),
        kind: Kind::Members,
        cli: CliKind::Codex,
    }))
    .unwrap();
    assert!(matches!(event(&mut rx).await, Ev::SeatIssue { .. }));
    assert!(!file.exists());
    assert!(!t.path().join("fixture/spawns").exists());
}
#[tokio::test]
async fn choosing_openrouter_for_retry_prices_one_member_in_the_same_folder() {
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&[
        "vendor/own",
        "vendor/peer",
        "vendor/repair",
        "vendor/fallback",
    ])
    .await;
    server.behave(
        "vendor/own",
        support::Reply::Text(support::full_prd("Paid choice", 2600)),
        0,
        Some(0.001),
    );
    server.behave(
        "vendor/peer",
        support::Reply::Text(support::full_prd("Peer", 2600)),
        0,
        Some(0.001),
    );
    let mut cfg = config(t.path(), &server.base_url, "quota");
    cfg.leader = "vendor/own".into();
    cfg.members.push(Member {
        nick: "peer".into(),
        model: "vendor/peer".into(),
    });
    let (cmd, mut rx) = spawn_tuned(
        cfg,
        t.path().to_path_buf(),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
        Tuning {
            retry_wait: Duration::ZERO,
        },
    )
    .unwrap();
    cmd.send(Cmd::Submit("idea".into())).unwrap();
    loop {
        if matches!(event(&mut rx).await, Ev::Quote { .. }) {
            break;
        }
    }
    cmd.send(Cmd::Approve).unwrap();
    let mut folder = None;
    loop {
        match event(&mut rx).await {
            Ev::Started { folder: f } => folder = Some(f),
            Ev::SeatIssue { .. } => break,
            _ => {}
        }
    }
    cmd.send(Cmd::Seat(crate::engine::SeatCommand::UseOpenRouter {
        kind: Kind::Retry(0),
        seat: "member:fake".into(),
    }))
    .unwrap();
    loop {
        if let Ev::Quote { kind, quote, .. } = event(&mut rx).await {
            assert_eq!(kind, Kind::Retry(0));
            assert_eq!(quote.lines.len(), 1);
            assert_eq!(quote.lines[0].model, "vendor/own");
            break;
        }
    }
    assert_eq!(server.chat_requests("vendor/own"), 0);
    assert_eq!(server.chat_requests("vendor/peer"), 1);
    cmd.send(Cmd::Approve).unwrap();
    loop {
        match event(&mut rx).await {
            Ev::Saved { index: 0, path } => {
                assert_eq!(path.parent(), folder.as_deref());
                break;
            }
            Ev::Member(_, MemberEv::Failed { reason, .. }) => panic!("{reason}"),
            _ => {}
        }
    }
    assert_eq!(server.chat_requests("vendor/own"), 1);
    assert_eq!(server.chat_requests("vendor/fallback"), 0);
    assert_eq!(
        std::fs::read_to_string(t.path().join("fixture/spawns"))
            .unwrap()
            .lines()
            .count(),
        1
    );
    // Plan case 14b: continue the same run through combine, then attack.
    server.behave(
        "vendor/own",
        support::Reply::Text(format!(
            "# Analysis\nRead both.\n# Master PRD\n{}\n# Audit\nComplete.",
            support::full_prd("Ultimate", 2600)
        )),
        0,
        Some(0.001),
    );
    cmd.send(Cmd::PrepareCombine).unwrap();
    while !matches!(
        event(&mut rx).await,
        Ev::Quote {
            kind: Kind::Combine,
            ..
        }
    ) {}
    cmd.send(Cmd::Approve).unwrap();
    loop {
        match event(&mut rx).await {
            Ev::Combine(CombineEv::Done { .. }) => break,
            Ev::Combine(CombineEv::Failed { reason, .. }) => panic!("{reason}"),
            _ => {}
        }
    }
    server.behave(
        "vendor/own",
        support::Reply::Text("No defects found.".into()),
        0,
        Some(0.001),
    );
    cmd.send(Cmd::PrepareBlow).unwrap();
    loop {
        if let Ev::Quote {
            kind: Kind::Blow,
            quote,
            ..
        } = event(&mut rx).await
        {
            assert_eq!(quote.lines[0].model, "vendor/own");
            assert!(quote.lines[0].label.contains("fake"), "{:?}", quote.lines);
            break;
        }
    }
    cmd.send(Cmd::Approve).unwrap();
    loop {
        match event(&mut rx).await {
            Ev::Attack(0, MemberEv::Done { .. }) => break,
            Ev::Attack(0, MemberEv::Failed { reason, .. }) => {
                panic!("attack failed before verifying route: {reason}")
            }
            _ => {}
        }
    }
    assert_eq!(server.chat_requests("vendor/own"), 3);
    assert_eq!(
        std::fs::read_to_string(t.path().join("fixture/spawns"))
            .unwrap()
            .lines()
            .count(),
        1
    );
}
#[tokio::test]
async fn overflow_is_remembered_at_the_same_size_without_another_spawn() {
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let cfg = config(t.path(), &server.base_url, "overflow");
    let (cmd, mut rx) = spawn(
        cfg,
        t.path().to_path_buf(),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
    )
    .unwrap();
    cmd.send(Cmd::Submit("idea".into())).unwrap();
    loop {
        if matches!(event(&mut rx).await, Ev::Quote { .. }) {
            break;
        }
    }
    cmd.send(Cmd::Approve).unwrap();
    loop {
        if let Ev::SeatIssue { problems, .. } = event(&mut rx).await {
            assert_eq!(problems[0].outcome, CliOutcome::Overflow);
            break;
        }
    }
    cmd.send(Cmd::Seat(crate::engine::SeatCommand::Recheck {
        kind: Kind::Retry(0),
    }))
    .unwrap();
    loop {
        if let Ev::SeatIssue { problems, .. } = event(&mut rx).await {
            assert_eq!(problems[0].outcome, CliOutcome::TooBig);
            break;
        }
    }
    assert_eq!(
        std::fs::read_to_string(t.path().join("fixture/spawns"))
            .unwrap()
            .lines()
            .count(),
        1
    );
    assert!(server.chat_bodies().is_empty());
}
#[tokio::test]
async fn a_failed_pin_reload_restores_the_file_and_keeps_live_state() {
    let t = workspace::test_dir();
    let launch = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let mut cfg = config(t.path(), &server.base_url, "success");
    let file = cfg.seats_file.clone().unwrap();
    crate::config::save_seat_lines(&file, &[("SQUAD_SEAT_FAKE".into(), "codex".into())]).unwrap();
    let before = std::fs::read(&file).unwrap();
    let path = cfg.cli.pins[&CliKind::Codex].bin.clone();
    cfg.cli
        .fake_env
        .insert("SQUAD_CLI_TIMEOUT_SECS".into(), "invalid".into());
    let (cmd, mut rx) = spawn(
        cfg,
        launch.path().to_path_buf(),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
    )
    .unwrap();
    cmd.send(Cmd::Seat(crate::engine::SeatCommand::Pin {
        kind: Kind::Members,
        cli: CliKind::Codex,
        path,
    }))
    .unwrap();
    match event(&mut rx).await {
        Ev::Failed { message, .. } => assert!(message.contains("restored"), "{message}"),
        other => panic!("{other:?}"),
    }
    assert_eq!(std::fs::read(file).unwrap(), before);
    cmd.send(Cmd::Submit("idea".into())).unwrap();
    loop {
        match event(&mut rx).await {
            Ev::Quote { quote, .. } => {
                assert!(quote.lines.is_empty());
                break;
            }
            Ev::Failed { message, .. } => panic!("{message}"),
            _ => {}
        }
    }
}
#[test]
fn leaders_never_offer_skip_and_api_billing_names_plan_login() {
    let p = SeatProblem {
        leader_capacity_writers: None,
        during_run: false,
        out_of_credits: false,
        proof: false,
        seat: "leader".into(),
        who: "leader".into(),
        kind: CliKind::Codex,
        outcome: CliOutcome::ApiBilling,
        detail: "API key".into(),
        candidate: None,
        openrouter_model: "v/m".into(),
    };
    assert!(p.options(false)[0].contains("Sign in with your plan"));
    assert!(
        !p.options(false)
            .iter()
            .any(|s| s.contains("Leave this seat out"))
    );
    assert!(p.options(false).last().unwrap().starts_with("Back"));
}

fn screen_text(app: &mut crate::app::App) -> String {
    let area = ratatui::layout::Rect::new(0, 0, 160, 50);
    let mut buf = ratatui::buffer::Buffer::empty(area);
    app.render(area, &mut buf);
    (0..area.height)
        .map(|y| {
            (0..area.width)
                .map(|x| buf[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[tokio::test]
async fn real_engine_retains_all_quote_and_concurrent_writer_problems_in_both_uis() {
    use crate::app::{App, Look, Msg};
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    for quote_time in [true, false] {
        let t = workspace::test_dir();
        let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
        let mut cfg = config(t.path(), &server.base_url, "muse-quota");
        let pin = cfg.cli.pins.remove(&CliKind::Codex).unwrap();
        cfg.cli.pins.insert(CliKind::Muse, pin);
        cfg.cli.concurrency.insert(CliKind::Muse, 2);
        let home = PathBuf::from(&cfg.cli.fake_env["HOME"]);
        std::fs::create_dir_all(home.join(".config/muse")).unwrap();
        std::fs::write(
            home.join(".config/muse/auth.json"),
            r#"{"providers":{"meta":{"mechanism":"oauth"}}}"#,
        )
        .unwrap();
        cfg.members[0].nick = "alpha".into();
        cfg.members.push(Member {
            nick: "bravo".into(),
            model: "vendor/own".into(),
        });
        cfg.seats.clear();
        for nick in ["alpha", "bravo"] {
            cfg.seats
                .insert(cli_seats::member_seat(nick), CliKind::Muse);
        }
        if quote_time {
            cfg.cli.pins.clear();
        }
        let members = cfg.members.clone();
        let ledger = Arc::new(Mutex::new(money::Ledger::in_memory()));
        let (cmd, mut rx) = spawn_tuned(
            cfg,
            t.path().into(),
            ledger.clone(),
            Tuning {
                retry_wait: Duration::ZERO,
            },
        )
        .unwrap();
        let mut app = App::new(Look::plain(), members.clone(), cmd.clone());
        let (_, hub_rx) = unbounded_channel();
        let hub = crate::web::state::WebHub::start(
            crate::web::state::HubConfig {
                members,
                base: t.path().into(),
                cap_usd: 3.,
                yolo_file: None,
                env_file: None,
                allow: vec![],
            },
            cmd.clone(),
            hub_rx,
            ledger,
            false,
            false,
        );
        cmd.send(Cmd::Submit("idea".into())).unwrap();
        let mut found = std::collections::BTreeSet::new();
        while found.len() < 2 {
            let ev = event(&mut rx).await;
            if matches!(ev, Ev::Quote { .. }) {
                assert!(!quote_time);
                cmd.send(Cmd::Approve).unwrap();
            }
            if let Ev::SeatIssue { kind, problems } = &ev {
                if quote_time {
                    assert_eq!(problems.len(), 2);
                } else {
                    assert!(matches!(kind, Kind::Retry(_)));
                    assert_eq!(problems.len(), 1);
                }
                found.extend(problems.iter().map(|p| p.seat.clone()));
            }
            hub.apply(ev.clone());
            app.update(Msg::Engine(ev));
        }
        let first = screen_text(&mut app);
        assert!(first.contains("Seat 1 of 2"), "{first}");
        let first_who = if first.contains("alpha on muse") {
            "alpha"
        } else {
            "bravo"
        };
        assert!(first.contains(&format!("{first_who} on muse")), "{first}");
        app.update(Msg::Key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)));
        let second = screen_text(&mut app);
        let second_who = if first_who == "alpha" {
            "bravo"
        } else {
            "alpha"
        };
        assert!(
            second.contains(&format!("{second_who} on muse")),
            "{second}"
        );
        let web = hub.snapshot().to_string();
        for nick in ["alpha", "bravo"] {
            assert!(web.contains(&format!("{nick} on muse")), "{web}");
        }
        assert!(!web.contains("retry the proof"));
        assert!(server.chat_bodies().is_empty());
        if !quote_time {
            assert_eq!(
                std::fs::read_to_string(t.path().join("fixture/spawns"))
                    .unwrap()
                    .lines()
                    .count(),
                2
            );
        }
    }
}

#[tokio::test]
async fn real_submit_approve_then_new_idea_or_code_can_skip_and_resets_choices() {
    for code in [false, true] {
        let t = workspace::test_dir();
        let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
        server.behave(
            "vendor/own",
            support::Reply::Text(support::full_prd("Paid", 2600)),
            0,
            Some(0.001),
        );
        let mut cfg = config(t.path(), &server.base_url, "quota");
        cfg.members.push(Member {
            nick: "paid".into(),
            model: "vendor/own".into(),
        });
        cfg.fallback_models.clear();
        let (cmd, mut rx) = spawn_tuned(
            cfg,
            t.path().into(),
            Arc::new(Mutex::new(money::Ledger::in_memory())),
            Tuning {
                retry_wait: Duration::ZERO,
            },
        )
        .unwrap();
        cmd.send(Cmd::Submit("first".into())).unwrap();
        loop {
            if matches!(event(&mut rx).await, Ev::Quote { .. }) {
                break;
            }
        }
        cmd.send(Cmd::Approve).unwrap();
        let (mut failed, mut saved) = (false, false);
        while !failed || !saved {
            match event(&mut rx).await {
                Ev::SeatIssue { .. } => failed = true,
                Ev::Saved { .. } => saved = true,
                _ => {}
            }
        }
        let repo = t.path().join("repo");
        std::fs::create_dir(&repo).unwrap();
        std::fs::write(repo.join("README.md"), "A small repository").unwrap();
        let submit = || {
            if code {
                Cmd::SubmitCode(CodeJob {
                    mode: Mode::Feature,
                    repo: repo.clone(),
                    opts: PackOptions {
                        include_tests: true,
                        only: vec![],
                    },
                    feature: "second".into(),
                    context: None,
                })
            } else {
                Cmd::Submit("second".into())
            }
        };
        cmd.send(submit()).unwrap();
        loop {
            match event(&mut rx).await {
                Ev::Quote { .. } => break,
                Ev::Failed { message, .. } => panic!("{message}"),
                _ => {}
            }
        }
        cmd.send(Cmd::Seat(SeatCommand::Skip {
            kind: Kind::Members,
            seat: "member:fake".into(),
        }))
        .unwrap();
        loop {
            match event(&mut rx).await {
                Ev::Quote { quote, skipped, .. } => {
                    assert_eq!(quote.lines.len(), 1);
                    assert_eq!(skipped[0].0, "fake");
                    break;
                }
                Ev::Failed { message, .. } => panic!("{message}"),
                _ => {}
            }
        }
        cmd.send(Cmd::Approve).unwrap();
        loop {
            if matches!(event(&mut rx).await, Ev::Saved { .. }) {
                break;
            }
        }
        // A third real Submit must restore the CLI route and clear the skip.
        cmd.send(submit()).unwrap();
        loop {
            match event(&mut rx).await {
                Ev::Seats(seats) => {
                    assert_eq!(seats.cli.len(), 1);
                    break;
                }
                Ev::Failed { message, .. } => panic!("{message}"),
                _ => {}
            }
        }
    }
}

#[tokio::test]
async fn real_quote_savings_are_net_when_two_nicknames_share_a_cached_model() {
    for routed_first in [false, true] {
        let t = workspace::test_dir();
        let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
        let mut listing = support::price_entry("vendor/own", "0.000002", "0.000004");
        listing["pricing"]["input_cache_read"] = serde_json::json!("0.0000002");
        server.set_listing(serde_json::json!({"data":[listing,support::price_entry("vendor/repair","0.000002","0.000004")]}));
        let mut cfg = config(t.path(), &server.base_url, "success");
        cfg.members.push(Member {
            nick: "paid".into(),
            model: "vendor/own".into(),
        });
        if !routed_first {
            cfg.members.swap(0, 1);
        }
        let repo = t.path().join("repo");
        std::fs::create_dir(&repo).unwrap();
        std::fs::write(repo.join("README.md"), "pack material\n".repeat(2000)).unwrap();
        let (cmd, mut rx) = spawn(
            cfg,
            t.path().into(),
            Arc::new(Mutex::new(money::Ledger::in_memory())),
        )
        .unwrap();
        cmd.send(Cmd::SubmitCode(CodeJob {
            mode: Mode::Feature,
            repo,
            opts: PackOptions {
                include_tests: true,
                only: vec![],
            },
            feature: "cache case".into(),
            context: None,
        }))
        .unwrap();
        loop {
            if let Ev::Seats(seats) = event(&mut rx).await {
                let s = &seats.savings;
                let baseline = s.baseline_typical.unwrap();
                let net = baseline - s.openrouter_typical;
                assert_eq!(s.pct, Some(((net * 100 + baseline / 2) / baseline) as u8));
                assert!(seats.notes()[2].contains(&money::fmt_usd(net)));
                if routed_first {
                    assert!(
                        net < s.cli_typical.unwrap(),
                        "cache price was not exercised: {s:?}"
                    );
                } else {
                    assert_eq!(net, s.cli_typical.unwrap());
                }
                break;
            }
        }
        assert!(server.chat_bodies().is_empty());
    }
}

#[tokio::test]
async fn lowering_live_concurrency_retains_inflight_accounting_on_reload() {
    let t = workspace::test_dir();
    let cfg = config(t.path(), "http://localhost/", "success");
    let (s, _) = shared_fixture(cfg, t.path());
    let limit = s.cli_permits.lock().unwrap()[&CliKind::Muse].clone();
    limit.resize(2);
    s.seats
        .write()
        .unwrap()
        .settings
        .concurrency
        .insert(CliKind::Muse, 2);
    let first = limit.clone().acquire_owned().await;
    let second = limit.clone().acquire_owned().await;
    s.seats
        .write()
        .unwrap()
        .settings
        .fake_env
        .insert("SQUAD_CLI_MUSE_CONCURRENCY".into(), "1".into());
    s.reload_seats().unwrap();
    let current = s.cli_permits.lock().unwrap()[&CliKind::Muse].clone();
    assert!(Arc::ptr_eq(&limit, &current));
    assert!(
        tokio::time::timeout(Duration::from_millis(30), current.clone().acquire_owned())
            .await
            .is_err()
    );
    drop(first);
    assert!(
        tokio::time::timeout(Duration::from_millis(30), current.clone().acquire_owned())
            .await
            .is_err()
    );
    drop(second);
    let _third = tokio::time::timeout(Duration::from_millis(100), current.acquire_owned())
        .await
        .unwrap();
}

#[tokio::test]
async fn real_approved_cli_run_records_seats_and_old_folders_still_open() {
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let mut cfg = config(t.path(), &server.base_url, "success");
    cfg.members.push(Member {
        nick: "other".into(),
        model: "vendor/own".into(),
    });
    cfg.seats.insert("member:other".into(), CliKind::Codex);
    cfg.cli
        .models
        .insert(CliKind::Codex, "fixture-model".into());
    std::fs::write(
        t.path().join("fixture/answer"),
        support::full_prd("Recorded", 2600),
    )
    .unwrap();
    let (cmd, mut rx) = spawn(
        cfg,
        t.path().into(),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
    )
    .unwrap();
    cmd.send(Cmd::Submit("record this".into())).unwrap();
    loop {
        if matches!(event(&mut rx).await, Ev::Quote { .. }) {
            break;
        }
    }
    cmd.send(Cmd::Approve).unwrap();
    let mut folder = None;
    let mut saved = 0;
    while saved < 2 {
        match event(&mut rx).await {
            Ev::Started { folder: f } => folder = Some(f),
            Ev::Saved { .. } => saved += 1,
            Ev::SeatIssue { problems, .. } => panic!("{problems:?}"),
            _ => {}
        }
    }
    let folder = folder.unwrap();
    let records: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.join("cli-seats.json")).unwrap()).unwrap();
    assert_eq!(records.as_array().unwrap().len(), 2);
    for (index, seat) in ["member:fake", "member:other"].iter().enumerate() {
        assert_eq!(
            records[index],
            serde_json::json!({"seat":seat,"kind":"codex","version":"synthetic-1","model":"fixture-model","effort":"low","flags_ok":true,"auth":"plan"})
        );
    }
    let nicks = vec!["fake".into(), "other".into()];
    assert!(crate::files::load_run(&folder, &nicks, None).is_ok());
    std::fs::remove_file(folder.join("cli-seats.json")).unwrap();
    assert!(crate::files::load_run(&folder, &nicks, None).is_ok());
    assert!(server.chat_bodies().is_empty());
}

#[tokio::test]
async fn muse_pin_refusal_never_offers_proof_and_test_only_proof_cancellation_is_specific() {
    use crate::app::{App, Look, Msg};
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let mut cfg = config(t.path(), &server.base_url, "muse-proof");
    let mut pin = cfg.cli.pins.remove(&CliKind::Codex).unwrap();
    pin.version = "unadmitted-test-version".into();
    cfg.cli.pins.insert(CliKind::Muse, pin);
    cfg.cli.fake_require_proof = true;
    cfg.seats.insert("member:fake".into(), CliKind::Muse);
    let home = PathBuf::from(&cfg.cli.fake_env["HOME"]);
    std::fs::create_dir_all(home.join(".config/muse")).unwrap();
    std::fs::write(
        home.join(".config/muse/auth.json"),
        r#"{"providers":{"meta":{"mechanism":"oauth"}}}"#,
    )
    .unwrap();
    let seat_file = cfg.seats_file.clone().unwrap();
    let members = cfg.members.clone();
    let (cmd, mut rx) = spawn(
        cfg,
        t.path().into(),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
    )
    .unwrap();
    let mut app = App::new(Look::plain(), members, cmd.clone());
    cmd.send(Cmd::Submit("first local use".into())).unwrap();
    loop {
        let ev = event(&mut rx).await;
        let issue = matches!(ev, Ev::SeatIssue { .. });
        if let Ev::SeatIssue { problems, .. } = &ev {
            assert_eq!(problems[0].outcome, CliOutcome::Unproven);
        }
        app.update(Msg::Engine(ev));
        if issue {
            break;
        }
    }
    let notice = screen_text(&mut app);
    assert!(notice.contains("Local proof cannot unlock"));
    assert!(
        notice.contains(if cfg!(target_os = "linux") {
            "Install the pinned Muse 1.5.1 (1.4.28 also accepted)"
        } else {
            "reviewed record"
        }),
        "{notice}"
    );
    assert!(!notice.contains("spends about 4 plan model turns"));
    app.update(Msg::Key(KeyEvent::new(
        KeyCode::Char('2'),
        KeyModifiers::NONE,
    )));
    let install = screen_text(&mut app);
    assert!(
        install.contains(if cfg!(target_os = "linux") {
            "Install the pinned Muse"
        } else {
            "machine's bash/OS is not covered yet"
        }),
        "{install}"
    );
    assert!(!t.path().join("fixture/spawns").exists());
    app.update(Msg::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)));
    // The test-only admission record still exercises real proof cancellation.
    cmd.send(Cmd::Seat(crate::engine::SeatCommand::Prove {
        kind: Kind::Members,
        cli: CliKind::Muse,
        seat: "member:fake".into(),
    }))
    .unwrap();
    tokio::time::timeout(Duration::from_secs(10), async {
        while !t.path().join("fixture/spawns").exists() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap();
    cmd.send(Cmd::Cancel).unwrap();
    loop {
        let ev = event(&mut rx).await;
        let issue = matches!(ev, Ev::SeatIssue { .. });
        if let Ev::SeatIssue { problems, .. } = &ev {
            assert!(problems[0].proof);
            assert_eq!(problems[0].outcome, CliOutcome::Cancelled);
        }
        app.update(Msg::Engine(ev));
        if issue {
            break;
        }
    }
    let cancelled = screen_text(&mut app);
    assert!(
        cancelled.contains("Proof cancelled; nothing saved"),
        "{cancelled}"
    );
    assert_eq!(
        cancelled.matches("Proof cancelled; nothing saved").count(),
        1
    );
    assert!(cancelled.contains("OpenRouter model"), "{cancelled}");
    assert!(!cancelled.contains("Prove again"), "{cancelled}");
    assert!(
        cancelled.contains("Use this seat's OpenRouter model"),
        "{cancelled}"
    );
    assert!(!cancelled.contains("did not pass"), "{cancelled}");
    assert!(!seat_file.exists());
    assert!(server.chat_bodies().is_empty());
}

#[tokio::test]
async fn real_engine_reload_lower_limit_keeps_new_writers_out_while_old_call_runs() {
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let mut cfg = config(t.path(), &server.base_url, "muse-gated");
    let pin = cfg.cli.pins.remove(&CliKind::Codex).unwrap();
    cfg.cli.pins.insert(CliKind::Muse, pin.clone());
    cfg.cli.concurrency.insert(CliKind::Muse, 2);
    cfg.seats.insert("member:fake".into(), CliKind::Muse);
    let home = PathBuf::from(&cfg.cli.fake_env["HOME"]);
    std::fs::create_dir_all(home.join(".config/muse")).unwrap();
    std::fs::write(
        home.join(".config/muse/auth.json"),
        r#"{"providers":{"meta":{"mechanism":"oauth"}}}"#,
    )
    .unwrap();
    std::fs::write(
        t.path().join("fixture/answer"),
        support::full_prd("Limited", 2600),
    )
    .unwrap();
    let mut lines = cli_seats::detect::pin_lines(CliKind::Muse, &pin);
    lines.extend([
        ("SQUAD_SEAT_FAKE".into(), "muse".into()),
        ("SQUAD_CLI_MUSE_CONCURRENCY".into(), "1".into()),
    ]);
    crate::config::save_seat_lines(cfg.seats_file.as_ref().unwrap(), &lines).unwrap();
    let runtime = PathBuf::from(&cfg.cli.fake_env["XDG_RUNTIME_DIR"]).join("squad-cli");
    let (cmd, mut rx) = spawn(
        cfg,
        t.path().into(),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
    )
    .unwrap();
    cmd.send(Cmd::Submit("old call".into())).unwrap();
    loop {
        if matches!(event(&mut rx).await, Ev::Quote { .. }) {
            break;
        }
    }
    cmd.send(Cmd::Approve).unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        while !t.path().join("fixture/spawns").exists() {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    // This is an actual in-flight supervisor, not an injected permit.
    cmd.send(Cmd::Seat(SeatCommand::Reload)).unwrap();
    loop {
        if matches!(event(&mut rx).await, Ev::Quote { .. }) {
            break;
        }
    }
    cmd.send(Cmd::Submit("new call".into())).unwrap();
    loop {
        if matches!(event(&mut rx).await, Ev::Quote { .. }) {
            break;
        }
    }
    cmd.send(Cmd::Approve).unwrap();
    loop {
        if matches!(event(&mut rx).await, Ev::Member(_, MemberEv::Running)) {
            break;
        }
    }
    tokio::time::sleep(Duration::from_millis(150)).await;
    // Workspace allocation follows permit acquisition, before the credential
    // lock. A swapped semaphore would create a second workspace here even
    // though the old call is still running under the newly lowered limit.
    let active = std::fs::read_dir(&runtime)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with("cli-memberfake-")
                && e.path().is_dir()
        })
        .count();
    assert_eq!(active, 1);
    std::fs::write(t.path().join("fixture/release"), "continue").unwrap();
    let mut saved = 0;
    while saved < 2 {
        match event(&mut rx).await {
            Ev::Saved { .. } => saved += 1,
            Ev::SeatIssue { problems, .. } => panic!("{problems:?}"),
            _ => {}
        }
    }
    assert_eq!(
        std::fs::read_to_string(t.path().join("fixture/spawns"))
            .unwrap()
            .lines()
            .count(),
        2
    );
    assert!(server.chat_bodies().is_empty());
}

#[tokio::test]
async fn held_kind_and_another_bad_seat_are_both_reported_before_catalog() {
    let t = workspace::test_dir();
    let mut cfg = config(t.path(), "http://127.0.0.1:1/", "success");
    cfg.cli.fake = false;
    cfg.seats.insert("member:fake".into(), CliKind::Grok);
    cfg.members.push(Member {
        nick: "other".into(),
        model: "vendor/other".into(),
    });
    cfg.seats.insert("member:other".into(), CliKind::Muse);
    let (s, _) = shared_fixture(cfg, t.path());
    let error = s
        .quote_members("all problems")
        .await
        .err()
        .expect("seat failure");
    let QuoteErr::Seat(problems) = error else {
        panic!("expected every seat problem");
    };
    assert_eq!(problems.len(), 2);
    assert_eq!(problems[0].seat, "member:fake");
    assert_eq!(problems[0].outcome, CliOutcome::NotAdmitted);
    assert_eq!(problems[1].seat, "member:other");
    assert_eq!(problems[1].outcome, CliOutcome::Unconfirmed);
    assert!(!t.path().join("fixture/spawns").exists());
}

#[tokio::test]
async fn muse_cap_screen_names_count_and_reset_once_without_internal_attempt_prefix() {
    use crate::app::{App, Look, Msg};
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let mut cfg = config(t.path(), &server.base_url, "muse-success");
    let pin = cfg.cli.pins.remove(&CliKind::Codex).unwrap();
    cfg.cli.pins.insert(CliKind::Muse, pin);
    cfg.seats.insert("member:fake".into(), CliKind::Muse);
    cfg.cli.daily_max_calls = 0;
    let home = PathBuf::from(&cfg.cli.fake_env["HOME"]);
    std::fs::create_dir_all(home.join(".config/muse")).unwrap();
    std::fs::write(
        home.join(".config/muse/auth.json"),
        r#"{"providers":{"meta":{"mechanism":"oauth"}}}"#,
    )
    .unwrap();
    let members = cfg.members.clone();
    let (cmd, mut rx) = spawn(
        cfg,
        t.path().into(),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
    )
    .unwrap();
    let mut app = App::new(Look::plain(), members, cmd.clone());
    cmd.send(Cmd::Submit("cap".into())).unwrap();
    loop {
        let ev = event(&mut rx).await;
        let quoted = matches!(ev, Ev::Quote { .. });
        app.update(Msg::Engine(ev));
        if quoted {
            break;
        }
    }
    cmd.send(Cmd::Approve).unwrap();
    loop {
        let ev = event(&mut rx).await;
        let issue = matches!(ev, Ev::SeatIssue { .. });
        app.update(Msg::Engine(ev));
        if issue {
            break;
        }
    }
    let text = screen_text(&mut app);
    assert_eq!(text.matches("CLI calls turned off").count(), 1, "{text}");
    assert!(
        text.contains("CLI calls are turned off (SQUAD_CLI_DAILY_MAX_CALLS=0)"),
        "{text}"
    );
    assert!(!text.contains("cli:muse attempt"), "{text}");
    assert!(!t.path().join("fixture/spawns").exists());
    assert!(server.chat_bodies().is_empty());
}

fn phase3_config(t: &std::path::Path, base: &str, mode: &str) -> Config {
    let mut cfg = config(t, base, mode);
    cfg.leader = "vendor/own".into();
    cfg.members.push(Member {
        nick: "peer".into(),
        model: "vendor/peer".into(),
    });
    cfg.seats.insert("member:peer".into(), CliKind::Codex);
    cfg.seats.insert("leader".into(), CliKind::Codex);
    cfg
}
#[tokio::test]
async fn phase3_combine_uses_framed_cli_parser_and_no_paid_request() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let cfg = phase3_config(t.path(), &server.base_url, "success");
    let answer = format!(
        "# Analysis\nThe two plans agree.\n# Master PRD\n{}\n# Audit\nComplete.",
        support::full_prd("Ultimate", 200)
    );
    std::fs::write(t.path().join("fixture/answer"), answer).unwrap();
    let (s, mut rx) = shared_fixture(cfg, t.path());
    let (quote, prepared) = s
        .quote_combine(
            "idea",
            vec![("a".into(), "plan a".into()), ("b".into(), "plan b".into())],
            false,
        )
        .await
        .unwrap();
    assert_eq!(quote.total(), 0);
    assert!(quote.lines.is_empty());
    let folder = OutputDir::create(t.path(), "combine").unwrap();
    *s.run_folder.lock().unwrap() = Some(folder.path.clone());
    let (_, _, writers) = s.quote_members("idea").await.unwrap();
    for writer in writers.runs {
        s.call_flagged(
            &writer.plan,
            Some(s.system_for()),
            s.member_user("idea"),
            None,
            None,
            |_| {},
        )
        .await
        .unwrap();
    }

    let (tx, mut done) = unbounded_channel();
    s.run_combine(prepared, folder.clone(), "idea".into(), tx)
        .await;
    let prd = done.recv().await.unwrap();
    assert!(prd.contains("## 13.") && !prd.contains("# Analysis"));
    assert!(folder.combine_analysis_file().exists());
    assert!(server.chat_bodies().is_empty());
    let mut finished = false;
    while let Ok(ev) = rx.try_recv() {
        if matches!(ev, Ev::Combine(CombineEv::Done { .. })) {
            finished = true;
        }
    }
    assert!(finished);
    let record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.costs_file()).unwrap()).unwrap();
    assert_eq!(record["cliCalls"], 3);
    assert_eq!(record["turns"][0]["framing"], "valid");
    let seats: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.path.join("cli-seats.json")).unwrap())
            .unwrap();
    assert_eq!(seats.as_array().unwrap().len(), 3);
    for seat in seats.as_array().unwrap() {
        assert_eq!(seat["flags_ok"], true);
        assert_eq!(seat["auth"], "plan");
        assert_eq!(seat.as_object().unwrap().len(), 7);
        assert_eq!(seat["effort"], "low");
        assert!(
            seat.get("kind").is_some()
                && seat.get("version").is_some()
                && seat.get("model").is_some()
        );
    }
    for name in ["member:fake", "member:peer", "leader"] {
        assert!(seats.as_array().unwrap().iter().any(|s| s["seat"] == name));
    }
    let text = record.to_string();
    assert!(
        !text.contains("prompt.md")
            && !text.contains("synthetic-key")
            && !text.contains(t.path().to_str().unwrap())
    );
}
#[tokio::test]
async fn phase4_claude_leader_combine_routes_through_fake_claude_seat() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let mut cfg = phase3_config(t.path(), &server.base_url, "claude-success");
    cfg.seats
        .values_mut()
        .for_each(|kind| *kind = CliKind::Claude);
    let pin = cfg.cli.pins.remove(&CliKind::Codex).unwrap();
    cfg.cli.pins.insert(CliKind::Claude, pin);
    let (_, parsed) = crate::cli_seats::configure::parse(
        &std::collections::BTreeMap::from([(
            "SQUAD_CLI_CLAUDE_MAX_PROMPT_TOKENS".into(),
            "1000000".into(),
        )]),
        &[],
        crate::cli_seats::configure::LaunchLimits::default(),
    )
    .unwrap();
    assert_eq!(
        parsed.token_limits[&CliKind::Claude],
        CliKind::Claude.prompt_token_limit()
    );
    cfg.cli.token_limits = parsed.token_limits;
    cfg.cli.fake_env.insert(
        "CLAUDE_CODE_OAUTH_TOKEN".into(),
        "synthetic-plan-token".into(),
    );
    let answer = format!(
        "# Analysis\nThe two plans agree.\n# Master PRD\n{}\n# Audit\nComplete.",
        support::full_prd("Ultimate", 200)
    );
    std::fs::write(t.path().join("fixture/answer"), answer).unwrap();
    let (s, mut rx) = shared_fixture(cfg, t.path());
    let (quote, prepared) = s
        .quote_combine(
            "idea",
            vec![("a".into(), "plan a".into()), ("b".into(), "plan b".into())],
            false,
        )
        .await
        .unwrap();
    assert_eq!(quote.total(), 0);
    assert!(quote.lines.is_empty());
    let folder = OutputDir::create(t.path(), "combine").unwrap();
    *s.run_folder.lock().unwrap() = Some(folder.path.clone());
    let (_, _, writers) = s.quote_members("idea").await.unwrap();
    for writer in writers.runs {
        s.call_flagged(
            &writer.plan,
            Some(s.system_for()),
            s.member_user("idea"),
            None,
            None,
            |_| {},
        )
        .await
        .unwrap();
    }

    let (tx, mut done) = unbounded_channel();
    s.run_combine(prepared, folder.clone(), "idea".into(), tx)
        .await;
    let prd = done.recv().await.unwrap();
    assert!(prd.contains("## 13.") && !prd.contains("# Analysis"));
    assert!(folder.combine_analysis_file().exists());
    assert!(server.chat_bodies().is_empty());
    let mut finished = false;
    while let Ok(ev) = rx.try_recv() {
        if matches!(ev, Ev::Combine(CombineEv::Done { .. })) {
            finished = true;
        }
    }
    assert!(finished);
    let record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.costs_file()).unwrap()).unwrap();
    assert_eq!(record["cliCalls"], 3);
    assert_eq!(record["turns"][0]["framing"], "valid");
    let seats: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.path.join("cli-seats.json")).unwrap())
            .unwrap();
    assert_eq!(seats.as_array().unwrap().len(), 3);
    for seat in seats.as_array().unwrap() {
        assert_eq!(seat["flags_ok"], true);
        assert_eq!(seat["auth"], "plan");
        assert_eq!(seat.as_object().unwrap().len(), 7);
        assert_eq!(seat["effort"], "low");
        assert!(
            seat.get("kind").is_some()
                && seat.get("version").is_some()
                && seat.get("model").is_some()
        );
    }
    for name in ["member:fake", "member:peer", "leader"] {
        assert!(seats.as_array().unwrap().iter().any(|s| s["seat"] == name));
    }
    fn scan(path: &std::path::Path) {
        for entry in std::fs::read_dir(path).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                scan(&path);
            } else {
                assert!(
                    !String::from_utf8_lossy(&std::fs::read(&path).unwrap())
                        .contains("synthetic-plan-token"),
                    "token leaked to {}",
                    path.display()
                );
            }
        }
    }
    scan(&folder.path);
    let text = record.to_string();
    assert!(
        !text.contains("prompt.md")
            && !text.contains("synthetic-key")
            && !text.contains(t.path().to_str().unwrap())
    );
}
#[tokio::test]
async fn phase3_leader_failure_and_policy_bound_use_own_model() {
    for policy in [
        FailurePolicy::Ask,
        FailurePolicy::Fail,
        FailurePolicy::OpenRouter,
        FailurePolicy::Fallbacks,
    ] {
        let t = workspace::test_dir();
        let server = support::OfflineServer::start(&[
            "vendor/own",
            "vendor/peer",
            "vendor/repair",
            "vendor/fallback",
        ])
        .await;
        let mut cfg = phase3_config(t.path(), &server.base_url, "quota");
        cfg.cli.on_failure = policy;
        let (s, mut events) = shared_fixture(cfg, t.path());
        let (q, prepared) = s
            .quote_combine(
                "idea",
                vec![("a".into(), "a".into()), ("b".into(), "b".into())],
                false,
            )
            .await
            .unwrap();
        let info = s.catalog().await.unwrap();
        let expected = s
            .plan_with(
                info.priced("vendor/own").unwrap(),
                prepared.user.chars().count() + s.system_for().chars().count(),
                COMBINE_MAX_OUTPUT_TOKENS,
                money::LEADER_EFFORT,
            )
            .unwrap()
            .max_micros
            * 3;
        let paid = matches!(policy, FailurePolicy::OpenRouter | FailurePolicy::Fallbacks);
        assert_eq!(
            q.extra.as_ref().map_or(0, |l| l.micros),
            if paid { expected } else { 0 }
        );
        let folder = OutputDir::create(t.path(), "policy").unwrap();
        let (tx, _rx) = unbounded_channel();
        s.run_combine(prepared, folder, "idea".into(), tx).await;
        let bodies = server.chat_bodies();
        assert_eq!(bodies.len(), usize::from(paid));
        if paid {
            assert_eq!(bodies[0]["model"], "vendor/own");
        } else {
            assert!(
                std::iter::from_fn(|| events.try_recv().ok()).any(|ev| match ev {
                    Ev::SeatIssue {
                        kind: Kind::Combine,
                        problems,
                    } => {
                        let opts = problems[0].stage_options(Kind::Combine, false);
                        assert!(!opts.iter().any(|s| s.contains("Leave")));
                        true
                    }
                    _ => false,
                })
            );
        }
    }
}
#[tokio::test]
async fn phase3_member_paid_policy_and_bound_are_once_per_seat() {
    for policy in [
        FailurePolicy::Ask,
        FailurePolicy::Fail,
        FailurePolicy::OpenRouter,
        FailurePolicy::Fallbacks,
    ] {
        let t = workspace::test_dir();
        let server =
            support::OfflineServer::start(&["vendor/own", "vendor/repair", "vendor/fallback"])
                .await;
        let mut cfg = config(t.path(), &server.base_url, "quota");
        cfg.cli.on_failure = policy;
        let (s, _) = shared_fixture(cfg, t.path());
        let (q, _, prepared) = s.quote_members("idea").await.unwrap();
        let catalog = s.catalog().await.unwrap();
        let plan = &prepared.runs[0].plan;
        let chars = s.system_for().chars().count() + s.member_user("idea").chars().count();
        let paid = s
            .seat_paid_steps(&catalog, plan, "vendor/own", chars)
            .unwrap();
        if !paid.is_empty() {
            let label = &q.extra.as_ref().unwrap().label;
            assert!(!label.starts_with(';') && label.contains("vendor/own"));
            if policy == FailurePolicy::Fallbacks {
                assert!(label.contains("vendor/fallback") && label.contains("each up to 3 tries"));
            }
        }

        assert_eq!(
            paid.len(),
            match policy {
                FailurePolicy::Ask | FailurePolicy::Fail => 0,
                FailurePolicy::OpenRouter => 1,
                FailurePolicy::Fallbacks => 2,
            }
        );
        let existing = s
            .extra_line(&catalog, std::slice::from_ref(plan), chars, true, true, 0)
            .map_or(0, |l| l.micros);
        assert_eq!(
            q.extra.as_ref().map_or(0, |l| l.micros) - existing,
            paid.iter().map(|p| p.plan.max_micros * 3).sum::<u64>()
        );
        let steps: Vec<_> = std::iter::once(Step {
            model: plan.model.clone(),
            plan: plan.clone(),
        })
        .chain(paid.clone())
        .collect();
        let notes = Mutex::new(Vec::new());
        let chain = s
            .run_chain(
                &steps,
                Some(s.system_for()),
                s.member_user("idea"),
                true,
                "Writer",
                |_| {},
                |_| {},
                |note| notes.lock().unwrap().push(note),
            )
            .await;
        let notes = notes.lock().unwrap();
        if let Some(next) = paid.first() {
            assert!(
                notes
                    .iter()
                    .any(|n| n.contains("fake on codex: plan quota unavailable")
                        && n.contains(&next.model)
                        && n.contains("upper bound $")),
                "{notes:?}"
            );
            for note in notes.iter() {
                assert!(!note.contains("HTTP 0"));
                assert_eq!(crate::plain::summarize(note), None);
            }
        }
        assert_eq!(server.chat_bodies().len(), usize::from(!paid.is_empty()));
        assert_eq!(chain.result.is_ok(), !paid.is_empty());
    }
}
#[tokio::test]
async fn phase3_later_attack_respects_off_and_overflow_and_unlisted_models() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let cfg = phase3_config(t.path(), &server.base_url, "overflow");
    let (cmd, mut rx) = spawn(
        cfg,
        t.path().into(),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
    )
    .unwrap();
    let folder = OutputDir::create(t.path(), "later-overflow").unwrap();
    cmd.send(Cmd::Restore(Box::new(Restore {
        idea: "idea".into(),
        dir: folder,
        plans: vec![Some("a".into()), Some("b".into())],
        ultimate: Some(support::full_prd("Ultimate", 130)),
    })))
    .unwrap();
    cmd.send(Cmd::PrepareBlow).unwrap();
    while !matches!(
        event(&mut rx).await,
        Ev::Quote {
            kind: Kind::Blow,
            ..
        }
    ) {}
    cmd.send(Cmd::Approve).unwrap();
    while !matches!(event(&mut rx).await, Ev::Rule(RuleEv::Failed { .. })) {}
    cmd.send(Cmd::Seat(SeatCommand::UseOpenRouter {
        kind: Kind::Blow,
        seat: "member:fake".into(),
    }))
    .unwrap();
    loop {
        if let Ev::SeatIssue {
            kind: Kind::Blow,
            problems,
        } = event(&mut rx).await
        {
            assert_eq!(problems.len(), 1);
            assert_eq!(problems[0].seat, "member:peer");
            assert_eq!(problems[0].outcome, CliOutcome::TooBig);
            break;
        }
    }
    assert_eq!(
        std::fs::read_to_string(t.path().join("fixture/spawns"))
            .unwrap()
            .lines()
            .count(),
        2
    );
    assert!(server.chat_bodies().is_empty());
}
#[tokio::test]
async fn phase3_fully_routed_later_estimate_is_zero_with_nonzero_counterfactual() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let cfg = phase3_config(t.path(), &server.base_url, "success");
    let (s, _) = shared_fixture(cfg, t.path());
    // Synthetic admission is deliberately large enough for the upper-bound stand-ins.
    s.seats
        .write()
        .unwrap()
        .settings
        .token_limits
        .insert(CliKind::Codex, 10_000_000);
    s.seats.write().unwrap().settings.max_prompt_bytes = 32 * 1024 * 1024;
    assert_eq!(s.typical_later(true, 0).await, 0);
    assert_eq!(money::input_tokens(8808), 3000);
    let baseline = s.baseline_later(true).await.unwrap();
    let catalog = s.catalog().await.unwrap();
    let own = catalog.priced("vendor/own").unwrap();
    let peer = catalog.priced("vendor/peer").unwrap();
    let expected = money::usd_up(
        money::typical_call_usd(own, 3000 + 2 * 4600, 0, true, 11500)
            + money::typical_call_usd(own, 3000 + 7800, 0, true, 3000)
            + money::typical_call_usd(peer, 3000 + 7800, 0, true, 3000)
            + money::typical_call_usd(own, 3000 + 7800 + 2 * 3000, 0, true, 11300),
    );
    assert_eq!(baseline, expected);
    assert!(baseline > 0);
    let (combine, blow, _) = s.estimate_rest("idea", true, false).await.unwrap();
    assert_eq!((combine, blow), (0, 0));
    s.swaps
        .lock()
        .unwrap()
        .insert("vendor/own".into(), "unlisted/model".into());
    assert_eq!(s.baseline_later(true).await, None);
}
#[tokio::test]
async fn phase3_bad_framing_recorded_without_paid_repair() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let cfg = phase3_config(t.path(), &server.base_url, "protocol");
    let (s, _) = shared_fixture(cfg, t.path());
    let folder = OutputDir::create(t.path(), "framing").unwrap();
    *s.run_folder.lock().unwrap() = Some(folder.path.clone());
    let (_, prepared) = s
        .quote_combine(
            "idea",
            vec![("a".into(), "a".into()), ("b".into(), "b".into())],
            false,
        )
        .await
        .unwrap();
    let (tx, _rx) = unbounded_channel();
    s.run_combine(prepared, folder.clone(), "idea".into(), tx)
        .await;
    let record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.costs_file()).unwrap()).unwrap();
    assert_eq!(record["cliCalls"], 1);
    assert_eq!(record["turns"][0]["framing"], "invalid");
    assert!(server.chat_bodies().is_empty());
}
#[tokio::test]
async fn phase3_blow_saves_cli_findings_v2_and_preserves_shortening_guard() {
    for short in [false, true] {
        let t = workspace::test_dir();
        let server =
            support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
        let cfg = phase3_config(t.path(), &server.base_url, "success");
        let ultimate = support::full_prd("Ultimate", 2600);
        let attack = "### D1. Clarify scope\n- Type: CLARIFY\n- Section: 3\n- Quote: \"Ultimate section 3 body.\"\n- Problem: The scope omits the offline invariant.\n- Fix: state that no networking is allowed.\n";
        std::fs::write(t.path().join("fixture/attack-answer"), attack).unwrap();
        let change = if short {
            "tiny".into()
        } else {
            format!(
                "The scope is entirely offline. {}",
                "Keep all acceptance criteria. ".repeat(80)
            )
        };
        let changed = if short {
            support::NAMES
                .iter()
                .enumerate()
                .map(|(i, n)| format!("## {}. {n}\ntiny\n", i + 1))
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            format!("## 3. Scope\n{change}")
        };
        let ruling = format!(
            "# Rulings\n| ID | Verdict | Reason |\n|---|---|---|\n| A-D1 | ACCEPT | clarify offline |\n| B-D1 | MERGE A-D1 | duplicate |\n# Changed sections\n{changed}"
        );
        std::fs::write(t.path().join("fixture/ruling-answer"), ruling).unwrap();
        let (s, mut rx) = shared_fixture(cfg, t.path());
        let (quote, _, pending) = s.quote_blow("idea", &ultimate, false).await.unwrap();
        assert_eq!(quote.total(), 0);
        let folder = OutputDir::create(t.path(), "blow").unwrap();
        folder.save(&folder.ultimate_file(), &ultimate).unwrap();
        s.run_blow(pending, folder.clone()).await;
        let result = std::iter::from_fn(|| rx.try_recv().ok())
            .find_map(|e| match e {
                Ev::Rule(RuleEv::Done { v2, kept_v1, .. }) => Some((v2, kept_v1)),
                _ => None,
            })
            .expect("ruling completed");
        assert_eq!(result.0.is_some(), !short, "{result:?}");
        assert_eq!(result.1.is_some(), short);
        assert!(folder.blow_file().exists());
        assert_eq!(
            std::fs::read_to_string(folder.ultimate_file())
                .unwrap()
                .trim(),
            ultimate.trim()
        );
        assert!(server.chat_bodies().is_empty());
        assert_eq!(
            std::fs::read_to_string(t.path().join("fixture/spawns"))
                .unwrap()
                .lines()
                .count(),
            3
        );
    }
}
#[tokio::test]
async fn phase3_failed_attackers_are_unanswered_without_seat_issue_or_ruling() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let cfg = phase3_config(t.path(), &server.base_url, "quota");
    let (s, mut rx) = shared_fixture(cfg, t.path());
    let (_, _, pending) = s.quote_blow("idea", "Ultimate", false).await.unwrap();
    let folder = OutputDir::create(t.path(), "unanswered").unwrap();
    s.run_blow(pending, folder.clone()).await;
    let events: Vec<_> = std::iter::from_fn(|| rx.try_recv().ok()).collect();
    assert!(!events.iter().any(|e| matches!(e, Ev::SeatIssue { .. })));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Ev::Rule(RuleEv::Failed { .. })))
    );
    let findings = std::fs::read_to_string(folder.blow_file()).unwrap();
    assert!(
        findings.contains("fake")
            && findings.contains("peer")
            && findings.contains("did not answer"),
        "{findings}"
    );
    assert!(server.chat_bodies().is_empty());
}
#[test]
fn phase3_run_record_roundtrip_preserves_old_json_and_new_measurements() {
    let t = workspace::test_dir();
    let costs = crate::files::RunCosts::default();
    crate::files::write_costs(t.path(), &costs);
    let original = std::fs::read(t.path().join("run.json")).unwrap();
    crate::files::write_costs(t.path(), &costs);
    assert_eq!(std::fs::read(t.path().join("run.json")).unwrap(), original);
    assert!(!String::from_utf8(original).unwrap().contains("cliCalls"));
    crate::files::update_cli_record(t.path(), |r| {
        r.cli_calls = 3;
        r.seat_fallbacks = 1;
        r.counterfactual_typical_micros = Some(12345);
    });
    crate::files::write_costs(
        t.path(),
        &crate::files::RunCosts {
            total_micros: 321,
            ..Default::default()
        },
    );
    let record: crate::files::RunCosts =
        serde_json::from_slice(&std::fs::read(t.path().join("run.json")).unwrap()).unwrap();
    let cli = record.cli.unwrap();
    assert_eq!(
        (cli.cli_calls, cli.seat_fallbacks, cli.openrouter_micros),
        (3, 1, 321)
    );
    assert_eq!(cli.counterfactual_typical_micros, Some(12345));
}
#[tokio::test]
async fn phase3_approved_policy_survives_reload_without_gaining_permission() {
    for policy in [FailurePolicy::Ask, FailurePolicy::OpenRouter] {
        let t = workspace::test_dir();
        let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
        let mut cfg = config(t.path(), &server.base_url, "quota");
        cfg.cli.on_failure = policy;
        let (s, _) = shared_fixture(cfg, t.path());
        let (_, _, prepared) = s.quote_members("idea").await.unwrap();
        s.seats.write().unwrap().settings.on_failure = if policy == FailurePolicy::Ask {
            FailurePolicy::OpenRouter
        } else {
            FailurePolicy::Ask
        };
        let folder = OutputDir::create(t.path(), "frozen-policy").unwrap();
        let (tx, _rx) = unbounded_channel();
        s.run_member(
            prepared.runs.into_iter().next().unwrap(),
            "system".into(),
            "user".into(),
            folder,
            tx,
            "Writer",
        )
        .await;
        assert_eq!(
            server.chat_bodies().len(),
            usize::from(policy == FailurePolicy::OpenRouter)
        );
    }
}
#[tokio::test]
async fn phase3_complete_ruling_input_rechecked_before_spawn() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let mut cfg = phase3_config(t.path(), &server.base_url, "success");
    cfg.cli.token_limits.insert(CliKind::Codex, 20_000);
    let ultimate = support::full_prd("Ultimate", 130);
    let attack = format!(
        "### D1. Scope\n- Type: CLARIFY\n- Section: 3\n- Quote: \"Ultimate section 3 body.\"\n- Problem: {}\n- Fix: define offline\n",
        "word ".repeat(6000)
    );
    std::fs::write(t.path().join("fixture/attack-answer"), attack).unwrap();
    std::fs::write(t.path().join("fixture/ruling-answer"), "must never run").unwrap();
    let (s, mut rx) = shared_fixture(cfg, t.path());
    let (_, _, pending) = s.quote_blow("idea", &ultimate, false).await.unwrap();
    let folder = OutputDir::create(t.path(), "ruling-fit").unwrap();
    *s.run_folder.lock().unwrap() = Some(folder.path.clone());
    s.run_blow(pending, folder.clone()).await;
    let events: Vec<_> = std::iter::from_fn(|| rx.try_recv().ok()).collect();
    assert!(events.iter().any(|e| matches!(e, Ev::SeatIssue { kind: Kind::Blow, problems } if problems[0].outcome == CliOutcome::TooBig && problems[0].during_run)));
    assert_eq!(
        std::fs::read_to_string(t.path().join("fixture/spawns"))
            .unwrap()
            .lines()
            .count(),
        2
    );
    assert!(server.chat_bodies().is_empty());
    let record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.costs_file()).unwrap()).unwrap();
    assert_eq!(record["cliCalls"], 2);
    let refused = record["turns"].as_array().unwrap().last().unwrap();
    assert_eq!(refused["framing"], "not_checked");
    assert_eq!(refused["outcome"], "prompt exceeds CLI limits");
    assert_eq!(refused["dispatched"], false);
}
#[tokio::test]
async fn phase3_leader_recovery_reprices_the_combine_in_the_engine_loop() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let mut cfg = phase3_config(t.path(), &server.base_url, "success");
    cfg.cli.pins.clear();
    let folder = OutputDir::create(t.path(), "recovery").unwrap();
    let (cmd, mut rx) = spawn(
        cfg,
        t.path().into(),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
    )
    .unwrap();
    cmd.send(Cmd::Restore(Box::new(Restore {
        idea: "idea".into(),
        dir: folder,
        plans: vec![Some("a".into()), Some("b".into())],
        ultimate: None,
    })))
    .unwrap();
    cmd.send(Cmd::PrepareCombine).unwrap();
    loop {
        if let Ev::SeatIssue { kind, problems } = event(&mut rx).await {
            assert_eq!(kind, Kind::Combine);
            assert_eq!(problems[0].seat, "leader");
            break;
        }
    }
    cmd.send(Cmd::Seat(SeatCommand::UseOpenRouter {
        kind: Kind::Combine,
        seat: "leader".into(),
    }))
    .unwrap();
    loop {
        if let Ev::Quote { kind, quote, .. } = event(&mut rx).await {
            assert_eq!(kind, Kind::Combine);
            assert_eq!(quote.lines[0].model, "vendor/own");
            assert!(quote.total() > 0);
            break;
        }
    }
    assert!(server.chat_bodies().is_empty());
}
#[tokio::test]
async fn phase3_run_estimates_accumulate_approved_stages_only() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let cfg = phase3_config(t.path(), &server.base_url, "success");
    let (s, _) = shared_fixture(cfg, t.path());
    s.quote_members("idea").await.unwrap();
    let folder = OutputDir::create(t.path(), "approved-estimates").unwrap();
    s.approve_seat_estimate(Kind::Members, &folder.path);
    let read = || {
        serde_json::from_slice::<crate::files::RunCosts>(
            &std::fs::read(folder.costs_file()).unwrap(),
        )
        .unwrap()
        .cli
        .unwrap()
    };
    let first = read();
    let writer = first.counterfactual_typical_micros.unwrap();
    assert_eq!(first.stage_estimates.len(), 1);
    s.quote_combine(
        "idea",
        vec![("a".into(), "a".into()), ("b".into(), "b".into())],
        false,
    )
    .await
    .unwrap();
    assert_eq!(read(), first, "a quote is not approval");
    s.approve_seat_estimate(Kind::Combine, &folder.path);
    let combined = read();
    assert_eq!(combined.stage_estimates.len(), 2);
    assert!(combined.counterfactual_typical_micros.unwrap() > writer);
    assert_eq!(combined.estimated_saving_pct, Some(100));
    // A combine retry is approved again, without inventing a second saved deliverable.
    s.approve_seat_estimate(Kind::Combine, &folder.path);
    assert_eq!(read(), combined);
    s.quote_blow("idea", "Ultimate", false).await.unwrap();
    assert_eq!(
        read(),
        combined,
        "declined Blow quote must not change run measurements"
    );
    assert!(server.chat_bodies().is_empty());
}
#[test]
fn phase3_run_counterfactual_keeps_unknowns_and_uses_weighted_savings() {
    use crate::cli_seats::record::{RunRecord, StageEstimate};
    let mut run = RunRecord::default();
    run.approve_estimate(StageEstimate {
        stage: "members".into(),
        counterfactual: Some(10_000),
        openrouter_typical: 2_000,
    });
    run.approve_estimate(StageEstimate {
        stage: "combine".into(),
        counterfactual: Some(20_000),
        openrouter_typical: 3_000,
    });
    assert_eq!(run.counterfactual_typical_micros, Some(30_000));
    assert_eq!(run.estimated_saving_pct, Some(83));
    run.approve_estimate(StageEstimate {
        stage: "blow".into(),
        counterfactual: None,
        openrouter_typical: 0,
    });
    assert_eq!(run.counterfactual_typical_micros, None);
    assert_eq!(run.estimated_saving_pct, None);
}
#[tokio::test]
async fn phase3_estimate_refusal_names_the_seat_and_available_action() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let mut cfg = phase3_config(t.path(), &server.base_url, "success");
    cfg.cli.pins.clear();
    let (s, _) = shared_fixture(cfg, t.path());
    let message = s.estimate_rest("idea", true, false).await.unwrap_err();
    let QuoteErr::Seat(problems) = message else {
        panic!("expected typed seat problems")
    };
    assert_eq!(problems[0].who, "Squad Leader");
    assert_eq!(problems[0].outcome, CliOutcome::Unconfirmed);
    assert!(server.chat_bodies().is_empty());
    assert!(!t.path().join("fixture/spawns").exists());
}
#[tokio::test]
async fn phase3_requested_unpriced_paid_fallback_refuses_before_any_dispatch() {
    for policy in [FailurePolicy::OpenRouter, FailurePolicy::Fallbacks] {
        let t = workspace::test_dir();
        let server = support::OfflineServer::start(if policy == FailurePolicy::OpenRouter {
            &["vendor/repair"]
        } else {
            &["vendor/own", "vendor/repair"]
        })
        .await;
        let mut cfg = config(t.path(), &server.base_url, "success");
        cfg.cli.on_failure = policy;
        let (s, _) = shared_fixture(cfg, t.path());
        assert!(
            matches!(s.quote_members("idea").await, Err(QuoteErr::Msg(message)) if message.contains("fallback you asked for cannot be priced") && message.contains("nothing was sent"))
        );
        assert!(server.chat_bodies().is_empty());
        assert!(!t.path().join("fixture/spawns").exists());
    }
}
#[tokio::test]
async fn phase3_retry_and_blow_quotes_hold_routed_paid_bounds_once() {
    for policy in [FailurePolicy::OpenRouter, FailurePolicy::Fallbacks] {
        let t = workspace::test_dir();
        let server = support::OfflineServer::start(&[
            "vendor/own",
            "vendor/peer",
            "vendor/repair",
            "vendor/fallback",
        ])
        .await;
        let mut cfg = phase3_config(t.path(), &server.base_url, "success");
        cfg.cli.on_failure = policy;
        let mut all_or = cfg.clone();
        all_or.seats.clear();
        if policy == FailurePolicy::OpenRouter {
            all_or.fallback_models.clear();
        }
        let (api, _) = shared_fixture(all_or, t.path());
        let (expected_blow, _, _) = api.quote_blow("idea", "Ultimate", false).await.unwrap();
        let mut ask = cfg.clone();
        ask.cli.on_failure = FailurePolicy::Ask;
        let (ask, _) = shared_fixture(ask, t.path());
        let (ask_retry, _) = ask.quote_retry(0, "idea", true).await.unwrap();
        let (s, _) = shared_fixture(cfg, t.path());
        let (blow, _, _) = s.quote_blow("idea", "Ultimate", false).await.unwrap();
        assert!(blow.lines.is_empty());
        assert_eq!(
            blow.total(),
            expected_blow.total(),
            "same approved paid worst case as the equivalent API chain"
        );
        let (retry, _) = s.quote_retry(0, "idea", true).await.unwrap();
        let catalog = s.catalog().await.unwrap();
        let chars = s.system_for().chars().count() + s.member_user("idea").chars().count();
        let mut expected = s
            .plan_member(catalog.priced("vendor/own").unwrap(), chars)
            .unwrap()
            .max_micros
            * 3;
        if policy == FailurePolicy::Fallbacks {
            expected += s
                .plan_member(catalog.priced("vendor/fallback").unwrap(), chars)
                .unwrap()
                .max_micros
                * 3;
        }
        // The paid cover also prices the OpenRouter repair; "ask" leaves it to the plan.
        let repair_chars = openrouter::MAX_OUTPUT_TOKENS as usize * PRD_CHARS_PER_TOKEN + 4000;
        for model in ["vendor/repair", "vendor/fallback"] {
            expected += money::plan_call(catalog.priced(model).unwrap(), repair_chars)
                .unwrap()
                .max_micros
                * 3;
        }
        assert_eq!(retry.total() - ask_retry.total(), expected);
        assert!(server.chat_bodies().is_empty());
        assert!(!t.path().join("fixture/spawns").exists());
    }
}

#[tokio::test]
async fn phase3_late_check_remembers_provider_overflow_below_token_limit() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let cfg = phase3_config(t.path(), &server.base_url, "overflow");
    let (s, _) = shared_fixture(cfg, t.path());
    let (_, _, pending) = s.quote_blow("idea", "Ultimate", false).await.unwrap();
    let findings = format!(
        "### D1. Scope\n- Quote: \"Ultimate section 3 body.\"\n- Problem: {}\n- Fix: define offline\n",
        "finding ".repeat(1000)
    );
    let user = prompts::ruling_user_message_for(Mode::Plan, "idea", "Ultimate", &[&findings]);
    let system = s.system_for();
    let plan = pending.leader;
    let size = s.seat_size(CliKind::Codex, &system, &user, plan.max_tokens);
    assert!(size.est_tokens < size.limit_tokens);
    let step = Step {
        model: plan.model.clone(),
        plan,
    };
    let first = s
        .run_chain(
            std::slice::from_ref(&step),
            Some(system.clone()),
            user.clone(),
            true,
            "ruling",
            |_| {},
            |_| {},
            |_| {},
        )
        .await;
    assert_eq!(first.cli, Some(CliOutcome::Overflow));
    // The next Blow quote's small known-input check fits, but the complete prompt is remembered.
    s.quote_blow("idea", "Ultimate", false).await.unwrap();
    let second = s
        .run_chain(
            &[step],
            Some(system),
            user,
            true,
            "ruling",
            |_| {},
            |_| {},
            |_| {},
        )
        .await;
    assert_eq!(second.cli, Some(CliOutcome::TooBig));
    assert_eq!(
        std::fs::read_to_string(t.path().join("fixture/spawns"))
            .unwrap()
            .lines()
            .count(),
        1
    );
}
#[tokio::test]
async fn phase3_fallback_count_requires_hold_and_dispatch() {
    for case in ["refused", "skipped", "dispatched"] {
        let skip_call = case == "skipped";
        let t = workspace::test_dir();
        let server =
            support::OfflineServer::start(&["vendor/own", "vendor/repair", "vendor/fallback"])
                .await;
        let mut cfg = config(t.path(), &server.base_url, "quota");
        cfg.cli.on_failure = FailurePolicy::OpenRouter;
        if case == "refused" {
            cfg.daily_max_usd = 0.;
        }
        let (s, _) = shared_fixture(cfg, t.path());
        let (_, _, prepared) = s.quote_members("idea").await.unwrap();
        let plan = &prepared.runs[0].plan;
        let catalog = s.catalog().await.unwrap();
        let mut steps = vec![Step {
            model: plan.model.clone(),
            plan: plan.clone(),
        }];
        steps.extend(
            s.seat_paid_steps(&catalog, plan, "vendor/own", 100)
                .unwrap(),
        );
        let folder = OutputDir::create(t.path(), "fallback-count").unwrap();
        *s.run_folder.lock().unwrap() = Some(folder.path.clone());
        files::write_costs(
            &folder.path,
            &files::RunCosts {
                cli: Some(Default::default()),
                ..Default::default()
            },
        );
        let (skip_tx, skip_rx) = watch::channel(false);
        let _ = s
            .run_chain_skippable(
                &steps,
                Some(s.system_for()),
                s.member_user("idea"),
                true,
                "writer",
                |_| {},
                |a| {
                    if skip_call && a.step == 1 {
                        skip_tx.send(true).unwrap();
                    }
                },
                |_| {},
                Some(skip_rx),
            )
            .await;
        let costs: files::RunCosts =
            serde_json::from_slice(&std::fs::read(folder.costs_file()).unwrap()).unwrap();
        let expected = u64::from(case == "dispatched");
        assert_eq!(costs.cli.unwrap().seat_fallbacks, expected, "{case}");
        assert_eq!(server.chat_bodies().len() as u64, expected, "{case}");
    }
}
#[tokio::test]
async fn phase3_cancelled_cli_turn_is_explicitly_recorded() {
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let cfg = config(t.path(), &server.base_url, "hang");
    let (s, _) = shared_fixture(cfg, t.path());
    let (_, _, prepared) = s.quote_members("idea").await.unwrap();
    let folder = OutputDir::create(t.path(), "cancel-record").unwrap();
    *s.run_folder.lock().unwrap() = Some(folder.path.clone());
    let step = Step {
        model: prepared.runs[0].plan.model.clone(),
        plan: prepared.runs[0].plan.clone(),
    };
    let steps = [step];
    let (skip_tx, skip_rx) = watch::channel(false);
    let work = s.run_chain_skippable(
        &steps,
        Some(s.system_for()),
        s.member_user("idea"),
        true,
        "writer",
        |_| {},
        |_| {},
        |_| {},
        Some(skip_rx),
    );
    tokio::pin!(work);
    tokio::select! { _ = &mut work => panic!("call did not wait"), () = async { while !t.path().join("fixture/spawns").exists() { tokio::time::sleep(Duration::from_millis(10)).await; } } => {} }
    skip_tx.send(true).unwrap();
    work.await;
    tokio::time::timeout(Duration::from_secs(4), async {
        loop {
            if let Ok(bytes) = std::fs::read(folder.costs_file()) {
                let costs: files::RunCosts = serde_json::from_slice(&bytes).unwrap();
                if let Some(record) = costs.cli
                    && !record.turns.is_empty()
                {
                    assert_eq!(record.cli_calls, 1);
                    assert_eq!(record.turns[0]["outcome"], "cancelled");
                    break;
                }
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn phase3_routed_member_does_not_warm_openrouter_leader_baseline() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let mut entry = support::price_entry("vendor/own", "0.000001", "0.000004");
    entry["pricing"]["input_cache_read"] = serde_json::json!("0.0000001");
    entry["pricing"]["input_cache_write"] = serde_json::json!("0.00000125");
    server.set_listing(serde_json::json!({"data": [entry, support::price_entry("vendor/peer", "0.000001", "0.000004"), support::price_entry("vendor/repair", "0.000001", "0.000004")]}));
    let cfg = phase3_config(t.path(), &server.base_url, "success");
    let (s, _) = shared_fixture(cfg, t.path());
    let pack = Arc::new(codepack::Pack::from_saved(
        "cache-test",
        t.path(),
        "cache data ".repeat(2000),
    ));
    *s.code.lock().unwrap() = Some(Arc::new(CodeCtx {
        job: CodeJob {
            mode: Mode::Feature,
            repo: t.path().into(),
            opts: Default::default(),
            feature: "feature".into(),
            context: None,
        },
        text: pack.text.clone(),
        tokens: pack.tokens,
        est_tokens: pack.est_tokens,
        chars: pack.chars(),
        pack,
        idea: "feature".into(),
        evidence: None,
        images: Arc::new(Vec::new()),
    }));
    let catalog = s.catalog().await.unwrap();
    let (_, pending) = s
        .quote_combine(
            "idea",
            vec![("a".into(), "a".into()), ("b".into(), "b".into())],
            false,
        )
        .await
        .unwrap();
    let info = catalog.priced("vendor/own").unwrap();
    let chars = pending.user.chars().count() + s.system_for().chars().count();
    let worst = s
        .plan_with(info, chars, pending.plan.max_tokens, money::LEADER_EFFORT)
        .unwrap()
        .max_micros;
    let expected = money::usd_up(money::typical_call_usd(
        info,
        money::input_tokens(chars),
        s.ctx().unwrap().tokens,
        false,
        money::TYPICAL_COMBINE_OUT,
    ))
    .min(worst);
    let hot = money::usd_up(money::typical_call_usd(
        info,
        money::input_tokens(chars),
        s.ctx().unwrap().tokens,
        true,
        money::TYPICAL_COMBINE_OUT,
    ))
    .min(worst);
    assert!(expected > hot, "fixture must distinguish cold from warm");
    let estimate = s
        .seat_baseline
        .lock()
        .unwrap()
        .get("combine")
        .unwrap()
        .clone();
    assert_eq!(estimate.counterfactual, Some(expected));
}
#[tokio::test]
async fn phase3_leader_capacity_choice_precedes_writer_dispatch() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let mut cfg = phase3_config(t.path(), &server.base_url, "success");
    // Writer prompts fit, expected two-writer combine plus leader answer does not.
    cfg.cli.token_limits.insert(CliKind::Codex, 19_000);
    let (cmd, mut rx) = spawn(
        cfg,
        t.path().into(),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
    )
    .unwrap();
    cmd.send(Cmd::Submit("idea".into())).unwrap();
    loop {
        if let Ev::SeatIssue {
            kind: Kind::Members,
            problems,
        } = event(&mut rx).await
        {
            assert_eq!(problems[0].seat, "leader");
            assert!(
                problems[0]
                    .detail
                    .contains("OpenRouter Squad Leader upper bound: $")
            );
            let options = problems[0].stage_options(Kind::Members, false);
            assert_eq!(options.len(), 3);
            assert!(options[0].contains("recommended"));
            assert!(options[1].contains("two writers is the minimum"));
            assert_eq!(options[2], "Cancel");
            break;
        }
    }
    assert!(!t.path().join("fixture/spawns").exists());
    cmd.send(Cmd::Seat(SeatCommand::UseOpenRouter {
        kind: Kind::Members,
        seat: "leader".into(),
    }))
    .unwrap();
    while !matches!(
        event(&mut rx).await,
        Ev::Quote {
            kind: Kind::Members,
            ..
        }
    ) {}
    assert!(!t.path().join("fixture/spawns").exists());
}

#[test]
#[cfg(unix)]
fn phase3_unrouted_run_json_keeps_original_mode() {
    use std::os::unix::fs::PermissionsExt;
    // Run umask mutations in isolated test processes, never in the threaded suite.
    if let Ok(mask) = std::env::var("SQUAD_TEST_RUN_UMASK") {
        let mask = u32::from_str_radix(&mask, 8).unwrap();
        let t = workspace::test_dir();
        files::write_costs(t.path(), &files::RunCosts::default());
        let control = t.path().join("main-write");
        std::fs::write(&control, "main used std::fs::write").unwrap();
        let mode = |p| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(t.path().join("run.json")), mode(control));
        assert_eq!(mode(t.path().join("run.json")), 0o666 & !mask);
        return;
    }
    for mask in ["022", "077"] {
        assert!(
            std::process::Command::new("sh")
                .args(["-c", "umask \"$1\"; exec \"$2\" --exact engine::seats::tests::phase3_unrouted_run_json_keeps_original_mode --nocapture", "umask-test", mask])
                .arg(std::env::current_exe().unwrap())
                .env("SQUAD_TEST_RUN_UMASK", mask)
                .status()
                .unwrap()
                .success()
        );
    }
}

#[test]
fn phase3_muse_usage_retains_reported_tokens_without_inventing_cache_writes() {
    let parsed = cli_seats::events::line(cli_seats::events::EventShape::MuseJson, r#"{"schema_version":1,"payload_schema_version":1,"payload_type":"run.usage","payload":{"models":[{"input_tokens":100963,"output_tokens":4039,"cached_tokens":0}]}}"#).unwrap();
    let usage = parsed.usage.unwrap();
    assert_eq!(usage.prompt_tokens, Some(100963));
    assert_eq!(usage.completion_tokens, Some(4039));
    let cache = usage.cache.unwrap();
    assert_eq!(cache.read, Some(0));
    assert_eq!(cache.write, None);
}
#[tokio::test]
async fn phase3_fewer_writers_reprices_without_starting_any_writer() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let mut cfg = phase3_config(t.path(), &server.base_url, "success");
    for nick in ["third", "fourth", "fifth"] {
        cfg.members.push(Member {
            nick: nick.into(),
            model: "vendor/own".into(),
        });
        cfg.seats
            .insert(cli_seats::member_seat(nick), CliKind::Codex);
    }
    cfg.cli.token_limits.insert(CliKind::Codex, 60_000);
    let (cmd, mut rx) = spawn(
        cfg,
        t.path().into(),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
    )
    .unwrap();
    cmd.send(Cmd::Submit("idea".into())).unwrap();
    let mut choices = 0;
    loop {
        match event(&mut rx).await {
            Ev::SeatIssue {
                kind: Kind::Members,
                problems,
            } => {
                assert_eq!(problems[0].seat, "leader");
                choices += 1;
                assert!(choices <= 3);
                cmd.send(Cmd::Seat(SeatCommand::FewerWriters)).unwrap();
            }
            Ev::Quote {
                kind: Kind::Members,
                skipped,
                ..
            } => {
                assert!(choices > 0);
                assert!(!skipped.is_empty());
                break;
            }
            _ => {}
        }
    }
    assert!(!t.path().join("fixture/spawns").exists());
    assert!(server.chat_bodies().is_empty());
}

#[tokio::test]
async fn phase3_skipped_writer_is_excluded_from_later_estimates() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let mut cfg = phase3_config(t.path(), &server.base_url, "success");
    cfg.members.push(Member {
        nick: "third".into(),
        model: "vendor/own".into(),
    });
    cfg.seats.insert("member:third".into(), CliKind::Codex);
    let (s, _) = shared_fixture(cfg, t.path());
    let before = s.baseline_later(true).await.unwrap();
    s.seat_skip.lock().unwrap().insert("member:peer".into());
    let after = s.baseline_later(true).await.unwrap();
    assert!(after < before);
    assert_eq!(s.stand_ins().len(), 2);
    // An unlisted skipped model must not poison the counterfactual.
    s.swaps
        .lock()
        .unwrap()
        .insert("vendor/peer".into(), "missing/skipped".into());
    assert_eq!(s.baseline_later(true).await, Some(after));
    let (_, _, blow) = s
        .quote_blow("idea", &support::full_prd("Ultimate", 100), false)
        .await
        .unwrap();
    assert_eq!(blow.attackers.len(), 2);
    assert!(blow.attackers.iter().all(|a| a.member.nick != "peer"));
}
#[tokio::test]
async fn phase3_no_seats_unpriced_leader_error_matches_catalog_at_combine() {
    for model in ["missing/model", "vendor/unpriced"] {
        let t = workspace::test_dir();
        let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
        let mut cfg = config(t.path(), &server.base_url, "success");
        cfg.seats.clear();
        cfg.leader = model.into();
        let (s, _) = shared_fixture(cfg, t.path());
        let expected = s.catalog().await.unwrap().priced(model).unwrap_err();
        let error = s
            .quote_combine(
                "idea",
                vec![("a".into(), "one".into()), ("b".into(), "two".into())],
                false,
            )
            .await
            .err()
            .unwrap();
        assert!(matches!(error, QuoteErr::Msg(ref text) if *text == expected));
        assert!(server.chat_bodies().is_empty());
    }
}
#[tokio::test]
async fn phase3_seats_off_engine_estimate_omits_counterfactual() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let mut cfg = phase3_config(t.path(), &server.base_url, "success");
    cfg.cli.off = true;
    let (cmd, mut rx) = spawn(
        cfg,
        t.path().into(),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
    )
    .unwrap();
    cmd.send(Cmd::Submit("idea".into())).unwrap();
    while !matches!(event(&mut rx).await, Ev::Quote { .. }) {}
    cmd.send(Cmd::Estimate {
        blow: true,
        swap: false,
    })
    .unwrap();
    loop {
        if let Ev::Estimate {
            plan_counterfactual,
            ..
        } = event(&mut rx).await
        {
            assert_eq!(plan_counterfactual, None);
            break;
        }
    }
}

#[tokio::test]
async fn case_22b_writer_overflow_refuses_next_stage_attack_without_spawn() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let cfg = phase3_config(t.path(), &server.base_url, "overflow");
    let (s, _) = shared_fixture(cfg, t.path());
    let (_, _, writers) = s.quote_members("idea").await.unwrap();
    let plan = &writers.runs[0].plan;
    let chain = s
        .run_chain(
            &[Step {
                model: plan.model.clone(),
                plan: plan.clone(),
            }],
            Some(s.system_for()),
            s.member_user("idea"),
            true,
            "Writer",
            |_| {},
            |_| {},
            |_| {},
        )
        .await;
    assert_eq!(chain.cli, Some(CliOutcome::Overflow));
    // What is remembered is measured the way the next check measures, Codex's own ending included.
    let size = s.seat_size_for(
        CliKind::Codex,
        &s.system_for(),
        &s.member_user("idea"),
        plan.max_tokens,
        None,
        false,
    );
    assert_eq!(s.cli_overflowed.lock().unwrap()["member:fake"], size.bytes);
    let before = std::fs::read_to_string(t.path().join("fixture/spawns")).unwrap();
    let error = s
        .quote_blow("idea", &support::full_prd("Ultimate", 2600), false)
        .await
        .err()
        .unwrap();
    assert!(
        matches!(error, QuoteErr::Seat(ref p) if p.iter().any(|p| p.seat == "member:fake" && p.outcome == CliOutcome::TooBig))
    );
    assert_eq!(
        std::fs::read_to_string(t.path().join("fixture/spawns")).unwrap(),
        before
    );
    assert!(server.chat_bodies().is_empty());
}

#[tokio::test]
async fn phase3_default_idea_capacity_routes_before_any_writer() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let mut cfg = phase3_config(t.path(), &server.base_url, "success");
    for nick in ["third", "fourth", "fifth"] {
        cfg.members.push(Member {
            nick: nick.into(),
            model: "vendor/own".into(),
        });
        cfg.seats
            .insert(cli_seats::member_seat(nick), CliKind::Codex);
    }
    cfg.cli.token_limits.insert(CliKind::Codex, 60_000);
    let (s, _) = shared_fixture(cfg, t.path());
    let error = s.quote_members("idea").await.err().unwrap();
    let QuoteErr::Seat(problems) = error else {
        panic!("expected capacity choice");
    };
    assert_eq!(problems[0].leader_capacity_writers, Some(5));
    for (index, option) in problems[0]
        .stage_options(Kind::Members, false)
        .iter()
        .enumerate()
    {
        assert!(
            problems[0]
                .detail
                .contains(&format!("{}. {option}", index + 1))
        );
    }
    assert!(!t.path().join("fixture/spawns").exists());
    assert!(server.chat_bodies().is_empty());
}

// Exercise the admitted product kind rather than the synthetic Codex test route.
fn phase3_muse_leader_config(t: &std::path::Path, base: &str) -> Config {
    let mut cfg = phase3_config(t, base, "muse-success");
    let mut pin = cfg.cli.pins.remove(&CliKind::Codex).unwrap();
    pin.version = CliKind::Muse.admitted_versions()[0].into();
    cfg.cli
        .proven
        .insert(CliKind::Muse, cli_seats::prove::binding(&pin));
    cfg.cli.pins.insert(CliKind::Muse, pin);
    cfg.cli.fake_require_proof = true;
    cfg.seats.clear();
    cfg.seats.insert("leader".into(), CliKind::Muse);
    cfg
}

#[tokio::test]
async fn phase3_muse_capacity_estimate_matches_actual_gate_at_boundary() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let (s, _) = shared_fixture(
        phase3_muse_leader_config(t.path(), &server.base_url),
        t.path(),
    );
    let record: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../docs/benchmarks/cli-seats-p3/r3-pair-11.json"
    ))
    .unwrap();
    let words = record["arms"]["B"]["wordCounts"]["an-offline-cli-stores-one-boolean-grok.prd.md"]
        .as_u64()
        .unwrap() as usize;
    assert_eq!(words, 8_283);
    // The record stores word counts, not raw text. Use its largest writer's
    // six-char/word sample, independent of the production allowance.
    let sample = "word. ".repeat(words);
    for count in [3, 4, 5] {
        let plans = vec![sample.as_str(); count];
        let system = s.system_for();
        let user = s.leader_user("idea", &plans);
        let size = s.seat_size(CliKind::Muse, &system, &user, COMBINE_MAX_OUTPUT_TOKENS);
        let input = size.est_tokens - cli_seats::plan::MUSE_ANSWER_RESERVE;
        for cap in [size.est_tokens, size.est_tokens - 1, 60_000] {
            s.seats
                .write()
                .unwrap()
                .settings
                .token_limits
                .insert(CliKind::Muse, cap);
            let fits = cli_seats::plan::combine_fits(
                CliKind::Muse,
                input,
                size.bytes,
                cap,
                size.cap_bytes,
            );
            let actual = s
                .quote_combine(
                    "idea",
                    (0..count)
                        .map(|i| (format!("writer{i}"), sample.clone()))
                        .collect(),
                    false,
                )
                .await;
            assert_eq!(fits, actual.is_ok(), "count {count}, cap {cap}");
            if cap == 60_000 {
                assert_eq!(fits, count == 3);
            }
        }
    }
    assert!(!t.path().join("fixture/spawns").exists());
    assert!(server.chat_bodies().is_empty());
}

#[tokio::test]
async fn phase3_muse_before_writers_admits_three_and_offers_choice_for_four() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    for count in [3, 4] {
        let mut cfg = phase3_muse_leader_config(t.path(), &server.base_url);
        cfg.members = (0..count)
            .map(|i| Member {
                nick: format!("writer{i}"),
                model: "vendor/own".into(),
            })
            .collect();
        let (s, _) = shared_fixture(cfg, t.path());
        let quote = s.quote_members("idea").await;
        if count == 3 {
            quote.unwrap();
        } else {
            let Err(QuoteErr::Seat(problems)) = quote else {
                panic!("expected up-front choice");
            };
            assert_eq!(problems[0].kind, CliKind::Muse);
            assert_eq!(problems[0].leader_capacity_writers, Some(count));
            assert!(problems[0].detail.contains("Before writers"));
            let options = problems[0].stage_options(Kind::Members, false);
            assert!(options[0].starts_with("Squad Leader and ruling on OpenRouter;"));
            assert!(options[0].ends_with("(recommended)"));
            assert!(options[1].contains("fewer writers"));
            assert_eq!(options[2], "Cancel");
        }
    }
    assert!(!t.path().join("fixture/spawns").exists());
    assert!(server.chat_bodies().is_empty());
}

#[tokio::test]
async fn phase3_largest_writer_allowances_keep_measured_feature_and_review_admitted() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    for (mode, text) in [
        (
            Mode::Feature,
            include_str!("../../tests/fixtures/cli/phase3-pair-12-pack.md"),
        ),
        (
            Mode::Review,
            include_str!("../../tests/fixtures/cli/phase3-pair-13-pack.md"),
        ),
    ] {
        let mut cfg = phase3_muse_leader_config(t.path(), &server.base_url);
        cfg.members = (0..5)
            .map(|i| Member {
                nick: format!("writer{i}"),
                model: "vendor/own".into(),
            })
            .collect();
        let (s, _) = shared_fixture(cfg, t.path());
        let pack = Arc::new(codepack::Pack::from_saved("repo", t.path(), text.into()));
        *s.code.lock().unwrap() = Some(Arc::new(CodeCtx {
            job: CodeJob { mode, repo: t.path().into(), opts: Default::default(), feature: "Add a reset command to a local counter CLI; reset must set the value to zero atomically and preserve malformed input without writing. Specify errors and tests.".into(), context: None },
            text: pack.text.clone(), tokens: pack.tokens, est_tokens: pack.est_tokens, chars: pack.chars(), pack,
            idea: "feature".into(), evidence: None, images: Arc::new(Vec::new()),
        }));
        s.quote_members("feature").await.unwrap();
    }
    assert!(!t.path().join("fixture/spawns").exists());
    assert!(server.chat_bodies().is_empty());
}

#[tokio::test]
async fn phase3_upfront_admission_allows_actual_combine_for_same_estimate() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let (s, _) = shared_fixture(
        phase3_config(t.path(), &server.base_url, "success"),
        t.path(),
    );
    let sample = "x".repeat(cli_seats::plan::expected_writer_chars(s.mode()));
    let system = s.system_for();
    let user = s.leader_user("idea", &[&sample, &sample]);
    let size = s.seat_size(CliKind::Codex, &system, &user, COMBINE_MAX_OUTPUT_TOKENS);
    s.seats
        .write()
        .unwrap()
        .settings
        .token_limits
        .insert(CliKind::Codex, size.est_tokens);
    s.quote_members("idea").await.unwrap();
    s.quote_combine(
        "idea",
        vec![("a".into(), sample.clone()), ("b".into(), sample.clone())],
        false,
    )
    .await
    .unwrap();
    s.seats
        .write()
        .unwrap()
        .settings
        .token_limits
        .insert(CliKind::Codex, size.est_tokens - 1);
    assert!(matches!(
        s.quote_members("idea").await,
        Err(QuoteErr::Seat(_))
    ));
    assert!(matches!(
        s.quote_combine(
            "idea",
            vec![("a".into(), sample.clone()), ("b".into(), sample)],
            false
        )
        .await,
        Err(QuoteErr::Seat(_))
    ));
    assert!(!t.path().join("fixture/spawns").exists());
    assert!(server.chat_bodies().is_empty());
}

#[tokio::test]
async fn phase3_combine_and_ruling_fallback_quotes_name_squad_leader() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let mut cfg = phase3_config(t.path(), &server.base_url, "success");
    cfg.cli.on_failure = FailurePolicy::OpenRouter;
    let (s, _) = shared_fixture(cfg, t.path());
    let (combine, _) = s
        .quote_combine("idea", vec![("a".into(), "plan".into())], false)
        .await
        .unwrap();
    let (blow, _, _) = s
        .quote_blow("idea", &support::full_prd("Ultimate", 100), false)
        .await
        .unwrap();
    for quote in [combine, blow] {
        let label = quote.extra.unwrap().label;
        assert!(label.contains("Squad Leader's OpenRouter model"), "{label}");
        assert!(!label.contains("this seat"), "{label}");
    }
}

#[test]
fn claude_recovery_never_offers_unavailable_complete_prover() {
    for proof in [false, true] {
        for outcome in [
            CliOutcome::Unproven,
            CliOutcome::NotAdmitted,
            CliOutcome::LoggedOut,
            CliOutcome::Cancelled,
        ] {
            let problem = SeatProblem {
                leader_capacity_writers: None,
                during_run: false,
                out_of_credits: false,
                proof,
                seat: "leader".into(),
                who: "Squad Leader".into(),
                kind: CliKind::Claude,
                outcome,
                detail: String::new(),
                candidate: None,
                openrouter_model: "vendor/own".into(),
            };
            let options = problem.options(false);
            assert!(
                options
                    .iter()
                    .all(|option| !option.to_ascii_lowercase().contains("prove"))
            );
            assert!(options.iter().any(|option| option.contains("recommended")));
            assert!(options.iter().any(|option| option == "Back"));
            if !cfg!(target_os = "linux") {
                assert!(options.iter().all(|option| !option.contains("setup-token")));
            }
        }
    }
}

#[tokio::test]
#[ignore = "requires explicitly selected native Claude token and pin; 6 real invocations"]
async fn phase4_native_claude_leader_combine_with_doctor_preflight() {
    native_claude_leader_combine(true).await;
}

#[tokio::test]
#[ignore = "requires selected native Claude token and pin; 2 real invocations; run the production smoke first"]
async fn phase4_native_claude_leader_combine_after_smoke() {
    native_claude_leader_combine(false).await;
}

async fn native_claude_leader_combine(probe_health: bool) {
    use crate::cli_seats::{detect, health, run};
    let t = workspace::test_dir();
    let out = std::path::PathBuf::from(std::env::var("SQUAD_NATIVE_EVIDENCE").unwrap());
    let binary = std::path::PathBuf::from(std::env::var("SQUAD_NATIVE_CLAUDE_BIN").unwrap());
    let token = std::env::var("CLAUDE_CODE_OAUTH_TOKEN").unwrap();
    let pin = Pin {
        bin: binary.clone(),
        sha256: detect::hash(&binary).unwrap(),
        version: "2.1.346 (Claude Code)".into(),
        runtime_sha256: None,
        interp: None,
        interp_sha256: None,
    };
    let settings = crate::cli_seats::CliSettings::default();
    assert!(crate::cli_seats::prove::version_is_proven(
        CliKind::Claude,
        &pin,
        &settings
    ));
    let auth = if probe_health {
        let env = crate::config::process_env();
        let stop = tokio_util::sync::CancellationToken::new();
        let ws = Arc::new(
            workspace::Workspace::create(CliKind::Claude, "health", &env, &settings, true, &stop)
                .await
                .unwrap(),
        );
        // Live help and live plan status, each gated by doctor. The exact binary
        // digest above binds the version without spending a redundant --version call.
        let help = run::probe(
            &pin,
            &["--help"],
            &ws,
            &settings,
            &stop,
            Duration::from_secs(30),
        )
        .await
        .unwrap();
        assert!(help.status.success());
        assert!(
            health::flag_contract(CliKind::Claude, std::str::from_utf8(&help.stdout).unwrap())
                .is_empty()
        );
        let status = run::probe(
            &pin,
            &["auth", "status"],
            &ws,
            &settings,
            &stop,
            Duration::from_secs(30),
        )
        .await
        .unwrap();
        assert!(status.status.success());
        let auth = health::auth_from_status(
            CliKind::Claude,
            std::str::from_utf8(&status.stdout).unwrap(),
        );
        assert_eq!(auth, health::Auth::Plan);
        workspace::Workspace::finish_shared(ws).unwrap();
        auth
    } else {
        // The same-head production smoke already checked live help and plan auth.
        // Actual combine dispatch still performs its own doctor and token checks.
        health::Auth::Plan
    };
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let mut cfg = phase3_config(t.path(), &server.base_url, "unused");
    cfg.seats.clear();
    cfg.seats.insert("leader".into(), CliKind::Claude);
    cfg.cli = settings;
    cfg.cli.pins.insert(CliKind::Claude, pin.clone());
    cfg.cli.models.insert(CliKind::Claude, "opus".into());
    cfg.cli.timeout = Duration::from_secs(180);
    let (s, mut rx) = shared_fixture(cfg, t.path());
    s.cli_health.lock().unwrap().insert(
        CliKind::Claude,
        pin,
        Some("opus".into()),
        health::Health {
            version: "2.1.346 (Claude Code)".into(),
            flags_ok: true,
            missing_flags: vec![],
            auth,
            detail: String::new(),
            outcome: None,
        },
    );
    let idea = "A local command-line task list for one person. Store tasks locally; support add, list, complete and delete. No accounts, network or server. Keep scope small.";
    let (quote, prepared) = s
        .quote_combine(
            idea,
            vec![
                (
                    "a".into(),
                    support::full_prd("Local tasks with atomic JSON storage", 100),
                ),
                (
                    "b".into(),
                    support::full_prd("Local tasks with clear CLI recovery choices", 100),
                ),
            ],
            false,
        )
        .await
        .unwrap();
    assert_eq!(quote.total(), 0);
    let folder = OutputDir::create(t.path(), "native-combine").unwrap();
    *s.run_folder.lock().unwrap() = Some(folder.path.clone());
    let (tx, mut done) = unbounded_channel();
    s.run_combine(prepared, folder.clone(), idea.into(), tx)
        .await;
    let prd = done.recv().await.unwrap();
    assert!(prd.contains("## 13.") && !prd.contains("# Analysis"));
    assert!(folder.combine_analysis_file().exists());
    assert!(server.chat_bodies().is_empty());
    assert!(
        std::iter::from_fn(|| rx.try_recv().ok())
            .any(|ev| matches!(ev, Ev::Combine(CombineEv::Done { .. })))
    );
    let record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.costs_file()).unwrap()).unwrap();
    assert_eq!(record["cliCalls"], 1);
    assert_eq!(record["turns"][0]["framing"], "valid");
    for entry in std::fs::read_dir(&folder.path).unwrap() {
        let path = entry.unwrap().path();
        if path.is_file() {
            assert!(!String::from_utf8_lossy(&std::fs::read(path).unwrap()).contains(&token));
        }
    }
    std::fs::write(out.join("native-combine-prd.md"), &prd).unwrap();
    std::fs::write(
        out.join("native-combine-analysis.md"),
        std::fs::read(folder.combine_analysis_file()).unwrap(),
    )
    .unwrap();
    std::fs::write(out.join("native-combine.json"), serde_json::to_vec_pretty(&serde_json::json!({
        "completed":true,"model":"opus","cli_calls":1,"real_invocations":if probe_health {6} else {2},"health_probed_here":probe_health,"plan_auth":true,
        "doctor_preflights":if probe_health {3} else {1},"openrouter_requests":0,"sections":prd.lines().filter(|l| l.strip_prefix("## ").and_then(|s| s.split_once(". ")).is_some_and(|(n, _)| n.parse::<usize>().is_ok())).count(),"prd_words":prd.split_whitespace().count(),"token_scan_hits":0
    })).unwrap()).unwrap();
}

#[test]
fn claude_admitted_runtime_outcomes_keep_normal_recovery() {
    for outcome in [
        CliOutcome::Quota,
        CliOutcome::Timeout,
        CliOutcome::Protocol,
        CliOutcome::NoText,
        CliOutcome::Failed(1),
        CliOutcome::UnsafeRoot,
        CliOutcome::CallCap,
        CliOutcome::TooBig,
    ] {
        let problem = SeatProblem {
            leader_capacity_writers: None,
            during_run: true,
            out_of_credits: false,
            proof: false,
            seat: "member:a".into(),
            who: "A".into(),
            kind: CliKind::Claude,
            outcome: outcome.clone(),
            detail: String::new(),
            candidate: None,
            openrouter_model: "vendor/own".into(),
        };
        let mut normal = problem.clone();
        normal.kind = CliKind::Muse;
        if cfg!(target_os = "linux") {
            assert_eq!(problem.options(true), normal.options(true), "{outcome:?}");
        }
    }
}

#[test]
fn claude_doctor_recovery_preserves_inconclusive_reason_and_retry() {
    let t = workspace::test_dir();
    let cfg = config(t.path(), "http://localhost/", "claude-doctor-none");
    let (shared, _) = shared_fixture(cfg, t.path());
    for reason in [
        "failed",
        "timeout",
        "skipped",
        "budget exhausted",
        "spawn failure",
        "unparseable",
    ] {
        let detail = crate::cli_seats::run::doctor_error(reason).message;
        let problem = shared.seat_problem(
            "leader",
            "vendor/own",
            CliKind::Claude,
            CliOutcome::DoctorUnknown,
            &detail,
        );
        assert_eq!(problem.detail, detail);
        if cfg!(target_os = "linux") {
            assert_eq!(problem.options(false)[0], "Try again (recommended)");
            assert_eq!(problem.options(false).last().unwrap(), "Back");
        }
    }
}

#[tokio::test]
async fn gemini_attacks_are_priced_on_openrouter_while_other_cli_attacks_keep_full_depth() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let mut cfg = phase3_config(t.path(), &server.base_url, "success");
    cfg.seats.insert("member:fake".into(), CliKind::Gemini);
    cfg.cli.on_failure = FailurePolicy::OpenRouter;
    let (s, mut rx) = shared_fixture(cfg, t.path());
    let document = support::full_prd("Ultimate", 100) + "\n\n=== PRD ===\nquoted ### D{n}.";
    let (quote, _, blow) = s.quote_blow("real task", &document, false).await.unwrap();
    assert!(blow.attackers[0].plan.cli.is_none());
    assert_eq!(blow.attackers[0].plan.model, "vendor/own");
    assert!(
        quote
            .lines
            .iter()
            .any(|l| l.label == "fake attack" && l.micros > 0)
    );
    let other = blow.attackers[1].plan.cli_attack.as_ref().unwrap();
    assert_eq!(other.document, document);
    assert!(other.task.contains("List at most 10"));
    assert!(!other.task.contains("300 words"));
    assert!(blow.leader.cli_attack.is_none());
    let mut policy = false;
    while let Ok(ev) = rx.try_recv() {
        if let Ev::QuoteNote(notes) = ev {
            policy |= notes
                .iter()
                .any(|n| n.contains("Gemini-configured attacks, combine and ruling"));
        }
    }
    assert!(policy);
    s.announce_blow("real task", &document, &mut None, &mut None)
        .await;
    let mut quoted = false;
    while let Ok(ev) = rx.try_recv() {
        if let Ev::Quote {
            kind: Kind::Blow,
            requires_price_approval,
            ..
        } = ev
        {
            assert!(requires_price_approval);
            quoted = true;
        }
    }
    assert!(quoted);
    assert!(!t.path().join("fixture/spawns").exists());
}

fn fake_gemini_config(t: &std::path::Path, base: &str, mode: &str) -> Config {
    let mut cfg = config(t, base, mode);
    let mut pin = cfg.cli.pins.remove(&CliKind::Codex).unwrap();
    pin.version = "0.73.0".into();
    cfg.cli.pins.insert(CliKind::Gemini, pin);
    cfg.cli.token_limits.insert(CliKind::Gemini, 1_000_000);
    cfg.seats.insert("member:fake".into(), CliKind::Gemini);
    let home = PathBuf::from(&cfg.cli.fake_env["HOME"]);
    std::fs::create_dir_all(home.join(".gemini")).unwrap();
    crate::config::write_private(&home.join(".gemini/oauth_creds.json"), r#"{"access_token":"syntheticaccess","refresh_token":"syntheticrefresh","expiry_date":9999999999999}"#).unwrap();
    crate::config::write_private(&home.join(".gemini/google_accounts.json"), "{}").unwrap();
    cfg
}

#[tokio::test]
async fn gemini_whole_process_timeout_is_never_retried() {
    let t = workspace::test_dir();
    let mut cfg = fake_gemini_config(t.path(), "http://localhost/", "gemini-hang");
    cfg.cli.timeout = Duration::from_secs(2);
    let (s, _) = shared_fixture(cfg, t.path());
    let (plan, _) = s
        .plan_seat("member:fake", "vendor/own", None, "system", "user")
        .await
        .unwrap();
    let chain = s
        .run_chain(
            &[Step {
                model: plan.model.clone(),
                plan,
            }],
            Some("system".into()),
            "user".into(),
            false,
            "test",
            |_| {},
            |_| {},
            |_| {},
        )
        .await;
    assert!(chain.result.is_err());
    assert_eq!(chain.cli, Some(CliOutcome::Timeout));
    assert_eq!(
        std::fs::read_to_string(t.path().join("fixture/spawns"))
            .unwrap()
            .lines()
            .count(),
        1
    );
}

#[tokio::test]
async fn cancelling_pending_gemini_planning_cancels_account_health_request() {
    use tokio::io::AsyncReadExt;
    let t = workspace::test_dir();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let (ready, received) = tokio::sync::oneshot::channel();
    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut buf = [0; 4096];
        let _ = socket.read(&mut buf).await;
        let _ = ready.send(());
        std::future::pending::<()>().await;
    });
    let catalog = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let mut cfg = fake_gemini_config(t.path(), &catalog.base_url, "gemini-ok");
    cfg.cli.fake_gemini_endpoints = Some(base);
    let (cmd, mut rx) = spawn(
        cfg,
        t.path().into(),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
    )
    .unwrap();
    cmd.send(Cmd::Submit("idea".into())).unwrap();
    tokio::time::timeout(Duration::from_secs(5), received)
        .await
        .unwrap()
        .unwrap();
    cmd.send(Cmd::Cancel).unwrap();
    tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            if let Ev::PricingCancelled(Kind::Members) = rx.recv().await.unwrap() {
                break;
            }
        }
    })
    .await
    .expect("planning cancellation must reach the account HTTP request");
    server.abort();
    assert!(!t.path().join("fixture/spawns").exists());
    assert!(catalog.chat_bodies().is_empty());
}

#[test]
fn gemini_timeout_recovery_recommends_openrouter_and_has_no_retry_loop() {
    let t = workspace::test_dir();
    let cfg = config(t.path(), "http://localhost/", "success");
    let (s, _) = shared_fixture(cfg, t.path());
    let problem = s.seat_problem(
        "member:fake",
        "vendor/own",
        CliKind::Gemini,
        CliOutcome::Timeout,
        "hard process cap",
    );
    let options = problem.options(false);
    assert!(options[0].contains("OpenRouter") && options[0].contains("(recommended)"));
    assert!(!options.iter().any(|o| o.contains("CLI again")));
    assert_eq!(options.last().unwrap(), "Back");
}

#[tokio::test]
async fn gemini_attack_fail_policy_never_calls_openrouter() {
    for policy in [FailurePolicy::Fail, FailurePolicy::Ask] {
        let t = workspace::test_dir();
        let server =
            support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
        let mut cfg = phase3_config(t.path(), &server.base_url, "success");
        cfg.seats.insert("member:fake".into(), CliKind::Gemini);
        cfg.cli.on_failure = policy;
        let (s, _) = shared_fixture(cfg, t.path());
        let err = s
            .quote_blow("idea", &support::full_prd("Ultimate", 100), false)
            .await
            .err()
            .unwrap();
        match (policy, err) {
            (FailurePolicy::Fail | FailurePolicy::Ask, QuoteErr::Seat(problems)) => {
                assert_eq!(problems[0].outcome, CliOutcome::NotAdmitted);
                assert!(problems[0].options(false)[0].contains("OpenRouter"))
            }
            (_, other) => panic!("wrong policy result: {other:?}"),
        }
        assert!(server.chat_bodies().is_empty());
    }
}

#[tokio::test]
async fn gemini_writer_attack_is_paid_in_all_cli_later_estimate_and_savings() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let mut cfg = phase3_config(t.path(), &server.base_url, "success");
    cfg.seats.insert("member:fake".into(), CliKind::Gemini);
    let (s, _) = shared_fixture(cfg, t.path());
    let catalog = s.catalog().await.unwrap();
    let info = catalog.priced("vendor/own").unwrap();
    let attack = money::usd_up(money::typical_call_usd(
        info,
        money::TYPICAL_PROMPT_TOKENS + money::TYPICAL_ULTIMATE_TOKENS,
        0,
        true,
        money::TYPICAL_ATTACK_OUT,
    ));
    assert!(attack > 0);
    assert_eq!(s.later_cost(true, false).await, Some(attack));
    let peer = catalog.priced("vendor/peer").unwrap();
    let expected = money::usd_up(
        money::typical_call_usd(info, 3000 + 2 * 4600, 0, true, 11500)
            + money::typical_call_usd(peer, 3000 + 7800, 0, true, 3000)
            + money::typical_call_usd(info, 3000 + 7800 + 2 * 3000, 0, true, 11300),
    );
    assert_eq!(s.baseline_later(true).await, Some(expected));
}

#[tokio::test]
async fn cancel_buffered_after_submit_prevents_planning_health_http() {
    let t = workspace::test_dir();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut cfg = fake_gemini_config(t.path(), "http://localhost/", "gemini-ok");
    cfg.cli.fake_gemini_endpoints = Some(format!("http://{}", listener.local_addr().unwrap()));
    let (cmd, mut rx) = spawn(
        cfg,
        t.path().into(),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
    )
    .unwrap();
    cmd.send(Cmd::Submit("idea".into())).unwrap();
    cmd.send(Cmd::Cancel).unwrap();
    loop {
        if let Ev::PricingCancelled(Kind::Members) = event(&mut rx).await {
            break;
        }
    }
    assert!(
        tokio::time::timeout(Duration::from_millis(50), listener.accept())
            .await
            .is_err()
    );
    assert!(!t.path().join("fixture/spawns").exists());
}

#[test]
fn unproven_options_offer_only_supported_prover() {
    let t = workspace::test_dir();
    let (s, _) = shared_fixture(config(t.path(), "http://localhost/", "success"), t.path());
    for kind in [
        CliKind::Muse,
        CliKind::Gemini,
        CliKind::Qwen,
        CliKind::Claude,
    ] {
        let p = s.seat_problem(
            "member:fake",
            "vendor/own",
            kind,
            CliOutcome::Unproven,
            "unproven",
        );
        let choices = p.options(false);
        assert!(!choices.iter().any(|c| c.contains("Prove this version")));
        if kind == CliKind::Muse && cfg!(target_os = "linux") {
            assert!(
                choices
                    .iter()
                    .any(|c| c.contains("Install the pinned Muse"))
            );
        }
        assert!(choices[0].contains("recommended"));
        assert_eq!(choices.last().unwrap(), "Back");
    }
}

#[test]
fn muse_interpreter_and_os_recovery_never_offers_an_ineffective_reinstall() {
    let t = workspace::test_dir();
    let (s, _) = shared_fixture(config(t.path(), "http://localhost/", "success"), t.path());
    for field in ["interpreter digest", "OS"] {
        let detail = format!(
            "Muse admission failed: {field} differs from the qualified record. This machine's bash/OS is not covered yet; use OpenRouter (recommended). A new reviewed record is needed."
        );
        let p = s.seat_problem(
            "member:fake",
            "vendor/own",
            CliKind::Muse,
            CliOutcome::Unproven,
            &detail,
        );
        let choices = p.options(false);
        assert!(choices[0].contains("OpenRouter") && choices[0].contains("recommended"));
        assert!(
            !choices
                .iter()
                .any(|c| c.contains("Install the pinned Muse"))
        );
        assert!(choices[1].contains("reviewed record"));
        assert_eq!(choices.last().unwrap(), "Back");
    }
}

#[test]
#[cfg(target_os = "linux")]
fn muse_mixed_recovery_offers_install_for_every_reinstall_fixable_field() {
    let t = workspace::test_dir();
    let (s, _) = shared_fixture(config(t.path(), "http://localhost/", "success"), t.path());
    for fields in [
        "launcher digest, runtime digest, interpreter digest",
        "version, interpreter digest",
        "runtime digest, interpreter digest",
        "OS, unconfirmed installation",
    ] {
        let detail = format!(
            "Muse admission failed: {fields} differ from the qualified record. Local proof cannot change this refusal."
        );
        let p = s.seat_problem(
            "member:fake",
            "vendor/own",
            CliKind::Muse,
            CliOutcome::Unproven,
            &detail,
        );
        let choices = p.options(false);
        assert!(choices[0].contains("OpenRouter") && choices[0].contains("recommended"));
        // No record covers another OS, so installing cannot fix it.
        let second = if fields.starts_with("OS") {
            "Why this machine needs a reviewed record"
        } else {
            "Install the pinned Muse 1.5.1 (1.4.28 also accepted)"
        };
        assert!(choices[1].contains(second), "{fields}: {choices:?}");
        assert_eq!(choices.last().unwrap(), "Back");
    }
}

#[tokio::test]
async fn gemini_leader_stages_require_policy_and_price_on_openrouter() {
    for policy in [
        FailurePolicy::Ask,
        FailurePolicy::Fail,
        FailurePolicy::OpenRouter,
    ] {
        let t = workspace::test_dir();
        let server =
            support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
        let mut cfg = phase3_config(t.path(), &server.base_url, "success");
        cfg.seats.insert("leader".into(), CliKind::Gemini);
        cfg.cli.on_failure = policy;
        let (s, _) = shared_fixture(cfg, t.path());
        let combine = s.quote_combine("idea", s.stand_ins(), false).await;
        let blow = s
            .quote_blow("idea", &support::full_prd("Ultimate", 100), false)
            .await;
        match policy {
            FailurePolicy::OpenRouter => {
                let (quote, prepared) = combine.unwrap();
                assert!(quote.total() > 0);
                assert!(prepared.plan.cli.is_none());
                let (quote, _, prepared) = blow.unwrap();
                assert!(quote.total() > 0);
                assert!(prepared.leader.cli.is_none());
            }
            FailurePolicy::Ask => {
                assert!(matches!(combine, Err(QuoteErr::Seat(_))));
                assert!(matches!(blow, Err(QuoteErr::Seat(_))));
            }
            FailurePolicy::Fail => {
                assert!(matches!(combine, Err(QuoteErr::Seat(_))));
                assert!(matches!(blow, Err(QuoteErr::Seat(_))));
            }
            _ => unreachable!(),
        }
        assert!(server.chat_bodies().is_empty());
    }
}

#[test]
fn gemini_personal_account_recovery_recommends_paid_choice_then_login_and_back() {
    let t = workspace::test_dir();
    let (s, _) = shared_fixture(config(t.path(), "http://localhost/", "success"), t.path());
    let p = s.seat_problem(
        "member:fake",
        "vendor/own",
        CliKind::Gemini,
        CliOutcome::UnsupportedAccount,
        cli_seats::GEMINI_PERSONAL_ACCOUNT_RECOVERY,
    );
    assert!(!p.detail.contains("1."));
    assert!(!p.detail.contains("recommended"));
    let member_options = p.stage_options(Kind::Members, true);
    assert_eq!(member_options[2], "Leave this seat out");
    assert_eq!(member_options[3], "Back");
    let options = p.options(false);
    assert_eq!(options.len(), 3);
    assert!(options[0].contains("OpenRouter") && options[0].contains("recommended"));
    assert!(options[1].starts_with("Sign in with your plan"));
    assert_eq!(options[2], "Back");
    assert!(
        CliKind::Gemini
            .login_command()
            .contains("Standard/Enterprise Workspace")
    );
    assert!(
        CliKind::Gemini
            .login_command()
            .contains("Antigravity CLI (agy)")
    );
}

#[tokio::test]
async fn gemini_leader_combine_sends_policy_note_and_price_approval_flag() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let mut cfg = phase3_config(t.path(), &server.base_url, "success");
    cfg.seats.insert("leader".into(), CliKind::Gemini);
    cfg.cli.on_failure = FailurePolicy::OpenRouter;
    let (s, mut rx) = shared_fixture(cfg, t.path());
    s.announce_combine("idea", s.stand_ins(), &mut None, &mut None)
        .await;
    let mut policy = false;
    let mut quoted = false;
    while let Ok(ev) = rx.try_recv() {
        match ev {
            Ev::QuoteNote(notes) => {
                policy |= notes.iter().any(|n| n == cli_seats::GEMINI_ATTACK_POLICY)
            }
            Ev::Quote {
                kind: Kind::Combine,
                requires_price_approval,
                quote,
                ..
            } => {
                assert!(requires_price_approval);
                assert!(quote.total() > 0);
                quoted = true;
            }
            _ => {}
        }
    }
    assert!(policy && quoted);
    assert!(server.chat_bodies().is_empty());
}

#[test]
fn seat_price_approval_covers_paid_policies_and_explicit_choices_only() {
    let t = workspace::test_dir();
    let (s, _) = shared_fixture(config(t.path(), "http://localhost/", "success"), t.path());
    for policy in [
        FailurePolicy::OpenRouter,
        FailurePolicy::Fallbacks,
        FailurePolicy::Ask,
        FailurePolicy::Fail,
    ] {
        s.seats.write().unwrap().settings.on_failure = policy;
        for kind in [CliKind::Gemini, CliKind::Muse] {
            s.seats
                .write()
                .unwrap()
                .router
                .seats
                .insert("member:fake".into(), kind);
            let paid = matches!(policy, FailurePolicy::OpenRouter | FailurePolicy::Fallbacks);
            assert_eq!(s.seat_price_approval(Kind::Members), paid);
            assert_eq!(s.seat_price_approval(Kind::Blow), paid);
            assert!(!s.seat_price_approval(Kind::Combine));
        }
    }
    s.seat_off.lock().unwrap().insert("member:fake".into());
    assert!(s.seat_price_approval(Kind::Members));
    s.seats.write().unwrap().router.seats.clear();
    for stage in [Kind::Members, Kind::Combine, Kind::Blow] {
        assert!(!s.seat_price_approval(stage));
    }
}

#[tokio::test]
async fn cancelled_unrouted_pricing_has_no_cli_vendor_label() {
    let t = workspace::test_dir();
    let mut cfg = config(t.path(), "http://localhost/", "success");
    cfg.seats.clear();
    let (s, mut rx) = shared_fixture(cfg, t.path());
    s.run_cancel.lock().unwrap().cancel();
    let err = s
        .plan_seat("member:fake", "vendor/own", None, "system", "user")
        .await
        .unwrap_err();
    assert!(
        matches!(err, QuoteErr::Msg(ref message) if message == "Pricing cancelled; nothing sent")
    );
    s.quote_failed(Kind::Retry(0), err, &mut None);
    assert!(matches!(
        rx.try_recv().unwrap(),
        Ev::PricingCancelled(Kind::Retry(0))
    ));
}

#[tokio::test]
async fn codex_is_a_member_seat_that_attacks_but_never_leads() {
    let t = workspace::test_dir();
    let mut cfg = phase3_config(t.path(), "http://localhost/", "success");
    cfg.cli.fake_real_codex = true;
    let (s, _) = shared_fixture(cfg, t.path());
    assert_eq!(s.attack_seat_kind("member:fake"), Some(CliKind::Codex));
    assert_eq!(s.leader_seat_kind(), None);
    assert!(matches!(
        s.require_writer_only_openrouter("leader", "vendor/own"),
        Err(QuoteErr::Seat(_))
    ));
    assert!(
        s.require_writer_only_openrouter("member:fake", "vendor/own")
            .is_ok()
    );
}

fn agy_attack_config(t: &std::path::Path, base: &str, mode: &str) -> Config {
    let mut cfg = config(t, base, mode);
    let mut pin = cfg.cli.pins.remove(&CliKind::Codex).unwrap();
    pin.version = "1.5.30".into();
    cfg.cli.pins.insert(CliKind::Antigravity, pin);
    cfg.seats.clear();
    cfg.seats.insert("member:fake".into(), CliKind::Antigravity);
    cfg.leader = "vendor/own".into();
    for (nick, model) in [("peer", "vendor/peer"), ("third", "vendor/repair")] {
        cfg.members.push(Member {
            nick: nick.into(),
            model: model.into(),
        });
    }
    let login = PathBuf::from(&cfg.cli.fake_env["HOME"]).join(".gemini/antigravity-cli");
    std::fs::create_dir_all(&login).unwrap();
    crate::config::write_private(
        &login.join("antigravity-oauth-token-unified"),
        r#"{"token":{"access_token":"syntheticagyenginetoken"}}"#,
    )
    .unwrap();
    cfg
}

#[tokio::test]
async fn agy_attack_is_planned_free_when_it_fits_and_sits_out_when_it_does_not() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let cfg = agy_attack_config(t.path(), &server.base_url, "agy-ok");
    let (s, mut rx) = shared_fixture(cfg, t.path());

    let (quote, skipped, blow) = s.quote_blow("idea", "Ultimate", false).await.unwrap();
    assert!(skipped.is_empty());
    let agy = blow.attackers.iter().find(|a| a.index == 0).unwrap();
    assert_eq!(agy.plan.cli.as_ref().unwrap().kind, CliKind::Antigravity);
    assert_eq!(agy.plan.max_micros, 0);
    assert!(agy.plan.cli_attack.is_some());
    assert!(!quote.lines.iter().any(|l| l.label.starts_with("fake ")));

    // About 40k tokens: over the writer cap, inside the attack cap.
    let (_, skipped, blow) = s
        .quote_blow("idea", &"x".repeat(120_000), false)
        .await
        .unwrap();
    assert!(skipped.is_empty());
    assert_eq!(blow.attackers.len(), 3);

    while rx.try_recv().is_ok() {}
    let (quote, skipped, blow) = s
        .quote_blow("idea", &"x".repeat(150_000), false)
        .await
        .unwrap();
    assert_eq!(blow.attackers.len(), 2);
    assert_eq!(skipped.len(), 1);
    assert!(skipped[0].1.contains("sits out"), "{}", skipped[0].1);
    assert!(skipped[0].1.contains("limit 48000"), "{}", skipped[0].1);
    assert!(!quote.lines.iter().any(|l| l.label.starts_with("fake ")));
    // Pricing alone says nothing on the attack lanes: a declined price leaves no trace.
    while let Ok(ev) = rx.try_recv() {
        assert!(!matches!(ev, Ev::Attack(..)));
    }
    assert!(server.chat_bodies().is_empty());
}

/// Price and run one round with an agy attacker and two OpenRouter attackers.
async fn agy_round(
    ultimate: &str,
    mode: &str,
    timeout: Option<Duration>,
) -> (tempfile::TempDir, Vec<Ev>, String, PathBuf) {
    agy_round_over(ultimate, mode, timeout, |_| {}).await
}

/// The same round in a folder that `earlier` has already written to.
async fn agy_round_over(
    ultimate: &str,
    mode: &str,
    timeout: Option<Duration>,
    earlier: impl FnOnce(&OutputDir),
) -> (tempfile::TempDir, Vec<Ev>, String, PathBuf) {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let finding = "### D1. Gap\n- Type: WRONG\n- Section: 1\n- Quote: \"the marker sentence to quote\"\n- Problem: p\n- Fix: f\n";
    server.answer_when(
        None,
        "the marker sentence to quote",
        support::Reply::Text(finding.into()),
        None,
    );
    let mut cfg = agy_attack_config(t.path(), &server.base_url, mode);
    if let Some(timeout) = timeout {
        cfg.cli.timeout = timeout;
    }
    std::fs::write(t.path().join("fixture/answer"), finding).unwrap();
    let (s, mut rx) = shared_fixture(cfg, t.path());
    let (_, _, pending) = s.quote_blow("idea", ultimate, false).await.unwrap();
    let folder = OutputDir::create(t.path(), "agy-round").unwrap();
    earlier(&folder);
    s.run_blow(pending, folder.clone()).await;
    let events = std::iter::from_fn(|| rx.try_recv().ok()).collect();
    let findings = std::fs::read_to_string(folder.blow_file()).unwrap();
    (t, events, findings, folder.blow_file())
}

fn agy_spawns(t: &std::path::Path) -> usize {
    std::fs::read_to_string(t.join("fixture/spawns")).map_or(0, |s| s.lines().count())
}

fn ultimate_of(chars: usize) -> String {
    format!("the marker sentence to quote\n{}", "x".repeat(chars))
}

#[tokio::test]
async fn agy_attack_between_the_writer_and_attack_caps_really_runs() {
    let (t, events, findings, _) = agy_round(&ultimate_of(120_000), "agy-ok", None).await;
    assert!(events.iter().any(|e| matches!(
        e,
        Ev::Attack(0, MemberEv::Done { text, .. }) if text.contains("D1. Gap")
    )));
    assert_eq!(agy_spawns(t.path()), 1);
    // The attack framing survived from the quote to the CLI.
    let sent = std::fs::read_to_string(t.path().join("fixture/assert.json")).unwrap();
    assert!(
        sent.contains("=== END PRD ==="),
        "attack parts were dropped"
    );
    assert!(findings.contains("(fake, vendor/own)"), "{findings}");
    assert!(!findings.contains("sat out"), "{findings}");
}

#[tokio::test]
async fn agy_over_the_attack_cap_sits_out_once_while_the_others_attack() {
    let (t, events, findings, blow) = agy_round(&ultimate_of(150_000), "agy-ok", None).await;
    let lane: Vec<_> = events
        .iter()
        .filter_map(|e| match e {
            Ev::Attack(0, ev) => Some(ev),
            _ => None,
        })
        .collect();
    assert!(matches!(lane[..], [MemberEv::SatOut(_)]), "{lane:?}");
    for other in [1, 2] {
        assert!(events.iter().any(|e| matches!(
            e,
            Ev::Attack(i, MemberEv::Done { .. }) if *i == other
        )));
    }
    assert_eq!(agy_spawns(t.path()), 0);
    // Text the leader or a reviewer could write after it does not hide the record of who sat out.
    let saved = format!(
        "{findings}\n## The leader's answer (could not be read)\n\n\n## Dropped: imitated\n"
    );
    let why = crate::files::sat_out(&saved, Some(&blow), "fake").expect(&saved);
    assert!(why.contains("limit 48000"), "{why}");
    assert!(crate::files::sat_out(&saved, Some(&blow), "peer").is_none());
    assert!(!findings.contains("fake: did not answer"), "{findings}");
}

#[cfg(unix)]
#[tokio::test]
async fn an_earlier_rounds_sat_out_record_never_speaks_for_this_one() {
    use std::os::unix::fs::PermissionsExt;
    // A record that cannot be written over stands in for a save that fails.
    let (_t, _, findings, blow) = agy_round_over(&ultimate_of(10), "agy-ok", None, |folder| {
        let record = crate::files::sat_out_record(&folder.blow_file());
        std::fs::write(&record, r#"{"fake":"from the round before"}"#).unwrap();
        std::fs::set_permissions(&record, std::fs::Permissions::from_mode(0o444)).unwrap();
    })
    .await;
    assert_eq!(crate::files::sat_out(&findings, Some(&blow), "fake"), None);
}

#[tokio::test]
async fn agy_attack_timeout_is_unanswered_never_finished() {
    let (t, events, findings, _) = agy_round(
        &ultimate_of(10),
        "agy-timeout",
        Some(Duration::from_secs(3)),
    )
    .await;
    assert_eq!(agy_spawns(t.path()), 1);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Ev::Attack(0, MemberEv::Failed { .. })))
    );
    assert!(!events.iter().any(|e| matches!(
        e,
        Ev::Attack(0, MemberEv::Done { .. } | MemberEv::SatOut(_))
    )));
    assert!(findings.contains("### fake: did not answer"), "{findings}");
    assert!(!findings.contains("(fake, vendor/own)"), "{findings}");
}

#[tokio::test]
async fn agy_sit_out_reason_names_what_triggered_it() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let cfg = agy_attack_config(t.path(), &server.base_url, "agy-ok");
    let (s, _) = shared_fixture(cfg, t.path());
    let why = || async {
        s.quote_blow("idea", "Ultimate", false).await.unwrap().1[0]
            .1
            .clone()
    };
    s.cli_overflowed
        .lock()
        .unwrap()
        .insert("member:fake".into(), 1);
    assert!(why().await.contains("already overflowed"));
    s.cli_overflowed.lock().unwrap().clear();
    s.seats.write().unwrap().settings.max_prompt_bytes = 100;
    let bytes = why().await;
    assert!(bytes.contains("byte limit 100"), "{bytes}");
    assert!(!bytes.contains("prompt tokens"), "{bytes}");
    s.seats.write().unwrap().settings.max_prompt_bytes = 1 << 20;
    s.seats
        .write()
        .unwrap()
        .settings
        .token_limits
        .insert(CliKind::Antigravity, 10);
    assert!(why().await.contains("prompt tokens, limit 10"));
}

#[tokio::test]
async fn agy_attack_cap_is_separate_from_the_writer_cap_and_can_only_be_lowered() {
    let t = workspace::test_dir();
    let cfg = agy_attack_config(t.path(), "http://localhost/", "agy-ok");
    let (s, _) = shared_fixture(cfg, t.path());
    let attack = crate::prompts::cli_attack(crate::modes::Mode::Plan, "idea", "prd");
    let limit = |a| {
        s.seat_size_for(CliKind::Antigravity, "", "", 64_000, a, true)
            .limit_tokens
    };
    assert_eq!((limit(None), limit(Some(&attack))), (32_000, 48_000));
    let set = |n| {
        s.seats
            .write()
            .unwrap()
            .settings
            .token_limits
            .insert(CliKind::Antigravity, n);
    };
    set(60_000);
    assert_eq!((limit(None), limit(Some(&attack))), (32_000, 48_000));
    let values = std::collections::BTreeMap::from([(
        "SQUAD_CLI_AGY_MAX_PROMPT_TOKENS".to_owned(),
        "60000".to_owned(),
    )]);
    let (_, parsed) = cli_seats::configure::parse(&values, &[], Default::default()).unwrap();
    assert_eq!(parsed.token_limits[&CliKind::Antigravity], 48_000);
    set(40_000);
    assert_eq!((limit(None), limit(Some(&attack))), (32_000, 40_000));
    set(1_000);
    assert_eq!((limit(None), limit(Some(&attack))), (1_000, 1_000));
}

#[tokio::test]
async fn agy_unqualified_stages_obey_policy_and_emit_typed_price_approval() {
    for policy in [
        FailurePolicy::Ask,
        FailurePolicy::Fail,
        FailurePolicy::OpenRouter,
    ] {
        let t = workspace::test_dir();
        let server =
            support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
        let mut cfg = agy_attack_config(t.path(), &server.base_url, "agy-ok");
        cfg.seats.insert("leader".into(), CliKind::Antigravity);
        cfg.cli.on_failure = policy;
        let (s, mut rx) = shared_fixture(cfg, t.path());
        // Attacks run on the plan; combine and ruling on agy stay refused.
        assert_eq!(
            s.attack_seat_kind("member:fake"),
            Some(CliKind::Antigravity)
        );
        assert_eq!(s.leader_seat_kind(), None);
        assert!(
            s.require_writer_only_openrouter("member:fake", "vendor/own")
                .is_ok()
        );
        if policy != FailurePolicy::OpenRouter {
            for error in [
                s.quote_blow("idea", "Ultimate", false).await.err(),
                s.quote_combine("idea", s.stand_ins(), false).await.err(),
            ] {
                let Some(QuoteErr::Seat(problems)) = error else {
                    panic!("combine and ruling on agy must be refused")
                };
                assert_eq!(problems[0].seat, "leader");
                assert_eq!(problems[0].outcome, CliOutcome::NotAdmitted);
            }
        } else {
            s.announce_blow("idea", "Ultimate", &mut None, &mut None)
                .await;
            assert!(std::iter::from_fn(|| rx.try_recv().ok()).any(|ev| matches!(
                ev,
                Ev::Quote {
                    kind: Kind::Blow,
                    requires_price_approval: true,
                    ..
                }
            )));
        }
        match policy {
            FailurePolicy::Ask => assert!(matches!(
                s.quote_combine("idea", s.stand_ins(), false).await,
                Err(QuoteErr::Seat(_))
            )),
            FailurePolicy::Fail => assert!(matches!(
                s.quote_combine("idea", s.stand_ins(), false).await,
                Err(QuoteErr::Seat(_))
            )),
            FailurePolicy::OpenRouter => {
                s.announce_combine("idea", s.stand_ins(), &mut None, &mut None)
                    .await;
                let mut found = false;
                while let Ok(ev) = rx.try_recv() {
                    if let Ev::Quote {
                        requires_price_approval,
                        quote,
                        ..
                    } = ev
                    {
                        assert!(requires_price_approval);
                        assert!(quote.total() > 0);
                        found = true;
                    }
                }
                assert!(found);
            }
            _ => unreachable!(),
        }
        assert!(server.chat_bodies().is_empty());
    }
}

#[tokio::test]
async fn agy_writer_normal_engine_plan_spawns_with_real_64k_allowance() {
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let mut cfg = config(t.path(), &server.base_url, "agy-ok");
    let mut pin = cfg.cli.pins.remove(&CliKind::Codex).unwrap();
    pin.version = "1.5.30".into();
    cfg.cli.pins.insert(CliKind::Antigravity, pin);
    cfg.seats.insert("member:fake".into(), CliKind::Antigravity);
    let login = PathBuf::from(&cfg.cli.fake_env["HOME"]).join(".gemini/antigravity-cli");
    std::fs::create_dir_all(&login).unwrap();
    crate::config::write_private(
        &login.join("antigravity-oauth-token-unified"),
        r#"{"token":{"access_token":"syntheticagyenginetoken"}}"#,
    )
    .unwrap();
    let (s, _) = shared_fixture(cfg, t.path());
    let overhead = crate::cli_seats::run::user_text_for("", "0000000000000000", None)
        .chars()
        .count()
        + 4;
    for (chars, expected) in [(95_808 - overhead, 32_000), (95_811 - overhead, 32_001)] {
        let user = "x".repeat(chars);
        let size = s.seat_size(CliKind::Antigravity, "", &user, 64_000);
        assert_eq!(size.est_tokens, expected);
        assert_eq!(size.est_tokens <= size.limit_tokens, expected == 32_000);
    }
    let error = s
        .plan_seat("member:fake", "vendor/own", None, "", &"x".repeat(96_000))
        .await
        .unwrap_err();
    let QuoteErr::Seat(problems) = error else {
        panic!("prompt cap menu")
    };
    assert!(
        problems[0]
            .detail
            .contains("prompt tokens; answer not counted")
    );
    assert!(!problems[0].detail.contains("including answer"));
    let (_, _, writers) = s.quote_members("tiny idea").await.unwrap();
    assert_eq!(writers.runs.len(), 1);
    let plan = &writers.runs[0].plan;
    assert_eq!(plan.max_tokens, openrouter::MAX_OUTPUT_TOKENS);
    assert_eq!(plan.max_tokens, 64_000);
    let answer = s
        .call_flagged(
            plan,
            Some(s.system_for()),
            s.member_user("tiny idea"),
            None,
            None,
            |_| {},
        )
        .await
        .unwrap();
    assert!(answer.text.contains("synthetic PRD"));
    assert_eq!(
        std::fs::read_to_string(t.path().join("fixture/spawns"))
            .unwrap()
            .lines()
            .count(),
        1
    );
    assert!(server.chat_bodies().is_empty());
}

#[tokio::test]
async fn agy_unknown_failures_stop_once_and_typed_retry_really_runs_again() {
    for mode in ["agy-exit1", "agy-result-unknown-error", "agy-step-unknown"] {
        let t = workspace::test_dir();
        let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
        let mut cfg = config(t.path(), &server.base_url, mode);
        let mut pin = cfg.cli.pins.remove(&CliKind::Codex).unwrap();
        pin.version = "1.5.30".into();
        cfg.cli.pins.insert(CliKind::Antigravity, pin);
        cfg.seats.insert("member:fake".into(), CliKind::Antigravity);
        let login = PathBuf::from(&cfg.cli.fake_env["HOME"]).join(".gemini/antigravity-cli");
        std::fs::create_dir_all(&login).unwrap();
        crate::config::write_private(
            &login.join("antigravity-oauth-token-unified"),
            r#"{"token":{"access_token":"syntheticagyenginetoken"}}"#,
        )
        .unwrap();
        let (cmd, mut rx) = spawn_tuned(
            cfg,
            t.path().into(),
            Arc::new(Mutex::new(money::Ledger::in_memory())),
            Tuning {
                retry_wait: Duration::ZERO,
            },
        )
        .unwrap();
        cmd.send(Cmd::Submit("tiny idea".into())).unwrap();
        while !matches!(event(&mut rx).await, Ev::Quote { .. }) {}
        cmd.send(Cmd::Approve).unwrap();
        let problem = loop {
            if let Ev::SeatIssue { problems, .. } = event(&mut rx).await {
                break problems[0].clone();
            }
        };
        let count = || {
            std::fs::read_to_string(t.path().join("fixture/spawns"))
                .unwrap()
                .lines()
                .count()
        };
        assert_eq!(count(), 1, "{mode} must never blind retry");
        let choice = problem
            .stage_choices(Kind::Retry(0), false)
            .into_iter()
            .find(|o| o.action == RecoveryAction::Recheck)
            .unwrap();
        let RecoveryResolution::Command(recheck) = problem.resolve(Kind::Retry(0), choice.action)
        else {
            panic!("retry command")
        };
        cmd.send(recheck).unwrap();
        while !matches!(event(&mut rx).await, Ev::Quote { .. }) {}
        cmd.send(Cmd::Approve).unwrap();
        while !matches!(event(&mut rx).await, Ev::SeatIssue { .. }) {}
        assert_eq!(count(), 2, "{mode} explicit retry must rerun exactly once");
        assert!(server.chat_bodies().is_empty());
    }
}

#[test]
fn agy_safety_rechecks_only_settings_refusals() {
    let t = workspace::test_dir();
    let (s, _) = shared_fixture(config(t.path(), "http://localhost/", "success"), t.path());
    for (detail, recheck) in [
        (
            "Cannot inspect agy billing settings; repair settings.json",
            true,
        ),
        ("agy billing settings must be a bounded regular file", true),
        ("Cannot read agy billing settings", true),
        ("agy billing settings exceeded their size cap", true),
        ("Invalid agy settings.json", true),
        (
            "CLI advertised execution capabilities or emitted a tool event; answer discarded",
            false,
        ),
    ] {
        let p = s.seat_problem(
            "member:fake",
            "vendor/own",
            CliKind::Antigravity,
            CliOutcome::Safety {
                tool_tripwire: !recheck,
            },
            detail,
        );
        for can_skip in [false, true] {
            let actions: Vec<_> = p.choices(can_skip).into_iter().map(|c| c.action).collect();
            assert_eq!(
                actions.contains(&RecoveryAction::Recheck),
                recheck,
                "{detail}"
            );
            if !recheck {
                assert_eq!(
                    actions,
                    vec![RecoveryAction::OpenRouter, RecoveryAction::Back]
                );
            }
        }
    }
}

#[test]
fn agy_settings_safety_can_skip_but_tool_tripwire_cannot() {
    for (detail, skip) in [
        ("Invalid agy settings.json", true),
        ("Execution denied; answer discarded", false),
        (
            "Description mentions tool event without observing one",
            true,
        ),
    ] {
        for during_run in [false, true] {
            let problem = SeatProblem {
                leader_capacity_writers: None,
                during_run,
                out_of_credits: false,
                proof: false,
                seat: "member:one".into(),
                who: "one".into(),
                kind: CliKind::Antigravity,
                outcome: CliOutcome::Safety {
                    tool_tripwire: !skip,
                },
                detail: detail.into(),
                candidate: None,
                openrouter_model: "vendor/model".into(),
            };
            assert_eq!(
                problem
                    .choices(true)
                    .iter()
                    .any(|choice| choice.action == RecoveryAction::Skip),
                skip
            );
        }
    }
}

#[tokio::test]
async fn phase6_tui_shared_draft_save_reloads_next_quote_model_argv_without_restart() {
    use crate::{
        app::{App, Look, Msg},
        cli_seats::walkthrough::Action,
    };
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    let t = workspace::test_dir();
    let launch = t.path().join("launch");
    std::fs::create_dir(&launch).unwrap();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let mut cfg = config(t.path(), &server.base_url, "claude-ok");
    let bin = cfg.cli.pins[&CliKind::Codex].bin.clone();
    cfg.seats.clear();
    cfg.cli.pins.clear();
    cfg.cli.fake_env.insert(
        "CLAUDE_CODE_OAUTH_TOKEN".into(),
        "synthetic-p6-token".into(),
    );
    let file = cfg.seats_file.clone().unwrap();
    let members = cfg.members.clone();
    let (cmd, mut rx) = spawn(
        cfg,
        launch,
        Arc::new(Mutex::new(money::Ledger::in_memory())),
    )
    .unwrap();
    let mut app = App::new(Look::plain(), members, cmd.clone());
    app.update(Msg::Key(KeyEvent::new(
        KeyCode::Char('S'),
        KeyModifiers::SHIFT,
    )));
    let ev = event(&mut rx).await;
    assert!(matches!(&ev,Ev::SeatsConfig(Some(v)) if v.choices[0].label.contains("recommended")));
    app.update(Msg::Engine(ev));
    assert!(screen_text(&mut app).contains("Keep every seat on OpenRouter (recommended)"));
    for action in [
        Action::Choose("assign".into()),
        Action::Choose("member:fake".into()),
        Action::Choose("claude".into()),
        Action::Input(bin.display().to_string()),
        Action::Choose("accept".into()),
        Action::Choose("sonnet".into()),
        Action::Choose("check".into()),
    ] {
        cmd.send(Cmd::SeatsConfigure(action)).unwrap();
        loop {
            let ev = event(&mut rx).await;
            let waiting = matches!(&ev,Ev::SeatsConfig(Some(v)) if v.step=="waiting");
            app.update(Msg::Engine(ev));
            if !waiting {
                break;
            }
        }
    }
    assert!(!file.exists());
    assert!(screen_text(&mut app).contains("6. Save"));
    cmd.send(Cmd::SeatsReload).unwrap();
    assert!(matches!(event(&mut rx).await,Ev::SeatsConfig(Some(v)) if v.step=="saved"));
    assert!(std::fs::read_to_string(&file).unwrap().contains("sonnet"));
    // New quote and dispatch share the reloaded settings, in this same engine task.
    cmd.send(Cmd::Submit("idea".into())).unwrap();
    loop {
        match event(&mut rx).await {
            Ev::Quote { .. } => break,
            Ev::SeatIssue { problems, .. } => panic!("Unexpected refusal: {problems:?}"),
            _ => {}
        }
    }
    cmd.send(Cmd::Approve).unwrap();
    loop {
        if matches!(event(&mut rx).await, Ev::Member(_, MemberEv::Done { .. })) {
            break;
        }
    }
    let record: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(t.path().join("fixture/assert.json")).unwrap(),
    )
    .unwrap();
    let args = record["argv"].as_array().unwrap();
    assert!(
        args.windows(2)
            .any(|w| w[0] == "--model" && w[1] == "sonnet")
    );
}

#[tokio::test]
async fn seats_missing_config_path_is_visible_and_back_closes_without_writing() {
    use crate::cli_seats::walkthrough::Action;
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let mut cfg = config(t.path(), &server.base_url, "claude-ok");
    cfg.seats_file = None;
    let (cmd, mut rx) = spawn(
        cfg,
        t.path().into(),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
    )
    .unwrap();
    cmd.send(Cmd::SeatsConfigure(Action::Open)).unwrap();
    assert!(
        matches!(event(&mut rx).await, Ev::SeatsConfig(Some(v)) if v.title=="CLI seats unavailable" && v.choices[0].value=="back" && v.detail.contains("HOME"))
    );
    cmd.send(Cmd::SeatsConfigure(Action::Back)).unwrap();
    assert!(matches!(event(&mut rx).await, Ev::SeatsConfig(None)));
}

#[tokio::test]
async fn seats_reopen_preserves_draft_and_back_cancels_inflight_confirmation() {
    use crate::cli_seats::walkthrough::Action;
    let t = workspace::test_dir();
    let launch = t.path().join("launch");
    std::fs::create_dir(&launch).unwrap();
    let mut cfg = config(t.path(), "http://localhost/", "claude-ok");
    let bin = cfg.cli.pins[&CliKind::Codex].bin.clone();
    let script = std::fs::read_to_string(&bin).unwrap().replace(
        "if args == ['--version']:",
        "if args == ['--version']:\n    time.sleep(60)",
    );
    std::fs::write(&bin, script).unwrap();
    cfg.seats.clear();
    cfg.cli.pins.clear();
    let file = cfg.seats_file.clone().unwrap();
    let (cmd, mut rx) = spawn(
        cfg,
        launch,
        Arc::new(Mutex::new(money::Ledger::in_memory())),
    )
    .unwrap();
    for action in [
        Action::Open,
        Action::Choose("assign".into()),
        Action::Choose("member:fake".into()),
        Action::Choose("claude".into()),
    ] {
        cmd.send(Cmd::SeatsConfigure(action)).unwrap();
        loop {
            if matches!(event(&mut rx).await, Ev::SeatsConfig(Some(v)) if v.step != "waiting") {
                break;
            }
        }
    }
    cmd.send(Cmd::SeatsConfigure(Action::Open)).unwrap();
    assert!(
        matches!(event(&mut rx).await, Ev::SeatsConfig(Some(v)) if v.step == "path" && v.detail.contains("already open"))
    );
    cmd.send(Cmd::SeatsConfigure(Action::Input(
        bin.display().to_string(),
    )))
    .unwrap();
    assert!(matches!(event(&mut rx).await, Ev::SeatsConfig(Some(v)) if v.step == "waiting"));
    let start = std::time::Instant::now();
    cmd.send(Cmd::SeatsConfigure(Action::Back)).unwrap();
    loop {
        if matches!(event(&mut rx).await, Ev::SeatsConfig(Some(v)) if v.step == "backend") {
            break;
        }
    }
    assert!(start.elapsed() < Duration::from_secs(3));
    assert!(!file.exists());
}

#[tokio::test]
async fn phase6_disable_save_reloads_all_roles_and_keeps_launch_off() {
    let t = workspace::test_dir();
    let mut cfg = config(t.path(), "http://localhost/", "success");
    cfg.cli.off = true;
    let file = cfg.seats_file.clone().unwrap();
    let (s, _) = shared_fixture(cfg, t.path());
    let lines = [
        "SQUAD_SEAT_FAKE",
        "SQUAD_LEADER_SEAT",
        "SQUAD_DEBATE_SEAT_A",
        "SQUAD_DEBATE_SEAT_B",
        "SQUAD_DEBATE_SEAT_JUDGE",
    ]
    .map(|k| (k.into(), "openrouter".into()));
    s.persist_seat_lines(&lines).unwrap();
    assert!(s.seats.read().unwrap().router.seats.is_empty());
    assert!(s.seats.read().unwrap().settings.off);
    let text = std::fs::read_to_string(file).unwrap();
    for (key, _) in lines {
        assert!(text.contains(&format!("{key}=\"openrouter\"")));
    }
}

#[tokio::test]
async fn stale_walkthrough_action_replies_with_closed_overlay() {
    use crate::cli_seats::walkthrough::Action;
    let t = workspace::test_dir();
    let cfg = config(t.path(), "http://localhost/", "claude-ok");
    let (cmd, mut rx) = spawn(
        cfg,
        t.path().into(),
        Arc::new(Mutex::new(money::Ledger::in_memory())),
    )
    .unwrap();
    for action in [Action::Back, Action::Choose("show".into()), Action::Save] {
        cmd.send(Cmd::SeatsConfigure(action)).unwrap();
        assert!(matches!(event(&mut rx).await, Ev::SeatsConfig(None)));
    }
}

mod debate_phase7 {
    use super::*;
    use crate::debate::{
        self, rules,
        runner::{DebateCmd as D, DebateEv as E, Decision, Role, Setup, TurnEv, next_id},
    };
    const A: &str = "vendor/debate-a";
    const B: &str = "vendor/debate-b";
    const J: &str = "vendor/debate-judge";
    const QUESTION: &str = "Tabs or spaces?";
    fn setup() -> Setup {
        Setup {
            prompt: QUESTION.into(),
            a: A.into(),
            b: B.into(),
            judge: J.into(),
            rounds: 1,
        }
    }
    fn cfg(t: &std::path::Path, base: &str, mode: &str, seat: Option<&str>) -> Config {
        let mut cfg = config(t, base, &format!("muse-{mode}"));
        let pin = cfg.cli.pins.remove(&CliKind::Codex).unwrap();
        cfg.cli.pins.insert(CliKind::Muse, pin);
        cfg.cli.token_limits.insert(CliKind::Muse, 1_000_000);
        let home = PathBuf::from(&cfg.cli.fake_env["HOME"]);
        std::fs::create_dir_all(home.join(".config/muse")).unwrap();
        std::fs::write(
            home.join(".config/muse/auth.json"),
            r#"{"providers":{"meta":{"mechanism":"oauth"}}}"#,
        )
        .unwrap();
        cfg.seats.clear();
        if let Some(seat) = seat {
            cfg.seats.insert(seat.into(), CliKind::Muse);
        } else {
            for seat in ["debate_a", "debate_b", "debate_judge"] {
                cfg.seats.insert(seat.into(), CliKind::Muse);
            }
        }
        cfg.leader = "vendor/own".into();
        cfg
    }
    async fn next(rx: &mut UnboundedReceiver<Ev>, id: u64) -> E {
        loop {
            if let Ev::Debate(E::For(current, ev)) = event(rx).await {
                assert_eq!(current, id);
                return *ev;
            }
        }
    }
    async fn priced(rx: &mut UnboundedReceiver<Ev>, id: u64) -> Quote {
        loop {
            match next(rx, id).await {
                E::Quote { quote, .. } => return quote,
                E::SeatIssue { problems, .. } => panic!("{problems:?}"),
                E::Failed(e) => panic!("{e}"),
                _ => {}
            }
        }
    }
    fn send(tx: &UnboundedSender<Cmd>, cmd: D) {
        tx.send(Cmd::Debate(cmd)).unwrap();
    }
    #[tokio::test]
    async fn a_debate_summary_after_a_code_review_takes_no_review_effort() {
        let t = workspace::test_dir();
        let server = server().await;
        let mut cfg = config(t.path(), &server.base_url, "success");
        let pin = cfg.cli.pins[&CliKind::Codex].clone();
        cfg.seats.clear();
        cfg.seats.insert("leader".into(), CliKind::Claude);
        cfg.cli.pins.insert(CliKind::Claude, pin);
        cfg.cli.token_limits.insert(CliKind::Claude, 1_000_000);
        cfg.cli.review_leader_effort = Some(crate::cli_seats::Effort::High);
        cfg.leader = "vendor/own".into();
        let (s, mut rx) = shared_fixture(cfg, t.path());
        let job = CodeJob {
            mode: Mode::Review,
            repo: t.path().into(),
            opts: PackOptions {
                include_tests: true,
                only: vec![],
            },
            feature: String::new(),
            context: None,
        };
        let pack = crate::codepack::Pack::from_saved("demo", t.path(), String::new());
        s.install(job, pack, "idea".into(), None);
        let tx = debate::runner::spawn(s.clone());
        let id = next_id();
        tx.send(D::EstimateSummary(setup(), id)).unwrap();
        loop {
            match next(&mut rx, id).await {
                E::Seats(seats) => {
                    assert_eq!(seats.cli[0].effort, "low");
                    break;
                }
                E::Quote { .. } => panic!("no seat line"),
                E::Failed(e) => panic!("{e}"),
                _ => {}
            }
        }
    }
    #[tokio::test]
    async fn a_debate_after_a_code_review_runs_at_low_effort() {
        use crate::cli_seats::Effort;
        let t = workspace::test_dir();
        let server = server().await;
        let mut cfg = config(t.path(), &server.base_url, "claude-success");
        let mut pin = cfg.cli.pins.remove(&CliKind::Codex).unwrap();
        pin.version = "2.1.346 (Claude Code)".into();
        pin.runtime_sha256 = None;
        cfg.cli.pins.insert(CliKind::Claude, pin);
        cfg.cli.token_limits.insert(CliKind::Claude, 1_000_000);
        cfg.cli.fake_env.insert(
            "CLAUDE_CODE_OAUTH_TOKEN".into(),
            "synthetic-plan-token".into(),
        );
        cfg.cli.fake_real_claude = true;
        // A combine needs two finished reviews.
        cfg.members.push(Member {
            nick: "other".into(),
            model: "vendor/own".into(),
        });
        cfg.seats.clear();
        for seat in [
            "member:fake",
            "member:other",
            "leader",
            "debate_a",
            "debate_b",
            "debate_judge",
        ] {
            cfg.seats.insert(seat.into(), CliKind::Claude);
        }
        cfg.cli.review_effort = Some(Effort::High);
        cfg.cli.review_leader_effort = Some(Effort::Medium);
        cfg.leader = "vendor/own".into();
        std::fs::write(
            t.path().join("fixture/answer"),
            support::full_prd("Reviewed", 2600),
        )
        .unwrap();
        let repo = t.path().join("repo");
        std::fs::create_dir(&repo).unwrap();
        std::fs::write(repo.join("README.md"), "pack material\n").unwrap();
        let (cmd, mut rx) = spawn(
            cfg,
            t.path().into(),
            Arc::new(Mutex::new(money::Ledger::in_memory())),
        )
        .unwrap();
        let argvs = t.path().join("fixture/argvs");
        let efforts = |from: usize| -> Vec<String> {
            std::fs::read_to_string(&argvs)
                .unwrap()
                .lines()
                .skip(from)
                .map(|line| {
                    let args: Vec<String> = serde_json::from_str(line).unwrap();
                    let at = args.iter().position(|a| a == "--effort");
                    let at = at.unwrap_or_else(|| panic!("no effort in {args:?}"));
                    args[at + 1].clone()
                })
                .collect()
        };

        // A whole Code Review: the writer at high, the leader's combine at medium.
        cmd.send(Cmd::SubmitCode(CodeJob {
            mode: Mode::Review,
            repo,
            opts: PackOptions {
                include_tests: true,
                only: vec![],
            },
            feature: String::new(),
            context: None,
        }))
        .unwrap();
        let mut folder = None;
        let mut saved = 0;
        let quote = |ev: &Ev| matches!(ev, Ev::Quote { .. });
        while !quote(&event(&mut rx).await) {}
        cmd.send(Cmd::Approve).unwrap();
        while saved < 2 {
            match event(&mut rx).await {
                Ev::Started { folder: f } => folder = Some(f),
                Ev::Saved { .. } => saved += 1,
                Ev::Failed { message, .. } => panic!("{message}"),
                Ev::SeatIssue { problems, .. } => panic!("{problems:?}"),
                _ => {}
            }
        }
        // The engine counts a writer as finished a little after its file is saved.
        cmd.send(Cmd::PrepareCombine).unwrap();
        for attempt in 0.. {
            match event(&mut rx).await {
                Ev::Quote { .. } => break,
                Ev::Failed { message, .. } => {
                    assert!(attempt < 500, "{message}");
                    tokio::time::sleep(Duration::from_millis(20)).await;
                    cmd.send(Cmd::PrepareCombine).unwrap();
                }
                Ev::SeatIssue { problems, .. } => panic!("{problems:?}"),
                _ => {}
            }
        }
        cmd.send(Cmd::Approve).unwrap();
        loop {
            match event(&mut rx).await {
                Ev::Combine(CombineEv::Done { .. }) => break,
                Ev::Combine(CombineEv::Failed { .. }) => panic!("combine failed"),
                Ev::Failed { message, .. } => panic!("{message}"),
                Ev::SeatIssue { problems, .. } => panic!("{problems:?}"),
                _ => {}
            }
        }
        // Both drafts miss review sections, so each is also repaired on the leader's plan, at low.
        let mut sent = efforts(0);
        sent.sort();
        assert_eq!(sent, ["high", "high", "low", "low", "medium"]);
        let record = folder.unwrap().join("cli-seats.json");
        let reviewed = std::fs::read_to_string(&record).unwrap();

        // Same session: an estimate, a debate, then its summary.
        let summary = debate::runner::SummaryJob {
            prompt: QUESTION.into(),
            rounds: 1,
            transcript: vec![],
            ruling: String::new(),
        };
        for (command, id) in [
            {
                let id = next_id();
                (D::EstimateSummary(setup(), id), id)
            },
            {
                let id = next_id();
                (D::Prepare(setup(), id), id)
            },
            {
                let id = next_id();
                (D::PrepareSummary(summary, id), id)
            },
        ] {
            let run = !matches!(command, D::EstimateSummary(..));
            let before = efforts(0).len();
            send(&cmd, command);
            let mut lines = vec![];
            loop {
                match next(&mut rx, id).await {
                    E::Seats(seats) => lines.extend(seats.cli.into_iter().map(|c| c.effort)),
                    E::Quote { .. } => break,
                    E::SeatIssue { problems, .. } => panic!("{problems:?}"),
                    E::Failed(e) => panic!("{e}"),
                    _ => {}
                }
            }
            assert!(!lines.is_empty());
            assert!(lines.iter().all(|e| e == "low"), "price line: {lines:?}");
            if !run {
                continue;
            }
            send(&cmd, D::Approve);
            loop {
                match next(&mut rx, id).await {
                    E::Finished | E::Summary(TurnEv::Done { .. }) => break,
                    E::SeatIssue { problems, .. } => panic!("{problems:?}"),
                    E::Failed(e) => panic!("{e}"),
                    _ => {}
                }
            }
            let sent = efforts(before);
            assert!(!sent.is_empty());
            assert!(sent.iter().all(|e| e == "low"), "arguments: {sent:?}");
        }
        // Debate calls save no seat record, and never touch the review's.
        assert_eq!(std::fs::read_to_string(&record).unwrap(), reviewed);
        let paid: Vec<_> = server
            .chat_bodies()
            .iter()
            .map(|b| b["model"].clone())
            .collect();
        // Nothing was paid: no seat fell back, and format repair ran on the leader's plan.
        assert!(paid.is_empty(), "{paid:?}");
    }
    async fn server() -> support::OfflineServer {
        let server = support::OfflineServer::start(&[
            A,
            B,
            J,
            "vendor/own",
            "vendor/repair",
            "vendor/fallback",
        ])
        .await;
        for model in [A, B, J, "vendor/own"] {
            server.behave(
                model,
                support::Reply::Text("A concise argument.".into()),
                0,
                Some(0.001),
            );
        }
        server
    }
    #[tokio::test]
    async fn an_unpaid_debate_fallback_recommends_the_cli_retry() {
        let t = workspace::test_dir();
        let server = server().await;
        server.behave(A, support::Reply::Status(402), 0, None);
        let mut cfg = cfg(t.path(), &server.base_url, "quota", Some("debate_a"));
        cfg.cli.on_failure = FailurePolicy::OpenRouter;
        let (s, mut rx) = shared_fixture(cfg, t.path());
        let tx = debate::runner::spawn(s);
        let id = next_id();
        tx.send(D::Prepare(setup(), id)).unwrap();
        priced(&mut rx, id).await;
        tx.send(D::Approve).unwrap();
        // First the CLI and its automatic fallback, then the fallback alone.
        for attempt in 0..2 {
            let problems = loop {
                match next(&mut rx, id).await {
                    E::SeatIssue {
                        role: Role::A,
                        problems,
                    } => break problems,
                    E::SeatConsent { .. } => tx.send(D::Decide(Decision::Consent)).unwrap(),
                    E::Failed(e) => panic!("{e}"),
                    _ => {}
                }
            };
            assert!(problems[0].out_of_credits, "attempt {attempt}");
            let choices = Role::A.recovery_choices(&problems);
            assert!(choices[0].contains("add credits first"), "{choices:?}");
            assert!(!choices[0].contains("recommended"), "{choices:?}");
            assert_eq!(choices[1], "Check again (recommended)");
            if attempt == 0 {
                tx.send(D::Decide(Decision::Fallback)).unwrap();
            }
        }
    }
    #[tokio::test]
    async fn changed_failure_policy_cannot_create_an_unquoted_automatic_allowance() {
        for policy in [FailurePolicy::OpenRouter, FailurePolicy::Fallbacks] {
            let t = workspace::test_dir();
            let server = server().await;
            let mut cfg = cfg(t.path(), &server.base_url, "quota", Some("debate_a"));
            cfg.cli.on_failure = FailurePolicy::Fail;
            let (s, mut rx) = shared_fixture(cfg, t.path());
            let tx = debate::runner::spawn(s.clone());
            let id = next_id();
            tx.send(D::Prepare(setup(), id)).unwrap();
            let quote = priced(&mut rx, id).await;
            assert!(
                !quote
                    .extra
                    .unwrap()
                    .label
                    .contains("automatic plan fallback")
            );
            {
                let mut seats = s.seats.write().unwrap();
                seats.settings.on_failure = policy;
                seats.router.settings.on_failure = policy;
            }
            tx.send(D::Approve).unwrap();
            loop {
                match next(&mut rx, id).await {
                    E::SeatIssue { role, .. } => {
                        assert_eq!(role, Role::A);
                        break;
                    }
                    E::Turn(0, TurnEv::Done { .. }) | E::Finished => {
                        panic!("policy change must not authorize an unquoted paid call")
                    }
                    _ => {}
                }
            }
            assert_eq!(server.chat_requests(A), 0);
            assert_eq!(server.chat_requests(J), 0);
            assert!(server.chat_bodies().is_empty());
            tx.send(D::Stop).unwrap();
        }
    }
    #[tokio::test]
    async fn preflight_paid_override_failure_cannot_gain_automatic_spend_on_recheck() {
        use std::os::unix::fs::PermissionsExt;
        for policy in [FailurePolicy::OpenRouter, FailurePolicy::Fallbacks] {
            for after_quote in [false, true] {
                let t = workspace::test_dir();
                let server = server().await;
                server.behave(A, support::Reply::Status(503), 0, None);
                let mut cfg = cfg(t.path(), &server.base_url, "quota", Some("debate_a"));
                cfg.cli.on_failure = policy;
                let bin = cfg.cli.pins[&CliKind::Muse].bin.clone();
                let bytes = std::fs::read(&bin).unwrap();
                if !after_quote {
                    std::fs::remove_file(&bin).unwrap();
                }
                let (s, mut rx) = shared_fixture(cfg, t.path());
                let tx = debate::runner::spawn(s);
                let id = next_id();
                tx.send(D::Prepare(setup(), id)).unwrap();
                if after_quote {
                    let quote = priced(&mut rx, id).await;
                    assert_eq!(quote.lines[0].micros, 0);
                    std::fs::remove_file(&bin).unwrap();
                    tx.send(D::Approve).unwrap();
                }
                while !matches!(next(&mut rx, id).await, E::SeatIssue { .. }) {}
                tx.send(D::Decide(Decision::Fallback)).unwrap();
                if after_quote {
                    while !matches!(next(&mut rx, id).await, E::SeatConsent { .. }) {}
                    tx.send(D::Decide(Decision::Consent)).unwrap();
                } else {
                    let quote = priced(&mut rx, id).await;
                    assert!(quote.lines[0].micros > 0);
                    tx.send(D::Approve).unwrap();
                }
                if after_quote {
                    while !matches!(next(&mut rx, id).await, E::SeatIssue { .. }) {}
                } else {
                    while !matches!(next(&mut rx, id).await, E::Turn(0, TurnEv::Failed { .. })) {}
                }
                assert_eq!(server.chat_requests(A), 3);
                std::fs::write(&bin, bytes).unwrap();
                std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o700)).unwrap();
                tx.send(D::Decide(Decision::Recheck)).unwrap();
                loop {
                    match next(&mut rx, id).await {
                        E::SeatIssue { role, problems } => {
                            assert_eq!(role, Role::A);
                            assert_eq!(problems[0].outcome, cli_seats::health::CliOutcome::Quota);
                            break;
                        }
                        E::Failed(e) => panic!("{e}"),
                        _ => {}
                    }
                }
                assert_eq!(
                    server.chat_requests(A),
                    3,
                    "a paid override already consumed the role allowance"
                );
                tx.send(D::Decide(Decision::Fallback)).unwrap();
                while !matches!(next(&mut rx, id).await, E::SeatConsent { .. }) {}
                assert_eq!(server.chat_requests(A), 3);
                assert_eq!(server.chat_requests(J), 0);
                tx.send(D::Stop).unwrap();
            }
        }
    }
    #[tokio::test]
    async fn debate_recheck_clears_only_the_failing_cli_kind() {
        let t = workspace::test_dir();
        let server = server().await;
        let cfg = cfg(t.path(), &server.base_url, "ok", None);
        let pin = cfg.cli.pins[&CliKind::Muse].clone();
        let (s, _) = shared_fixture(cfg, t.path());
        let health = cli_seats::health::Health {
            version: "fixture".into(),
            flags_ok: true,
            missing_flags: vec![],
            auth: cli_seats::health::Auth::Plan,
            detail: String::new(),
            outcome: None,
        };
        for kind in [CliKind::Muse, CliKind::Claude] {
            s.cli_health
                .lock()
                .unwrap()
                .insert(kind, pin.clone(), None, health.clone());
        }
        s.clear_debate_health("debate_a");
        assert!(
            s.cli_health
                .lock()
                .unwrap()
                .get(CliKind::Muse, &pin, None)
                .is_none()
        );
        assert!(
            s.cli_health
                .lock()
                .unwrap()
                .get(CliKind::Claude, &pin, None)
                .is_some()
        );
    }
    #[tokio::test]
    async fn retired_fallback_preserves_completed_turn_and_allows_judging() {
        let t = workspace::test_dir();
        let server = server().await;
        server.behave(B, support::Reply::Status(400), 0, None);
        let mut cfg = cfg(t.path(), &server.base_url, "ok", Some("debate_a"));
        cfg.fallback_models = vec!["retired/model".into()];
        let (s, mut rx) = shared_fixture(cfg, t.path());
        let tx = debate::runner::spawn(s);
        let id = next_id();
        tx.send(D::Prepare(setup(), id)).unwrap();
        priced(&mut rx, id).await;
        tx.send(D::Approve).unwrap();
        let mut completed = 0;
        loop {
            match next(&mut rx, id).await {
                E::Turn(0, TurnEv::Done { .. }) => completed += 1,
                E::Turn(1, TurnEv::Failed { .. }) => break,
                E::Failed(e) => panic!("{e}"),
                _ => {}
            }
        }
        tx.send(D::Decide(Decision::Fallback)).unwrap();
        loop {
            match next(&mut rx, id).await {
                E::Turn(1, TurnEv::Failed { can_fallback, .. }) => {
                    assert!(!can_fallback);
                    break;
                }
                E::Failed(e) => panic!("lost transcript: {e}"),
                _ => {}
            }
        }
        tx.send(D::Decide(Decision::EndAndJudge)).unwrap();
        while !matches!(next(&mut rx, id).await, E::Finished) {}
        assert_eq!(completed, 1);
        assert_eq!(server.chat_requests(J), 1);
        assert_eq!(server.chat_requests("retired/model"), 0);
    }
    #[tokio::test]
    async fn summary_estimate_uses_independent_cancellation_after_stop() {
        let t = workspace::test_dir();
        let server = server().await;
        let cfg = cfg(t.path(), &server.base_url, "ok", Some("leader"));
        let (s, mut rx) = shared_fixture(cfg, t.path());
        s.run_cancel.lock().unwrap().cancel();
        let tx = debate::runner::spawn(s.clone());
        let id = next_id();
        tx.send(D::EstimateSummary(setup(), id)).unwrap();
        assert_eq!(priced(&mut rx, id).await.total(), 0);
        assert!(
            s.run_cancel.lock().unwrap().is_cancelled(),
            "estimate must not revive another run"
        );
        assert!(!t.path().join("fixture/spawns").exists());
    }
    #[tokio::test]
    async fn claude_shaped_debate_has_two_turns_blind_judge_and_no_paid_requests() {
        let t = workspace::test_dir();
        let server = server().await;
        let mut cfg = cfg(t.path(), &server.base_url, "ok", None);
        let bin = fakecli::write(&t.path().join("claude-fixture"), "claude-success");
        let mut pin = cfg.cli.pins.remove(&CliKind::Muse).unwrap();
        pin.bin = bin.clone();
        pin.version = "2.1.346 (Claude Code)".into();
        pin.runtime_sha256 = None;
        pin.sha256 = cli_seats::detect::hash(&bin).unwrap();
        cfg.cli.pins.insert(CliKind::Claude, pin);
        cfg.cli.fake_env.insert(
            "CLAUDE_CODE_OAUTH_TOKEN".into(),
            "synthetic-plan-token".into(),
        );
        cfg.seats
            .values_mut()
            .for_each(|kind| *kind = CliKind::Claude);
        let (s, mut rx) = shared_fixture(cfg, t.path());
        let tx = debate::runner::spawn(s);
        let id = next_id();
        tx.send(D::Prepare(setup(), id)).unwrap();
        assert_eq!(priced(&mut rx, id).await.total(), 0);
        tx.send(D::Approve).unwrap();
        let mut transcript = Vec::new();
        let mut ruled = false;
        loop {
            match next(&mut rx, id).await {
                E::Turn(i, TurnEv::Done { text, model, .. }) => {
                    assert_eq!(model, "cli:claude");
                    transcript.push(rules::Turn {
                        backend: None,
                        round: rules::round_of(i),
                        side: rules::speaker(i),
                        text,
                    });
                }
                E::Judge(TurnEv::Prompt { system, user, .. }) => {
                    let body = format!("{system:?}{user}");
                    for name in ["claude", A, B, J] {
                        assert!(!body.contains(name));
                    }
                }
                E::Judge(TurnEv::Done { model, .. }) => {
                    assert_eq!(model, "cli:claude");
                    ruled = true;
                }
                E::SeatIssue { problems, .. } => panic!("{problems:?}"),
                E::Failed(e) => panic!("{e}"),
                E::Finished => break,
                _ => {}
            }
        }
        assert_eq!(transcript.len(), 2);
        assert!(ruled);
        let log = rules::log_markdown(
            QUESTION,
            ["cli:claude", "cli:claude"],
            &rules::positions(QUESTION),
            "cli:claude",
            1,
            &transcript,
            None,
        );
        std::fs::write(t.path().join("debate-log.md"), &log).unwrap();
        assert_eq!(rules::parse_log(&log).unwrap().transcript.len(), 2);
        for model in [A, B, J] {
            assert_eq!(server.chat_requests(model), 0);
        }
    }
    #[tokio::test]
    async fn automatic_paid_failure_consumes_allowance_and_recheck_cannot_spend() {
        for policy in [
            FailurePolicy::OpenRouter,
            FailurePolicy::Fallbacks,
            FailurePolicy::Ask,
            FailurePolicy::Fail,
        ] {
            let t = workspace::test_dir();
            let server = server().await;
            server.behave(A, support::Reply::Status(503), 0, None);
            let mut cfg = cfg(t.path(), &server.base_url, "quota", Some("debate_a"));
            cfg.cli.on_failure = policy;
            let (s, mut rx) = shared_fixture(cfg, t.path());
            let tx = debate::runner::spawn(s);
            let id = next_id();
            tx.send(D::Prepare(setup(), id)).unwrap();
            priced(&mut rx, id).await;
            tx.send(D::Approve).unwrap();
            let automatic = matches!(policy, FailurePolicy::OpenRouter | FailurePolicy::Fallbacks);
            if !automatic {
                while !matches!(next(&mut rx, id).await, E::SeatIssue { .. }) {}
                assert_eq!(server.chat_requests(A), 0);
                tx.send(D::Decide(Decision::Fallback)).unwrap();
                while !matches!(next(&mut rx, id).await, E::SeatConsent { .. }) {}
                tx.send(D::Decide(Decision::Consent)).unwrap();
            }
            loop {
                if let E::SeatIssue { problems, .. } = next(&mut rx, id).await {
                    assert_eq!(problems[0].outcome, cli_seats::health::CliOutcome::Quota);
                    if !automatic {
                        assert!(
                            problems[0].detail.contains("OpenRouter attempt failed"),
                            "{:?}",
                            problems
                        );
                        let choices = Role::A.recovery_choices(&problems);
                        assert!(!choices[0].contains("recommended"));
                        assert!(choices[1].contains("recommended"));
                    }
                    break;
                }
            }
            assert_eq!(server.chat_requests(A), 3);
            tx.send(D::Decide(Decision::Recheck)).unwrap();
            while !matches!(next(&mut rx, id).await, E::SeatIssue { .. }) {}
            assert_eq!(
                server.chat_requests(A),
                3,
                "Recheck retries only the CLI: {policy:?}"
            );
            tx.send(D::Decide(Decision::Fallback)).unwrap();
            while !matches!(next(&mut rx, id).await, E::SeatConsent { .. }) {}
            // None of these replies answers this price. They cannot abandon B or start the judge.
            for stale in [
                D::Approve,
                D::Decide(Decision::Fallback),
                D::Decide(Decision::Retry),
                D::Decide(Decision::Recheck),
            ] {
                tx.send(stale).unwrap();
            }
            assert!(
                tokio::time::timeout(Duration::from_millis(100), rx.recv())
                    .await
                    .is_err()
            );
            assert_eq!(server.chat_requests(A), 3);
            assert_eq!(server.chat_requests(J), 0);
            tx.send(D::Decide(Decision::Back)).unwrap();
            while !matches!(next(&mut rx, id).await, E::SeatIssue { .. }) {}
            tx.send(D::Decide(Decision::Fallback)).unwrap();
            while !matches!(next(&mut rx, id).await, E::SeatConsent { .. }) {}
            server.behave(
                A,
                support::Reply::Text("Recovered A".into()),
                0,
                Some(0.001),
            );
            tx.send(D::Decide(Decision::Consent)).unwrap();
            while !matches!(next(&mut rx, id).await, E::Finished) {}
            assert_eq!(server.chat_requests(A), 4);
        }
    }

    #[tokio::test]
    async fn automatic_paid_allowance_is_once_per_role_across_rounds() {
        for policy in [FailurePolicy::OpenRouter, FailurePolicy::Fallbacks] {
            let t = workspace::test_dir();
            let server = server().await;
            let mut cfg = cfg(t.path(), &server.base_url, "quota", Some("debate_a"));
            cfg.cli.on_failure = policy;
            let (s, mut rx) = shared_fixture(cfg, t.path());
            let tx = debate::runner::spawn(s);
            let id = next_id();
            let mut setup = setup();
            setup.rounds = 2;
            tx.send(D::Prepare(setup, id)).unwrap();
            priced(&mut rx, id).await;
            tx.send(D::Approve).unwrap();
            while !matches!(next(&mut rx, id).await, E::SeatIssue { role: Role::A, .. }) {}
            assert_eq!(server.chat_requests(A), 1);
            tx.send(D::Decide(Decision::Fallback)).unwrap();
            while !matches!(next(&mut rx, id).await, E::SeatConsent { .. }) {}
            assert_eq!(server.chat_requests(A), 1);
            tx.send(D::Decide(Decision::Consent)).unwrap();
            while !matches!(next(&mut rx, id).await, E::Finished) {}
            assert_eq!(server.chat_requests(A), 2);
        }
    }

    #[tokio::test]
    async fn debate_prepare_token_survives_command_token_replacement() {
        let t = workspace::test_dir();
        let server = server().await;
        let (s, _rx) = shared_fixture(cfg(t.path(), &server.base_url, "ok", None), t.path());
        s.prepare_debate(&D::Prepare(setup(), next_id()));
        let prepare = s.debate_prepare_cancel.lock().unwrap().clone();
        let command = tokio_util::sync::CancellationToken::new();
        *s.run_cancel.lock().unwrap() = command.clone();
        s.prepare_debate(&D::Stop);
        assert!(prepare.is_cancelled());
        assert!(!command.is_cancelled());
        s.prepare_debate(&D::Prepare(setup(), next_id()));
        assert!(!s.debate_prepare_cancel.lock().unwrap().is_cancelled());
    }

    #[tokio::test]
    async fn changed_price_alternatives_require_their_own_capped_chain_approval() {
        for available in [true, false] {
            let t = workspace::test_dir();
            let server = server().await;
            let mut cfg = cfg(t.path(), &server.base_url, "ok", Some("debate_a"));
            cfg.fallback_models = vec![
                if available {
                    "vendor/fallback"
                } else {
                    "retired/model"
                }
                .into(),
            ];
            std::fs::write(t.path().join("fixture/answer"), "x".repeat(12000)).unwrap();
            server.behave(
                "vendor/fallback",
                support::Reply::Text("Alternative B".into()),
                0,
                Some(0.001),
            );
            let (s, mut rx) = shared_fixture(cfg, t.path());
            let tx = debate::runner::spawn(s);
            let id = next_id();
            tx.send(D::Prepare(setup(), id)).unwrap();
            priced(&mut rx, id).await;
            tx.send(D::Approve).unwrap();
            loop {
                if let E::SeatConsent {
                    role: Role::B,
                    can_fallback,
                    ..
                } = next(&mut rx, id).await
                {
                    assert_eq!(can_fallback, available);
                    break;
                }
            }
            if !available {
                tx.send(D::Stop).unwrap();
                continue;
            }
            tx.send(D::Decide(Decision::Fallback)).unwrap();
            let q = loop {
                match next(&mut rx, id).await {
                    E::SeatConsent {
                        quote,
                        can_fallback,
                        ..
                    } => {
                        assert!(!can_fallback);
                        break quote;
                    }
                    E::Turn(1, TurnEv::Running) => {
                        panic!("alternative dispatched before its price approval")
                    }
                    _ => {}
                }
            };
            assert_eq!(q.lines[0].model, "vendor/fallback");
            assert!(q.total() > 0);
            assert!(server.chat_bodies().is_empty());
            tx.send(D::Decide(Decision::Consent)).unwrap();
            while !matches!(next(&mut rx, id).await, E::Turn(1, TurnEv::Done { .. })) {}
            let bodies = server.chat_bodies();
            let body = bodies
                .iter()
                .find(|b| b["model"] == "vendor/fallback")
                .unwrap();
            assert!(body["max_tokens"].as_u64().unwrap() <= rules::TURN_TOKENS);
            tx.send(D::Stop).unwrap();
        }
    }

    #[tokio::test]
    async fn routed_summary_handoff_releases_the_previous_legacy_hold() {
        let t = workspace::test_dir();
        let server = server().await;
        server.behave(B, support::Reply::Status(400), 0, None);
        let (s, mut rx) = shared_fixture(
            cfg(t.path(), &server.base_url, "ok", Some("leader")),
            t.path(),
        );
        let tx = debate::runner::spawn(s.clone());
        let id = next_id();
        tx.send(D::Prepare(setup(), id)).unwrap();
        priced(&mut rx, id).await;
        tx.send(D::Approve).unwrap();
        while !matches!(next(&mut rx, id).await, E::Turn(1, TurnEv::Failed { .. })) {}
        assert!(s.ledger.lock().unwrap().held() > 0);
        let summary_id = next_id();
        tx.send(D::PrepareSummary(
            debate::runner::SummaryJob {
                prompt: QUESTION.into(),
                rounds: 1,
                transcript: vec![],
                ruling: String::new(),
            },
            summary_id,
        ))
        .unwrap();
        priced(&mut rx, summary_id).await;
        assert_eq!(s.ledger.lock().unwrap().held(), 0);
        tx.send(D::Stop).unwrap();
        assert_eq!(server.chat_requests(J), 0);
    }

    #[tokio::test]
    async fn initial_quote_ignores_stale_recovery_answers() {
        let t = workspace::test_dir();
        let server = server().await;
        let (s, mut rx) = shared_fixture(cfg(t.path(), &server.base_url, "ok", None), t.path());
        let tx = debate::runner::spawn(s);
        let id = next_id();
        tx.send(D::Prepare(setup(), id)).unwrap();
        let q = priced(&mut rx, id).await;
        assert!(q.title.contains("Muse"));
        assert!(!q.title.contains("vendor/"));
        for decision in [
            Decision::Fallback,
            Decision::EndAndJudge,
            Decision::Retry,
            Decision::Recheck,
        ] {
            tx.send(D::Decide(decision)).unwrap();
        }
        assert!(
            tokio::time::timeout(Duration::from_millis(80), rx.recv())
                .await
                .is_err()
        );
        assert!(!t.path().join("fixture/spawns").exists());
        tx.send(D::Approve).unwrap();
        while !matches!(next(&mut rx, id).await, E::Finished) {}
    }

    #[tokio::test]
    async fn hard_context_plan_failure_retains_terminal_turn_and_saves_log() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
        let t = workspace::test_dir();
        let server = server().await;
        let entries = [A, B, J, "vendor/own"].map(|model| {
            let mut entry = support::price_entry(model, "0.000001", "0.000004");
            if model == B {
                entry["context_length"] = serde_json::json!(8000);
            }
            entry
        });
        server.set_listing(serde_json::json!({"data":entries}));
        let cfg = cfg(t.path(), &server.base_url, "ok", Some("debate_a"));
        let answer = "A completed argument. ".repeat(1400);
        std::fs::write(t.path().join("fixture/answer"), &answer).unwrap();
        let (s, mut rx) = shared_fixture(cfg, t.path());
        let tx = debate::runner::spawn(s);
        let (ui_tx, mut ui_rx) = tokio::sync::mpsc::unbounded_channel();
        let mut terminal =
            debate::Debate::open(ui_tx, t.path().into(), false, Default::default(), true);
        while ui_rx.try_recv().is_ok() {}
        terminal.phase = debate::Phase::Prompt;
        terminal.picks = [A.into(), B.into(), J.into()];
        terminal.rounds = 1;
        terminal.set_question(QUESTION);
        let enter = || KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
        terminal.key(enter(), Duration::ZERO);
        let Cmd::Debate(prepare @ D::Prepare(_, id)) = ui_rx.try_recv().unwrap() else {
            panic!("prepare")
        };
        tx.send(prepare).unwrap();
        loop {
            let ev = next(&mut rx, id).await;
            let quote = matches!(ev, E::Quote { .. });
            let failed = matches!(ev, E::Failed(_));
            assert!(!matches!(ev, E::Judge(_) | E::Finished));
            terminal.event(ev, Duration::ZERO);
            if quote {
                terminal.key(enter(), Duration::ZERO);
                assert!(matches!(ui_rx.try_recv().unwrap(), Cmd::Debate(D::Approve)));
                tx.send(D::Approve).unwrap();
            }
            if failed {
                break;
            }
        }
        assert_eq!(terminal.phase, debate::Phase::End);
        let live = terminal.live.as_ref().unwrap();
        assert_eq!(live.transcript.len(), 1);
        assert_eq!(live.transcript[0].text, answer.trim());
        assert_eq!(live.states[1], debate::TurnState::Failed);
        assert!(terminal.log_saved);
        let log = std::fs::read_to_string(terminal.saved.first().unwrap()).unwrap();
        assert_eq!(
            rules::parse_log(&log).unwrap().transcript[0].text,
            answer.trim()
        );
        assert_eq!(server.chat_requests(B), 0);
        assert_eq!(server.chat_requests(J), 0);
    }

    #[tokio::test]
    async fn growing_cli_answer_requires_new_price_for_mixed_paid_turn() {
        let t = workspace::test_dir();
        let server = server().await;
        let cfg = cfg(t.path(), &server.base_url, "ok", Some("debate_a"));
        std::fs::write(t.path().join("fixture/answer"), "x".repeat(12000)).unwrap();
        let (s, mut rx) = shared_fixture(cfg, t.path());
        let tx = debate::runner::spawn(s);
        let id = next_id();
        tx.send(D::Prepare(setup(), id)).unwrap();
        priced(&mut rx, id).await;
        tx.send(D::Approve).unwrap();
        loop {
            match next(&mut rx, id).await {
                E::SeatConsent { role: Role::B, .. } => break,
                E::Turn(1, TurnEv::Running) => panic!("unapproved larger prompt"),
                E::Failed(e) => panic!("{e}"),
                _ => {}
            }
        }
        assert_eq!(server.chat_requests(B), 0);
        server.behave(B, support::Reply::Status(503), 0, None);
        tx.send(D::Decide(Decision::Consent)).unwrap();
        while !matches!(next(&mut rx, id).await, E::Turn(1, TurnEv::Failed { .. })) {}
        server.behave(
            B,
            support::Reply::Text("Recovered B".into()),
            0,
            Some(0.001),
        );
        tx.send(D::Decide(Decision::Retry)).unwrap();
        loop {
            match next(&mut rx, id).await {
                E::SeatConsent { role: Role::B, .. } => panic!("approved bound was lost"),
                E::Turn(1, TurnEv::Done { .. }) => break,
                _ => {}
            }
        }
        tx.send(D::Stop).unwrap();
    }

    #[tokio::test]
    async fn routed_all_openrouter_script_matches_legacy_prompts_transcript_and_log() {
        let mut receipts = Vec::new();
        for routed in [false, true] {
            let t = workspace::test_dir();
            let server = server().await;
            let cfg = cfg_for_plain(t.path(), &server.base_url);
            let (s, mut rx) = shared_fixture(cfg, t.path());
            let tx = if routed {
                debate::seats::spawn(s)
            } else {
                debate::runner::spawn(s)
            };
            let id = next_id();
            tx.send(D::Prepare(setup(), id)).unwrap();
            priced(&mut rx, id).await;
            tx.send(D::Approve).unwrap();
            let mut script = Vec::new();
            let mut transcript = Vec::new();
            let mut ruling = String::new();
            loop {
                match next(&mut rx, id).await {
                    E::Turn(
                        i,
                        TurnEv::Prompt {
                            label,
                            model,
                            system,
                            user,
                        },
                    ) => script.push(format!("turn:{i}:{label}:{model}:{system:?}:{user}")),
                    E::Judge(TurnEv::Prompt {
                        label,
                        model,
                        system,
                        user,
                    }) => script.push(format!("judge:{label}:{model}:{system:?}:{user}")),
                    E::Turn(i, TurnEv::Done { text, .. }) => transcript.push(rules::Turn {
                        backend: None,
                        round: rules::round_of(i),
                        side: rules::speaker(i),
                        text,
                    }),
                    E::Judge(TurnEv::Done { text, .. }) => ruling = text,
                    E::SeatConsent { .. } => panic!("same scripted short prompts fit the quote"),
                    E::Finished => break,
                    E::Failed(e) => panic!("{e}"),
                    _ => {}
                }
            }
            let log = rules::log_markdown(
                QUESTION,
                [A, B],
                &rules::positions(QUESTION),
                J,
                1,
                &transcript,
                Some(&rules::parse_verdict(&ruling)),
            );
            receipts.push((script, format!("{transcript:?}"), log));
        }
        assert_eq!(receipts[0], receipts[1]);
    }
    #[tokio::test]
    async fn one_round_fake_debate_saves_log_without_openrouter_turns_and_blind_judge() {
        let t = workspace::test_dir();
        let server = server().await;
        let mut cfg = cfg(t.path(), &server.base_url, "ok", None);
        cfg.seats.insert("leader".into(), CliKind::Muse);
        let (cmd, mut rx) = spawn(
            cfg,
            t.path().into(),
            Arc::new(Mutex::new(money::Ledger::in_memory())),
        )
        .unwrap();
        let defaults = rules::Defaults {
            ids: [A.into(), B.into(), J.into()],
            rounds: 1,
            ..Default::default()
        };
        let mut d = debate::Debate::open(cmd.clone(), t.path().into(), false, defaults, true);
        while d.phase == debate::Phase::Loading {
            if let Ev::Debate(ev) = event(&mut rx).await {
                d.event(ev, Duration::ZERO);
            }
        }
        d.set_question(QUESTION);
        d.key(
            crossterm::event::KeyEvent::new(
                crossterm::event::KeyCode::Enter,
                crossterm::event::KeyModifiers::NONE,
            ),
            Duration::ZERO,
        );
        let mut saw_baseline = false;
        let mut judge_prompt = false;
        loop {
            if let Ev::Debate(ev) = event(&mut rx).await {
                if let E::For(_, inner) = &ev {
                    match inner.as_ref() {
                        E::Seats(seats) => {
                            assert_eq!(seats.cli.len(), 3);
                            assert!(seats.savings.baseline_typical.unwrap() > 0);
                            saw_baseline = true;
                        }
                        E::Quote { quote, .. } => {
                            assert_eq!(quote.total(), 0);
                            assert!(quote.extra.is_none());
                        }
                        E::Judge(TurnEv::Prompt { system, user, .. }) => {
                            let body = format!("{} {user}", system.as_deref().unwrap_or_default());
                            for name in [A, B, J, "codex", "muse", "claude"] {
                                assert!(!body.contains(name), "{name}: {body}");
                            }
                            judge_prompt = true;
                        }
                        E::Failed(e) => panic!("{e}"),
                        E::SeatIssue { problems, .. } => panic!("{problems:?}"),
                        _ => {}
                    }
                }
                d.event(ev, Duration::ZERO);
                if matches!(d.phase, debate::Phase::Consent { .. }) {
                    if let Ok(root) = std::env::var("SQUAD_P7B_CAPTURE") {
                        let mut buffer = ratatui::buffer::Buffer::empty(
                            ratatui::layout::Rect::new(0, 0, 80, 24),
                        );
                        d.render(
                            &crate::app::Look::plain(),
                            Duration::ZERO,
                            buffer.area,
                            &mut buffer,
                        );
                        let text = buffer
                            .content
                            .chunks(80)
                            .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
                            .collect::<Vec<_>>()
                            .join("\n");
                        std::fs::write(
                            std::path::Path::new(&root).join("tui-actual-quote.txt"),
                            text,
                        )
                        .unwrap();
                    }
                    d.key(
                        crossterm::event::KeyEvent::new(
                            crossterm::event::KeyCode::Enter,
                            crossterm::event::KeyModifiers::NONE,
                        ),
                        Duration::ZERO,
                    );
                }
                if matches!(d.phase, debate::Phase::Ruling | debate::Phase::End) {
                    break;
                }
            }
        }
        assert!(saw_baseline && judge_prompt);
        assert_eq!(d.live.as_ref().unwrap().transcript.len(), 2);
        d.phase = debate::Phase::End;
        d.key(
            crossterm::event::KeyEvent::new(
                crossterm::event::KeyCode::Char('2'),
                crossterm::event::KeyModifiers::NONE,
            ),
            Duration::ZERO,
        );
        assert!(d.log_saved, "{:?}", d.notice);
        let log = std::fs::read_to_string(&d.saved[0]).unwrap();
        assert_eq!(rules::parse_log(&log).unwrap().transcript.len(), 2);
        assert!(
            log.lines()
                .any(|line| line.starts_with("- Judge:") && line.contains("cli:muse")),
            "{log}"
        );
        for model in [A, B, J] {
            assert_eq!(server.chat_requests(model), 0);
        }
        assert_eq!(
            std::fs::read_to_string(t.path().join("fixture/spawns"))
                .unwrap()
                .lines()
                .count(),
            3
        );
        d.key(
            crossterm::event::KeyEvent::new(
                crossterm::event::KeyCode::Char('3'),
                crossterm::event::KeyModifiers::NONE,
            ),
            Duration::ZERO,
        );
        while !d.summary_saved {
            if let Ev::Debate(ev) = event(&mut rx).await {
                d.event(ev, Duration::ZERO);
                if matches!(d.phase, debate::Phase::Consent { .. }) {
                    d.key(
                        crossterm::event::KeyEvent::new(
                            crossterm::event::KeyCode::Enter,
                            crossterm::event::KeyModifiers::NONE,
                        ),
                        Duration::ZERO,
                    );
                }
            }
        }
        assert!(
            d.saved
                .iter()
                .any(|p| p.to_string_lossy().contains("summary"))
        );
        assert_eq!(server.chat_requests("vendor/own"), 0);
        assert_eq!(
            std::fs::read_to_string(t.path().join("fixture/spawns"))
                .unwrap()
                .lines()
                .count(),
            4
        );
    }
    #[tokio::test]
    async fn debate_quota_rows_pause_ask_and_fail_until_priced_chosen_model_consent() {
        for policy in [FailurePolicy::Ask, FailurePolicy::Fail] {
            for (seat, role, model) in [
                ("debate_a", Role::A, A),
                ("debate_b", Role::B, B),
                ("debate_judge", Role::Judge, J),
                ("leader", Role::Summary, "vendor/own"),
            ] {
                let t = workspace::test_dir();
                let server = server().await;
                let mut cfg = cfg(t.path(), &server.base_url, "quota", Some(seat));
                cfg.cli.on_failure = policy;
                let defaults_file = t.path().join("debate-defaults.env");
                std::fs::write(&defaults_file,"SQUAD_DEBATE_MODEL_A=defaults/a\nSQUAD_DEBATE_MODEL_B=defaults/b\nSQUAD_DEBATE_JUDGE=defaults/judge\n").unwrap();
                let defaults = rules::Defaults::from_env(t.path(), Some(&defaults_file));
                assert_ne!(defaults.ids[0], setup().a);
                assert_ne!(defaults.ids[1], setup().b);
                assert_ne!(defaults.ids[2], setup().judge);
                cfg.env_file = Some(defaults_file);

                let (cmd, mut rx) = spawn(
                    cfg,
                    t.path().into(),
                    Arc::new(Mutex::new(money::Ledger::in_memory())),
                )
                .unwrap();
                let id = next_id();
                if role == Role::Summary {
                    send(
                        &cmd,
                        D::PrepareSummary(
                            debate::runner::SummaryJob {
                                prompt: QUESTION.into(),
                                rounds: 1,
                                transcript: vec![],
                                ruling: "A wins".into(),
                            },
                            id,
                        ),
                    );
                } else {
                    send(&cmd, D::Prepare(setup(), id));
                }
                priced(&mut rx, id).await;
                send(&cmd, D::Approve);
                loop {
                    match next(&mut rx, id).await {
                        E::SeatIssue { role: r, problems } => {
                            assert_eq!(r, role);
                            assert_eq!(problems[0].outcome, cli_seats::health::CliOutcome::Quota);
                            assert!(r.choices()[0].contains("recommended"));
                            assert!(!r.choices().join(" ").contains("Leave this seat out"));
                            break;
                        }
                        E::Failed(e) => panic!("{e}"),
                        _ => {}
                    }
                }
                let before = server.chat_requests(model);
                assert_eq!(before, 0);
                tokio::time::sleep(Duration::from_millis(25)).await;
                assert_eq!(server.chat_requests(model), before);
                send(&cmd, D::Decide(Decision::Fallback));
                loop {
                    if let E::SeatConsent { role: r, quote, .. } = next(&mut rx, id).await {
                        assert_eq!(r, role);
                        assert_eq!(quote.lines[0].model, model);
                        assert!(quote.total() > 0);
                        break;
                    }
                }
                assert_eq!(server.chat_requests(model), 0);
                send(&cmd, D::Decide(Decision::Consent));
                loop {
                    let ev = next(&mut rx, id).await;
                    if matches!(ev, E::Finished | E::Summary(TurnEv::Done { .. })) {
                        break;
                    }
                    if let E::Failed(e) = ev {
                        panic!("{e}");
                    }
                }
                assert_eq!(server.chat_requests(model), 1);
                assert_eq!(server.chat_requests("vendor/fallback"), 0);
            }
        }
    }
    #[tokio::test]
    async fn debate_recheck_resumes_same_turn_once_and_keeps_current_id_case38() {
        let t = workspace::test_dir();
        let server = server().await;
        let cfg = cfg(t.path(), &server.base_url, "ok", None);
        // A reversible external marker makes only the first model call fail; the pin remains unchanged.
        let bin = cfg.cli.pins[&CliKind::Muse].bin.clone();
        let script = std::fs::read_to_string(&bin).unwrap().replace(
            "if BEHAVIOR == 'quota':",
            "if os.path.exists(ROOT+'/fail-now') or BEHAVIOR == 'quota':",
        );
        std::fs::write(&bin, script).unwrap();
        let mut cfg = cfg;
        cfg.cli.pins.get_mut(&CliKind::Muse).unwrap().sha256 =
            cli_seats::detect::hash(&bin).unwrap();
        std::fs::write(t.path().join("fixture/fail-now"), "").unwrap();
        let (cmd, mut rx) = spawn(
            cfg,
            t.path().into(),
            Arc::new(Mutex::new(money::Ledger::in_memory())),
        )
        .unwrap();
        let id = next_id();
        send(&cmd, D::Prepare(setup(), id));
        priced(&mut rx, id).await;
        send(&cmd, D::Approve);
        loop {
            if let E::SeatIssue { role, .. } = next(&mut rx, id).await {
                assert_eq!(role, Role::A);
                break;
            }
        }
        std::fs::remove_file(t.path().join("fixture/fail-now")).unwrap();
        send(&cmd, D::Decide(Decision::Recheck));
        let mut done = Vec::new();
        loop {
            match next(&mut rx, id).await {
                E::Turn(i, TurnEv::Done { .. }) => done.push(i),
                E::Finished => break,
                _ => {}
            }
        }
        assert_eq!(done, [0, 1]);
        assert_eq!(
            std::fs::read_to_string(t.path().join("fixture/spawns"))
                .unwrap()
                .lines()
                .count(),
            4
        );
        for model in [A, B, J] {
            assert_eq!(server.chat_requests(model), 0);
        }
    }
    #[tokio::test]
    async fn debate_d17_bound_counts_routed_fallback_once_and_retries_only_openrouter() {
        for policy in [
            FailurePolicy::Ask,
            FailurePolicy::Fail,
            FailurePolicy::OpenRouter,
            FailurePolicy::Fallbacks,
        ] {
            let t = workspace::test_dir();
            let server = server().await;
            let mut cfg = cfg(t.path(), &server.base_url, "ok", Some("debate_a"));
            cfg.cli.on_failure = policy;
            let (cmd, mut rx) = spawn(
                cfg,
                t.path().into(),
                Arc::new(Mutex::new(money::Ledger::in_memory())),
            )
            .unwrap();
            let id = next_id();
            send(&cmd, D::Prepare(setup(), id));
            let quote = priced(&mut rx, id).await;
            assert_eq!(quote.lines[0].micros, 0);
            let base = quote.base_total();
            let extra = quote.extra.unwrap().micros;
            if matches!(policy, FailurePolicy::Ask | FailurePolicy::Fail) {
                assert_eq!(extra, base * 2);
            } else {
                let s = setup();
                let system =
                    rules::debater_system(rules::Side::A, &rules::positions(QUESTION), QUESTION);
                let user = rules::debater_user(QUESTION, 0, s.rounds, &[]);
                // Compare policy bound with an all-OpenRouter quote of the same prompts.
                send(&cmd, D::Stop);
                let mut cfg = cfg_for_plain(t.path(), &server.base_url);
                cfg.cli.on_failure = FailurePolicy::Ask;
                let (plain, mut events) = spawn(
                    cfg,
                    t.path().into(),
                    Arc::new(Mutex::new(money::Ledger::in_memory())),
                )
                .unwrap();
                let plain_id = next_id();
                send(&plain, D::Prepare(s, plain_id));
                let full = priced(&mut events, plain_id).await;
                assert_eq!(
                    extra,
                    base * 2 + full.lines[0].micros * 3,
                    "{system} {user}"
                );
            }
            send(&cmd, D::Stop);
        }
    }

    #[tokio::test]
    async fn debate_preflight_fallback_is_priced_once_and_recheck_spawns_once() {
        for decision in [Decision::Fallback, Decision::Recheck, Decision::Retry] {
            let recheck = decision != Decision::Fallback;
            let t = workspace::test_dir();
            let server = server().await;
            let cfg = cfg(t.path(), &server.base_url, "ok", Some("debate_a"));
            let bin = cfg.cli.pins[&CliKind::Muse].bin.clone();
            let bytes = std::fs::read(&bin).unwrap();
            std::fs::remove_file(&bin).unwrap();
            let (cmd, mut rx) = spawn(
                cfg,
                t.path().into(),
                Arc::new(Mutex::new(money::Ledger::in_memory())),
            )
            .unwrap();
            let id = next_id();
            send(&cmd, D::Prepare(setup(), id));
            loop {
                if let E::SeatIssue { role, problems } = next(&mut rx, id).await {
                    assert_eq!(role, Role::A);
                    assert_eq!(problems[0].outcome, cli_seats::health::CliOutcome::Missing);
                    break;
                }
            }
            for model in [A, B, J] {
                assert_eq!(server.chat_requests(model), 0);
            }
            if recheck {
                std::fs::write(&bin, bytes).unwrap();
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o700)).unwrap();
            }
            send(&cmd, D::Decide(decision));
            let quote = priced(&mut rx, id).await;
            assert_eq!(quote.lines[0].micros == 0, recheck);
            assert!(!t.path().join("fixture/spawns").exists());
            send(&cmd, D::Approve);
            loop {
                match next(&mut rx, id).await {
                    E::SeatConsent { .. } => {
                        panic!("initial fallback was already priced and approved")
                    }
                    E::Finished => break,
                    E::Failed(e) => panic!("{e}"),
                    _ => {}
                }
            }
            assert_eq!(server.chat_requests(A), usize::from(!recheck));
            if recheck {
                assert_eq!(
                    std::fs::read_to_string(t.path().join("fixture/spawns"))
                        .unwrap()
                        .lines()
                        .count(),
                    1
                );
            }
        }
    }

    fn instrument(cfg: &mut Config, extra: &str) {
        let pin = cfg.cli.pins.get_mut(&CliKind::Muse).unwrap();
        let script = std::fs::read_to_string(&pin.bin).unwrap().replace(
            "if BEHAVIOR == 'quota':",
            &format!("{extra}\nif BEHAVIOR == 'quota':"),
        );
        std::fs::write(&pin.bin, script).unwrap();
        pin.sha256 = cli_seats::detect::hash(&pin.bin).unwrap();
    }
    async fn marker(path: &std::path::Path) {
        tokio::time::timeout(Duration::from_secs(10), async {
            while !path.exists() {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn final_turn_end_decision_cannot_answer_later_judge_recovery() {
        let t = workspace::test_dir();
        let server = server().await;
        let mut cfg = cfg(t.path(), &server.base_url, "ok", None);
        instrument(
            &mut cfg,
            "count=len(open(ROOT+'/spawns').readlines())\nif count == 2:\n    open(ROOT+'/held','w').close()\n    while not os.path.exists(ROOT+'/go'): time.sleep(.005)\nif count == 3: print('quota exceeded',file=sys.stderr); sys.exit(1)",
        );
        let (s, mut rx) = shared_fixture(cfg, t.path());
        let tx = debate::runner::spawn(s);
        let id = next_id();
        tx.send(D::Prepare(setup(), id)).unwrap();
        priced(&mut rx, id).await;
        tx.send(D::Approve).unwrap();
        marker(&t.path().join("fixture/held")).await;
        tx.send(D::Decide(Decision::EndAndJudge)).unwrap();
        // A one-shot estimate is a command-channel barrier; it must leave the active job alone.
        let estimate_id = next_id();
        tx.send(D::EstimateSummary(setup(), estimate_id)).unwrap();
        loop {
            if let Ev::Debate(E::For(i, ev)) = event(&mut rx).await
                && i == estimate_id
                && matches!(*ev, E::Quote { .. })
            {
                break;
            }
        }
        std::fs::write(t.path().join("fixture/go"), "").unwrap();
        loop {
            if let E::SeatIssue { role, .. } = next(&mut rx, id).await {
                assert_eq!(role, Role::Judge);
                break;
            }
        }
        assert!(
            tokio::time::timeout(Duration::from_millis(100), rx.recv())
                .await
                .is_err(),
            "judge must wait for its own choice"
        );
        tx.send(D::Decide(Decision::Recheck)).unwrap();
        let mut judge_done = false;
        loop {
            match next(&mut rx, id).await {
                E::Judge(TurnEv::Done { .. }) => judge_done = true,
                E::Finished => break,
                E::Failed(e) => panic!("{e}"),
                _ => {}
            }
        }
        assert!(judge_done);
    }

    #[tokio::test]
    async fn mixed_roster_openrouter_failure_uses_only_configured_fallbacks() {
        for configured in [false, true] {
            let t = workspace::test_dir();
            let server = server().await;
            server.behave(B, support::Reply::Status(400), 0, None);
            server.behave(
                "vendor/fallback",
                support::Reply::Text("Recovered B".into()),
                0,
                Some(0.001),
            );
            let mut cfg = cfg(t.path(), &server.base_url, "ok", Some("debate_a"));
            if !configured {
                cfg.fallback_models.clear();
            }
            let (s, mut rx) = shared_fixture(cfg, t.path());
            let tx = debate::runner::spawn(s);
            let id = next_id();
            tx.send(D::Prepare(setup(), id)).unwrap();
            priced(&mut rx, id).await;
            tx.send(D::Approve).unwrap();
            loop {
                if let E::Turn(
                    1,
                    TurnEv::Failed {
                        can_fallback, seat, ..
                    },
                ) = next(&mut rx, id).await
                {
                    assert_eq!(can_fallback, configured);
                    assert!(seat.is_none());
                    break;
                }
            }
            tx.send(D::Decide(if configured {
                Decision::Fallback
            } else {
                Decision::EndAndJudge
            }))
            .unwrap();
            let mut recovered = false;
            loop {
                match next(&mut rx, id).await {
                    E::Turn(1, TurnEv::Done { model, .. }) => {
                        assert_eq!(model, "vendor/fallback");
                        recovered = true;
                    }
                    E::SeatConsent { quote, .. } => {
                        assert!(configured);
                        assert_eq!(quote.lines[0].model, "vendor/fallback");
                        assert_eq!(server.chat_requests("vendor/fallback"), 0);
                        tx.send(D::Decide(Decision::Consent)).unwrap();
                    }
                    E::Finished => break,
                    E::Failed(e) => panic!("{e}"),
                    _ => {}
                }
            }
            assert_eq!(recovered, configured);
            assert_eq!(
                server.chat_requests("vendor/fallback"),
                usize::from(configured)
            );
        }
    }

    #[tokio::test]
    async fn already_paid_debate_seat_price_growth_is_not_new_cli_consent() {
        let t = workspace::test_dir();
        let server = server().await;
        server.behave(
            A,
            support::Reply::Text("Short paid argument.".into()),
            0,
            None,
        );
        server.behave(
            B,
            support::Reply::Text("Long rebuttal. ".repeat(5000)),
            0,
            None,
        );
        let mut cfg = cfg(t.path(), &server.base_url, "ok", Some("debate_a"));
        cfg.cli.on_failure = FailurePolicy::OpenRouter;
        std::fs::remove_file(&cfg.cli.pins[&CliKind::Muse].bin).unwrap();
        let (s, mut rx) = shared_fixture(cfg, t.path());
        let tx = debate::runner::spawn(s);
        let id = next_id();
        let mut setup = setup();
        setup.rounds = 2;
        tx.send(D::Prepare(setup, id)).unwrap();
        while !matches!(next(&mut rx, id).await, E::SeatIssue { role: Role::A, .. }) {}
        tx.send(D::Decide(Decision::Fallback)).unwrap();
        priced(&mut rx, id).await;
        tx.send(D::Approve).unwrap();
        loop {
            match next(&mut rx, id).await {
                E::SeatConsent {
                    role,
                    recovery,
                    quote,
                    ..
                } => {
                    assert_eq!(role, Role::A);
                    assert!(!recovery, "already priced paid role needs PRICE_CHANGED");
                    assert!(quote.total() > 0);
                    assert_eq!(server.chat_requests(A), 1);
                    assert_eq!(server.chat_requests(B), 1);
                    tx.send(D::Stop).unwrap();
                    break;
                }
                E::SeatIssue { problems, .. } => panic!("{problems:?}"),
                E::Failed(e) => panic!("{e}"),
                _ => {}
            }
        }
    }

    #[tokio::test]
    async fn multiround_paid_override_keeps_cli_recovery_and_never_configured_fallbacks() {
        let t = workspace::test_dir();
        let server = server().await;
        server.behave(A, support::Reply::Text("Paid A".into()), 200, Some(0.001));
        let mut cfg = cfg(t.path(), &server.base_url, "ok", None);
        cfg.fallback_models = vec!["vendor/fallback".into()];
        instrument(
            &mut cfg,
            "count=len(open(ROOT+'/spawns').readlines())\nif count == 1: print('quota exceeded',file=sys.stderr); sys.exit(1)",
        );
        let (s, mut rx) = shared_fixture(cfg, t.path());
        let tx = debate::runner::spawn(s);
        let id = next_id();
        let mut setup = setup();
        setup.rounds = 2;
        tx.send(D::Prepare(setup, id)).unwrap();
        priced(&mut rx, id).await;
        tx.send(D::Approve).unwrap();
        let mut consent_count = 0;
        let mut backed = false;
        let mut done = vec![];
        loop {
            match next(&mut rx, id).await {
                E::SeatIssue { role, problems } => {
                    assert_eq!(role, Role::A);
                    if consent_count == 2 {
                        assert!(problems[0].detail.contains("earlier CLI problem"));
                        assert!(!problems.is_empty());
                        backed = true;
                        tx.send(D::Decide(Decision::Recheck)).unwrap();
                    } else {
                        tx.send(D::Decide(Decision::Fallback)).unwrap();
                    }
                }
                E::SeatConsent {
                    role,
                    quote,
                    recovery,
                    can_fallback,
                } => {
                    assert_eq!(role, Role::A);
                    assert!(recovery, "later paid turns must retain Back to CLI choices");
                    assert!(
                        !can_fallback,
                        "CLI roles must never use configured alternatives"
                    );
                    assert_eq!(quote.title, "Run Debater A on OpenRouter");
                    consent_count += 1;
                    tx.send(D::Decide(if consent_count == 1 {
                        Decision::Consent
                    } else {
                        Decision::Back
                    }))
                    .unwrap();
                }
                E::Turn(i, TurnEv::Done { .. }) => done.push(i),
                E::Finished => break,
                E::Failed(e) => panic!("{e}"),
                _ => {}
            }
        }
        assert_eq!(consent_count, 2);
        assert!(backed);
        assert_eq!(done, [0, 1, 2, 3]);
        assert_eq!(server.chat_requests(A), 1);
        assert_eq!(server.chat_requests("vendor/fallback"), 0);
    }

    #[tokio::test]
    async fn multiround_recheck_preserves_turn_order_and_blind_prompts() {
        let t = workspace::test_dir();
        let server = server().await;
        let mut cfg = cfg(t.path(), &server.base_url, "ok", None);
        instrument(
            &mut cfg,
            "count=len(open(ROOT+'/spawns').readlines())\nif count == 4: print('quota exceeded',file=sys.stderr); sys.exit(1)",
        );
        let (s, mut rx) = shared_fixture(cfg, t.path());
        let tx = debate::runner::spawn(s);
        let id = next_id();
        let mut setup = setup();
        setup.rounds = 3;
        tx.send(D::Prepare(setup, id)).unwrap();
        priced(&mut rx, id).await;
        tx.send(D::Approve).unwrap();
        let mut done = vec![];
        let mut judged = false;
        loop {
            match next(&mut rx, id).await {
                E::Turn(i, TurnEv::Done { .. }) => done.push(i),
                E::SeatIssue { role, .. } => {
                    assert_eq!(role, Role::B);
                    tx.send(D::Decide(Decision::Recheck)).unwrap();
                }
                E::Judge(TurnEv::Prompt { system, user, .. }) => {
                    let body = format!("{} {user}", system.unwrap_or_default());
                    for name in [A, B, J, "codex", "muse", "claude"] {
                        assert!(!body.contains(name), "{body}");
                    }
                    for round in 1..=3 {
                        assert!(body.contains(&format!("Round {round}")), "{body}");
                    }
                    judged = true;
                }
                E::Finished => break,
                E::Failed(e) => panic!("{e}"),
                _ => {}
            }
        }
        assert_eq!(done, [0, 1, 2, 3, 4, 5]);
        assert!(judged);
        for m in [A, B, J] {
            assert_eq!(server.chat_requests(m), 0);
        }
    }

    #[tokio::test]
    async fn debate_stop_reaps_running_cli_process_group() {
        let t = workspace::test_dir();
        let server = server().await;
        let mut cfg = cfg(t.path(), &server.base_url, "grandchild", None);
        let pin = cfg.cli.pins.get_mut(&CliKind::Muse).unwrap();
        let script = std::fs::read_to_string(&pin.bin).unwrap().replace(
            "with open(ROOT+'/pid','w') as f: f.write(str(p.pid))",
            "with open(ROOT+'/pid.tmp','w') as f: f.write(str(p.pid))\n    os.replace(ROOT+'/pid.tmp',ROOT+'/pid')",
        );
        std::fs::write(&pin.bin, script).unwrap();
        pin.sha256 = cli_seats::detect::hash(&pin.bin).unwrap();
        let ledger = Arc::new(Mutex::new(money::Ledger::in_memory()));
        let (cmd, mut rx) = spawn(cfg, t.path().into(), ledger.clone()).unwrap();
        let id = next_id();
        send(&cmd, D::Prepare(setup(), id));
        priced(&mut rx, id).await;
        send(&cmd, D::Approve);
        let pidfile = t.path().join("fixture/pid");
        marker(&pidfile).await;
        let child: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(t.path().join("fixture/assert.json")).unwrap(),
        )
        .unwrap();
        let pids = [
            child["pid"].as_u64().unwrap() as u32,
            std::fs::read_to_string(pidfile)
                .unwrap()
                .parse::<u32>()
                .unwrap(),
        ];
        send(&cmd, D::Stop);
        tokio::time::timeout(Duration::from_secs(10), async {
            loop {
                let alive = pids.iter().any(|pid| {
                    let pid = rustix::process::Pid::from_raw(*pid as i32).unwrap();
                    rustix::process::test_kill_process(pid).is_ok()
                });
                if !alive {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap();
        while let Ok(ev) = rx.try_recv() {
            assert!(!matches!(ev,Ev::Debate(E::For(_,v)) if matches!(*v,E::Finished)));
        }
    }

    #[tokio::test]
    async fn debate_guard_rejects_writer_only_clis_before_any_spawn() {
        for kind in [CliKind::Gemini, CliKind::Antigravity, CliKind::Codex] {
            let t = workspace::test_dir();
            let server = server().await;
            let mut cfg = cfg(t.path(), &server.base_url, "ok", Some("debate_a"));
            cfg.seats.insert("debate_a".into(), kind);
            cfg.cli.fake_real_codex = true;
            let (cmd, mut rx) = spawn(
                cfg,
                t.path().into(),
                Arc::new(Mutex::new(money::Ledger::in_memory())),
            )
            .unwrap();
            let id = next_id();
            send(&cmd, D::Prepare(setup(), id));
            loop {
                if let E::SeatIssue { role, problems } = next(&mut rx, id).await {
                    assert_eq!(role, Role::A);
                    assert_eq!(
                        problems[0].outcome,
                        cli_seats::health::CliOutcome::NotAdmitted
                    );
                    break;
                }
            }
            assert!(!t.path().join("fixture/spawns").exists());
            send(&cmd, D::Stop);
        }
    }

    #[tokio::test]
    async fn summary_estimate_does_not_redirect_pending_debate_approval() {
        for debate_routed in [false, true] {
            let t = workspace::test_dir();
            let server = server().await;
            let mut cfg = cfg(
                t.path(),
                &server.base_url,
                "ok",
                Some(if debate_routed { "debate_a" } else { "leader" }),
            );
            cfg.cli.on_failure = FailurePolicy::Ask;
            let (s, mut rx) = shared_fixture(cfg, t.path());
            let tx = debate::runner::spawn(s);
            let id = next_id();
            tx.send(D::Prepare(setup(), id)).unwrap();
            priced(&mut rx, id).await;
            let estimate = next_id();
            tx.send(D::EstimateSummary(setup(), estimate)).unwrap();
            priced(&mut rx, estimate).await;
            tx.send(D::Approve).unwrap();
            loop {
                if matches!(next(&mut rx, id).await, E::Finished) {
                    break;
                }
            }
            assert_eq!(server.chat_requests(A), usize::from(!debate_routed));
        }
    }

    #[tokio::test]
    async fn d17_multiround_counts_maximum_bound_once_per_routed_role() {
        for policy in [
            FailurePolicy::Ask,
            FailurePolicy::Fail,
            FailurePolicy::OpenRouter,
            FailurePolicy::Fallbacks,
        ] {
            let t = workspace::test_dir();
            let server = server().await;
            let mut setup = setup();
            setup.rounds = 3;
            let mut cfg = cfg(t.path(), &server.base_url, "ok", None);
            cfg.cli.on_failure = policy;
            let (s, mut rx) = shared_fixture(cfg, t.path());
            let tx = debate::runner::spawn(s.clone());
            let id = next_id();
            tx.send(D::Prepare(setup.clone(), id)).unwrap();
            let quote = priced(&mut rx, id).await;
            let catalog = s.catalog().await.unwrap();
            let mut maxima = std::collections::BTreeMap::new();
            for (role, model, system, user) in debate::runner::quote_requests(&setup) {
                let cap = if role == Role::Judge {
                    rules::JUDGE_TOKENS
                } else {
                    rules::TURN_TOKENS
                };
                let micros = debate::runner::plan_for(
                    &catalog,
                    &model,
                    system.chars().count() + user.chars().count(),
                    cap,
                )
                .unwrap()
                .max_micros;
                let old = maxima.entry(format!("{role:?}")).or_insert(0u64);
                *old = (*old).max(micros);
            }
            let expected = if matches!(policy, FailurePolicy::Ask | FailurePolicy::Fail) {
                0
            } else {
                maxima.values().sum::<u64>() * 3
            };
            assert_eq!(quote.extra.as_ref().map_or(0, |e| e.micros), expected);
            assert_eq!(quote.base_total(), 0);
            for line in quote.lines {
                assert!(!line.label.contains("debate_"));
                assert!(line.model.contains("Muse (Meta plan)"));
                assert!(!line.model.contains("vendor/"));
            }
            tx.send(D::Stop).unwrap();
        }
    }

    #[tokio::test]
    async fn hard_plan_error_after_a_turn_never_calls_judge_or_reports_finished() {
        let t = workspace::test_dir();
        let server = server().await;
        server.behave(
            A,
            support::Reply::Text("Argument A".into()),
            200,
            Some(0.001),
        );
        let cfg = cfg(t.path(), &server.base_url, "ok", Some("debate_b"));
        let (s, mut rx) = shared_fixture(cfg, t.path());
        let tx = debate::runner::spawn(s.clone());
        let id = next_id();
        tx.send(D::Prepare(setup(), id)).unwrap();
        priced(&mut rx, id).await;
        tx.send(D::Approve).unwrap();
        loop {
            if matches!(next(&mut rx, id).await, E::Turn(0, TurnEv::Running)) {
                break;
            }
        }
        s.debate_prepare_cancel.lock().unwrap().cancel();
        loop {
            match next(&mut rx, id).await {
                E::Failed(e) => {
                    assert!(e.contains("cancelled"), "{e}");
                    break;
                }
                E::Judge(_) | E::Finished => panic!("hard failure must terminate the actor"),
                _ => {}
            }
        }
        assert_eq!(server.chat_requests(J), 0);
        assert!(!t.path().join("fixture/spawns").exists());
        assert!(
            tokio::time::timeout(Duration::from_millis(50), rx.recv())
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn poisoned_debate_ledger_is_reported_as_storage_failure() {
        let t = workspace::test_dir();
        let server = server().await;
        let cfg = cfg(t.path(), &server.base_url, "ok", None);
        let (s, mut rx) = shared_fixture(cfg, t.path());
        let tx = debate::runner::spawn(s.clone());
        let id = next_id();
        tx.send(D::Prepare(setup(), id)).unwrap();
        priced(&mut rx, id).await;
        let ledger = s.ledger.clone();
        assert!(
            std::thread::spawn(move || {
                let _lock = ledger.lock().unwrap();
                panic!("synthetic poison");
            })
            .join()
            .is_err()
        );
        tx.send(D::Approve).unwrap();
        assert!(matches!(next(&mut rx, id).await, E::Failed(_)));
        assert!(!t.path().join("fixture/spawns").exists());
    }

    #[tokio::test]
    async fn debate_prepare_respects_run_seat_off_and_design_bypass() {
        let t = workspace::test_dir();
        let server = server().await;
        let cfg = cfg(t.path(), &server.base_url, "ok", Some("debate_a"));
        let (s, _) = shared_fixture(cfg, t.path());
        s.seat_off.lock().unwrap().insert("debate_a".into());
        *s.run_folder.lock().unwrap() = Some(t.path().into());
        s.prepare_debate(&D::Prepare(setup(), next_id()));
        assert!(s.run_folder.lock().unwrap().is_some());
        assert!(s.seat_kind("debate_a").is_none());
        s.seat_off.lock().unwrap().clear();
        let pack = Arc::new(codepack::Pack::from_saved(
            "design",
            t.path(),
            "image evidence".into(),
        ));
        *s.code.lock().unwrap() = Some(Arc::new(CodeCtx {
            job: CodeJob {
                mode: Mode::Design,
                repo: t.path().into(),
                opts: Default::default(),
                feature: String::new(),
                context: None,
            },
            text: pack.text.clone(),
            tokens: pack.tokens,
            est_tokens: pack.est_tokens,
            chars: pack.chars(),
            pack,
            idea: "design".into(),
            evidence: None,
            images: Arc::new(vec![]),
        }));
        s.prepare_debate(&D::Prepare(setup(), next_id()));
        assert!(s.run_folder.lock().unwrap().is_some());
        *s.code.lock().unwrap() = None;
        s.seat_off.lock().unwrap().insert("leader".into());
        s.prepare_debate(&D::Prepare(setup(), next_id()));
        assert!(s.run_folder.lock().unwrap().is_none());
        assert!(s.seat_off.lock().unwrap().contains("leader"));
    }

    #[tokio::test]
    async fn debate_stop_cancels_preflight_probe_before_any_model_call() {
        let t = workspace::test_dir();
        let server = server().await;
        let mut cfg = cfg(t.path(), &server.base_url, "ok", None);
        cfg.cli.fake_gemini_endpoints = Some("http://127.0.0.1:1".into());
        let pin = cfg.cli.pins.get_mut(&CliKind::Muse).unwrap();
        let script=std::fs::read_to_string(&pin.bin).unwrap().replace("if args == ['--help']:","if args == ['--help']:\n    with open(ROOT+'/probe-pid.tmp','w') as f: f.write(str(os.getpid()))\n    os.replace(ROOT+'/probe-pid.tmp',ROOT+'/probe-pid')\n    time.sleep(60)");
        std::fs::write(&pin.bin, script).unwrap();
        pin.sha256 = cli_seats::detect::hash(&pin.bin).unwrap();
        let (cmd, mut rx) = spawn(
            cfg,
            t.path().into(),
            Arc::new(Mutex::new(money::Ledger::in_memory())),
        )
        .unwrap();
        send(&cmd, D::Prepare(setup(), next_id()));
        let file = t.path().join("fixture/probe-pid");
        marker(&file).await;
        let pid = rustix::process::Pid::from_raw(
            std::fs::read_to_string(file)
                .unwrap()
                .parse::<i32>()
                .unwrap(),
        )
        .unwrap();
        send(&cmd, D::Stop);
        tokio::time::timeout(Duration::from_secs(5), async {
            while rustix::process::test_kill_process(pid).is_ok() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap();
        assert!(!t.path().join("fixture/spawns").exists());
        while let Ok(ev) = rx.try_recv() {
            assert!(!matches!(ev,Ev::Debate(E::For(_,v)) if matches!(*v,E::Quote{..}|E::Finished)));
        }
    }

    #[tokio::test]
    async fn shared_quote_builder_preserves_original_no_seat_price_arithmetic() {
        let t = workspace::test_dir();
        let server = server().await;
        let (s, mut rx) = shared_fixture(cfg_for_plain(t.path(), &server.base_url), t.path());
        let tx = debate::runner::spawn(s.clone());
        let catalog = s.catalog().await.unwrap();
        for rounds in [1, 3, 10] {
            let mut setup = setup();
            setup.rounds = rounds;
            let id = next_id();
            tx.send(D::Prepare(setup.clone(), id)).unwrap();
            let q = priced(&mut rx, id).await;
            let positions = rules::positions(QUESTION);
            let mut expected = [0u64; 3];
            for turn in 0..rounds * 2 {
                let side = rules::speaker(turn);
                let i = side.index();
                let model = if i == 0 { A } else { B };
                let chars = rules::debater_system(side, &positions, QUESTION)
                    .chars()
                    .count()
                    + rules::debater_user(QUESTION, turn, rounds, &[])
                        .chars()
                        .count()
                    + turn * rules::TURN_TOKENS as usize * 3;
                expected[i] += money::plan_call_capped(
                    catalog.priced(model).unwrap(),
                    chars,
                    rules::TURN_TOKENS,
                    money::MEMBER_EFFORT,
                )
                .unwrap()
                .max_micros;
            }
            let chars = rules::judge_system().chars().count()
                + rules::judge_user(QUESTION, &positions, rounds, &[])
                    .chars()
                    .count()
                + rounds * 2 * rules::TURN_TOKENS as usize * 3;
            expected[2] = money::plan_call_capped(
                catalog.priced(J).unwrap(),
                chars,
                rules::JUDGE_TOKENS,
                money::MEMBER_EFFORT,
            )
            .unwrap()
            .max_micros;
            assert_eq!(
                q.lines.iter().map(|l| l.micros).collect::<Vec<_>>(),
                expected
            );
            assert_eq!(q.extra.unwrap().micros, expected.iter().sum::<u64>() * 2);
        }
    }

    fn cfg_for_plain(t: &std::path::Path, base: &str) -> Config {
        let mut c = cfg(t, base, "ok", None);
        c.seats.clear();
        c
    }
}
#[tokio::test]
async fn an_unpaid_openrouter_fallback_recommends_the_cli_retry() {
    for status in [402, 500] {
        let t = workspace::test_dir();
        let server =
            support::OfflineServer::start(&["vendor/own", "vendor/repair", "vendor/fallback"])
                .await;
        server.behave("vendor/own", support::Reply::Status(status), 0, None);
        let mut cfg = config(t.path(), &server.base_url, "quota");
        cfg.cli.on_failure = FailurePolicy::OpenRouter;
        let (cmd, mut rx) = spawn_tuned(
            cfg,
            t.path().to_path_buf(),
            Arc::new(Mutex::new(money::Ledger::in_memory())),
            Tuning {
                retry_wait: Duration::ZERO,
            },
        )
        .unwrap();
        cmd.send(Cmd::Submit("idea".into())).unwrap();
        loop {
            if matches!(event(&mut rx).await, Ev::Quote { .. }) {
                break;
            }
        }
        cmd.send(Cmd::Approve).unwrap();
        let problem = loop {
            if let Ev::SeatIssue { problems, .. } = event(&mut rx).await {
                break problems[0].clone();
            }
        };
        assert_eq!(problem.outcome, CliOutcome::Quota);
        assert_eq!(problem.out_of_credits, status == 402);
        let first = &problem.stage_choices(Kind::Retry(0), false)[0];
        assert_eq!(
            first.action,
            if status == 402 {
                RecoveryAction::Recheck
            } else {
                RecoveryAction::OpenRouter
            }
        );
        assert!(first.recommended, "{}", first.label);
    }
}
#[test]
fn out_of_credits_never_recommends_openrouter_in_any_recovery_menu() {
    use RecoveryAction::*;
    for kind in [
        CliKind::Muse,
        CliKind::Claude,
        CliKind::Gemini,
        CliKind::Antigravity,
    ] {
        for outcome in cli_seats::health::all_test_outcomes() {
            for (stage, seat) in [
                (Kind::Retry(0), "member:fake"),
                (Kind::Combine, "leader"),
                (Kind::Blow, "leader"),
            ] {
                let mut problem = SeatProblem {
                    leader_capacity_writers: None,
                    during_run: true,
                    out_of_credits: false,
                    proof: false,
                    seat: seat.into(),
                    who: "writer".into(),
                    kind,
                    outcome: outcome.clone(),
                    detail: "cause".into(),
                    candidate: None,
                    openrouter_model: "vendor/own".into(),
                };
                let paid = problem.stage_choices(stage, false);
                problem.out_of_credits = true;
                let unpaid = problem.stage_choices(stage, false);
                let context = format!("{kind:?} {outcome:?} {stage:?}");
                assert_eq!(unpaid.len(), paid.len(), "{context}");
                let recommended: Vec<_> = unpaid.iter().filter(|o| o.recommended).collect();
                assert_eq!(recommended.len(), 1, "{context}");
                assert_eq!(recommended[0].label, unpaid[0].label, "{context}");
                assert_ne!(unpaid[0].action, OpenRouter, "{context}");
                if paid.iter().any(|o| o.action == Recheck) {
                    assert_eq!(unpaid[0].action, Recheck, "{context}");
                }
                for option in &unpaid {
                    assert_recovery_label_action(option);
                    assert_eq!(
                        option.action == OpenRouter,
                        option.label.contains("add credits first"),
                        "{context}: {}",
                        option.label
                    );
                }
            }
        }
    }
}
#[test]
fn an_os_mismatch_never_offers_a_muse_install() {
    let mut problem = SeatProblem {
        leader_capacity_writers: None,
        during_run: false,
        out_of_credits: false,
        proof: false,
        seat: "member:fake".into(),
        who: "writer".into(),
        kind: CliKind::Muse,
        outcome: CliOutcome::Unproven,
        detail: String::new(),
        candidate: None,
        openrouter_model: "vendor/own".into(),
    };
    for detail in [
        "Muse admission failed: OS, version differ from the qualified record.",
        "Muse admission failed: OS, unconfirmed installation differ from the qualified record.",
    ] {
        problem.detail = detail.into();
        let labels = problem.options(false).join("\n");
        assert!(labels.contains("needs a reviewed record"), "{labels}");
        assert!(!labels.contains("Install the pinned Muse"), "{labels}");
    }
}
#[tokio::test]
async fn a_refused_reservation_keeps_the_cli_outcome_and_the_402() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/repair", "vendor/fallback"]).await;
    server.behave("vendor/own", support::Reply::Status(402), 0, None);
    let mut cfg = config(t.path(), &server.base_url, "quota");
    cfg.cli.on_failure = FailurePolicy::Fallbacks;
    let (s, _rx) = shared_fixture(cfg, t.path());
    let (_, _, prepared) = s.quote_members("idea").await.unwrap();
    let catalog = s.catalog().await.unwrap();
    let plan = prepared.runs[0].plan.clone();
    let mut steps = vec![Step {
        model: plan.model.clone(),
        plan: plan.clone(),
    }];
    steps.extend(
        s.seat_paid_steps(&catalog, &plan, "vendor/own", 100)
            .unwrap(),
    );
    assert_eq!(steps.len(), 3);
    // Far past the daily cap: this reservation is refused after the 402s.
    steps[2].plan.max_micros = 1_000_000_000_000;
    let chain = s
        .run_chain_skippable(
            &steps,
            None,
            "idea".into(),
            true,
            "Writer",
            |_| {},
            |_| {},
            |_| {},
            None,
        )
        .await;
    assert!(chain.result.unwrap_err().contains("Retrying stopped"));
    assert_eq!(chain.cli, Some(CliOutcome::Quota));
    assert!(chain.out_of_credits);
    assert_eq!(server.chat_requests("vendor/fallback"), 0);
}

fn two_plans() -> Vec<(String, String)> {
    vec![("a".into(), "plan a".into()), ("b".into(), "plan b".into())]
}

#[tokio::test]
async fn an_asking_combine_on_a_cli_leader_runs_both_calls_on_the_plan() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let cfg = phase3_config(t.path(), &server.base_url, "success");
    std::fs::write(
        t.path().join("fixture/answer"),
        r#"{"questions":[{"question":"Which?","options":[{"label":"A"},{"label":"B"}]}]}"#,
    )
    .unwrap();
    let (s, mut rx) = shared_fixture(cfg, t.path());
    let (quote, mut prepared) = s
        .quote_combine_with("idea", two_plans(), false, true)
        .await
        .unwrap();
    let labels: Vec<&str> = quote.lines.iter().map(|l| l.label.as_str()).collect();
    assert_eq!(labels, ["Your questions", "Squad Leader"]);
    assert_eq!(quote.total(), 0);
    let mut names = Vec::new();
    while let Ok(ev) = rx.try_recv() {
        if let Ev::Seats(seats) = ev {
            names = seats.cli.into_iter().map(|l| l.who).collect();
        }
    }
    assert_eq!(names, ["Your questions", "Squad Leader"]);
    let call = prepared.ask.take().unwrap();
    let folder = OutputDir::create(t.path(), "asking").unwrap();
    *s.run_folder.lock().unwrap() = Some(folder.path.clone());
    let mut asking = Some(s.start_ask(call, prepared, folder.clone()));
    let chain = asking::finished(&mut asking).await;
    let (tx, mut done) = unbounded_channel();
    s.asked(&mut asking, chain, tx.clone());
    s.decide(
        &mut asking,
        &[crate::ask::Answer::Option { index: 1 }],
        "idea",
        tx,
    );
    assert!(asking.is_none());
    done.recv().await.unwrap();
    assert!(folder.read_decisions().unwrap().contains("Decided: B."));
    assert!(s.decisions().is_some());
    assert!(server.chat_bodies().is_empty(), "nothing was paid for");
}

#[tokio::test]
async fn a_cli_byte_cap_with_no_room_for_decisions_quotes_the_plain_combine() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let mut cfg = phase3_config(t.path(), &server.base_url, "success");
    // Room for the prompts, not for the answers the combine would also have to carry.
    cfg.cli.max_prompt_bytes = 12_000;
    let (s, mut rx) = shared_fixture(cfg, t.path());
    let (_, prepared) = s
        .quote_combine_with("idea", two_plans(), false, true)
        .await
        .unwrap();
    assert!(prepared.ask.is_none());
    let mut noted = false;
    while let Ok(ev) = rx.try_recv() {
        if let Ev::QuoteNote(notes) = ev {
            noted |= notes.iter().any(|n| n.contains("cannot ask you questions"));
        }
    }
    assert!(noted);
}

#[tokio::test]
async fn repricing_a_combine_after_a_seat_choice_keeps_asking() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let (s, _rx) = shared_fixture(
        phase3_config(t.path(), &server.base_url, "success"),
        t.path(),
    );
    for asking in [true, false] {
        s.ask_combine
            .store(asking, std::sync::atomic::Ordering::Relaxed);
        let mut queued = std::collections::VecDeque::new();
        s.reprice_seat(
            Kind::Combine,
            "idea",
            true,
            &mut None,
            &mut None,
            &mut None,
            &mut queued,
        )
        .await;
        let (cmd, _) = queued.pop_front().unwrap();
        assert_eq!(matches!(cmd, Cmd::PrepareCombineAsking), asking);
        assert_eq!(matches!(cmd, Cmd::PrepareCombine), !asking);
    }
}

/// Room for the plain prompt and 13,000 more bytes, or plenty.
#[tokio::test]
async fn a_maximum_cjk_block_at_the_byte_cap_never_fails_after_the_answers() {
    let long = |n| "漢".repeat(n);
    let option =
        |i: usize| serde_json::json!({"label": format!("{i}{}", long(79)), "means": long(300)});
    let question = serde_json::json!({
        "question": long(300),
        "options": (0..4).map(option).collect::<Vec<_>>(),
    });
    let answer = serde_json::json!({"questions": vec![question; 5]}).to_string();
    let plain = cli_seats::run::body_bytes_for(
        None,
        &prompts::system_message(),
        &prompts::leader_user_message("idea", &["plan a", "plan b"]),
        None,
    );
    for (cap, asks) in [(plain + 13_000, false), (plain + 40_000, true)] {
        let t = workspace::test_dir();
        let server =
            support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
        let mut cfg = phase3_config(t.path(), &server.base_url, "success");
        cfg.cli.max_prompt_bytes = cap;
        std::fs::write(t.path().join("fixture/answer"), &answer).unwrap();
        let (s, mut rx) = shared_fixture(cfg, t.path());
        let (_, mut prepared) = s
            .quote_combine_with("idea", two_plans(), false, true)
            .await
            .unwrap();
        assert_eq!(prepared.ask.is_some(), asks, "cap {cap}");
        let folder = OutputDir::create(t.path(), "cjk").unwrap();
        *s.run_folder.lock().unwrap() = Some(folder.path.clone());
        let (tx, mut done) = unbounded_channel();
        match prepared.ask.take() {
            Some(call) => {
                let mut asking = Some(s.start_ask(call, prepared, folder));
                let chain = asking::finished(&mut asking).await;
                s.asked(&mut asking, chain, tx.clone());
                let custom = crate::ask::Answer::Custom { text: long(300) };
                s.decide(&mut asking, &vec![custom; 5], "idea", tx);
            }
            None => s.start_combine(prepared, folder, tx),
        }
        done.recv().await.unwrap_or_else(|| {
            let events: Vec<Ev> = std::iter::from_fn(|| rx.try_recv().ok()).collect();
            panic!("cap {cap}: {events:?}")
        });
    }
}

/// The argv and price line of every role, per mode, through the engine's own quote.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn review_effort_reaches_review_seats_only() {
    use crate::cli_seats::Effort;
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let mut cfg = config(t.path(), &server.base_url, "success");
    let pin = cfg.cli.pins[&CliKind::Codex].clone();
    cfg.seats.clear();
    for (seat, kind) in [
        ("member:opus", CliKind::Claude),
        ("member:gemini", CliKind::Antigravity),
        ("member:gpt", CliKind::Codex),
        ("leader", CliKind::Claude),
    ] {
        cfg.seats.insert(seat.into(), kind);
        cfg.cli.pins.insert(kind, pin.clone());
        cfg.cli.token_limits.insert(kind, 1_000_000);
    }
    cfg.cli.review_effort = Some(Effort::High);
    cfg.cli.review_leader_effort = Some(Effort::Medium);
    let (s, _rx) = shared_fixture(cfg, t.path());
    for mode in [Mode::Plan, Mode::Feature, Mode::Review] {
        if mode != Mode::Plan {
            let job = CodeJob {
                mode,
                repo: t.path().into(),
                opts: PackOptions {
                    include_tests: true,
                    only: vec![],
                },
                feature: "a feature".into(),
                context: None,
            };
            let pack = crate::codepack::Pack::from_saved("demo", t.path(), String::new());
            s.install(job, pack, "idea".into(), None);
        }
        let review = mode == Mode::Review;
        for (seat, high) in [
            ("member:opus", "high"),
            ("member:gemini", "high"),
            ("member:gpt", "high"),
            ("leader", "medium"),
        ] {
            let (plan, line) = s
                .plan_seat(seat, "vendor/own", None, "system", "user")
                .await
                .unwrap();
            let call = plan.cli.unwrap();
            let argv: Vec<String> = call
                .kind
                .argv(&call, t.path())
                .unwrap()
                .0
                .into_iter()
                .map(|a| a.into_string().unwrap())
                .collect();
            let want = if review { high } else { "low" };
            let flag = |name: &str| {
                let at = argv.iter().position(|a| a == name).unwrap();
                argv[at + 1].as_str()
            };
            if call.kind == CliKind::Antigravity {
                // Outside a review agy keeps its configured model and 240s bound.
                let want = if review { "high" } else { "medium" };
                assert_eq!(flag("--model"), format!("gemini-4-neon-{want}"));
                assert_eq!(
                    flag("--print-timeout"),
                    if review { "900s" } else { "240s" }
                );
                assert_eq!(line.unwrap().effort, want, "{mode:?} {seat}");
            } else {
                assert_eq!(flag("--effort"), want, "{mode:?} {seat}");
                assert_eq!(line.unwrap().effort, want, "{mode:?} {seat}");
            }
        }
    }
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_high_review_effort_reaches_the_agy_attack_with_the_longer_limit() {
    use crate::cli_seats::Effort;
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let mut cfg = agy_attack_config(t.path(), &server.base_url, "agy-ok");
    cfg.cli.review_effort = Some(Effort::High);
    let (s, _rx) = shared_fixture(cfg, t.path());
    let job = CodeJob {
        mode: Mode::Review,
        repo: t.path().into(),
        opts: PackOptions {
            include_tests: true,
            only: vec![],
        },
        feature: String::new(),
        context: None,
    };
    let pack = crate::codepack::Pack::from_saved("demo", t.path(), String::new());
    s.install(job, pack, "idea".into(), None);

    let (_, skipped, blow) = s.quote_blow("idea", "Ultimate", false).await.unwrap();
    assert!(skipped.is_empty(), "{skipped:?}");
    let agy = blow.attackers.iter().find(|a| a.index == 0).unwrap();
    assert!(agy.plan.cli_attack.is_some());
    let call = agy.plan.cli.as_ref().unwrap();
    let argv: Vec<String> = call
        .kind
        .argv(call, t.path())
        .unwrap()
        .0
        .into_iter()
        .map(|a| a.into_string().unwrap())
        .collect();
    let flag = |name: &str| {
        let at = argv.iter().position(|a| a == name).unwrap();
        argv[at + 1].as_str()
    };
    assert_eq!(flag("--model"), "gemini-4-neon-high");
    assert_eq!(flag("--print-timeout"), "900s");
    assert_eq!(
        cli_seats::run::supervised_budget(call.kind, call.effort, Duration::from_secs(1800)),
        Duration::from_secs(900)
    );
}

#[tokio::test]
async fn a_member_named_like_the_leader_shows_its_own_effort() {
    use crate::cli_seats::Effort;
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let mut cfg = config(t.path(), &server.base_url, "success");
    let pin = cfg.cli.pins[&CliKind::Codex].clone();
    cfg.seats.clear();
    for nick in ["leader", "ask"] {
        cfg.seats
            .insert(cli_seats::member_seat(nick), CliKind::Claude);
    }
    cfg.cli.pins.insert(CliKind::Claude, pin);
    cfg.cli.token_limits.insert(CliKind::Claude, 1_000_000);
    cfg.cli.review_effort = Some(Effort::High);
    cfg.cli.review_leader_effort = Some(Effort::Medium);
    let (s, mut rx) = shared_fixture(cfg, t.path());
    let job = CodeJob {
        mode: Mode::Review,
        repo: t.path().into(),
        opts: PackOptions {
            include_tests: true,
            only: vec![],
        },
        feature: String::new(),
        context: None,
    };
    let pack = crate::codepack::Pack::from_saved("demo", t.path(), String::new());
    s.install(job, pack, "idea".into(), None);
    let catalog = s.catalog().await.unwrap();
    for nick in ["leader", "ask"] {
        let (plan, _) = s
            .plan_seat(
                &cli_seats::member_seat(nick),
                "vendor/own",
                None,
                "system",
                "user",
            )
            .await
            .unwrap();
        while rx.try_recv().is_ok() {}
        s.stage_baseline(
            Kind::Blow,
            &catalog,
            &[(nick, "vendor/own", &plan, 100, 100)],
        )
        .await;
        let mut seen = None;
        while let Ok(ev) = rx.try_recv() {
            if let Ev::Seats(quote) = ev {
                seen = Some(quote.cli[0].clone());
            }
        }
        let line = seen.unwrap();
        assert_eq!((line.who.as_str(), line.effort.as_str()), (nick, "high"));
    }
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_review_effort_checks_the_model_it_sends_once() {
    use crate::cli_seats::Effort;
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let mut cfg = agy_attack_config(t.path(), &server.base_url, "agy-ok");
    cfg.cli.review_effort = Some(Effort::High);
    // Turns the health check on for a fake seat.
    cfg.cli.fake_gemini_endpoints = Some("http://127.0.0.1:1".into());
    let mut missing = cfg.clone();
    missing
        .cli
        .models
        .insert(CliKind::Antigravity, "no-such-model-medium".into());
    let listed = || {
        std::fs::read_to_string(t.path().join("fixture/probes"))
            .map_or(0, |s| s.lines().filter(|l| *l == "models").count())
    };
    let review = |cfg: Config| {
        let (s, events) = shared_fixture(cfg, t.path());
        let job = CodeJob {
            mode: Mode::Review,
            repo: t.path().into(),
            opts: PackOptions {
                include_tests: true,
                only: vec![],
            },
            feature: String::new(),
            context: None,
        };
        let pack = crate::codepack::Pack::from_saved("demo", t.path(), String::new());
        s.install(job, pack, "idea".into(), None);
        (s, events)
    };

    let (s, _events) = review(cfg);
    for _ in 0..2 {
        let (plan, _) = s
            .plan_seat("member:fake", "vendor/own", None, "system", "user")
            .await
            .unwrap();
        assert_eq!(
            plan.cli.unwrap().model.as_deref(),
            Some("gemini-4-neon-high")
        );
    }
    assert_eq!(listed(), 1);

    let (s, _events) = review(missing);
    let refused = s
        .plan_seat("member:fake", "vendor/own", None, "system", "user")
        .await;
    assert!(matches!(refused, Err(QuoteErr::Seat(p)) if p[0].outcome == CliOutcome::BadFlags));
}

#[tokio::test]
async fn a_recommended_read_is_never_refused_for_its_size() {
    let t = workspace::test_dir();
    // Pack text just under and over each seat's room, and well past it.
    for (kind, edge) in [(CliKind::Antigravity, 89_100), (CliKind::Codex, 44_200)] {
        let mut cfg = config(t.path(), "http://localhost/", "success");
        cfg.seats.insert("member:fake".into(), kind);
        let pin = cfg.cli.pins[&CliKind::Codex].clone();
        cfg.cli.pins.insert(kind, pin);
        cfg.cli.token_limits.insert(kind, 32_000);
        let rooms = [Mode::Review, Mode::Feature].map(|mode| {
            let nicks = ["fake"].into_iter();
            cli_seats::plan::mode_rooms(&cfg.seats, &cfg.cli, nicks, mode)
        });
        let (s, _events) = shared_fixture(cfg, t.path());
        let mut recommended = Vec::new();
        for target in [edge * 9 / 10, edge - 600, edge + 600, edge * 108 / 100] {
            let repo = tempfile::tempdir_in(t.path()).unwrap();
            for n in 0..5 {
                std::fs::write(repo.path().join(format!("m{n}.rs")), "// m\n").unwrap();
            }
            let pack_of = |lines: usize| {
                std::fs::write(
                    repo.path().join("a.rs"),
                    "let value = 1; // padding text\n".repeat(lines),
                )
                .unwrap();
                crate::codepack::build(repo.path(), &PackOptions::default()).unwrap()
            };
            // Every line adds 38 characters to the pack text.
            let pack = pack_of((target - pack_of(0).chars()) / 38);
            assert!(
                pack.chars().abs_diff(target) < 100,
                "{} {target}",
                pack.chars()
            );
            for (mode, rooms) in [Mode::Review, Mode::Feature].into_iter().zip(&rooms) {
                let mut view =
                    crate::codeui::RepoView::open(mode, repo.path()).with_rooms(rooms.clone());
                while view.is_scanning() {
                    view.poll();
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
                let reads = view.recommended_label().starts_with("Read ");
                if mode == Mode::Review {
                    recommended.push(reads);
                }
                let job = CodeJob {
                    mode,
                    repo: repo.path().into(),
                    opts: PackOptions::default(),
                    feature: String::new(),
                    context: None,
                };
                let pack = crate::codepack::build(repo.path(), &PackOptions::default()).unwrap();
                let name = pack.name.clone();
                s.install(job, pack, "idea".into(), None);
                let idea = match mode {
                    // A review's request is Squad's own, a feature's is the person's.
                    Mode::Review => format!("Code review of the repository `{name}`"),
                    _ => "a feature request ".repeat(50),
                };
                let user = s.member_user(&idea);
                let refused = !s.oversized_writers(&s.system_for(), &user).await.is_empty();
                assert!(!(reads && refused), "{kind:?} {mode:?} {target}");
            }
        }
        assert_eq!(recommended, [true, true, false, false], "{kind:?}");
    }
}

#[tokio::test]
async fn the_paid_model_is_judged_by_what_the_refused_call_really_needs() {
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let cfg = config(t.path(), &server.base_url, "success");
    let (s, _events) = shared_fixture(cfg, t.path());
    let mut catalog = s.catalog().await.unwrap();
    for info in catalog.0.values_mut() {
        info.context_length = 40_000;
    }
    *s.catalog.lock().unwrap() = Some(catalog);
    let size = seats::SeatSize {
        bytes: 1,
        cap_bytes: 0,
        est_tokens: 1,
        limit_tokens: 0,
    };
    let offered = async |seat: &str, tokens: usize, packed: bool| {
        let request = "x".repeat(tokens * 3);
        let p = s
            .too_big(
                seat,
                "vendor/own",
                CliKind::Codex,
                &size,
                ("", &request),
                packed,
            )
            .await;
        !p.openrouter_model.is_empty()
    };
    // No pack was ever read: the window still counts.
    assert!(offered("debate_a", 1_000, false).await);
    assert!(!offered("debate_a", 50_000, false).await);
    let install = |lines: usize| {
        let job = CodeJob {
            mode: Mode::Review,
            repo: t.path().into(),
            opts: PackOptions::default(),
            feature: String::new(),
            context: None,
        };
        let text = "a line of code from an earlier run\n".repeat(lines);
        let pack = crate::codepack::Pack::from_saved("demo", t.path(), text);
        s.install(job, pack, "idea".into(), None);
    };
    // An earlier run's big pack is not part of a call without one.
    install(10_000);
    assert!(offered("debate_a", 1_000, false).await);
    assert!(!offered("member:fake", 1_000, true).await);
    // The leader needs more room for its answer than a writer does.
    install(1);
    assert!(offered("member:fake", 15_000, true).await);
    assert!(!offered("leader", 15_000, true).await);
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn leaving_out_the_tests_is_offered_only_when_it_saves_enough() {
    let t = workspace::test_dir();
    let mut cfg = config(t.path(), "http://localhost/", "success");
    let kind = CliKind::Antigravity;
    cfg.seats.insert("member:fake".into(), kind);
    let pin = cfg.cli.pins[&CliKind::Codex].clone();
    cfg.cli.pins.insert(kind, pin);
    let (s, mut events) = shared_fixture(cfg, t.path());
    // Lines of source, lines of tests, and the length of the request.
    for (source, tests, request, expected) in [
        (1_200, 2_000, 10, true),
        // A long request is what pushes it over, and one small test saves too little.
        (1_800, 1, 36_000, false),
    ] {
        let repo = tempfile::tempdir_in(t.path()).unwrap();
        let line = "let value = 1; // padding text\n";
        std::fs::write(repo.path().join("a.rs"), line.repeat(source)).unwrap();
        std::fs::create_dir(repo.path().join("tests")).unwrap();
        std::fs::write(repo.path().join("tests/it.rs"), line.repeat(tests)).unwrap();
        let job = CodeJob {
            mode: Mode::Feature,
            repo: repo.path().into(),
            opts: PackOptions::default(),
            feature: String::new(),
            context: None,
        };
        let pack = crate::codepack::build(repo.path(), &PackOptions::default()).unwrap();
        s.install(job, pack, "idea".into(), None);
        assert!(s.quote_members(&"x".repeat(request)).await.is_err());
        let said = std::iter::from_fn(|| events.try_recv().ok()).find_map(|ev| match ev {
            Ev::LeaveTestsOut(fits) => Some(fits),
            _ => None,
        });
        assert_eq!(said, Some(expected), "{source} {tests} {request}");
    }
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_writer_that_left_the_run_no_longer_hides_leaving_out_the_tests() {
    let t = workspace::test_dir();
    let mut cfg = config(t.path(), "http://localhost/", "success");
    // "fake" has the smaller seat, "other" the bigger one.
    cfg.members.push(Member {
        nick: "other".into(),
        model: "vendor/own".into(),
    });
    let pin = cfg.cli.pins[&CliKind::Codex].clone();
    cfg.cli.pins.insert(CliKind::Antigravity, pin);
    cfg.seats.insert("member:fake".into(), CliKind::Antigravity);
    cfg.seats.insert("member:other".into(), CliKind::Codex);
    cfg.cli.token_limits.insert(CliKind::Codex, 55_000);
    let (s, mut events) = shared_fixture(cfg, t.path());
    let repo = tempfile::tempdir_in(t.path()).unwrap();
    let line = "let value = 1; // padding text\n";
    std::fs::write(repo.path().join("a.rs"), line.repeat(1_800)).unwrap();
    std::fs::create_dir(repo.path().join("tests")).unwrap();
    std::fs::write(repo.path().join("tests/it.rs"), line.repeat(2_000)).unwrap();
    let request = "x".repeat(30_000);
    let mut offered = async || {
        let job = CodeJob {
            mode: Mode::Feature,
            repo: repo.path().into(),
            opts: PackOptions::default(),
            feature: String::new(),
            context: None,
        };
        let pack = crate::codepack::build(repo.path(), &PackOptions::default()).unwrap();
        s.install(job, pack, "idea".into(), None);
        assert!(s.quote_members(&request).await.is_err());
        let (mut fits, mut writers) = (None, Vec::new());
        for ev in std::iter::from_fn(|| events.try_recv().ok()) {
            match ev {
                Ev::LeaveTestsOut(said) => fits = Some(said),
                Ev::RunRooms(rooms) => writers = rooms.into_iter().map(|r| r.0).collect(),
                _ => {}
            }
        }
        (fits, writers)
    };
    let both = vec![CliKind::Antigravity, CliKind::Codex];
    let codex = vec![CliKind::Codex];
    // Too long for the small seat even without the tests.
    assert_eq!(offered().await, (Some(false), both.clone()));
    s.seat_off.lock().unwrap().insert("member:fake".into());
    assert_eq!(
        offered().await,
        (Some(true), codex.clone()),
        "moved to OpenRouter"
    );
    s.seat_off.lock().unwrap().clear();
    s.seat_skip.lock().unwrap().insert("member:fake".into());
    assert_eq!(offered().await, (Some(true), codex), "left out of the run");
    // A new job writes with the whole roster again.
    s.forget_code();
    assert_eq!(offered().await, (Some(false), both));
}

#[tokio::test]
async fn codex_size_counts_the_length_limit_it_adds_to_the_prompt() {
    let t = workspace::test_dir();
    let cfg = config(t.path(), "http://localhost/", "success");
    let (s, _rx) = shared_fixture(cfg, t.path());
    let (system, user) = ("system", "x".repeat(3000));
    let size = s.seat_size_for(CliKind::Codex, system, &user, 16_000, None, true);
    let plain = s.seat_size_for(CliKind::Claude, system, &user, 16_000, None, true);
    let added = cli_seats::codex::input("").len();
    assert_eq!(added, cli_seats::codex::SUFFIX_CHARS);
    assert_eq!(size.bytes, plain.bytes + added);
    assert!(size.est_tokens > plain.est_tokens);
}

#[tokio::test]
async fn the_estimate_and_the_real_quote_count_attackers_the_same_way() {
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/peer"]).await;
    let mut cfg = agy_attack_config(t.path(), &server.base_url, "agy-ok");
    cfg.members.truncate(2);
    // Too small for any PRD, so agy sits out and one attacker is left.
    cfg.cli.token_limits.insert(CliKind::Antigravity, 100);
    let (s, _rx) = shared_fixture(cfg, t.path());
    let prd = "x".repeat(60_000);
    for estimate in [false, true] {
        let refused = s.quote_blow("idea", &prd, estimate).await;
        assert!(refused.is_err(), "estimate: {estimate}");
    }
}

#[tokio::test]
async fn an_estimate_counts_an_agy_attacker_that_only_the_stand_in_is_too_large_for() {
    let mut covered = Vec::new();
    for policy in [FailurePolicy::Fail, FailurePolicy::OpenRouter] {
        let t = workspace::test_dir();
        let server = support::OfflineServer::start(&["vendor/own", "vendor/peer"]).await;
        let mut cfg = agy_attack_config(t.path(), &server.base_url, "agy-ok");
        cfg.members.truncate(2);
        cfg.cli.on_failure = policy;
        // Room for a short PRD, not for the stand-in.
        cfg.cli.token_limits.insert(CliKind::Antigravity, 8_000);
        let (s, mut rx) = shared_fixture(cfg, t.path());
        let prd = "x".repeat(60_000);
        let Ok((quote, skipped, pending)) = s.quote_blow("idea", &prd, true).await else {
            panic!("the estimate counts the attacker")
        };
        assert!(skipped.is_empty(), "{skipped:?}");
        assert_eq!(pending.attackers.len(), 2);
        assert!(pending.attackers[0].plan.cli.is_some());
        let mut notes = Vec::new();
        while let Ok(ev) = rx.try_recv() {
            if let Ev::QuoteNote(lines) = ev {
                notes.extend(lines);
            }
        }
        assert!(
            notes.iter().any(|n| n.contains("sits out the attack if")),
            "{notes:?}"
        );
        covered.push(quote.extra.as_ref().map_or(0, |line| line.micros));
    }
    // Its paid cover is priced only when the fallback is allowed.
    assert!(covered[1] > covered[0], "{covered:?}");
}

#[tokio::test]
async fn writer_only_attacker_stops_a_fail_policy_unless_mcp_withheld_the_fallback() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let mut cfg = phase3_config(t.path(), &server.base_url, "success");
    cfg.members.push(Member {
        nick: "google".into(),
        model: "vendor/own".into(),
    });
    cfg.seats.insert("member:google".into(), CliKind::Gemini);
    cfg.cli.on_failure = FailurePolicy::Fail;
    // A terminal or web session: the policy alone never drops an attacker.
    let (s, _rx) = shared_fixture(cfg.clone(), t.path());
    let Err(QuoteErr::Seat(problems)) = s.quote_blow("idea", "Ultimate", false).await else {
        panic!("expected the writer-only stop")
    };
    assert_eq!(problems[0].kind, CliKind::Gemini);
    cfg.cli.skip_paid_attackers = true;
    let (s, _rx) = shared_fixture(cfg, t.path());
    let Ok((_, skipped, pending)) = s.quote_blow("idea", "Ultimate", false).await else {
        panic!("expected the other writers to go on")
    };
    assert_eq!(skipped[0].0, "google");
    // A reopened run still says why it did not attack.
    let folder = OutputDir::create(t.path(), "writer-only").unwrap();
    s.run_blow(pending, folder.clone()).await;
    let findings = std::fs::read_to_string(folder.blow_file()).unwrap();
    let why = crate::files::sat_out(&findings, Some(&folder.blow_file()), "google");
    assert_eq!(
        why.as_deref(),
        Some(WRITER_ONLY_ATTACK_SKIPPED),
        "{findings}"
    );
}

/// A model with a 200,000-token window and a dearer long-prompt tier: a ceiling-sized prompt
/// leaves it little room to answer, so a shorter one can cost more.
fn narrow_listing() -> serde_json::Value {
    let mut own = support::price_entry("vendor/own", "0.000003", "0.000015");
    own["context_length"] = serde_json::json!(200_000);
    own["top_provider"]["context_length"] = serde_json::json!(200_000);
    own["pricing"]["overrides"] = serde_json::json!([
        {"min_prompt_tokens": 100_000, "prompt": "0.000006", "completion": "0.0000225"}
    ]);
    serde_json::json!({"data":[
        own,
        support::price_entry("vendor/peer", "0.000001", "0.000004"),
        support::price_entry("vendor/repair", "0.000001", "0.000004")
    ]})
}

#[tokio::test]
async fn an_up_front_price_is_never_below_the_same_stage_with_a_shorter_prompt() {
    for seated in [true, false] {
        let t = workspace::test_dir();
        let server =
            support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
        server.set_listing(narrow_listing());
        let mut cfg = phase3_config(t.path(), &server.base_url, "success");
        cfg.cli.on_failure = FailurePolicy::OpenRouter;
        cfg.cli.token_limits.insert(CliKind::Codex, 1_000_000);
        if !seated {
            cfg.seats.remove("leader");
        }
        let (s, _rx) = shared_fixture(cfg, t.path());
        let Ok((combine, _)) = s.quote_combine("idea", s.stand_ins(), true).await else {
            panic!("combine estimate")
        };
        let Ok((blow, _, _)) = s.quote_blow("idea", &s.stand_in_ultimate(), true).await else {
            panic!("Blow it up estimate")
        };
        for words in [100, 10_000, 20_000, 40_000] {
            let prd = support::full_prd("Real", words);
            let plans = vec![("a".into(), prd.clone()), ("b".into(), prd.clone())];
            let Ok((real, _)) = s.quote_combine("idea", plans, false).await else {
                panic!("combine at {words}")
            };
            assert!(
                combine.total() >= real.total(),
                "seated {seated}, combine at {words}: {} < {}",
                combine.total(),
                real.total()
            );
        }
        for words in [100, 20_000, 60_000] {
            let prd = support::full_prd("Real", words);
            let Ok((real, _, _)) = s.quote_blow("idea", &prd, false).await else {
                panic!("Blow it up at {words}")
            };
            assert!(
                blow.total() >= real.total(),
                "seated {seated}, Blow it up at {words}: {} < {}",
                blow.total(),
                real.total()
            );
        }
    }
}

#[tokio::test]
async fn a_swap_is_still_proposed_up_front_when_the_paid_cover_cannot_hold_the_ceiling() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    server.set_listing(narrow_listing());
    let mut cfg = phase3_config(t.path(), &server.base_url, "success");
    cfg.cli.on_failure = FailurePolicy::OpenRouter;
    cfg.cli.token_limits.insert(CliKind::Codex, 1_000_000);
    // Three PRD stand-ins are past 200,000 tokens less the answer's room.
    cfg.members.push(Member {
        nick: "third".into(),
        model: "vendor/peer".into(),
    });
    let (s, _rx) = shared_fixture(cfg, t.path());
    let pack = Arc::new(codepack::Pack::from_saved(
        "swap-test",
        t.path(),
        "code ".repeat(100),
    ));
    *s.code.lock().unwrap() = Some(Arc::new(CodeCtx {
        job: CodeJob {
            mode: Mode::Feature,
            repo: t.path().into(),
            opts: Default::default(),
            feature: "feature".into(),
            context: None,
        },
        text: pack.text.clone(),
        tokens: pack.tokens,
        est_tokens: pack.est_tokens,
        chars: pack.chars(),
        pack,
        idea: "feature".into(),
        evidence: None,
        images: Arc::new(Vec::new()),
    }));
    s.estimating
        .store(true, std::sync::atomic::Ordering::Relaxed);
    let Err(QuoteErr::Fit(report)) = s.quote_combine("idea", s.stand_ins(), false).await else {
        panic!("expected a fit choice")
    };
    assert_eq!(report.too_small[0].who, "Squad Leader");
}

#[tokio::test]
async fn a_paid_ruling_cover_dearer_than_the_approved_one_is_not_sent() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let mut cfg = phase3_config(t.path(), &server.base_url, "success");
    cfg.cli.on_failure = FailurePolicy::OpenRouter;
    cfg.cli.token_limits.insert(CliKind::Codex, 20_000);
    let ultimate = support::full_prd("Ultimate", 130);
    let attack = format!(
        "### D1. Scope\n- Type: CLARIFY\n- Section: 3\n- Quote: \"Ultimate section 3 body.\"\n- Problem: {}\n- Fix: define offline\n",
        "word ".repeat(6000)
    );
    std::fs::write(t.path().join("fixture/attack-answer"), attack).unwrap();
    let (s, mut rx) = shared_fixture(cfg, t.path());
    let Ok((_, _, mut pending)) = s.quote_blow("idea", &ultimate, false).await else {
        panic!("Blow it up price")
    };
    pending.ruling_cover = 0;
    let folder = OutputDir::create(t.path(), "ruling-cover").unwrap();
    s.run_blow(pending, folder).await;
    assert!(server.chat_bodies().is_empty());
    let events: Vec<Ev> = std::iter::from_fn(|| rx.try_recv().ok()).collect();
    let failed = events
        .iter()
        .find_map(|ev| match ev {
            Ev::Rule(RuleEv::Failed { reason, .. }) => Some(reason),
            _ => None,
        })
        .expect("the ruling fails");
    assert!(failed.contains(RULING_COVER_NOT_SENT), "{failed}");
    // The terminal and browser recovery screens show the seat's problem.
    let detail = events
        .iter()
        .find_map(|ev| match ev {
            Ev::SeatIssue { problems, .. } => Some(&problems[0].detail),
            _ => None,
        })
        .expect("the seat's problem");
    assert!(detail.contains(RULING_COVER_NOT_SENT), "{detail}");
    assert!(detail.contains("price Blow it up again"), "{detail}");
}

#[tokio::test]
async fn typical_cost_leaves_out_an_attacker_that_sits_out() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let mut cfg = phase3_config(t.path(), &server.base_url, "success");
    cfg.members.push(Member {
        nick: "google".into(),
        model: "vendor/own".into(),
    });
    cfg.seats.insert("member:google".into(), CliKind::Gemini);
    cfg.cli.on_failure = FailurePolicy::Fail;
    let (s, _rx) = shared_fixture(cfg.clone(), t.path());
    let counted = s.later_cost(true, false).await.unwrap();
    cfg.cli.skip_paid_attackers = true;
    let (s, _rx) = shared_fixture(cfg, t.path());
    let left_out = s.later_cost(true, false).await.unwrap();
    assert!(left_out < counted, "{left_out} >= {counted}");
}

/// The cap sits between a short PRD and the expected size: the estimate must still cover the
/// Antigravity attack the real run will make.
#[tokio::test]
async fn an_antigravity_attack_never_costs_more_than_its_up_front_price() {
    for policy in [FailurePolicy::OpenRouter, FailurePolicy::Fail] {
        let t = workspace::test_dir();
        let server =
            support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
        let mut cfg = agy_attack_config(t.path(), &server.base_url, "agy-ok");
        cfg.cli.on_failure = policy;
        cfg.cli.token_limits.insert(CliKind::Antigravity, 8_000);
        let (s, _rx) = shared_fixture(cfg, t.path());
        let Ok((up_front, skipped, priced)) =
            s.quote_blow("idea", &s.stand_in_ultimate(), true).await
        else {
            panic!("estimate, {policy:?}")
        };
        assert!(skipped.is_empty(), "{skipped:?}");
        assert!(priced.attackers.iter().any(|a| a.index == 0));
        let prd = support::full_prd("Real", 100);
        let Ok((real, skipped, blow)) = s.quote_blow("idea", &prd, false).await else {
            panic!("real quote, {policy:?}")
        };
        assert!(skipped.is_empty(), "{skipped:?}");
        assert!(blow.attackers.iter().any(|a| a.index == 0));
        assert!(
            up_front.total() >= real.total(),
            "{policy:?}: {} < {}",
            up_front.total(),
            real.total()
        );
    }
}

#[tokio::test]
async fn a_repair_fallback_is_priced_for_the_shortest_prd_too() {
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    // A window the longest repair prompt nearly fills: a short PRD leaves far more answer room.
    let mut small = support::price_entry("vendor/small", "0.000001", "0.00001");
    small["context_length"] = 100_000.into();
    small["top_provider"]["context_length"] = 100_000.into();
    server.set_listing(serde_json::json!({"data":[
        support::price_entry("vendor/own", "0.000001", "0.000004"),
        support::price_entry("vendor/repair", "0.000001", "0.000004"),
        small
    ]}));
    let mut cfg = config(t.path(), &server.base_url, "success");
    cfg.fallback_models = vec!["vendor/small".into()];
    cfg.format_model = "vendor/repair".into();
    let (s, _rx) = shared_fixture(cfg, t.path());
    let catalog = s.catalog().await.unwrap();
    let info = catalog.priced("vendor/small").unwrap();
    let short = money::plan_call(info, 4_000).unwrap().max_micros;
    let priced = s
        .repair_micros(
            info,
            openrouter::MAX_OUTPUT_TOKENS as usize * PRD_CHARS_PER_TOKEN + 4000,
        )
        .unwrap();
    assert!(priced >= short, "{priced} < {short}");
    let plan = money::plan_call(info, 4_000).unwrap();
    let line = |repairs| {
        s.extra_line(&catalog, std::slice::from_ref(&plan), 100, true, repairs, 0)
            .unwrap()
            .micros
    };
    let repair = s.repair_plan(&catalog).unwrap().max_micros;
    let added = line(true) - line(false) - repair * (ATTEMPTS as u64 - 1);
    assert!(added >= short * ATTEMPTS as u64, "{added} < {short} each");
}

#[tokio::test]
async fn a_code_ruling_is_priced_with_its_whole_frame() {
    let t = workspace::test_dir();
    let server =
        support::OfflineServer::start(&["vendor/own", "vendor/peer", "vendor/repair"]).await;
    let mut cfg = config(t.path(), &server.base_url, "success");
    cfg.seats.clear();
    cfg.leader = "vendor/own".into();
    cfg.members = ["one", "two"]
        .into_iter()
        .map(|nick| Member {
            nick: nick.into(),
            model: "vendor/own".into(),
        })
        .collect();
    for mode in [Mode::Feature, Mode::Review] {
        let (s, _rx) = shared_fixture(cfg.clone(), t.path());
        let job = CodeJob {
            mode,
            repo: t.path().into(),
            opts: PackOptions {
                include_tests: true,
                only: vec![],
            },
            feature: "Add a flag".into(),
            context: None,
        };
        let pack = crate::codepack::Pack::from_saved("demo", t.path(), String::new());
        s.install(job, pack, "idea".into(), None);
        let (quote, _, pending) = s.quote_blow("idea", "Ultimate", false).await.unwrap();
        let ruled = quote
            .lines
            .iter()
            .find(|line| line.label == "Squad Leader ruling + v2")
            .unwrap();
        // The longest ruling prompt the attacks can make: every list at its cap.
        let chars = s.system_for().chars().count()
            + prompts::ruling_user_message_for(mode, "idea", "Ultimate", &[])
                .chars()
                .count()
            + pending.attackers.len() * (prompts::DEFECT_CAP_CHARS + 80);
        let catalog = s.catalog().await.unwrap();
        let info = catalog.priced(&s.leader_model()).unwrap();
        let real = s.plan_leader(info, chars).unwrap().max_micros;
        assert!(ruled.micros >= real, "{mode:?}: {} < {real}", ruled.micros);
    }
}

#[tokio::test]
async fn a_too_big_writer_is_offered_the_paid_model_only_when_the_code_fits_it() {
    for window in [1_000_000u64, 1] {
        let t = workspace::test_dir();
        let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
        let mut cfg = config(t.path(), &server.base_url, "success");
        cfg.cli.token_limits.insert(CliKind::Codex, 1);
        std::fs::write(t.path().join("main.rs"), "fn main() {}\n").unwrap();
        let (s, _events) = shared_fixture(cfg, t.path());
        s.begin_code(CodeJob {
            mode: Mode::Review,
            repo: t.path().into(),
            opts: PackOptions::default(),
            feature: String::new(),
            context: None,
        })
        .await
        .unwrap();
        let mut catalog = s.catalog().await.unwrap();
        for info in catalog.0.values_mut() {
            info.context_length = window;
        }
        *s.catalog.lock().unwrap() = Some(catalog);
        let Err(QuoteErr::Seat(problems)) = s
            .plan_seat("member:fake", "vendor/own", None, "system", "user")
            .await
        else {
            panic!("expected a too-big seat")
        };
        let options = problems[0].stage_options(Kind::Members, false);
        let paid = options.iter().any(|o| o.contains("OpenRouter"));
        assert_eq!(paid, window > 1, "{options:?}");
        assert_eq!(options[0], "Back and send less (recommended)");
    }
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_refusal_sends_rooms_that_take_off_this_request() {
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let line = "let value = 1; // padding text\n";
    let repo = tempfile::tempdir_in(t.path()).unwrap();
    std::fs::write(repo.path().join("a.rs"), line.repeat(1_800)).unwrap();
    // A long request at the token limit, then a short one at the byte limit.
    for bytes in [false, true] {
        let mut cfg = config(t.path(), &server.base_url, "success");
        cfg.cli.token_limits.insert(CliKind::Codex, 55_000);
        if bytes {
            cfg.cli.token_limits.insert(CliKind::Codex, 1_000_000);
            cfg.cli.max_prompt_bytes = 40_000;
        }
        let typical =
            cli_seats::plan::mode_rooms(&cfg.seats, &cfg.cli, ["fake"].into_iter(), Mode::Feature);
        let (s, mut events) = shared_fixture(cfg, t.path());
        let job = CodeJob {
            mode: Mode::Feature,
            repo: repo.path().into(),
            opts: PackOptions::default(),
            feature: String::new(),
            context: None,
        };
        let pack = crate::codepack::build(repo.path(), &PackOptions::default()).unwrap();
        let code = cli_seats::plan::code_tokens(CliKind::Codex, pack.text_size());
        assert!(
            code < typical[0].1 || bytes,
            "the typical room takes this code"
        );
        let request = "x".repeat(if bytes { 10 } else { 60_000 });
        s.install(job, pack, request.clone(), None);
        let Err(QuoteErr::Seat(problems)) = s.quote_members(&request).await else {
            panic!("expected a too-big seat")
        };
        let rooms = std::iter::from_fn(|| events.try_recv().ok())
            .find_map(|ev| match ev {
                Ev::RunRooms(rooms) => Some(rooms),
                _ => None,
            })
            .expect("rooms of the refused run");
        assert!(
            rooms[0].1 < code,
            "code refused is code over the room: {rooms:?}"
        );
        assert!(rooms[0].1 > 0, "{rooms:?}");
        let said = &problems[0].detail;
        assert_eq!(problems[0].headline(), "Fake: ChatGPT plan");
        assert_eq!(problems[0].code_too_big(), !bytes, "{said}");
        if bytes {
            // The byte limit keeps its exact facts.
            assert!(
                said.starts_with("CLI prompt: ") && said.ends_with(" bytes (cap 40000)"),
                "{said}"
            );
        } else {
            let takes = format!(
                "This plan takes about {} per run.",
                crate::codepack::fmt_tokens(rooms[0].1)
            );
            let code = format!(
                "The code is about {} tokens.",
                crate::codepack::fmt_tokens(code)
            );
            assert_eq!(said, &format!("{code} {takes}"));
            // A merge or an attack carries drafts too: choosing less code is not the answer.
            let drafts = format!("{}\n{}", s.member_user(&request), "draft ".repeat(40_000));
            let Err(QuoteErr::Seat(merge)) = s
                .plan_seat("member:fake", "vendor/own", None, &s.system_for(), &drafts)
                .await
            else {
                panic!("expected a too-big merge")
            };
            assert!(!merge[0].code_too_big(), "{}", merge[0].detail);
            assert!(merge[0].detail.starts_with("CLI prompt: about "));
        }
    }
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn the_start_screen_has_the_room_the_run_will_have() {
    let t = workspace::test_dir();
    let repo = tempfile::tempdir_in(t.path()).unwrap();
    std::fs::write(repo.path().join("a.rs"), "let value = 1;\n".repeat(100)).unwrap();
    for kind in [CliKind::Antigravity, CliKind::Codex] {
        let mut cfg = config(t.path(), "http://localhost/", "success");
        cfg.seats.insert("member:fake".into(), kind);
        let pin = cfg.cli.pins[&CliKind::Codex].clone();
        cfg.cli.pins.insert(kind, pin);
        cfg.cli.token_limits.insert(kind, 32_000);
        let (s, mut events) = shared_fixture(cfg, t.path());
        s.send_plan_rooms();
        let job = CodeJob {
            mode: Mode::Review,
            repo: repo.path().into(),
            opts: PackOptions::default(),
            feature: String::new(),
            context: None,
        };
        let pack = crate::codepack::build(repo.path(), &PackOptions::default()).unwrap();
        let idea = format!("Code review of the repository `{}`", pack.name);
        s.install(job, pack, idea.clone(), None);
        s.send_run_rooms(&s.system_for(), &s.member_user(&idea));
        let (mut start, mut run) = (None, None);
        for ev in std::iter::from_fn(|| events.try_recv().ok()) {
            match ev {
                Ev::PlanRooms(rooms) => start = Some(rooms[0].1),
                Ev::RunRooms(rooms) => run = Some(rooms[0].1),
                _ => {}
            }
        }
        let (start, run) = (start.expect("no plan rooms"), run.expect("no run rooms"));
        assert!(
            start <= run && run - start < 30,
            "{kind:?}: {start} against {run}"
        );
    }
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn naming_the_other_seats_gives_up_on_a_held_one() {
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let mut cfg = config(t.path(), &server.base_url, "success");
    // Turns the health check on for a fake seat.
    cfg.cli.fake_gemini_endpoints = Some("http://127.0.0.1:1".into());
    cfg.cli.refused_sizes = Some(Default::default());
    cfg.members.push(Member {
        nick: "other".into(),
        model: "vendor/own".into(),
    });
    cfg.seats.insert("member:other".into(), CliKind::Codex);
    let _held = workspace::Workspace::create(
        CliKind::Codex,
        "holder",
        &cfg.cli.fake_env,
        &cfg.cli,
        true,
        &tokio_util::sync::CancellationToken::new(),
    )
    .await
    .unwrap();
    let (s, mut events) = shared_fixture(cfg, t.path());
    s.cli_overflowed
        .lock()
        .unwrap()
        .insert("member:other".into(), 0);
    let refused = tokio::time::timeout(Duration::from_secs(9), s.quote_members("idea"))
        .await
        .expect("the size answer waited for a held seat");
    let Err(QuoteErr::Seat(problems)) = refused else {
        panic!("expected a too-big seat")
    };
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].seat, "member:other");
    let mut waits = Vec::new();
    while let Ok(event) = events.try_recv() {
        if let Ev::SeatBusy(seat) = event {
            waits.push(seat);
        }
    }
    assert_eq!(waits, [Some(CliKind::Codex), None]);
    assert!(!t.path().join("fixture/spawns").exists());
}

#[tokio::test]
async fn a_held_seat_is_named_and_a_too_big_request_does_not_wait_for_it() {
    use crate::app::Look;
    use crate::app::{App, Msg};
    let t = workspace::test_dir();
    let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
    let mut cfg = config(t.path(), &server.base_url, "success");
    // Turns the health check on for a fake seat.
    cfg.cli.fake_gemini_endpoints = Some("http://127.0.0.1:1".into());
    let stop = tokio_util::sync::CancellationToken::new();
    let held = workspace::Workspace::create(
        CliKind::Codex,
        "holder",
        &cfg.cli.fake_env,
        &cfg.cli,
        true,
        &stop,
    )
    .await
    .unwrap();

    // One seat alone, and a later writer behind one that fits and would have to wait.
    let mut small = cfg.clone();
    small.cli.token_limits.insert(CliKind::Codex, 1);
    let (s, _events) = shared_fixture(small, t.path());
    let refused = tokio::time::timeout(
        Duration::from_secs(5),
        s.plan_seat("member:fake", "vendor/own", None, "system", "user"),
    )
    .await
    .expect("a too-big call waited for the seat");
    assert!(matches!(refused, Err(QuoteErr::Seat(p)) if p[0].outcome == CliOutcome::TooBig));

    let mut two = cfg.clone();
    two.members.push(Member {
        nick: "other".into(),
        model: "vendor/own".into(),
    });
    two.seats.insert("member:other".into(), CliKind::Codex);
    let (s, _events) = shared_fixture(two, t.path());
    s.cli_overflowed
        .lock()
        .unwrap()
        .insert("member:other".into(), 0);
    let refused = tokio::time::timeout(Duration::from_secs(5), s.quote_members("idea"))
        .await
        .expect("a too-big request waited for the seat");
    assert!(matches!(refused, Err(QuoteErr::Seat(p)) if p[0].seat == "member:other"));

    let (s, mut events) = shared_fixture(cfg, t.path());
    let quoting = tokio::spawn(async move {
        let _ = s.quote_members("idea").await;
    });
    let (tx, _commands) = unbounded_channel();
    let mut app = App::new(Look::plain(), vec![], tx);
    app.update(Msg::Engine(Ev::Pricing(Kind::Members)));
    loop {
        if let ev @ Ev::SeatBusy(_) = event(&mut events).await {
            assert!(matches!(ev, Ev::SeatBusy(Some(CliKind::Codex))));
            app.update(Msg::Engine(ev));
            break;
        }
    }
    let area = ratatui::layout::Rect::new(0, 0, 120, 30);
    let mut buf = ratatui::buffer::Buffer::empty(area);
    app.render(area, &mut buf);
    let screen: String = buf.content().iter().map(|c| c.symbol()).collect();
    assert!(
        screen.contains("Waiting for the ChatGPT seat: another Squad run is using it."),
        "{screen}"
    );
    assert!(!screen.contains("usually a few seconds"), "{screen}");
    drop(held);
    loop {
        if let Ev::SeatBusy(None) = event(&mut events).await {
            break;
        }
    }
    quoting.await.unwrap();
}

#[test]
fn the_mark_comes_from_the_flag_and_screens_get_the_finished_words() {
    let choice = RecoveryOption::suggested("Any wording", RecoveryAction::Back);
    assert_eq!(choice.text(), "Any wording (recommended)");
    assert_eq!(
        serde_json::to_value(&choice).unwrap(),
        serde_json::json!({"label": "Any wording (recommended)", "action": "back"})
    );
    let plain = RecoveryOption::new("Not recommended for large code", RecoveryAction::Back);
    assert!(!plain.recommended);
    assert_eq!(plain.text(), "Not recommended for large code");
}

#[cfg(target_os = "linux")]
#[test]
fn a_cancelled_check_does_not_wait_for_a_slow_disk() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(1)
        .build()
        .unwrap();
    rt.block_on(async {
        let t = workspace::test_dir();
        let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
        let (s, _events) = shared_fixture(config(t.path(), &server.base_url, "success"), t.path());
        // The one thread that reads files is busy, so the check cannot finish.
        let (release, held) = std::sync::mpsc::channel::<()>();
        let busy = tokio::task::spawn_blocking(move || held.recv());
        let stop = tokio_util::sync::CancellationToken::new();
        let mode = s.mode();
        let plan = s.plan_seat_capped_with_cancel(
            "member:fake",
            "vendor/own",
            None,
            "system",
            "user",
            None,
            100,
            Some(&stop),
            mode,
            true,
        );
        let cancel = async {
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            stop.cancel();
        };
        let limit = std::time::Duration::from_secs(5);
        let done = tokio::time::timeout(limit, async { tokio::join!(plan, cancel).0 }).await;
        drop(release);
        let _ = busy.await;
        assert!(
            matches!(done, Ok(Err(QuoteErr::Msg(ref m))) if m.contains("cancelled")),
            "the check was waited for"
        );
    });
}
