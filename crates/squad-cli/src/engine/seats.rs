//! Live writer-seat planning for admitted kinds.
use super::*;
use crate::cli_seats::{
    self, CliCall, CliKind, SeatState,
    health::CliOutcome,
    plan::{CliLine, Savings, SeatQuote},
};
#[derive(Clone, Debug)]
pub struct SeatSize {
    pub bytes: usize,
    pub cap_bytes: usize,
    pub est_tokens: u64,
    pub limit_tokens: u64,
}
#[derive(Clone, Debug)]
pub struct SeatProblem {
    pub proof: bool,
    pub seat: String,
    pub who: String,
    pub kind: CliKind,
    pub outcome: CliOutcome,
    pub detail: String,
    pub candidate: Option<PathBuf>,
    pub size: Option<SeatSize>,
    pub openrouter_model: String,
    pub openrouter_worst: Option<Micros>,
}
impl SeatProblem {
    pub fn options(&self, can_skip: bool) -> Vec<String> {
        if self.proof {
            return vec![
                "Retry the proof (spends plan quota) (recommended)".into(),
                "Keep this seat on OpenRouter (price shown next)".into(),
                "Back".into(),
            ];
        }
        let mut options: Vec<String> = match self.outcome {
            CliOutcome::ApiBilling => vec![
                "Sign in with your plan (shows the command) (recommended)",
                "Use this seat's OpenRouter model (price shown next)",
            ],
            CliOutcome::UnsafeRoot => vec![
                "Show the file to remove (recommended)",
                "Use this seat's OpenRouter model (price shown next)",
            ],
            CliOutcome::Unconfirmed => vec![
                "Confirm the CLI path (recommended)",
                "Enter another path",
                "Use this seat's OpenRouter model (price shown next)",
            ],
            CliOutcome::Missing => vec![
                "Use this seat's OpenRouter model (price shown next) (recommended)",
                "Enter the path to the binary",
            ],
            CliOutcome::Unproven => vec![
                "Use this seat's OpenRouter model (price shown next) (recommended)",
                "Prove this version now (spends plan quota)",
                "Confirm another binary",
            ],
            CliOutcome::BadFlags => vec![
                "Use this seat's OpenRouter model (price shown next) (recommended)",
                "Confirm another binary",
            ],
            CliOutcome::LoggedOut | CliOutcome::AuthUnknown => vec![
                "Check again (after you sign in) (recommended)",
                "Use this seat's OpenRouter model (price shown next)",
            ],
            CliOutcome::Quota
            | CliOutcome::Timeout
            | CliOutcome::Protocol
            | CliOutcome::NoText
            | CliOutcome::Failed(_) => vec![
                "Use this seat's OpenRouter model (price shown next) (recommended)",
                "Try the CLI again",
            ],
            _ => vec!["Use this seat's OpenRouter model (price shown next) (recommended)"],
        }
        .into_iter()
        .map(str::to_owned)
        .collect();
        if can_skip
            && !matches!(
                self.outcome,
                CliOutcome::CallCap
                    | CliOutcome::TooBig
                    | CliOutcome::UnsafeRoot
                    | CliOutcome::ApiBilling
            )
        {
            options.push("Leave this seat out".into());
        }
        if !can_skip
            && matches!(
                self.outcome,
                CliOutcome::Quota
                    | CliOutcome::Timeout
                    | CliOutcome::Protocol
                    | CliOutcome::NoText
                    | CliOutcome::Failed(_)
            )
        {
            options.push("Leave it failed".into());
        }
        if self.outcome == CliOutcome::Unconfirmed
            && let Some(path) = &self.candidate
        {
            options[0] = format!(
                "Use {} (its version is checked next) and remember it (recommended)",
                path.display()
            );
        }
        options.push("Back".into());
        options
    }
}
impl Shared {
    pub(super) fn seat_env(&self) -> std::collections::BTreeMap<String, String> {
        #[cfg(test)]
        {
            let state = self.seats.read().unwrap();
            if state.settings.fake {
                return state.settings.fake_env.clone();
            }
        }
        let mut env = crate::config::process_env();
        env.insert(
            "SQUAD_DATA_DIR".into(),
            self.cfg.data_dir.to_string_lossy().into_owned(),
        );
        env
    }
    pub(super) fn seat_kind(&self, seat: &str) -> Option<CliKind> {
        if self.mode() == Mode::Design || self.seat_off.lock().unwrap().contains(seat) {
            return None;
        }
        self.seats.read().unwrap().router.route(seat)
    }
    pub(super) fn seat_problem(
        &self,
        seat: &str,
        model: &str,
        kind: CliKind,
        outcome: CliOutcome,
        detail: impl Into<String>,
    ) -> SeatProblem {
        SeatProblem {
            proof: false,
            seat: seat.into(),
            who: seat.strip_prefix("member:").unwrap_or(seat).into(),
            kind,
            outcome,
            detail: detail.into(),
            candidate: self
                .seats
                .read()
                .unwrap()
                .settings
                .pins
                .get(&kind)
                .map(|p| p.bin.clone()),
            size: None,
            openrouter_model: model.into(),
            openrouter_worst: None,
        }
    }
    pub(super) fn seat_size(&self, kind: CliKind, system: &str, user: &str, out: u64) -> SeatSize {
        let state = self.seats.read().unwrap();
        let ctx = self.ctx();
        let bytes = cli_seats::run::body_bytes(ctx.as_ref().map(|c| c.text.as_str()), system, user);
        let pack = ctx.as_ref().map_or(0, |c| {
            money::pack_window_tokens(kind.bin_name(), c.tokens, c.est_tokens, c.chars)
        });
        SeatSize {
            bytes,
            cap_bytes: state.settings.max_prompt_bytes,
            est_tokens: pack
                + money::input_tokens(system.chars().count() + user.chars().count())
                // CLI argv has no OpenRouter max_tokens flag. Reserve the
                // writer fit allowance, rather than the API's 64k hard ceiling.
                + out.min(MEMBER_FIT_OUTPUT_TOKENS),
            limit_tokens: state
                .settings
                .token_limits
                .get(&kind)
                .copied()
                .unwrap_or_else(|| kind.prompt_token_limit()),
        }
    }
    pub(super) async fn plan_seat(
        &self,
        seat: &str,
        model: &str,
        info: Option<&ModelInfo>,
        system: &str,
        user: &str,
    ) -> Result<(CallPlan, Option<CliLine>), QuoteErr> {
        let chars = system.chars().count() + user.chars().count();
        let Some(kind) = self.seat_kind(seat) else {
            return Ok((
                self.plan_member(
                    info.ok_or_else(|| format!("{model} is not in OpenRouter's model list"))?,
                    chars,
                )?,
                None,
            ));
        };
        let settings = self.seats.read().unwrap().settings.clone();
        let problem =
            |o, d: String| QuoteErr::Seat(vec![self.seat_problem(seat, model, kind, o, d)]);
        if !cli_seats::admitted(kind, &settings) {
            return Err(problem(
                CliOutcome::NotAdmitted,
                kind.missing_proof().into(),
            ));
        }
        let pin = settings.pins.get(&kind).ok_or_else(|| {
            problem(
                CliOutcome::Unconfirmed,
                "Confirm the CLI path before use".into(),
            )
        })?;
        if cli_seats::detect::Integrity::check(kind, pin)
            .await
            .is_none()
        {
            self.cli_health.lock().unwrap().remove(&kind);
            return Err(problem(
                CliOutcome::Unconfirmed,
                "CLI pin changed; confirm again".into(),
            ));
        }
        let proven = cli_seats::prove::version_is_proven(kind, pin, &settings);
        if !proven {
            return Err(problem(
                CliOutcome::Unproven,
                "This version needs complete isolation proof".into(),
            ));
        }
        #[cfg(not(test))]
        let check_health = true;
        #[cfg(test)]
        let check_health = !settings.fake;
        if check_health {
            let cached = self.cli_health.lock().unwrap().get(kind, pin);
            let h = match cached {
                Some(h) => h,
                None => {
                    let h = cli_seats::health::check(kind, pin, &self.seat_env(), &settings).await;
                    self.cli_health
                        .lock()
                        .unwrap()
                        .insert(kind, pin.clone(), h.clone());
                    h
                }
            };
            if let Some(outcome) = h.outcome {
                return Err(problem(outcome, h.detail));
            }
        }
        let size = self.seat_size(kind, system, user, openrouter::MAX_OUTPUT_TOKENS);
        let overflow = self
            .cli_overflowed
            .lock()
            .unwrap()
            .get(seat)
            .is_some_and(|at| size.bytes >= *at);
        if size.bytes > size.cap_bytes || size.est_tokens > size.limit_tokens || overflow {
            let mut p = self.seat_problem(
                seat,
                model,
                kind,
                CliOutcome::TooBig,
                format!(
                    "CLI prompt: {} bytes (cap {}), about {} tokens including answer (limit {})",
                    size.bytes, size.cap_bytes, size.est_tokens, size.limit_tokens
                ),
            );
            p.size = Some(size);
            return Err(QuoteErr::Seat(vec![p]));
        }
        let call = CliCall {
            kind,
            seat: seat.into(),
            bin: pin.bin.clone(),
            pin: pin.clone(),
            model: settings.models.get(&kind).cloned(),
            budget: settings.timeout,
        };
        let line = CliLine {
            seat: seat.into(),
            who: seat.strip_prefix("member:").unwrap_or(seat).into(),
            kind,
            model: call.model.clone().unwrap_or_else(|| "CLI default".into()),
            version: pin.version.clone(),
        };
        Ok((
            cli_seats::plan::cli_plan(
                call,
                self.ctx().map(|c| c.text.clone()),
                openrouter::MAX_OUTPUT_TOKENS,
            ),
            Some(line),
        ))
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) async fn baseline_notes(
        &self,
        kind: Kind,
        cli: Vec<CliLine>,
        baseline: Option<Micros>,
        typical: Option<Micros>,
        openrouter_typical: Micros,
        cli_typical: Option<Micros>,
        quote: &Quote,
    ) {
        if cli.is_empty() {
            return;
        }
        let worst: u64 = quote.lines.iter().map(|l| l.micros).sum();
        let pct = typical
            .filter(|n| *n > 0)
            .zip(cli_typical)
            .map(|(n, share)| (share.saturating_mul(100).saturating_add(n / 2) / n).min(100) as u8);
        let cli_count = cli.len();
        let _ = self.tx.send(Ev::Seats(SeatQuote {
            kind,
            cli,
            savings: Savings {
                openrouter_worst: worst,
                openrouter_typical,
                baseline_worst: baseline,
                baseline_typical: typical,
                pct,
                cli_typical,
            },
        }));
        let cap = self.seats.read().unwrap().settings.daily_max_calls;
        let count = cli_seats::calls::CallCounter::open(&self.cfg.data_dir)
            .today(&tokio_util::sync::CancellationToken::new())
            .await;
        self.send_notes(vec![match count {
            Ok(used) => format!("CLI calls: about {} for this step · {} of {} used today · {} left (SQUAD_CLI_DAILY_MAX_CALLS){}",cli_count,used,cap,cap.saturating_sub(used),if cli_count as u64 > cap.saturating_sub(used) {" · Warning: this step may exceed the cap"} else {""}),
            Err(e) => format!("CLI daily count unavailable: {e}"),
        }]);
    }
    pub(super) fn persist_pin(&self, cli: CliKind, pin: &cli_seats::Pin) -> Result<(), String> {
        self.persist_seat_lines(&cli_seats::detect::pin_lines(cli, pin))
    }
    pub(super) fn persist_seat_lines(&self, lines: &[(String, String)]) -> Result<(), String> {
        let path = self
            .cfg
            .seats_file
            .as_ref()
            .ok_or("No seats.env path; configure a home first")?;
        let before = match std::fs::read_to_string(path) {
            Ok(s) => Some(s),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(e.to_string()),
        };
        crate::config::save_seat_lines(path, lines).map_err(|e| e.to_string())?;
        let written = std::fs::read(path).map_err(|e| e.to_string())?;
        if let Err(error) = self.reload_seats() {
            if std::fs::read(path).ok().as_ref() != Some(&written) {
                return Err(format!(
                    "{error}; seats.env changed elsewhere, so it was preserved. Live settings are unchanged."
                ));
            }
            let restored = match before {
                Some(text) => crate::config::write_private(path, &text),
                None => std::fs::remove_file(path),
            };
            return Err(match restored {
                Ok(()) => format!(
                    "{error}; previous seat configuration restored. Live settings are unchanged."
                ),
                Err(e) => format!(
                    "{error}; could not restore {}: {e}. Live settings are unchanged.",
                    path.display()
                ),
            });
        }
        Ok(())
    }
    pub(super) fn reload_seats(&self) -> Result<(), String> {
        self.cli_health.lock().unwrap().clear();
        if self.seats.read().unwrap().settings.off {
            return Err("CLI seats are off; no file was read or changed".into());
        }
        let cfg = crate::config::load(
            &crate::config::LoadOptions {
                working_dir: self.cwd.clone(),
                env_file: self.cfg.env_file.clone(),
            },
            &self.seat_env(),
        )
        .map_err(|errors| {
            errors
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; ")
        })?;
        #[cfg(test)]
        let cfg = {
            let mut cfg = cfg;
            let current = self.seats.read().unwrap();
            cfg.cli.fake = current.settings.fake;
            cfg.cli.fake_require_proof = current.settings.fake_require_proof;
            cfg.cli.fake_env = current.settings.fake_env.clone();
            cfg
        };
        {
            let old = self.seats.read().unwrap();
            let mut permits = self.cli_permits.lock().unwrap();
            for kind in CliKind::ALL {
                let size = |settings: &cli_seats::CliSettings| {
                    CliKind::resolved_concurrency(
                        settings.concurrency.get(&kind).copied().unwrap_or(1),
                        kind.rotating(),
                    )
                };
                if size(&old.settings) != size(&cfg.cli) {
                    permits.insert(
                        kind,
                        Arc::new(tokio::sync::Semaphore::new(size(&cfg.cli) as usize)),
                    );
                }
            }
        }
        *self.seats.write().unwrap() = SeatState {
            router: cli_seats::SeatRouter {
                seats: cfg.seats,
                settings: cfg.cli.clone(),
            },
            settings: cfg.cli,
        };
        Ok(())
    }
}

#[cfg(all(test, unix))]
#[path = "../../tests/support/mod.rs"]
mod support;
#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::cli_seats::{FailurePolicy, Pin, fakecli, workspace};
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
                runtime_sha256: None,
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
            tx.send(Cmd::SeatRecheck {
                kind: Kind::Members,
            })
            .unwrap();
            let spawns = t.path().join("fixture/spawns");
            let cancel_task = tokio::spawn(async move {
                if cancel_midway {
                    while !spawns.exists() {
                        tokio::time::sleep(Duration::from_millis(5)).await;
                    }
                    tx.send(Cmd::Cancel).unwrap();
                } else {
                    tokio::time::sleep(Duration::from_secs(5)).await;
                }
            });
            let (mut pending, mut retry, mut fit) = (None, None, None);
            let mut queue = std::collections::VecDeque::new();
            s.handle_seat_command(
                Cmd::SeatProve {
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
            assert!(p.options(false)[0].starts_with("Retry the proof"));
            assert!(matches!(queue.pop_front(), Some(Cmd::SeatRecheck { .. })));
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
        let cfg = config(t.path(), "http://localhost/", "success");
        let (s, _) = shared_fixture(cfg, t.path());
        s.seat_skip.lock().unwrap().insert("member:fake".into());
        s.seat_off.lock().unwrap().insert("member:fake".into());
        s.cli_overflowed
            .lock()
            .unwrap()
            .insert("member:fake".into(), 1);
        s.forget_code();
        assert!(s.seat_skip.lock().unwrap().is_empty());
        assert!(s.seat_off.lock().unwrap().is_empty());
        assert!(s.cli_overflowed.lock().unwrap().is_empty());
        assert_eq!(s.seat_kind("member:fake"), Some(CliKind::Codex));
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
        let mut cfg = config(t.path(), &server.base_url, "success");
        cfg.members.push(Member {
            nick: "other".into(),
            model: "vendor/own".into(),
        });
        let (s, mut events) = shared_fixture(cfg, t.path());
        let (_, mut commands) = unbounded_channel();
        let (mut pending, mut retry, mut fit) = (None, None, None);
        let mut queue = std::collections::VecDeque::new();
        for (kind, seat, started) in [
            (Kind::Members, "leader", false),
            (Kind::Retry(0), "member:fake", false),
            (Kind::Combine, "member:fake", false),
            (Kind::Members, "member:fake", true),
        ] {
            s.handle_seat_command(
                Cmd::SeatSkip {
                    kind,
                    seat: seat.into(),
                },
                "idea",
                started,
                &mut pending,
                &mut retry,
                &mut fit,
                &mut commands,
                &mut queue,
            )
            .await;
            assert!(matches!(events.try_recv().unwrap(), Ev::Failed { .. }));
            assert!(s.seat_skip.lock().unwrap().is_empty());
        }
        s.handle_seat_command(
            Cmd::SeatSkip {
                kind: Kind::Members,
                seat: "member:fake".into(),
            },
            "idea",
            false,
            &mut pending,
            &mut retry,
            &mut fit,
            &mut commands,
            &mut queue,
        )
        .await;
        assert!(s.seat_skip.lock().unwrap().contains("member:fake"));
        let mut found = false;
        while let Ok(ev) = events.try_recv() {
            if let Ev::Quote { quote, skipped, .. } = ev {
                assert_eq!(quote.lines.len(), 1);
                assert_eq!(quote.lines[0].label, "other");
                assert_eq!(skipped[0].0, "fake");
                found = true;
            }
        }
        assert!(found);
        assert!(server.chat_bodies().is_empty());
    }
    #[tokio::test]
    async fn case_8_mixed_quote_and_ledger_hold_only_openrouter_and_repairs() {
        for muse in [false, true] {
            let t = workspace::test_dir();
            let server =
                support::OfflineServer::start(&["vendor/own", "vendor/paid", "vendor/repair"])
                    .await;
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
        let (quote, _, _) = s.quote_members("idea").await.unwrap();
        let mut seat_quote = None;
        while let Ok(ev) = rx.try_recv() {
            if let Ev::Seats(q) = ev {
                seat_quote = Some(q);
            }
        }
        let mut lines = seat_quote.unwrap().cli;
        lines.extend([lines[0].clone(), lines[0].clone()]);
        s.baseline_notes(Kind::Members, lines, Some(1), Some(1), 0, Some(1), &quote)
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
            cmd.send(Cmd::SeatRecheck {
                kind: Kind::Members,
            })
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
        cmd.send(Cmd::SeatProve {
            seat: "member:fake".into(),
            kind: Kind::Members,
            cli: CliKind::Muse,
        })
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
        cmd.send(Cmd::SeatPin {
            kind: Kind::Retry(0),
            cli: CliKind::Muse,
            path: pin.bin.clone(),
        })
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
        cmd.send(Cmd::SeatProve {
            seat: "member:fake".into(),
            kind: Kind::Retry(0),
            cli: CliKind::Muse,
        })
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
            support::OfflineServer::start(&["vendor/own", "vendor/repair", "vendor/fallback"])
                .await;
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
                .ends_with(&transcript.unwrap())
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
                    let size = problems[0].size.as_ref().unwrap();
                    assert!(size.bytes > 0 && size.est_tokens > 0);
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
        cmd.send(Cmd::SeatsReload).unwrap();
        loop {
            match event(&mut rx).await {
                Ev::Quote { quote, .. } => {
                    assert_eq!(quote.lines.len(), 1);
                    assert_eq!(quote.lines[0].model, "vendor/own");
                    break;
                }
                Ev::Failed { message, .. } => panic!("{message}"),
                _ => {}
            }
        }
        assert!(server.chat_bodies().is_empty());
    }
    #[tokio::test]
    async fn seat_pin_persists_full_pin_and_reprices_live_state() {
        let t = workspace::test_dir();
        let launch = workspace::test_dir();
        let server = support::OfflineServer::start(&["vendor/own", "vendor/repair"]).await;
        let mut cfg = config(t.path(), &server.base_url, "success");
        let file = cfg.seats_file.clone().unwrap();
        crate::config::save_seat_lines(
            &file,
            &[
                ("SQUAD_SEAT_FAKE".into(), "codex".into()),
                ("SQUAD_CLI_CODEX_MAX_PROMPT_TOKENS".into(), "1000000".into()),
            ],
        )
        .unwrap();
        let path = cfg.cli.pins[&CliKind::Codex].bin.clone();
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
        cmd.send(Cmd::SeatPin {
            kind: Kind::Members,
            cli: CliKind::Codex,
            path,
        })
        .unwrap();
        loop {
            match event(&mut rx).await {
                Ev::Quote { quote, .. } => {
                    assert!(quote.lines.is_empty());
                    break;
                }
                Ev::Failed { message, .. } => panic!("{message}"),
                Ev::SeatIssue { problems, .. } => panic!("{problems:?}"),
                _ => {}
            }
        }
        let text = std::fs::read_to_string(file).unwrap();
        for key in ["BIN", "SHA256", "VERSION", "INTERP", "INTERP_SHA256"] {
            assert!(text.contains(&format!("SQUAD_CLI_CODEX_{key}=")));
        }
        assert!(!t.path().join("fixture/spawns").exists());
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
        cmd.send(Cmd::SeatPin {
            kind: Kind::Members,
            cli: CliKind::Codex,
            path,
        })
        .unwrap();
        assert!(matches!(event(&mut rx).await, Ev::Failed { .. }));
        cmd.send(Cmd::SeatRecheck {
            kind: Kind::Members,
        })
        .unwrap();
        assert!(matches!(event(&mut rx).await, Ev::Failed { .. }));
        cmd.send(Cmd::SeatProve {
            seat: "member:fake".into(),
            kind: Kind::Members,
            cli: CliKind::Codex,
        })
        .unwrap();
        assert!(matches!(event(&mut rx).await, Ev::SeatIssue { .. }));
        assert!(!file.exists());
        assert!(!t.path().join("fixture/spawns").exists());
    }
    #[tokio::test]
    async fn choosing_openrouter_for_retry_prices_one_member_in_the_same_folder() {
        let t = workspace::test_dir();
        let server =
            support::OfflineServer::start(&["vendor/own", "vendor/repair", "vendor/fallback"])
                .await;
        server.behave(
            "vendor/own",
            support::Reply::Text(support::full_prd("Paid choice", 2600)),
            0,
            Some(0.001),
        );
        let cfg = config(t.path(), &server.base_url, "quota");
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
        cmd.send(Cmd::SeatUseOpenRouter {
            kind: Kind::Retry(0),
            seat: "member:fake".into(),
        })
        .unwrap();
        loop {
            if let Ev::Quote { kind, quote, .. } = event(&mut rx).await {
                assert_eq!(kind, Kind::Retry(0));
                assert_eq!(quote.lines.len(), 1);
                assert_eq!(quote.lines[0].model, "vendor/own");
                break;
            }
        }
        assert!(server.chat_bodies().is_empty());
        cmd.send(Cmd::Approve).unwrap();
        loop {
            match event(&mut rx).await {
                Ev::Saved { path, .. } => {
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
        cmd.send(Cmd::SeatRecheck {
            kind: Kind::Retry(0),
        })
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
        crate::config::save_seat_lines(&file, &[("SQUAD_SEAT_FAKE".into(), "codex".into())])
            .unwrap();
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
        cmd.send(Cmd::SeatPin {
            kind: Kind::Members,
            cli: CliKind::Codex,
            path,
        })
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
            proof: false,
            seat: "leader".into(),
            who: "leader".into(),
            kind: CliKind::Codex,
            outcome: CliOutcome::ApiBilling,
            detail: "API key".into(),
            candidate: None,
            size: None,
            openrouter_model: "v/m".into(),
            openrouter_worst: None,
        };
        assert!(p.options(false)[0].contains("Sign in with your plan"));
        assert!(
            !p.options(false)
                .iter()
                .any(|s| s.contains("Leave this seat out"))
        );
        assert!(p.options(false).last().unwrap().starts_with("Back"));
    }
}
