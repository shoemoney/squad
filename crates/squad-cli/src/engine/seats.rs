//! Live writer-seat planning for admitted kinds.
use super::*;
use crate::cli_seats::{
    self, CliCall, CliKind, SeatState,
    health::CliOutcome,
    plan::{CliLine, Savings, SeatQuote},
};
/// Labels are presentation only; both front ends execute the attached action.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecoveryAction {
    OpenRouter,
    ConfirmBinary,
    EnterPath,
    FewerWriters,
    Skip,
    Recheck,
    Prove,
    NoTests,
    LimitPaths,
    Back,
    LeaveFailed,
    Cancel,
    IsolationGuide,
    LoginGuide,
    Reinstall,
    RemoveMarker,
}
#[derive(Clone, Debug)]
pub struct RecoveryOption {
    /// Without the "(recommended)" mark; [`Self::text`] adds it.
    pub label: String,
    pub action: RecoveryAction,
    pub recommended: bool,
}
impl RecoveryOption {
    pub fn new(label: impl Into<String>, action: RecoveryAction) -> Self {
        Self {
            label: label.into(),
            action,
            recommended: false,
        }
    }
    pub fn suggested(label: impl Into<String>, action: RecoveryAction) -> Self {
        Self {
            recommended: true,
            ..Self::new(label, action)
        }
    }
    /// What a screen shows. The only place that adds the mark.
    pub fn text(&self) -> String {
        if self.recommended {
            format!("{} (recommended)", self.label)
        } else {
            self.label.clone()
        }
    }
}
/// Screens get the finished words.
impl serde::Serialize for RecoveryOption {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut choice = serializer.serialize_struct("RecoveryOption", 2)?;
        choice.serialize_field("label", &self.text())?;
        choice.serialize_field("action", &self.action)?;
        choice.end()
    }
}
/// Independent label contract used by both front-end parity matrices.
#[cfg(test)]
pub(crate) fn assert_recovery_label_action(choice: &RecoveryOption) {
    use RecoveryAction::*;
    let label = choice.label.as_str();
    let expected = if label.contains("OpenRouter") {
        OpenRouter
    } else if label.starts_with("Check again")
        || label.starts_with("Wait,")
        || label.starts_with("Try again")
        || label.starts_with("Run it again on the CLI")
    {
        Recheck
    } else if label.starts_with("Sign in") {
        LoginGuide
    } else if label.starts_with("Reinstall")
        || label.starts_with("Install the pinned Muse")
        || label.starts_with("Why this machine needs a reviewed record")
    {
        Reinstall
    } else if label.starts_with("Show the file") {
        RemoveMarker
    } else if label.starts_with("Claude isolation") {
        IsolationGuide
    } else if label.starts_with("Install Claude")
        || label.starts_with("Enter ")
        || label.starts_with("Confirm another")
    {
        EnterPath
    } else if label.starts_with("Confirm the CLI") || label.starts_with("Use /") {
        ConfirmBinary
    } else if label.starts_with("Prove") || label.starts_with("Retry the proof") {
        Prove
    } else if label.starts_with("Leave this seat out") {
        Skip
    } else if label.starts_with("Leave it failed") {
        LeaveFailed
    } else if label.starts_with("Use fewer") {
        FewerWriters
    } else if label.starts_with("Cancel") {
        Cancel
    } else if label.starts_with("Back") {
        Back
    } else {
        panic!("Unspecified recovery label contract: {label}")
    };
    assert_eq!(choice.action, expected, "{label}");
}
pub enum RecoveryResolution {
    Command(Cmd),
    Notice(String),
    EnterPath,
    LimitPaths,
    Back,
}
#[derive(Clone, Debug)]
pub struct SeatSize {
    pub bytes: usize,
    pub cap_bytes: usize,
    pub est_tokens: u64,
    pub limit_tokens: u64,
}
/// Sort key for refusals shown one at a time: too big before anything else, smallest room first.
pub fn smallest_first(p: &SeatProblem, rooms: &[(CliKind, u64)]) -> (bool, u64) {
    let room = rooms
        .iter()
        .find(|r| r.0 == p.kind)
        .map_or(u64::MAX, |r| r.1);
    match p.outcome {
        CliOutcome::TooBig => (false, room),
        _ => (true, 0),
    }
}
/// The longest a too-big refusal waits to learn what else is wrong with the other seats.
const OTHER_SEATS_WAIT: std::time::Duration = std::time::Duration::from_secs(5);
impl SeatSize {
    /// The most code, in the seat's tokens, that fits beside everything else this call carried:
    /// Squad's words, the request and the room for the answer. `code_tokens` and `code_bytes`
    /// are what the code in it came to.
    pub(crate) fn room(&self, kind: CliKind, code_tokens: u64, code_bytes: usize) -> u64 {
        let by_tokens = self
            .limit_tokens
            .saturating_sub(self.est_tokens.saturating_sub(code_tokens));
        let spare = self
            .cap_bytes
            .saturating_sub(self.bytes.saturating_sub(code_bytes));
        // Code of long lines has the fewest tokens for its bytes, so count the spare as one line.
        by_tokens.min(cli_seats::plan::code_tokens(kind, (spare, 0)))
    }
    /// The limit that was hit, and only that one.
    pub(super) fn facts(&self, counted: &str) -> String {
        if self.est_tokens > self.limit_tokens {
            format!(
                "about {} {counted} (limit {})",
                self.est_tokens, self.limit_tokens
            )
        } else if self.bytes > self.cap_bytes {
            format!("{} bytes (cap {})", self.bytes, self.cap_bytes)
        } else {
            "as large as a prompt that already overflowed this seat".to_owned()
        }
    }
}
#[derive(Clone, Debug)]
pub struct SeatProblem {
    pub leader_capacity_writers: Option<usize>,
    pub during_run: bool,
    /// The OpenRouter fallback for this failure was refused with HTTP 402.
    pub out_of_credits: bool,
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
    /// Who has the problem and what it is, for a heading.
    pub fn headline(&self) -> String {
        if self.proof && self.outcome != CliOutcome::Cancelled {
            return format!(
                "Proof for {} on {} did not pass",
                self.who,
                self.kind.bin_name()
            );
        }
        if self.outcome == CliOutcome::TooBig {
            let mut who = self.who.chars();
            let first = who.next().map(|c| c.to_uppercase().to_string());
            return format!(
                "{}{}: {} plan",
                first.unwrap_or_default(),
                who.as_str(),
                self.kind.seat_name()
            );
        }
        format!(
            "{} on {}: {}",
            self.who,
            self.kind.bin_name(),
            self.outcome.label()
        )
    }
    /// Refused only because the code is over the plan's room.
    pub fn code_too_big(&self) -> bool {
        self.outcome == CliOutcome::TooBig && self.detail.starts_with("The code is about ")
    }
    pub fn capacity_options(writers: usize) -> Vec<String> {
        Self::capacity_choices(writers)
            .into_iter()
            .map(|o| o.text())
            .collect()
    }
    pub fn options(&self, can_skip: bool) -> Vec<String> {
        self.choices(can_skip)
            .into_iter()
            .map(|o| o.text())
            .collect()
    }
    pub fn stage_options(&self, stage: Kind, can_skip: bool) -> Vec<String> {
        self.stage_choices(stage, can_skip)
            .into_iter()
            .map(|o| o.text())
            .collect()
    }
    pub fn resolve(&self, kind: Kind, action: RecoveryAction) -> RecoveryResolution {
        use RecoveryAction::*;
        use RecoveryResolution as R;
        let cmd = match action {
            OpenRouter => Cmd::Seat(SeatCommand::UseOpenRouter {
                kind,
                seat: self.seat.clone(),
            }),
            ConfirmBinary => {
                return match &self.candidate {
                    Some(path) => R::Command(Cmd::Seat(SeatCommand::Pin {
                        kind,
                        cli: self.kind,
                        path: path.clone(),
                    })),
                    None => R::EnterPath,
                };
            }
            EnterPath => return R::EnterPath,
            FewerWriters => Cmd::Seat(SeatCommand::FewerWriters),
            Skip => Cmd::Seat(SeatCommand::Skip {
                kind,
                seat: self.seat.clone(),
            }),
            Recheck => Cmd::Seat(SeatCommand::Recheck { kind }),
            Prove => Cmd::Seat(SeatCommand::Prove {
                kind,
                cli: self.kind,
                seat: self.seat.clone(),
            }),
            NoTests => Cmd::FitNoTests,
            LimitPaths => return R::LimitPaths,
            Back | LeaveFailed => return R::Back,
            Cancel => Cmd::Cancel,
            IsolationGuide => return R::Notice(cli_seats::recovery::GUIDE.into()),
            LoginGuide => {
                return R::Notice(if self.kind == CliKind::Claude {
                    cli_seats::recovery::GUIDE.into()
                } else {
                    format!(
                        "{} Then check again or choose OpenRouter, or Back.",
                        self.kind.login_guidance()
                    )
                });
            }
            Reinstall => {
                return R::Notice(if self.kind == CliKind::Muse {
                    if self.detail.contains("Muse admission failed:") {
                        self.detail.clone()
                    } else {
                        cli_seats::prove::muse_refusal(None)
                    }
                } else {
                    if self.kind == CliKind::Codex {
                        cli_seats::codex::reinstall_guidance()
                    } else {
                        cli_seats::antigravity::reinstall_guidance()
                    }
                });
            }
            RemoveMarker => {
                return R::Notice(format!(
                    "{} Remove the named file yourself, then check again; OpenRouter and Back remain available.",
                    self.detail
                ));
            }
        };
        R::Command(cmd)
    }
    pub fn capacity_choices(writers: usize) -> Vec<RecoveryOption> {
        vec![
            RecoveryOption::suggested(
                "Squad Leader and ruling on OpenRouter; upper bound shown above",
                RecoveryAction::OpenRouter,
            ),
            RecoveryOption::new(
                if writers <= 2 {
                    "Back to the request (two writers is the minimum)"
                } else {
                    "Use fewer writers and price again"
                },
                if writers <= 2 {
                    RecoveryAction::Back
                } else {
                    RecoveryAction::FewerWriters
                },
            ),
            RecoveryOption::new("Cancel", RecoveryAction::Cancel),
        ]
    }

    pub fn stage_choices(&self, stage: Kind, can_skip: bool) -> Vec<RecoveryOption> {
        if stage == Kind::Members
            && let Some(writers) = self.leader_capacity_writers
        {
            return Self::capacity_choices(writers);
        }
        let mut options = self.base_choices(can_skip);
        // A writer's prompt is too big: paying is never the first answer to that.
        if self.outcome == CliOutcome::TooBig
            && stage == Kind::Members
            && self.seat.starts_with("member:")
        {
            for option in &mut options {
                option.recommended = option.action == RecoveryAction::Back;
                if option.recommended {
                    option.label = "Back and send less".into();
                }
            }
            options.sort_by_key(|o| o.action != RecoveryAction::Back);
        }
        if self.seat == "leader" && !self.proof {
            options.retain(|s| s.action != RecoveryAction::LeaveFailed);
            if let Some(option) = options
                .iter_mut()
                .find(|s| s.action == RecoveryAction::OpenRouter)
            {
                option.label = match stage {
                    Kind::Blow if self.during_run => {
                        "Run Blow it up again with the Squad Leader on OpenRouter (the attacks run again; price shown next)"
                    }
                    Kind::Blow => {
                        "Run Blow it up with the Squad Leader on OpenRouter (includes all attacks; price shown next)"
                    }
                    _ => "Combine on OpenRouter (price shown next)",
                }
                .into();
            }
            if stage == Kind::Blow
                && let Some(retry) = options.iter_mut().find(|s| {
                    s.action == RecoveryAction::Recheck && s.label == "Wait, then try the CLI again"
                })
            {
                retry.label = "Run it again on the CLI".into();
            }
        }
        self.demote_unpaid_openrouter(&mut options);
        options
    }
    /// OpenRouter just refused this seat with HTTP 402: recommend the CLI retry
    /// (else another way that costs no credits), first, and say why on the rest.
    fn demote_unpaid_openrouter(&self, options: &mut Vec<RecoveryOption>) {
        use RecoveryAction::*;
        if !self.out_of_credits {
            return;
        }
        for option in options.iter_mut() {
            option.recommended = false;
            if option.action == OpenRouter {
                option.label = option
                    .label
                    .replace("price shown next", "add credits first; price shown next");
            }
        }
        let pick = options
            .iter()
            .position(|o| o.action == Recheck)
            .or_else(|| {
                options.iter().position(|o| {
                    !matches!(o.action, OpenRouter | Skip | LeaveFailed | Back | Cancel)
                })
            })
            .or_else(|| {
                options
                    .iter()
                    .position(|o| matches!(o.action, LeaveFailed | Back))
            });
        if let Some(at) = pick {
            let mut option = options.remove(at);
            option.recommended = true;
            options.insert(0, option);
        }
    }
    fn agy_settings_refusal(&self) -> bool {
        !self.during_run
            && [
                "Cannot inspect agy billing settings",
                "agy billing settings must be",
                "Cannot read agy billing settings",
                "agy billing settings exceeded",
                "Invalid agy settings.json",
            ]
            .iter()
            .any(|cause| self.detail.contains(cause))
    }
    pub fn choices(&self, can_skip: bool) -> Vec<RecoveryOption> {
        let mut options = self.base_choices(can_skip);
        self.demote_unpaid_openrouter(&mut options);
        options
    }
    fn base_choices(&self, can_skip: bool) -> Vec<RecoveryOption> {
        if self.kind == CliKind::Muse
            && (self.outcome == CliOutcome::Unproven
                || (self.proof
                    && !matches!(
                        self.outcome,
                        CliOutcome::Missing
                            | CliOutcome::Unconfirmed
                            | CliOutcome::LoggedOut
                            | CliOutcome::AuthUnknown
                            | CliOutcome::ApiBilling
                    )))
        {
            return vec![
                RecoveryOption::suggested(
                    "Use this seat's OpenRouter model (price shown next)",
                    RecoveryAction::OpenRouter,
                ),
                RecoveryOption::new(
                    // No install helps on an OS without a record. A bash
                    // mismatch alone also needs a new record.
                    if !cfg!(target_os = "linux")
                        || self.detail.contains("failed: OS")
                        || (self.detail.contains("interpreter digest")
                            && ![
                                "version",
                                "launcher digest",
                                "runtime digest",
                                "unconfirmed installation",
                            ]
                            .iter()
                            .any(|field| self.detail.contains(field)))
                    {
                        "Why this machine needs a reviewed record (shows instructions)"
                    } else {
                        "Install the pinned Muse 1.5.1 (1.4.28 also accepted) (shows instructions)"
                    },
                    RecoveryAction::Reinstall,
                ),
                RecoveryOption::new("Back", RecoveryAction::Back),
            ];
        }
        if self.kind == CliKind::Claude
            && (self.proof
                || cli_seats::recovery::specialized(&self.outcome, cfg!(target_os = "linux")))
        {
            return cli_seats::recovery::choices(
                &self.outcome,
                cfg!(target_os = "linux"),
                can_skip,
            );
        }
        if self.proof && self.outcome == CliOutcome::Cancelled {
            return vec![
                RecoveryOption::suggested("Back", RecoveryAction::Back),
                RecoveryOption::new(
                    "Prove again (spends about 4 plan model turns)",
                    RecoveryAction::Prove,
                ),
                RecoveryOption::new(
                    "Use this seat's OpenRouter model (price shown next)",
                    RecoveryAction::OpenRouter,
                ),
            ];
        }
        if self.proof
            && matches!(
                self.outcome,
                CliOutcome::LoggedOut | CliOutcome::AuthUnknown | CliOutcome::ApiBilling
            )
        {
            return vec![
                RecoveryOption::suggested(
                    "Sign in with your plan (shows the command)",
                    RecoveryAction::LoginGuide,
                ),
                RecoveryOption::new(
                    "Keep this seat on OpenRouter (price shown next)",
                    RecoveryAction::OpenRouter,
                ),
                RecoveryOption::new("Back", RecoveryAction::Back),
            ];
        }
        if self.proof && matches!(self.outcome, CliOutcome::Missing | CliOutcome::Unconfirmed) {
            return vec![
                RecoveryOption::suggested("Confirm the CLI path", RecoveryAction::ConfirmBinary),
                RecoveryOption::new(
                    "Keep this seat on OpenRouter (price shown next)",
                    RecoveryAction::OpenRouter,
                ),
                RecoveryOption::new("Back", RecoveryAction::Back),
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
                RecoveryOption::suggested(
                    "Retry the proof (spends about 4 plan model turns)",
                    RecoveryAction::Prove,
                ),
                RecoveryOption::new(
                    "Keep this seat on OpenRouter (price shown next)",
                    RecoveryAction::OpenRouter,
                ),
                RecoveryOption::new("Back", RecoveryAction::Back),
            ];
        }
        let mut options: Vec<RecoveryOption> = match self.outcome {
            // No paid model can take this prompt either.
            CliOutcome::TooBig if self.openrouter_model.is_empty() => vec![],
            CliOutcome::UnsupportedAccount if self.kind == CliKind::Antigravity => vec![
                RecoveryOption::suggested("Use this seat's OpenRouter model (price shown next)", RecoveryAction::OpenRouter),
                RecoveryOption::new("Sign in with your plan (personal Google account; shows agy login)", RecoveryAction::LoginGuide),
            ],
            CliOutcome::UnsupportedAccount => vec![
                RecoveryOption::suggested("Use this seat's OpenRouter model (price shown next)", RecoveryAction::OpenRouter),
                RecoveryOption::new("Sign in with your plan (Workspace Standard/Enterprise; shows command)", RecoveryAction::LoginGuide),
            ],
            CliOutcome::ApiBilling if self.kind == CliKind::Antigravity => vec![
                RecoveryOption::suggested("Check again after removing modelProvider and API-key fields from $SQUAD_AGY_HOME/.gemini/antigravity-cli/settings.json (or $HOME when unset)", RecoveryAction::Recheck),
                RecoveryOption::new("Use this seat's OpenRouter model (price shown next)", RecoveryAction::OpenRouter),
            ],
            CliOutcome::ApiBilling => vec![
                RecoveryOption::suggested("Sign in with your plan (shows the command)", RecoveryAction::LoginGuide),
                RecoveryOption::new("Use this seat's OpenRouter model (price shown next)", RecoveryAction::OpenRouter),
            ],
            CliOutcome::Safety { .. } if self.kind == CliKind::Antigravity && self.agy_settings_refusal() => vec![
                RecoveryOption::suggested("Use this seat's OpenRouter model (price shown next)", RecoveryAction::OpenRouter),
                RecoveryOption::new("Check again after repairing the reported settings", RecoveryAction::Recheck),
            ],
            CliOutcome::UnsafeRoot => vec![
                RecoveryOption::suggested("Show the file to remove", RecoveryAction::RemoveMarker),
                RecoveryOption::new("Use this seat's OpenRouter model (price shown next)", RecoveryAction::OpenRouter),
            ],
            CliOutcome::Unconfirmed => vec![
                RecoveryOption::suggested("Confirm the CLI path", RecoveryAction::ConfirmBinary),
                RecoveryOption::new("Enter another path", RecoveryAction::EnterPath),
                RecoveryOption::new("Use this seat's OpenRouter model (price shown next)", RecoveryAction::OpenRouter),
            ],
            CliOutcome::Missing => vec![
                RecoveryOption::suggested("Use this seat's OpenRouter model (price shown next)", RecoveryAction::OpenRouter),
                RecoveryOption::new("Enter the path to the binary", RecoveryAction::EnterPath),
            ],
            CliOutcome::Unproven if self.kind == CliKind::Antigravity => vec![
                RecoveryOption::suggested("Use this seat's OpenRouter model (price shown next)", RecoveryAction::OpenRouter),
                RecoveryOption::new("Reinstall the exact agy 1.5.30 Linux pin from docs/cli-seats.md; no local prove path exists", RecoveryAction::Reinstall),
                RecoveryOption::new("Confirm another binary", RecoveryAction::EnterPath),
            ],
            CliOutcome::Unproven if self.kind == CliKind::Codex => vec![
                RecoveryOption::suggested("Use this seat's OpenRouter model (price shown next)", RecoveryAction::OpenRouter),
                RecoveryOption::new("Reinstall the exact Codex CLI 0.180.0 Linux pin from docs/cli-seats.md; no local prove path exists", RecoveryAction::Reinstall),
                RecoveryOption::new("Confirm another binary", RecoveryAction::EnterPath),
            ],
            CliOutcome::Unproven | CliOutcome::BadFlags => vec![
                RecoveryOption::suggested("Use this seat's OpenRouter model (price shown next)", RecoveryAction::OpenRouter),
                RecoveryOption::new("Confirm another binary", RecoveryAction::EnterPath),
            ],
            CliOutcome::LoggedOut | CliOutcome::AuthUnknown => vec![
                RecoveryOption::suggested("Check again (after you sign in)", RecoveryAction::Recheck),
                RecoveryOption::new("Use this seat's OpenRouter model (price shown next)", RecoveryAction::OpenRouter),
            ],
            CliOutcome::Timeout if matches!(self.kind, CliKind::Gemini | CliKind::Antigravity) => {
                vec![RecoveryOption::suggested("Use this seat's OpenRouter model (price shown next)", RecoveryAction::OpenRouter)]
            }
            CliOutcome::Quota if self.kind == CliKind::Antigravity => vec![
                RecoveryOption::suggested("Use this seat's OpenRouter model (price shown next)", RecoveryAction::OpenRouter),
                RecoveryOption::new("Check again after the selected model's quota resets", RecoveryAction::Recheck),
            ],
            CliOutcome::Capacity
            | CliOutcome::Quota
            | CliOutcome::Timeout
            | CliOutcome::Protocol
            | CliOutcome::NoText
            | CliOutcome::OutputLimit
            | CliOutcome::Failed(_) => vec![
                RecoveryOption::suggested("Use this seat's OpenRouter model (price shown next)", RecoveryAction::OpenRouter),
                RecoveryOption::new("Wait, then try the CLI again", RecoveryAction::Recheck),
            ],
            _ => vec![RecoveryOption::suggested("Use this seat's OpenRouter model (price shown next)", RecoveryAction::OpenRouter)],
        }
        .into_iter()
        .collect();
        if can_skip
            && !(self.kind == CliKind::Antigravity
                && self.outcome
                    == CliOutcome::Safety {
                        tool_tripwire: true,
                    })
            && !matches!(
                self.outcome,
                CliOutcome::CallCap
                    | CliOutcome::CallsOff
                    | CliOutcome::Unconfirmed
                    | CliOutcome::TooBig
                    | CliOutcome::UnsafeRoot
                    | CliOutcome::ApiBilling
            )
        {
            options.push(RecoveryOption::new(
                "Leave this seat out",
                RecoveryAction::Skip,
            ));
        }
        if !can_skip
            && matches!(
                self.outcome,
                CliOutcome::Quota
                    | CliOutcome::Timeout
                    | CliOutcome::Protocol
                    | CliOutcome::NoText
                    | CliOutcome::OutputLimit
                    | CliOutcome::Failed(_)
            )
        {
            options.push(RecoveryOption::new(
                "Leave it failed",
                RecoveryAction::LeaveFailed,
            ));
        }
        if self.outcome == CliOutcome::Unconfirmed
            && let Some(path) = &self.candidate
        {
            options[0].label = format!(
                "Use {} (its version is checked next) and remember it",
                path.display()
            );
            options[0].recommended = true;
        }
        let mut back = RecoveryOption::new("Back", RecoveryAction::Back);
        back.recommended = options.is_empty();
        options.push(back);
        options
    }
}
impl Shared {
    pub(crate) fn clear_debate_health(&self, seat: &str) {
        if let Some(kind) = self.seat_kind(seat) {
            self.cli_health.lock().unwrap().remove(&kind);
        }
    }
    /// Keep seat-related OpenRouter decisions visible in both local front ends.
    pub(super) fn seat_price_approval(&self, stage: Kind) -> bool {
        if self.mode() == Mode::Design {
            return false;
        }
        let state = self.seats.read().unwrap();
        let off = self.seat_off.lock().unwrap();
        let paid_policy = matches!(
            state.settings.on_failure,
            cli_seats::FailurePolicy::OpenRouter | cli_seats::FailurePolicy::Fallbacks
        );
        let paid =
            |seat: &str| state.router.route(seat).is_some() && (off.contains(seat) || paid_policy);
        match stage {
            Kind::Members => self
                .cfg
                .members
                .iter()
                .any(|m| !self.writer_skipped(m) && paid(&cli_seats::member_seat(&m.nick))),
            Kind::Retry(i) => self
                .cfg
                .members
                .get(i)
                .is_some_and(|m| paid(&cli_seats::member_seat(&m.nick))),
            Kind::Combine => paid("leader"),
            Kind::Blow => {
                paid("leader")
                    || self
                        .cfg
                        .members
                        .iter()
                        .any(|m| !self.writer_skipped(m) && paid(&cli_seats::member_seat(&m.nick)))
            }
        }
    }
    pub(super) fn writer_only_policy(&self) -> &'static str {
        if self
            .seats
            .read()
            .unwrap()
            .router
            .seats
            .values()
            .any(|k| *k == CliKind::Antigravity)
        {
            cli_seats::ANTIGRAVITY_STAGE_POLICY
        } else {
            cli_seats::GEMINI_ATTACK_POLICY
        }
    }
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
    pub(crate) fn seat_kind(&self, seat: &str) -> Option<CliKind> {
        if self.mode() == Mode::Design
            || self.seat_off.lock().unwrap().contains(seat)
            || self.moved(seat)
        {
            return None;
        }
        self.seats.read().unwrap().router.route(seat)
    }
    /// Moved to OpenRouter for the stage being priced and run.
    pub(super) fn moved(&self, seat: &str) -> bool {
        self.stage_paid.lock().unwrap().contains_key(seat)
    }
    /// A plan seat that fails or cannot take a prompt has a paid cover to price.
    pub(super) fn paid_cover(&self) -> bool {
        matches!(
            self.seats.read().unwrap().settings.on_failure,
            cli_seats::FailurePolicy::OpenRouter | cli_seats::FailurePolicy::Fallbacks
        )
    }
    /// A writer-only seat whose paid attack nobody allowed.
    fn attack_sits_out(&self, seat: &str, model: &str) -> bool {
        self.seats.read().unwrap().settings.skip_paid_attackers
            && self.require_writer_only_openrouter(seat, model).is_err()
    }
    pub(super) fn attack_seat_kind(&self, seat: &str) -> Option<CliKind> {
        self.seat_kind(seat).filter(|k| !cli_seats::writer_only(*k))
    }
    pub(super) fn leader_seat_kind(&self) -> Option<CliKind> {
        self.seat_kind("leader")
            .filter(|k| cli_seats::can_lead(&self.seats.read().unwrap().settings, *k))
    }
    /// Member seats write and attack, but never lead, debate or design.
    pub(crate) fn member_only(&self, kind: CliKind) -> bool {
        self.seats.read().unwrap().settings.member_only(kind)
    }
    /// A configured CLI stage that cannot run locally still requires the seat's paid policy.
    pub(super) fn require_writer_only_openrouter(
        &self,
        seat: &str,
        model: &str,
    ) -> Result<(), QuoteErr> {
        let Some(kind) = self.seat_kind(seat).filter(|k| {
            cli_seats::writer_only(*k)
                || (seat == "leader" && (*k == CliKind::Antigravity || self.member_only(*k)))
        }) else {
            return Ok(());
        };
        match self.seats.read().unwrap().settings.on_failure {
            cli_seats::FailurePolicy::Ask | cli_seats::FailurePolicy::Fail => Err(QuoteErr::Seat(vec![self.seat_problem(
                seat, model, kind, CliOutcome::NotAdmitted,
                format!("{} is not offered for this stage. Choose this seat's priced OpenRouter model (recommended), change seats.env, or Back; nothing sent.", kind.bin_name()),
            )])),
            _ => Ok(()),
        }
    }
    pub(crate) fn seat_problem(
        &self,
        seat: &str,
        model: &str,
        kind: CliKind,
        outcome: CliOutcome,
        detail: impl Into<String>,
    ) -> SeatProblem {
        let mut detail = detail.into();
        if kind == CliKind::Claude
            && (matches!(
                outcome,
                CliOutcome::Missing
                    | CliOutcome::Unconfirmed
                    | CliOutcome::Unproven
                    | CliOutcome::LoggedOut
                    | CliOutcome::AuthUnknown
                    | CliOutcome::ApiBilling
            ))
        {
            detail = cli_seats::recovery::detail(&outcome, cfg!(target_os = "linux")).into();
        }
        SeatProblem {
            leader_capacity_writers: None,
            during_run: false,
            out_of_credits: false,
            proof: false,
            seat: seat.into(),
            who: cli_seats::seat_display_name(seat).into(),
            kind,
            outcome,
            detail,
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
    pub(super) fn writer_skipped(&self, member: &crate::config::Member) -> bool {
        self.seat_skip
            .lock()
            .unwrap()
            .contains(&cli_seats::member_seat(&member.nick))
    }
    /// A plan seat's refusal of a prompt that is over its limits. The paid model is
    /// offered only when the catalogue says its window can take the same call.
    async fn too_big(
        &self,
        seat: &str,
        model: &str,
        kind: CliKind,
        size: &SeatSize,
        (system, user): (&str, &str),
        // False for a call that carries no code pack, whatever an earlier run left loaded.
        packed: bool,
    ) -> SeatProblem {
        let stage_min = if seat == "leader" {
            FIT_OUTPUT_TOKENS
        } else {
            MEMBER_FIT_OUTPUT_TOKENS
        };
        let chars = system.chars().count() + user.chars().count();
        let paid_fits = self.catalog().await.ok().is_none_or(|catalog| {
            catalog.priced(model).ok().is_none_or(|info| {
                if packed && self.ctx().is_some() {
                    self.fits(info, chars, stage_min)
                } else {
                    // Without a pack, the paid price step is the whole check.
                    money::plan_call(info, chars).is_ok()
                }
            })
        });
        let words = self.size_words(kind, size, system, user, packed);
        if let Some(sizes) = &self.seats.read().unwrap().settings.refused_sizes {
            sizes
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .insert(seat.into(), size.clone());
        }
        self.seat_problem(
            seat,
            if paid_fits { model } else { "" },
            kind,
            CliOutcome::TooBig,
            words,
        )
    }
    pub(super) fn send_plan_rooms(&self) {
        let state = self.seats.read().unwrap();
        let rooms = |mode| {
            let nicks = self.cfg.members.iter().map(|m| m.nick.as_str());
            cli_seats::plan::mode_rooms(&state.router.seats, &state.settings, nicks, mode)
        };
        let _ = self.tx.send(Ev::PlanRooms(rooms(Mode::Review)));
        let _ = self.tx.send(Ev::FeatureRooms(rooms(Mode::Feature)));
    }
    /// The rooms of the writers still in the run, each taking off what this request and the
    /// loaded pack really carry.
    fn run_rooms(&self, system: &str, user: &str) -> Vec<(CliKind, u64)> {
        let nicks: Vec<&str> = self
            .cfg
            .members
            .iter()
            .filter(|m| !self.writer_skipped(m))
            .filter(|m| self.seat_kind(&cli_seats::member_seat(&m.nick)).is_some())
            .map(|m| m.nick.as_str())
            .collect();
        let mut rooms = {
            let state = self.seats.read().unwrap();
            cli_seats::plan::writer_rooms(
                &state.router.seats,
                &state.settings,
                nicks.into_iter(),
                |kind| cli_seats::plan::besides(kind, system, user),
            )
        };
        if let Some(ctx) = self.ctx() {
            for (kind, room) in &mut rooms {
                let size = self.seat_size(*kind, system, user, openrouter::MAX_OUTPUT_TOKENS);
                let code = cli_seats::plan::code_tokens(*kind, ctx.pack.text_size());
                *room = size.room(*kind, code, ctx.text.len());
            }
            rooms.sort_by_key(|(_, room)| *room);
        }
        rooms
    }
    /// [`Self::send_plan_rooms`] for a refused request: the writers left out or moved off
    /// their seat are gone.
    pub(super) fn send_run_rooms(&self, system: &str, user: &str) {
        let _ = self.tx.send(Ev::RunRooms(self.run_rooms(system, user)));
    }
    /// Why a seat cannot take a prompt. A writer's code over the token limit is said as the
    /// folders box says it; anything else keeps the exact facts: a merge or an attack also
    /// carries the drafts, which choosing less code does not shrink.
    pub(super) fn size_words(
        &self,
        kind: CliKind,
        size: &SeatSize,
        system: &str,
        user: &str,
        packed: bool,
    ) -> String {
        let ctx = self
            .ctx()
            .filter(|_| packed && size.est_tokens > size.limit_tokens)
            .filter(|ctx| user == self.member_user(&ctx.idea));
        let Some(ctx) = ctx else {
            let counted = if kind == CliKind::Antigravity {
                "prompt tokens; answer not counted"
            } else {
                "tokens including answer"
            };
            return format!("CLI prompt: {}", size.facts(counted));
        };
        let text = ctx.pack.text_size();
        let own = cli_seats::plan::code_tokens(kind, text);
        let room = size.room(kind, own, ctx.text.len());
        // The size the folders box shows, unless this seat counts the code higher and that
        // figure would look as if it fitted.
        let shown = crate::codeui::plan_tokens(&self.run_rooms(system, user), text)
            .filter(|shown| {
                crate::codepack::fmt_tokens(*shown) != crate::codepack::fmt_tokens(room)
            })
            .filter(|shown| *shown > room)
            .unwrap_or(own);
        let (shown, room) = crate::codepack::fmt_over(shown, room);
        format!("The code is about {shown} tokens. This plan takes about {room} per run.")
    }
    /// Over the seat's byte or token limit, or a size its provider already refused.
    fn over_limit(&self, seat: &str, size: &SeatSize) -> bool {
        let overflowed = self
            .cli_overflowed
            .lock()
            .unwrap()
            .get(seat)
            .is_some_and(|at| size.bytes >= *at);
        size.bytes > size.cap_bytes || size.est_tokens > size.limit_tokens || overflowed
    }
    /// The writers whose seat cannot take this prompt. Touches no seat.
    pub(super) async fn oversized_writers(&self, system: &str, user: &str) -> Vec<SeatProblem> {
        let mut problems = Vec::new();
        for member in &self.cfg.members {
            let seat = cli_seats::member_seat(&member.nick);
            let Some(kind) = self
                .seat_kind(&seat)
                .filter(|_| !self.writer_skipped(member))
            else {
                continue;
            };
            let settings = self.seats.read().unwrap().settings.clone();
            // An unusable seat has its own problem to report, and no limit to compare.
            if !cli_seats::admitted(kind, &settings)
                || !settings.pins.contains_key(&kind)
                || settings.token_limit(kind, false) == 0
            {
                continue;
            }
            let size = self.seat_size(kind, system, user, openrouter::MAX_OUTPUT_TOKENS);
            if self.over_limit(&seat, &size) {
                let model = self.swapped(&member.model);
                let asked = (system, user);
                problems.push(self.too_big(&seat, &model, kind, &size, asked, true).await);
            }
        }
        problems
    }
    /// The seats not among `refused` that cannot run for a reason of their own. A seat that is
    /// busy or slow to check is not named: the size answer does not wait for it.
    pub(super) async fn other_seat_problems(
        &self,
        system: &str,
        user: &str,
        refused: &[SeatProblem],
    ) -> Vec<SeatProblem> {
        let mut seats: Vec<_> = self
            .cfg
            .members
            .iter()
            .filter(|m| !self.writer_skipped(m))
            .map(|m| {
                (
                    cli_seats::member_seat(&m.nick),
                    self.swapped(&m.model),
                    user,
                    true,
                )
            })
            .filter(|(seat, ..)| self.seat_kind(seat).is_some())
            .collect();
        if self.leader_seat_kind().is_some() {
            // Only its health: the leader's real prompts are sized when they exist.
            seats.push(("leader".into(), self.leader_model(), "", false));
        }
        // One kind's seats share a login, so they go one after another; kinds go side by side.
        let mut kinds = std::collections::BTreeMap::<CliKind, Vec<_>>::new();
        for (seat, model, user, sized) in seats {
            if let Some(kind) = self.seat_kind(&seat)
                && !refused.iter().any(|p| p.seat == seat)
            {
                kinds
                    .entry(kind)
                    .or_default()
                    .push((seat, model, user, sized));
            }
        }
        // Cancelling, not dropping, ends a check: its process is reaped and a wait for a seat
        // is reported over.
        let stop = self.run_cancel.lock().unwrap().child_token();
        let mode = self.mode();
        let checks = futures_util::future::join_all(kinds.into_values().map(|seats| async {
            let mut found = Vec::new();
            for (seat, model, user, sized) in seats {
                let result = self
                    .check_and_plan_seat(
                        &seat,
                        &model,
                        None,
                        system,
                        user,
                        None,
                        openrouter::MAX_OUTPUT_TOKENS,
                        Some(&stop),
                        mode,
                        true,
                        sized,
                    )
                    .await;
                if stop.is_cancelled() {
                    break;
                }
                if let Err(QuoteErr::Seat(mut problems)) = result {
                    found.append(&mut problems);
                }
            }
            found
        }));
        tokio::pin!(checks);
        let found = tokio::select! {
            found = &mut checks => found,
            () = tokio::time::sleep(OTHER_SEATS_WAIT) => {
                stop.cancel();
                checks.await
            }
        };
        found.into_iter().flatten().collect()
    }
    /// Whether the pack without its tests clears the limits of every writer just refused,
    /// judged by the size that was refused, so a long request counts too.
    pub(super) fn leaving_tests_out_fits(
        &self,
        system: &str,
        user: &str,
        refused: &[SeatProblem],
    ) -> bool {
        let Some(ctx) = self.ctx().filter(|c| c.job.opts.include_tests) else {
            return false;
        };
        let Some(less) = ctx.pack.size_without_tests() else {
            return false;
        };
        let full = ctx.pack.text_size();
        refused.iter().all(|p| {
            let size = self.seat_size(p.kind, system, user, openrouter::MAX_OUTPUT_TOKENS);
            let saved = cli_seats::plan::code_tokens(p.kind, full)
                .saturating_sub(cli_seats::plan::code_tokens(p.kind, less));
            let reduced = SeatSize {
                bytes: size.bytes.saturating_sub(full.0.saturating_sub(less.0)),
                est_tokens: size.est_tokens.saturating_sub(saved),
                ..size
            };
            !self.over_limit(&p.seat, &reduced)
        })
    }
    /// The health check, saying so when another Squad run holds the seat.
    async fn check_seat_health(
        &self,
        kind: CliKind,
        pin: &cli_seats::Pin,
        settings: &cli_seats::CliSettings,
        cancel: &tokio_util::sync::CancellationToken,
    ) -> cli_seats::health::Health {
        let tx = self.tx.clone();
        let env = self.seat_env();
        cli_seats::lock::reporting(
            move |waiting| {
                let _ = tx.send(Ev::SeatBusy(waiting.then_some(kind)));
            },
            cli_seats::health::check_with(kind, pin, &env, settings, cancel),
        )
        .await
    }
    /// The Codex seat adds its length limit after the prompt is built.
    pub(super) fn suffix_chars(kind: CliKind) -> usize {
        if kind == CliKind::Codex {
            cli_seats::codex::SUFFIX_CHARS
        } else {
            0
        }
    }
    pub(super) fn seat_size(&self, kind: CliKind, system: &str, user: &str, out: u64) -> SeatSize {
        self.seat_size_for(kind, system, user, out, None, true)
    }
    pub(super) fn seat_size_for(
        &self,
        kind: CliKind,
        system: &str,
        user: &str,
        out: u64,
        attack: Option<&crate::prompts::CliAttack>,
        packed: bool,
    ) -> SeatSize {
        let state = self.seats.read().unwrap();
        let ctx = self.ctx().filter(|_| packed);
        let suffix = Self::suffix_chars(kind);
        let bytes = suffix
            + cli_seats::run::body_bytes_for(
                ctx.as_ref().map(|c| c.text.as_str()),
                system,
                user,
                attack,
            );
        let pack = ctx.as_ref().map_or(0, |c| {
            money::pack_window_tokens(kind.bin_name(), c.tokens, c.est_tokens, c.chars)
        });
        let extra_chars = attack.map_or(0, |_| {
            cli_seats::run::user_text_for(user, "0000000000000000", attack)
                .chars()
                .count()
                .saturating_sub(user.chars().count())
        });
        let agy_prompt_tokens = (kind == CliKind::Antigravity).then(|| {
            // Match dispatch exactly, including transport separators and nonce framing.
            let tail = cli_seats::run::user_text_for(user, "0000000000000000", attack);
            money::input_tokens(
                ctx.as_ref().map_or(0, |c| c.text.chars().count())
                    + system.chars().count()
                    + tail.chars().count()
                    + 4,
            )
        });
        SeatSize {
            bytes,
            cap_bytes: state.settings.max_prompt_bytes,
            est_tokens: agy_prompt_tokens.unwrap_or_else(|| {
                pack
                + money::input_tokens(
                    system.chars().count() + user.chars().count() + extra_chars + suffix,
                )
                // CLI argv has no OpenRouter max_tokens flag. Reserve the
                // writer fit allowance, rather than the API's 64k hard ceiling.
                + cli_seats::plan::fit_reserve(kind, out)
            }),
            limit_tokens: state.settings.token_limit(kind, attack.is_some()),
        }
    }
    pub(crate) async fn plan_seat(
        &self,
        seat: &str,
        model: &str,
        info: Option<&ModelInfo>,
        system: &str,
        user: &str,
    ) -> Result<(CallPlan, Option<CliLine>), QuoteErr> {
        self.plan_seat_for(seat, model, info, system, user, None)
            .await
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) async fn plan_seat_for(
        &self,
        seat: &str,
        model: &str,
        info: Option<&ModelInfo>,
        system: &str,
        user: &str,
        attack: Option<Arc<crate::prompts::CliAttack>>,
    ) -> Result<(CallPlan, Option<CliLine>), QuoteErr> {
        self.plan_seat_capped(
            seat,
            model,
            info,
            system,
            user,
            attack,
            openrouter::MAX_OUTPUT_TOKENS,
        )
        .await
    }
    /// Debate uses its role's output allowance and never adds a repository pack.
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn plan_seat_capped(
        &self,
        seat: &str,
        model: &str,
        info: Option<&ModelInfo>,
        system: &str,
        user: &str,
        attack: Option<Arc<crate::prompts::CliAttack>>,
        cap: u64,
    ) -> Result<(CallPlan, Option<CliLine>), QuoteErr> {
        let mode = self.mode();
        self.plan_seat_capped_with_cancel(
            seat, model, info, system, user, attack, cap, None, mode, true,
        )
        .await
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn plan_seat_capped_with_cancel(
        &self,
        seat: &str,
        model: &str,
        info: Option<&ModelInfo>,
        system: &str,
        user: &str,
        attack: Option<Arc<crate::prompts::CliAttack>>,
        cap: u64,
        cancel: Option<&tokio_util::sync::CancellationToken>,
        // Which mode's effort settings apply. A debate is never a review, even
        // while an earlier review's code is still loaded.
        mode: Mode,
        // False for a call that carries no code pack (format repair).
        packed: bool,
    ) -> Result<(CallPlan, Option<CliLine>), QuoteErr> {
        self.check_and_plan_seat(
            seat, model, info, system, user, attack, cap, cancel, mode, packed, true,
        )
        .await
    }
    #[allow(clippy::too_many_arguments)]
    async fn check_and_plan_seat(
        &self,
        seat: &str,
        model: &str,
        info: Option<&ModelInfo>,
        system: &str,
        user: &str,
        attack: Option<Arc<crate::prompts::CliAttack>>,
        cap: u64,
        cancel: Option<&tokio_util::sync::CancellationToken>,
        mode: Mode,
        packed: bool,
        // False to learn only whether the seat can run at all.
        sized: bool,
    ) -> Result<(CallPlan, Option<CliLine>), QuoteErr> {
        let cancel = cancel
            .cloned()
            .unwrap_or_else(|| self.run_cancel.lock().unwrap().clone());
        let chars = system.chars().count() + user.chars().count();
        if cancel.is_cancelled() {
            return Err(QuoteErr::Msg("Pricing cancelled; nothing sent".into()));
        }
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
        // Hashing the files can be slow on a slow disk. Nothing is running yet, so a caller
        // that gave up does not wait for it.
        let checked = tokio::select! {
            checked = cli_seats::detect::Integrity::check(kind, pin) => checked,
            _ = cancel.cancelled() => {
                return Err(QuoteErr::Msg("Pricing cancelled; nothing sent".into()));
            }
        };
        if checked.is_none() {
            self.cli_health.lock().unwrap().remove(&kind);
            return Err(problem(
                if pin.bin.exists() {
                    CliOutcome::Unconfirmed
                } else {
                    CliOutcome::Missing
                },
                if pin.bin.exists() {
                    "CLI pin changed; confirm again".into()
                } else {
                    format!(
                        "The {} binary is missing at {}. Keep OpenRouter (recommended), install it and enter its path, or Back.",
                        kind.bin_name(),
                        pin.bin.display()
                    )
                },
            ));
        }
        let proven = cli_seats::prove::version_is_proven(kind, pin, &settings);
        if !proven {
            return Err(problem(
                CliOutcome::Unproven,
                if kind == CliKind::Muse {
                    cli_seats::prove::muse_refusal(Some(pin))
                } else if kind == CliKind::Codex {
                    cli_seats::codex::reinstall_guidance()
                } else {
                    "This version needs complete isolation proof".into()
                },
            ));
        }
        // Size needs no seat, so it is refused before any wait for one.
        let size = self.seat_size_for(kind, system, user, cap, attack.as_deref(), packed);
        if sized && self.over_limit(seat, &size) {
            let p = self
                .too_big(seat, model, kind, &size, (system, user), packed)
                .await;
            return Err(QuoteErr::Seat(vec![p]));
        }
        #[cfg(not(test))]
        let check_health = true;
        #[cfg(test)]
        let check_health = !settings.fake || settings.fake_gemini_endpoints.is_some();
        let mut flags_ok = true;
        let mut auth = cli_seats::health::Auth::Plan;
        let (cli_model, effort) = cli_seats::seat_effort(&settings, mode, seat, kind);
        if check_health {
            // Check the model this call sends; an effort setting can rename agy's.
            let mut checked = settings.clone();
            checked.models.extend(cli_model.clone().map(|m| (kind, m)));
            let cached = self
                .cli_health
                .lock()
                .unwrap()
                .get(kind, pin, cli_model.as_deref());
            let h = match cached {
                Some(h) => h,
                None => {
                    let h = self.check_seat_health(kind, pin, &checked, &cancel).await;
                    if h.outcome != Some(CliOutcome::Cancelled) {
                        self.cli_health.lock().unwrap().insert(
                            kind,
                            pin.clone(),
                            cli_model.clone(),
                            h.clone(),
                        );
                    }
                    h
                }
            };
            flags_ok = h.flags_ok;
            auth = h.auth;
            if let Some(outcome) = h.outcome {
                return Err(problem(outcome, h.detail));
            }
        }
        let call = CliCall {
            flags_ok,
            auth,
            on_failure: settings.on_failure,
            openrouter_model: model.into(),
            kind,
            seat: seat.into(),
            bin: pin.bin.clone(),
            pin: pin.clone(),
            model: cli_model,
            effort,
            budget: settings.timeout,
        };
        let line = CliLine {
            who: cli_seats::seat_display_name(seat).into(),
            kind,
            model: call.model.clone().unwrap_or_else(|| "CLI default".into()),
            version: pin.version.clone(),
            effort: cli_seats::effort_label(&settings, mode, seat, kind),
        };
        let pack = self.ctx().filter(|_| packed).map(|c| c.text.clone());
        let mut plan = cli_seats::plan::cli_plan(call, pack, cap);
        plan.cli_attack = attack;
        Ok((plan, Some(line)))
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) async fn baseline_notes(
        &self,
        stage: Kind,
        cli: Vec<CliLine>,
        typical: Option<Micros>,
        openrouter_typical: Micros,
        cli_typical: Option<Micros>,
    ) {
        let estimating = self.estimating.load(std::sync::atomic::Ordering::Relaxed);
        let key = stage.record_key();
        if !estimating {
            self.seat_baseline.lock().unwrap().insert(
                key.clone(),
                cli_seats::record::StageEstimate {
                    stage: key,
                    counterfactual: typical,
                    openrouter_typical,
                },
            );
        }
        if cli.is_empty() {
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
        if estimating {
            return;
        }
        let cap = self.seats.read().unwrap().settings.daily_max_calls;
        let count = cli_seats::calls::CallCounter::open(&self.cfg.data_dir)
            .today(&tokio_util::sync::CancellationToken::new())
            .await;
        self.send_notes(vec![match count {
            Ok(used) => format!("CLI calls: about {} for this step · {} of {} used today · {} left (SQUAD_CLI_DAILY_MAX_CALLS){}",cli_count,used,cap,cap.saturating_sub(used),if cli_count as u64 > cap.saturating_sub(used) {" · Warning: this step may exceed the cap"} else {""}),
            Err(e) => format!("CLI daily count unavailable: {e}"),
        }]);
    }
    pub(super) fn approve_seat_estimate(&self, stage: Kind, folder: &std::path::Path) {
        if !folder.join("cli-seats.json").exists()
            && self.seat_kind("leader").is_none()
            && !self
                .cfg
                .members
                .iter()
                .any(|m| self.seat_kind(&cli_seats::member_seat(&m.nick)).is_some())
        {
            return;
        }
        let estimate = self
            .seat_baseline
            .lock()
            .unwrap()
            .get(&stage.record_key())
            .cloned();
        if let Some(estimate) = estimate {
            crate::files::update_cli_record(folder, |r| r.approve_estimate(estimate));
        }
    }
    /// A format repair may be paid for only when the Squad Leader is on OpenRouter, or the
    /// user allowed the paid fallback.
    pub(super) fn paid_repair_allowed(&self) -> bool {
        self.leader_seat_kind().is_none()
            || matches!(
                self.seats.read().unwrap().settings.on_failure,
                cli_seats::FailurePolicy::OpenRouter | cli_seats::FailurePolicy::Fallbacks
            )
    }
    /// The format repair on the Squad Leader's plan seat, at low effort. None when the leader
    /// is not on a plan seat, or that seat cannot take the prompt now.
    pub(super) async fn plan_repair_step(&self, message: &str) -> Option<Step> {
        self.leader_seat_kind()?;
        let (mut plan, _) = self
            .plan_seat_capped_with_cancel(
                "leader",
                &self.leader_model(),
                None,
                "",
                message,
                None,
                openrouter::MAX_OUTPUT_TOKENS,
                None,
                self.mode(),
                false,
            )
            .await
            .ok()?;
        // A higher review effort is for the combine and ruling, not for a reformat.
        Arc::make_mut(plan.cli.as_mut()?).effort = Some(cli_seats::Effort::Low);
        Some(Step {
            model: plan.model.clone(),
            plan,
        })
    }
    /// The price screen's line for a repair that would run on the leader's plan.
    pub(super) fn plan_repair_note(&self) {
        let Some(kind) = self.leader_seat_kind() else {
            return;
        };
        let paid = if self.paid_repair_allowed() {
            "; if that fails, the priced repair on OpenRouter"
        } else {
            ""
        };
        self.send_notes(vec![format!(
            "Possible plan call: a PRD missing sections is repaired on the Squad Leader's plan ({}, low effort) · $0 OpenRouter{paid}",
            kind.bin_name()
        )]);
    }
    /// Price the paid policy before approval, using the same steps execution will walk.
    pub(super) fn seat_paid_steps(
        &self,
        catalog: &Catalog,
        plan: &CallPlan,
        own: &str,
        chars: usize,
    ) -> Result<Vec<Step>, String> {
        use cli_seats::FailurePolicy;
        let policy = plan
            .cli
            .as_ref()
            .map_or(cli_seats::FailurePolicy::Ask, |c| c.on_failure);
        if plan.cli.is_none() || matches!(policy, FailurePolicy::Ask | FailurePolicy::Fail) {
            return Ok(Vec::new());
        }
        let leader = plan.cli.as_ref().is_some_and(|c| c.seat == "leader");
        let models = std::iter::once(own.to_owned()).chain(
            self.cfg
                .fallback_models
                .iter()
                .filter(|_| !leader && policy == FailurePolicy::Fallbacks)
                .cloned(),
        );
        let mut steps = Vec::new();
        for model in models {
            if steps.iter().any(|s: &Step| s.model == model) {
                continue;
            }
            let info = catalog.priced(&model).map_err(|_| {
                "The OpenRouter fallback you asked for cannot be priced, so nothing was sent."
                    .to_owned()
            })?;
            if !self.fits(
                info,
                chars,
                if leader {
                    FIT_OUTPUT_TOKENS
                } else {
                    MEMBER_FIT_OUTPUT_TOKENS
                },
            ) {
                return Err(format!(
                    "The OpenRouter fallback {model} cannot hold this prompt. Nothing was sent. Next: use ask policy or choose a larger fallback."
                ));
            }
            let paid = self.plan_with(
                info,
                chars,
                plan.max_tokens,
                if leader {
                    money::LEADER_EFFORT
                } else {
                    money::MEMBER_EFFORT
                },
            )?;
            steps.push(Step { model, plan: paid });
        }
        Ok(steps)
    }
    pub(super) fn add_seat_fallback(
        &self,
        quote: &mut Quote,
        catalog: &Catalog,
        plan: &CallPlan,
        own: &str,
        chars: usize,
        // `chars` only bounds the prompt this cover will be sent.
        ceiling: bool,
    ) -> Result<(), QuoteErr> {
        let mut steps = self.seat_paid_steps(catalog, plan, own, chars)?;
        if ceiling {
            for step in &mut steps {
                // Both efforts are the same, so the cover needs no role of its own here.
                step.plan.max_micros = self
                    .dearest_plan(
                        catalog.priced(&step.model)?,
                        chars,
                        plan.max_tokens,
                        money::LEADER_EFFORT,
                    )?
                    .max_micros;
            }
        }
        if steps.is_empty() {
            return Ok(());
        }
        let bound: Micros = steps
            .iter()
            .map(|s| s.plan.max_micros * ATTEMPTS as u64)
            .sum();
        let extra = quote.extra.get_or_insert_with(|| QuoteLine {
            label: String::new(),
            model: String::new(),
            micros: 0,
        });
        extra.micros += bound;
        if !extra.label.is_empty() {
            extra.label.push_str("; ");
        }
        let seat = plan
            .cli
            .as_ref()
            .map(|call| call.seat.as_str())
            .unwrap_or("");
        let who = cli_seats::seat_display_name(seat);
        extra.label.push_str(&format!(
            "If {who}'s plan CLI fails: {who}'s OpenRouter model, up to 3 tries ({own})"
        ));
        if steps.len() > 1 {
            extra.label.push_str("; then ");
            extra.label.push_str(
                &steps
                    .iter()
                    .skip(1)
                    .map(|s| s.model.as_str())
                    .collect::<Vec<_>>()
                    .join(", then "),
            );
            extra.label.push_str(" (each up to 3 tries)");
        }
        Ok(())
    }
    pub(super) fn own_seat_model(&self, seat: &str) -> String {
        if seat == "leader" {
            return self.leader_model();
        }
        self.cfg
            .members
            .iter()
            .find(|m| cli_seats::member_seat(&m.nick) == seat)
            .map(|m| self.swapped(&m.model))
            .unwrap_or_default()
    }
    pub(super) fn failed_seat(
        &self,
        plan: &CallPlan,
        stage: Kind,
        (outcome, out_of_credits): (Option<CliOutcome>, bool),
        detail: &str,
    ) {
        if let Some(call) = &plan.cli {
            let mut problem = self.seat_problem(
                &call.seat,
                &self.own_seat_model(&call.seat),
                call.kind,
                outcome.unwrap_or(CliOutcome::Failed(-1)),
                detail,
            );
            problem.during_run = true;
            problem.out_of_credits = out_of_credits;
            let _ = self.tx.send(Ev::SeatIssue {
                kind: stage,
                problems: vec![problem],
            });
        }
    }
    pub(super) async fn stage_baseline(
        &self,
        stage: Kind,
        catalog: &Catalog,
        entries: &[(&str, &str, &CallPlan, u64, usize)],
    ) {
        let mut cli = Vec::new();
        let mut baseline = Some(0u64);
        let mut gross = Some(0u64);
        let mut actual = 0;
        for (seat, model, plan, out, chars) in entries {
            let typical = catalog.priced(model).ok().and_then(|info| {
                let worst = self
                    .plan_with(info, *chars, plan.max_tokens, money::LEADER_EFFORT)
                    .ok()?
                    .max_micros;
                let hot = self
                    .warm
                    .lock()
                    .unwrap()
                    .get(*model)
                    .is_some_and(|t| t.elapsed() < info.cache_lifetime())
                    || *out != money::TYPICAL_COMBINE_OUT;
                Some(
                    money::usd_up(money::typical_call_usd(
                        info,
                        money::input_tokens(*chars),
                        self.ctx().map_or(0, |c| c.tokens),
                        hot,
                        *out,
                    ))
                    .min(worst),
                )
            });
            baseline = baseline.zip(typical).map(|(a, b)| a + b);
            if let Some(call) = &plan.cli {
                gross = gross.zip(typical).map(|(a, b)| a + b);
                cli.push(CliLine {
                    // The question call is the leader's seat under its own name.
                    // `seat` is a short name here, and a member may be called
                    // "leader" or "ask": the call knows its own seat.
                    who: if *seat == "ask" && call.seat == cli_seats::LEADER {
                        crate::ask::QUOTE_LABEL.to_owned()
                    } else {
                        cli_seats::seat_display_name(&call.seat).to_string()
                    },
                    kind: call.kind,
                    model: call.model.clone().unwrap_or_else(|| "CLI default".into()),
                    version: call.pin.version.clone(),
                    effort: cli_seats::effort_label(
                        &self.seats.read().unwrap().settings,
                        self.mode(),
                        &call.seat,
                        call.kind,
                    ),
                });
            } else {
                actual += typical.unwrap_or(plan.max_micros);
            }
        }
        self.baseline_notes(stage, cli, baseline, actual, gross)
            .await;
    }
    pub(super) async fn baseline_later(&self, blow: bool) -> Option<Micros> {
        if self.seat_kind("leader").is_none()
            && !self
                .cfg
                .members
                .iter()
                .any(|m| self.seat_kind(&cli_seats::member_seat(&m.nick)).is_some())
        {
            return None;
        }
        self.later_cost(blow, true).await
    }
    pub(super) async fn later_cost(&self, blow: bool, counterfactual: bool) -> Option<Micros> {
        let catalog = self.catalog().await.ok()?;
        let pack = self.ctx().map_or(0, |c| c.tokens);
        let model = self.leader_model();
        let leader_cli = self.leader_seat_kind().is_some();
        let warm = self.warm.lock().unwrap().clone();
        let hot = |info: &ModelInfo| {
            warm.get(&info.id)
                .is_some_and(|t| t.elapsed() < info.cache_lifetime())
        };
        let members: Vec<_> = self
            .cfg
            .members
            .iter()
            .filter(|m| !self.writer_skipped(m))
            .map(|m| {
                (
                    self.swapped(&m.model),
                    self.seat_kind(&cli_seats::member_seat(&m.nick)).is_some(),
                    self.attack_seat_kind(&cli_seats::member_seat(&m.nick))
                        .is_some(),
                    self.attack_sits_out(&cli_seats::member_seat(&m.nick), &m.model),
                )
            })
            .collect();
        let n = members.len() as u64;
        let attacks = members.iter().filter(|(.., sits_out)| !sits_out).count() as u64;
        let mut usd = 0.;
        let prompt = money::TYPICAL_PROMPT_TOKENS;
        if leader_cli == counterfactual {
            let info = catalog.priced(&model).ok()?;
            let writer_hot = members
                .iter()
                .any(|(m, cli, ..)| m == &model && (counterfactual || !cli));
            usd += money::typical_call_usd(
                info,
                prompt + n * money::TYPICAL_PRD_TOKENS,
                pack,
                hot(info) || writer_hot,
                money::TYPICAL_COMBINE_OUT,
            );
        }
        if blow {
            for (model, _, cli, sits_out) in &members {
                if *cli == counterfactual && !sits_out {
                    let info = catalog.priced(model).ok()?;
                    usd += money::typical_call_usd(
                        info,
                        prompt + money::TYPICAL_ULTIMATE_TOKENS,
                        pack,
                        true,
                        money::TYPICAL_ATTACK_OUT,
                    );
                }
            }
            if leader_cli == counterfactual {
                let info = catalog.priced(&model).ok()?;
                usd += money::typical_call_usd(
                    info,
                    prompt + money::TYPICAL_ULTIMATE_TOKENS + attacks * money::TYPICAL_ATTACK_OUT,
                    pack,
                    true,
                    money::TYPICAL_RULING_OUT,
                );
            }
        }
        Some(money::usd_up(usd))
    }
    pub(super) async fn configure_seats(
        &self,
        action: cli_seats::walkthrough::Action,
        draft: &mut Option<cli_seats::walkthrough::Draft>,
        cancel: &tokio_util::sync::CancellationToken,
    ) -> bool {
        use cli_seats::walkthrough::{Action, Context, Draft};
        let env = self.seat_env();
        let Some(file) = self.cfg.seats_file.as_ref() else {
            let _ = self.tx.send(Ev::SeatsConfig(if action == Action::Back { None } else { Some(cli_seats::walkthrough::View::unavailable("No configuration path is available. Set HOME and restart Squad to configure CLI seats. OpenRouter remains available.")) }));
            return false;
        };
        let cx = Context {
            env: &env,
            launch: &self.cwd,
            file,
            shadow_file: (self.cfg.env_trust == crate::config::EnvTrust::Trusted)
                .then_some(self.cfg.env_file.as_deref())
                .flatten(),
        };
        let already_open = draft.is_some();
        if action == Action::Open && !already_open {
            let state = self.seats.read().unwrap();
            *draft = Some(Draft::new(
                self.cfg.members.iter().map(|m| m.nick.clone()).collect(),
                state.router.seats.clone(),
                state.settings.clone(),
            ));
        }
        let Some(d) = draft else {
            let _ = self.tx.send(Ev::SeatsConfig(None));
            return false;
        };
        let mut saved = false;
        let result = if action == Action::Open {
            if already_open {
                d.problem("CLI seats walkthrough is already open. Continue this draft (recommended), or Back / Esc without saving.".into());
            }
            Ok(true)
        } else if action == Action::Save {
            d.save_lines(&cx).and_then(|lines| {
                if let Some(lines) = lines {
                    self.persist_seat_lines(&lines)?;
                    self.seat_off.lock().unwrap().clear();
                    d.saved_with_env(file, &lines, &env);
                    saved = true;
                }
                Ok(true)
            })
        } else {
            let _ = self.tx.send(Ev::SeatsConfig(Some(
                cli_seats::walkthrough::View::waiting(),
            )));
            d.apply_with(action, &cx, cancel).await
        };
        match result {
            Ok(false) => {
                *draft = None;
                let _ = self.tx.send(Ev::SeatsConfig(None));
            }
            result => {
                if let Err(error) = result {
                    d.problem(error);
                }
                let _ = self.tx.send(Ev::SeatsConfig(Some(d.view(&cx))));
            }
        }
        saved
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
            Err(e) => {
                return Err(format!(
                    "Cannot save seats: {e}. Try Save again (recommended), or Back without saving."
                ));
            }
        };
        crate::config::save_seat_lines(path, lines).map_err(|e| {
            format!("Cannot save seats: {e}. Try Save again (recommended), or Back without saving.")
        })?;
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
        let mut cfg = crate::config::load(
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
        cfg.cli.off |= self.seats.read().unwrap().settings.off;
        #[cfg(test)]
        let cfg = {
            let mut cfg = cfg;
            let current = self.seats.read().unwrap();
            cfg.cli.fake = current.settings.fake;
            cfg.cli.fake_require_proof = current.settings.fake_require_proof;
            cfg.cli.fake_claude_preflight = current.settings.fake_claude_preflight;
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
pub(crate) mod support;
#[cfg(all(test, unix))]
#[path = "seats_tests.rs"]
mod tests;

#[cfg(test)]
mod size_fact_tests {
    use super::SeatSize;

    #[test]
    fn a_refusal_shows_only_the_limit_that_was_hit() {
        let size = SeatSize {
            bytes: 7_378_102,
            cap_bytes: 16_777_216,
            est_tokens: 2_000_000,
            limit_tokens: 160_000,
        };
        assert_eq!(
            size.facts("tokens including answer"),
            "about 2000000 tokens including answer (limit 160000)"
        );
        let size = SeatSize {
            est_tokens: 10,
            cap_bytes: 1_000,
            ..size
        };
        assert_eq!(size.facts("tokens"), "7378102 bytes (cap 1000)");
    }
}
