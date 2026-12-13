//! Live writer-seat planning. No production kind is enabled by this module.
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
        let first = match self.outcome {
            CliOutcome::ApiBilling => "Sign in with your plan (shows the command) (recommended)",
            CliOutcome::Unproven => "Prove this version now (spends plan quota) (recommended)",
            CliOutcome::UnsafeRoot => "Show the file to remove (recommended)",
            CliOutcome::Unconfirmed | CliOutcome::Missing => "Confirm the CLI path (recommended)",
            CliOutcome::CallCap => {
                "Use this seat's OpenRouter model (price shown next) (recommended)"
            }
            _ => "Check again (recommended)",
        };
        let mut options = vec![first.into()];
        if self.outcome != CliOutcome::CallCap {
            options.push("Use this seat's OpenRouter model (price shown next)".into());
        }
        if self.outcome == CliOutcome::TooBig {
            options.push("Leave out the tests and price again".into());
        }
        if matches!(
            self.outcome,
            CliOutcome::ApiBilling | CliOutcome::UnsafeRoot
        ) {
            options.push("Check again".into());
        }
        if can_skip {
            options.push("Leave this seat out".into());
        }
        options.push("Back — leave it failed; send nothing".into());
        options
    }
}
impl Shared {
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
                + out,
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
            return Err(problem(
                CliOutcome::Unconfirmed,
                "CLI pin changed; confirm again".into(),
            ));
        }
        let proof = format!(
            "{}:{}:{}:{}",
            pin.version,
            pin.sha256,
            pin.runtime_sha256.as_deref().unwrap_or_default(),
            pin.interp_sha256.as_deref().unwrap_or_default()
        );
        let proven = kind.admitted_versions().contains(&pin.version.as_str())
            || settings.proven.get(&kind) == Some(&proof);
        #[cfg(test)]
        let proven = proven || settings.fake;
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
            let h =
                cli_seats::health::check(kind, pin, &crate::config::process_env(), &settings).await;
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
    pub(super) async fn baseline_notes(
        &self,
        kind: Kind,
        cli: Vec<CliLine>,
        baseline: Option<Micros>,
        typical: Option<Micros>,
        openrouter_typical: Micros,
        quote: &Quote,
    ) {
        if cli.is_empty() {
            return;
        }
        let worst: u64 = quote.lines.iter().map(|l| l.micros).sum();
        let pct = typical.filter(|n| *n > 0).map(|n| {
            (100u64.saturating_sub(openrouter_typical.saturating_mul(100) / n)).min(100) as u8
        });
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
    pub(super) fn reload_seats(&self) -> Result<(), String> {
        if self.seats.read().unwrap().settings.off {
            return Err("CLI seats are off; no file was read or changed".into());
        }
        let cfg = crate::config::load(
            &crate::config::LoadOptions {
                working_dir: self.cwd.clone(),
                env_file: self.cfg.env_file.clone(),
            },
            &crate::config::process_env(),
        )
        .map_err(|errors| {
            errors
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; ")
        })?;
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
        cfg.cli.fake_env = env;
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
    #[test]
    fn leaders_never_offer_skip_and_api_billing_names_plan_login() {
        let p = SeatProblem {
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
