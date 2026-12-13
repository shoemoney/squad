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
    pub openrouter_model: String,
}
impl SeatProblem {
    pub fn options(&self, can_skip: bool) -> Vec<String> {
        if self.proof && self.outcome == CliOutcome::Cancelled {
            return vec![
                "Back (recommended)".into(),
                "Prove again (spends about 4 plan model turns)".into(),
                "Use this seat's OpenRouter model (price shown next)".into(),
            ];
        }
        if self.proof
            && matches!(
                self.outcome,
                CliOutcome::LoggedOut | CliOutcome::AuthUnknown | CliOutcome::ApiBilling
            )
        {
            return vec![
                "Sign in with your plan (shows the command) (recommended)".into(),
                "Keep this seat on OpenRouter (price shown next)".into(),
                "Back".into(),
            ];
        }
        if self.proof && matches!(self.outcome, CliOutcome::Missing | CliOutcome::Unconfirmed) {
            return vec![
                "Confirm the CLI path (recommended)".into(),
                "Keep this seat on OpenRouter (price shown next)".into(),
                "Back".into(),
            ];
        }
        if self.proof
            && !matches!(
                self.outcome,
                CliOutcome::Unconfirmed
                    | CliOutcome::Missing
                    | CliOutcome::LoggedOut
                    | CliOutcome::AuthUnknown
                    | CliOutcome::ApiBilling
            )
        {
            return vec![
                "Retry the proof (spends about 4 plan model turns) (recommended)".into(),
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
                "Prove this version now (spends about 4 plan model turns)",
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
                    | CliOutcome::Unconfirmed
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
            openrouter_model: model.into(),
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
                + out.min(if kind == CliKind::Muse { 4096 } else { MEMBER_FIT_OUTPUT_TOKENS }),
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
            let p = self.seat_problem(
                seat,
                model,
                kind,
                CliOutcome::TooBig,
                format!(
                    "CLI prompt: {} bytes (cap {}), about {} tokens including answer (limit {})",
                    size.bytes, size.cap_bytes, size.est_tokens, size.limit_tokens
                ),
            );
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
        cli: Vec<CliLine>,
        typical: Option<Micros>,
        openrouter_typical: Micros,
        cli_typical: Option<Micros>,
    ) {
        if cli.is_empty() || self.estimating.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        let saving = typical.map(|n| n.saturating_sub(openrouter_typical));
        let pct = typical
            .filter(|n| *n > 0)
            .zip(saving)
            .map(|(n, share)| (share.saturating_mul(100).saturating_add(n / 2) / n).min(100) as u8);
        let cli_count = cli.len();
        let _ = self.tx.send(Ev::Seats(SeatQuote {
            cli,
            savings: Savings {
                openrouter_typical,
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
            let permits = self.cli_permits.lock().unwrap();
            for kind in CliKind::ALL {
                let size = |settings: &cli_seats::CliSettings| {
                    CliKind::resolved_concurrency(
                        settings.concurrency.get(&kind).copied().unwrap_or(1),
                        kind.rotating(),
                    )
                };
                if size(&old.settings) != size(&cfg.cli) {
                    permits.get(&kind).unwrap().resize(size(&cfg.cli) as usize);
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
#[path = "seats_tests.rs"]
mod tests;
