//! Contextual help. The registry macro generates both the enum and exhaustive inventory.
mod content {
    pub mod session_edits {
        use super::super::{HelpContext, HelpTopic};
        #[allow(non_upper_case_globals)]
        pub static SessionRename: HelpTopic = HelpTopic {
            id: "session-rename",
            title: "Rename session",
            summary: "Edit the selected session name. Saving changes its name; the conversation is kept.",
            keys: &[
                ("Enter", "Save name (recommended)"),
                ("Esc", "Back without renaming"),
                ("Left / Right / Home / End", "Move the cursor"),
                ("Backspace / Delete", "Edit name"),
            ],
            commands: &[],
            tips: &[],
            see_also: &[HelpContext::Sessions],
        };
        #[allow(non_upper_case_globals)]
        pub static SessionDelete: HelpTopic = HelpTopic {
            id: "session-delete",
            title: "Delete session",
            summary: "Review the selected session and its files before deleting. Keep is selected first.",
            keys: &[
                ("Up / Down", "Choose Keep or Delete"),
                ("Enter", "Choose selected action; Keep (recommended)"),
                ("Esc", "Back; keep session"),
            ],
            commands: &[],
            tips: &[
                "Deleting removes the named session files. Review the confirmation before choosing Delete.",
            ],
            see_also: &[HelpContext::Sessions],
        };
    }
    pub mod errors;
    pub mod guided;
    pub mod modes;
    pub mod palette;
    pub mod panels;
    pub mod room;
    pub mod startup;
}
pub mod bindings;
pub mod costs;
pub mod details;
pub mod mcp;
pub mod menus;
pub mod recovery;
pub mod setup;
pub mod states;
#[derive(Debug)]
pub struct HelpTopic {
    pub id: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub keys: &'static [(&'static str, &'static str)],
    pub commands: &'static [(&'static str, &'static str)],
    pub tips: &'static [&'static str],
    pub see_also: &'static [HelpContext],
}
macro_rules! contexts { ($($v:ident => $area:ident),+ $(,)?) => {
 #[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum HelpContext { $($v),+ }
 impl HelpContext { pub const ALL: &'static [Self] = &[$(Self::$v),+]; }
 pub fn topic(ctx: HelpContext) -> &'static HelpTopic { match ctx { $(HelpContext::$v => &content::$area::$v),+ } }
}; }
contexts! {
GuidedMenus => room,
GuidedStart => guided,
GuidedBuild => guided,
GuidedBreak => guided,
GuidedMaterial => guided,
GuidedParticipants => guided,
GuidedOffer => guided,
ResultMenu => guided,
FollowupConfirm => guided,
ResultReader => room,
ThemePicker => room,
Palette => palette,
Startup => startup,
ModelCheck => startup,
ModelScan => startup,
KeyCheck => startup,
CatalogWait => startup,
CreditsLink => startup,
WizardKey => startup,
ModelPicker => startup,
ReadinessGate => startup,
ScanConsent => startup,
RoomLocked => startup,
Case => panels,
CensusReport => panels,
CrosscheckReport => panels,
SurveyReport => panels,
ProbeReport => panels,

MissingKey => startup,
TooSmall => startup,
Composer => room,
PatchRunning => room,
Commands => room,
Settings => room,
StatusDetails => room,
Sessions => room,
SessionRename => session_edits,
SessionDelete => session_edits,
Transcript => room,
Search => room,
Typeahead => room,
Confirm => room,
QuitConfirm => room,
FreeQuota => room,
AdmissionWaiting => room,
ExportPath => room,
Pick => room,
HumanStep => room,
Participants => panels,
Debug => panels,
Grid => panels,
Detail => panels,
TraceClaim => panels,
Verdict => panels,
Reports => panels,
Actions => panels,
Error => errors,
Retry => errors,
Debate => modes,
Grill => modes,
Tournament => modes,
Census => modes,
Crosscheck => modes,
Survey => modes,
Probe => modes,
Forge => modes,
Forecast => modes,
Decide => modes,
Negotiate => modes,
BlowItUp => modes,
NegativeNancy => modes,
Readback => modes,
Debugging => modes,
Trace => modes,
Rank => modes,
Tune => modes,
BassAckwardsPrd => modes,
}

macro_rules! dead_ends { ($($v:ident),+ $(,)?) => {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum DeadEnd { $($v),+ }
    impl DeadEnd { pub const ALL: &'static [Self] = &[$(Self::$v),+]; }
}; }
dead_ends! { ScanConsent, WizardKey, ModelPicker, PingFailure, ContestFailure, ContextRefusal, MemberCount, ModelSelection, NoJudge, CancelledReply, Error, Recipient, Validation, EmptyRoom, CapRefusal, Stopped, Failed, UnknownCommand, OfflineMember, Credentials, RateLimit, Provider, InvalidOutput, Accounting }
pub struct NextAction {
    pub message: String,
    pub keys: &'static [(&'static str, &'static str)],
}
pub fn next_action(state: DeadEnd) -> NextAction {
    let message = match state {
        DeadEnd::ScanConsent => {
            "Press f to check free models, a to approve paid checks, Esc or q to go back."
        }
        DeadEnd::WizardKey => {
            "Paste your OpenRouter key and press Enter, open its page with Alt+o, or open Quit setup choices with Esc."
        }
        DeadEnd::ModelPicker => {
            "Select 1–12 models with Space; f selects all working free models. Enter saves, Esc and q go back."
        }
        DeadEnd::PingFailure => {
            "Retry with r, continue without failed members with c when available, or quit with q."
        }
        DeadEnd::ContestFailure => "Rerun the contest.",
        DeadEnd::ContextRefusal => {
            "Choose a computed smaller-roster or shorter-plan option when offered; /models changes the models. Esc cancels and keeps your draft."
        }
        DeadEnd::MemberCount => {
            "Esc keeps your draft; add the required @members, then Enter retries. /models changes the roster."
        }
        DeadEnd::ModelSelection => {
            "Esc keeps your draft; /models opens model selection. Choose available models with published input and output prices, then retry."
        }
        DeadEnd::NoJudge => {
            "Chat works with two. Retry the scan in /models, or add credits. Draft kept for editing."
        }
        DeadEnd::CancelledReply => "Send again: Up recalls it.",
        DeadEnd::Credentials => {
            "The key is wrong or revoked. Run squad doctor; check OPENROUTER_API_KEY in your selected --env-file (default .env), or environment."
        }
        DeadEnd::RateLimit => {
            "Rate limited. Wait for the provider retry-after time, then F6, then ↑/↓ to this reply, then t to retry."
        }
        DeadEnd::Provider => {
            "Temporary provider problem. F6, then ↑/↓ to this reply, then t to retry, or ask another @member."
        }
        DeadEnd::InvalidOutput => {
            "The contest output was malformed. Rerun the contest command; reply retry cannot restart it."
        }
        DeadEnd::Accounting => {
            "Wait for accounting to settle, or press Esc to dismiss this notice. Cost unknown: pending is a held reserve, unknown counts calls without a final cost. Use /help participants for the budget terms before another run."
        }
        DeadEnd::Error => {
            "Esc closes this notice and keeps your draft. Edit the draft, then Enter retries; /models changes the roster."
        }
        DeadEnd::Recipient => "Add @all or a member name, then press Enter.",
        DeadEnd::Validation => "Correct the input using the error details, then press Enter.",
        DeadEnd::EmptyRoom => "Write @all and a question, then press Enter.",
        DeadEnd::CapRefusal => {
            "Raise SQUAD_DAILY_MAX_USD in configuration and restart, or wait: the daily max resets tomorrow."
        }
        DeadEnd::Stopped => {
            "Use /save when partial results exist; otherwise /export <scope> inspects the contest."
        }
        DeadEnd::Failed => "Inspect failed work; rerun the contest.",
        DeadEnd::UnknownCommand => "Use /help to find supported commands.",
        DeadEnd::OfflineMember => {
            "Check model configuration with squad doctor or choose another @member."
        }
    };
    NextAction {
        message: message.replace(
            "press t",
            &format!("press {}", bindings::key(bindings::Action::Retry)),
        ),
        keys: bindings::RECOVERY_KEYS,
    }
}
pub fn recovery_message(app: &crate::app::App, dead_end: DeadEnd) -> String {
    if dead_end == DeadEnd::Accounting && app.session.execution_in_flight() {
        return "Models are working. /stop cancels the active work · Esc dismisses this notice · F7 shows accounting details.".into();
    }
    if matches!(
        dead_end,
        DeadEnd::ContestFailure
            | DeadEnd::Failed
            | DeadEnd::Stopped
            | DeadEnd::InvalidOutput
            | DeadEnd::Provider
            | DeadEnd::RateLimit
    ) && let Some(state) = app
        .session
        .snapshot
        .context
        .active_contest
        .as_ref()
        .filter(|s| {
            crate::widgets::contest_status::outcome(s)
                == crate::widgets::contest_status::RunOutcome::Running
        })
        .or_else(|| {
            app.session
                .contests
                .values()
                .filter_map(|c| c.state.as_ref())
                .find(|s| {
                    crate::widgets::contest_status::outcome(s)
                        == crate::widgets::contest_status::RunOutcome::Running
                })
        })
    {
        if let squad_protocol::ContestState::Tournament(s) = state {
            if let Some(entry) = app
                .session
                .tournaments
                .get(&s.contest_id)
                .and_then(|view| view.rounds.iter().rev().find(|r| r.number == s.round))
                .and_then(|round| round.entries.iter().find(|e| e.status == "forfeit"))
            {
                return format!(
                    "{} is out of this round; the tournament continues.",
                    entry.nick
                );
            }
            return "The tournament continues; remaining entries and votes are still running."
                .into();
        }
        return "The contest continues; remaining work is still running.".into();
    }
    if matches!(
        dead_end,
        DeadEnd::Stopped | DeadEnd::Failed | DeadEnd::InvalidOutput
    ) && let Some(id) = crate::widgets::contest_status::latest_contest(&app.session)
        && let Some(state) = app.session.contests.get(&id).and_then(|v| v.state.as_ref())
    {
        return format!(
            "Review results with {} or start a new contest.",
            crate::widgets::contest_status::result_action(&app.session, state)
        );
    }
    if app
        .session
        .last_error
        .as_deref()
        .is_some_and(|message| message.contains("Storage operation failed:"))
    {
        return "Your draft is kept. Repair storage, then press Enter again. If active work was interrupted, reopen with squad -r.".into();
    }
    if let Some(error) = &app.session.error_payload
        && !matches!(
            dead_end,
            DeadEnd::Credentials
                | DeadEnd::Provider
                | DeadEnd::RateLimit
                | DeadEnd::OfflineMember
                | DeadEnd::CancelledReply
                | DeadEnd::NoJudge
        )
    {
        return recovery::repair(error.code).into();
    }
    next_action(dead_end).message
}

pub fn next_action_line(state: DeadEnd) -> String {
    let n = next_action(state);
    format!("Next: {} · Ctrl+C exit · ? help", n.message)
}

pub fn contest_context(state: &squad_protocol::ContestState) -> HelpContext {
    use squad_protocol::ContestState as S;
    match state {
        S::Debate(_) => HelpContext::Debate,
        S::Grill(_) => HelpContext::Grill,
        S::Tournament(_) => HelpContext::Tournament,
        S::Census(_) => HelpContext::Census,
        S::Survey(_) => HelpContext::Survey,
        S::Probe(_) => HelpContext::Probe,
        S::Forge(_) => HelpContext::Forge,
        S::Tune(_) => HelpContext::Tune,
        S::BassAckwardsPrd(_) => HelpContext::BassAckwardsPrd,
        S::Forecast(_) => HelpContext::Forecast,
        S::Decide(_) => HelpContext::Decide,
        S::Negotiate(_) => HelpContext::Negotiate,
        S::BlowItUp(_) => HelpContext::BlowItUp,
        S::NegativeNancy(_) => HelpContext::NegativeNancy,
        S::Readback(_) => HelpContext::Readback,
        S::Debugging(_) => HelpContext::Debugging,
        S::Trace(_) => HelpContext::Trace,
        S::Rank(_) => HelpContext::Rank,
        S::Generic(s) => kind_context(s.kind),
        S::Selection(s) if s.state == squad_protocol::ContestSelectionStatus::CollectingAnswers => {
            kind_context(s.kind)
        }
        S::Selection(_) => HelpContext::Pick,
    }
}

pub fn classify_error(error: &squad_protocol::ErrorPayload) -> DeadEnd {
    if error.contest_id.is_some() {
        // Rerunning cannot help when the room has nobody left to judge.
        return if error.code == squad_protocol::ErrorCode::MODEL_UNAVAILABLE {
            DeadEnd::NoJudge
        } else {
            DeadEnd::ContestFailure
        };
    }
    use squad_protocol::ErrorCode as E;
    match error.code {
        E::PROVIDER_ERROR if matches!(error.provider_status, Some(401 | 403)) => {
            DeadEnd::Credentials
        }
        E::CREDENTIALS_MISSING => DeadEnd::Credentials,
        E::PROVIDER_ERROR if error.provider_status == Some(429) => DeadEnd::RateLimit,
        E::RATE_LIMITED => DeadEnd::RateLimit,
        E::PROVIDER_ERROR | E::PROVIDER_TIMEOUT | E::PROVIDER_NETWORK_ERROR => DeadEnd::Provider,
        E::MODE_INVALID_OUTPUT
        | E::JUDGE_INVALID_MODE_OUTPUT
        | E::JUDGE_INVALID_VERDICT
        | E::JUDGE_INVALID_RANKING => DeadEnd::InvalidOutput,
        E::COST_UNKNOWN
            if error.work_id.is_none()
                && error.recovery.as_ref().is_some_and(|decision| {
                    decision
                        .options
                        .iter()
                        .any(|option| option.action == squad_protocol::RecoveryAction::Models)
                }) =>
        {
            DeadEnd::ModelSelection
        }
        E::COST_UNKNOWN => DeadEnd::Accounting,
        E::CONTEXT_TOO_LARGE => DeadEnd::ContextRefusal,
        E::MODEL_UNAVAILABLE | E::MODEL_PARAMETER_UNSUPPORTED => DeadEnd::ModelSelection,
        E::TOURNAMENT_ENTRANTS_REQUIRED
        | E::GRILL_PARTICIPANTS_REQUIRED
        | E::CENSUS_PARTICIPANTS_REQUIRED
        | E::CROSSCHECK_PARTICIPANTS_REQUIRED
        | E::SURVEY_PARTICIPANTS_REQUIRED
        | E::PROBE_PARTICIPANTS_REQUIRED => DeadEnd::MemberCount,
        E::DAILY_MAX_REACHED => DeadEnd::CapRefusal,
        E::INVALID_COMMAND => DeadEnd::UnknownCommand,
        E::RECIPIENT_REQUIRED | E::UNKNOWN_RECIPIENT => DeadEnd::Recipient,
        _ if error.contest_id.is_some() => DeadEnd::InvalidOutput,
        _ if error.work_id.is_some() => DeadEnd::Failed,
        _ => DeadEnd::Error,
    }
}

pub fn dead_end(app: &crate::app::App) -> Option<DeadEnd> {
    if let Some(error) = app
        .preview
        .as_ref()
        .err()
        .filter(|e| app.notice.as_deref() == Some(e.message.as_str()))
    {
        return Some(match error.code {
            squad_protocol::ErrorCode::DAILY_MAX_REACHED => DeadEnd::CapRefusal,
            squad_protocol::ErrorCode::INVALID_COMMAND => DeadEnd::UnknownCommand,
            squad_protocol::ErrorCode::RECIPIENT_REQUIRED
            | squad_protocol::ErrorCode::UNKNOWN_RECIPIENT => DeadEnd::Recipient,
            _ => DeadEnd::Validation,
        });
    }
    if let Some(error) = &app.session.error_payload {
        if !error
            .work_id
            .is_some_and(|work| app.session.can_retry(work))
            && matches!(
                classify_error(error),
                DeadEnd::Provider | DeadEnd::RateLimit
            )
        {
            return Some(DeadEnd::OfflineMember);
        }
        if let Some(work) = error.work_id
            && !app.session.can_retry(work)
        {
            return Some(if error.contest_id.is_some() {
                DeadEnd::ContestFailure
            } else {
                DeadEnd::CancelledReply
            });
        }
        return Some(classify_error(error));
    }
    if app.session.last_error.is_some() {
        return Some(DeadEnd::Error);
    }
    let contest_start = |id: squad_protocol::ContestId| {
        app.session.snapshot.events.iter().find_map(|e| {
            let squad_protocol::EnvelopePayload::ContestState(state) = &e.content else {
                return None;
            };
            let value = serde_json::to_value(state).ok()?;
            (value.get("state")?.get("contestId")?.as_str()? == id.to_string())
                .then_some(e.commit.seq)
        })
    };
    if let Some(contest) = app
        .session
        .contests
        .iter()
        .max_by_key(|(id, _)| contest_start(**id))
        .filter(|(id, _)| {
            app.session.snapshot.context.active_contest.is_none()
                && !app.session.recovery_dismissed
                && !app.session.snapshot.context.records.iter().any(|r| {
                    r.author == squad_protocol::Actor::Me
                        && contest_start(**id).is_some_and(|start| r.seq > start)
                })
        })
        .map(|(_, view)| view)
    {
        match contest.outcome() {
            Some(crate::widgets::contest_status::RunOutcome::Stopped) => {
                return Some(DeadEnd::Stopped);
            }
            Some(crate::widgets::contest_status::RunOutcome::Failed) => {
                return Some(DeadEnd::Failed);
            }
            _ => {}
        }
    }
    if app
        .session
        .snapshot
        .participants
        .iter()
        .any(|p| p.status == squad_protocol::PresenceStatus::Offline)
    {
        return Some(DeadEnd::OfflineMember);
    }
    if app.notice.is_some()
        || app.working.is_some()
        || app.awaiting_ack
        || !app.session.transcript.follow
    {
        return None;
    }
    if app.accounting_visible() && !app.session.execution_in_flight() {
        return Some(DeadEnd::Accounting);
    }
    if app.session.snapshot.events.is_empty()
        && app.session.transcript.cards.is_empty()
        && app.session.contests.is_empty()
        && app.session.debates.is_empty()
        && app.session.grills.is_empty()
        && app.session.probes.is_empty()
        && app.session.tournaments.is_empty()
        && app.session.census.is_empty()
        && app.session.cases.is_empty()
    {
        return Some(DeadEnd::EmptyRoom);
    }
    None
}

/// Contest kind mapping is exhaustive across the protocol registry.
pub fn kind_context(kind: squad_protocol::ContestKind) -> HelpContext {
    use squad_protocol::ContestKind as K;
    match kind {
        K::Debate => HelpContext::Debate,
        K::Grill => HelpContext::Grill,
        K::Tournament => HelpContext::Tournament,
        K::Census => HelpContext::Census,
        K::Crosscheck => HelpContext::Crosscheck,
        K::Survey => HelpContext::Survey,
        K::Probe => HelpContext::Probe,
        K::Forge => HelpContext::Forge,
        K::Forecast => HelpContext::Forecast,
        K::Decide => HelpContext::Decide,
        K::Negotiate => HelpContext::Negotiate,
        K::BlowItUp => HelpContext::BlowItUp,
        K::NegativeNancy => HelpContext::NegativeNancy,
        K::Readback => HelpContext::Readback,
        K::Debugging => HelpContext::Debugging,
        K::Trace => HelpContext::Trace,
        K::Rank => HelpContext::Rank,
        K::Tune => HelpContext::Tune,
        K::BassAckwardsPrd => HelpContext::BassAckwardsPrd,
    }
}

/// Recognize local help without extending the room command grammar.
pub fn command_query(raw: &str) -> Option<&str> {
    let mut words = raw.trim().splitn(2, char::is_whitespace);
    if words.next()? != "/help" {
        return None;
    }
    Some(words.next().unwrap_or_default().trim())
}

/// Complete references derive from protocol inventories; current values are captured on open.
pub fn reference(
    ctx: HelpContext,
    vars: &std::collections::BTreeMap<squad_protocol::parser::VariableName, u8>,
) -> String {
    match ctx {
        HelpContext::Commands => {
            let mut lines = squad_protocol::parser::SLASH_COMMANDS
                .iter()
                .map(|(name, _)| format!("{name} {}", command_hint(name)))
                .collect::<Vec<_>>();
            lines.push("/sessions: List and switch sessions".into());
            lines
                .push("/theme: Preview themes · Up/Down preview · Enter keep · Esc restore".into());
            lines.push(format!(
                "Export scopes: {}",
                squad_protocol::parser::export_scopes().join(", ")
            ));
            lines.push("room exports the transcript. A mode exports its latest contest; an optional contestId selects an exact result in this room.".into());
            lines.join("\n")
        }
        HelpContext::Settings => squad_protocol::parser::VARIABLE_INVENTORY
            .iter()
            .map(|v| {
                format!(
                    "{}: {} ({}–{}, default {}) · {} · applies to the next contest",
                    v.name.as_str(),
                    vars.get(&v.name).copied().unwrap_or(v.default),
                    v.min,
                    v.max,
                    v.default,
                    v.description
                )
            })
            .chain([
                "SQUAD_DAILY_MAX_USD: $150 default daily limit per session. Set before starting Squad.".into(),
                "SQUAD_CONFIRM_USD: $2 default approval threshold for ordinary questions, retries and regenerations. The daily limit still applies.".into(),
            ])
            .collect::<Vec<_>>()
            .join("\n"),
        HelpContext::ResultMenu | HelpContext::FollowupConfirm => menus::reference(),
        _ => [costs::reference(ctx), details::reference(ctx)]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("\n"),
    }
}
pub fn command_hint(name: &str) -> String {
    let hint = squad_protocol::parser::SLASH_COMMANDS
        .iter()
        .find(|(n, _)| *n == name)
        .map_or("", |(_, s)| *s);
    if name == "/help" && hint.is_empty() {
        "[topic] · Open context help".into()
    } else {
        hint.into()
    }
}

/// The store counts live provider calls as unknown until billing arrives.
/// Queued work may already be executing: provider starts do not emit a Running event.
/// Explicit completed calls with missing costs remain uncertainty even during new work.
pub fn accounting_uncertain(app: &crate::app::App) -> bool {
    if !app.accounting_visible() {
        return false;
    }
    let mut work = std::collections::BTreeMap::new();
    for event in &app.session.snapshot.events {
        if let squad_protocol::EnvelopePayload::WorkState(w) = &event.content {
            work.insert(w.work_id, &w.status);
        }
    }
    let mut usage = std::collections::BTreeMap::new();
    for event in &app.session.snapshot.events {
        if let squad_protocol::EnvelopePayload::UsageRecord(record) = &event.content {
            usage.insert((record.work_id, record.attempt), record);
        }
    }
    if usage.values().any(|r| {
        r.day == app.session.snapshot.daily_spend.day
            && r.ended_at.is_some()
            && r.usage.as_ref().and_then(|u| u.cost_usd).is_none()
    }) {
        return true;
    }
    let mut running = work
        .iter()
        .filter(|(_, s)| {
            matches!(
                s,
                squad_protocol::WorkStatus::Queued | squad_protocol::WorkStatus::Running
            )
        })
        .map(|(id, _)| *id)
        .collect::<std::collections::BTreeSet<_>>();
    // A restored/live presence can precede its WorkState projection. Count its
    // active call once, while an explicit terminal WorkState always wins.
    running.extend(
        app.session
            .snapshot
            .participants
            .iter()
            .filter_map(|presence| {
                let id = presence.work_id?;
                (matches!(
                    presence.status,
                    squad_protocol::PresenceStatus::Thinking
                        | squad_protocol::PresenceStatus::Streaming
                ) && !work.get(&id).is_some_and(|status| {
                    !matches!(
                        status,
                        squad_protocol::WorkStatus::Queued | squad_protocol::WorkStatus::Running
                    )
                }))
                .then_some(id)
            }),
    );
    usize::try_from(app.session.snapshot.daily_spend.unknown_calls).unwrap_or(usize::MAX)
        > running.len()
}

/// Patch is an ordinary saved-plan reply, so it has no active contest state.
pub fn patch_running(app: &crate::app::App) -> bool {
    // Ordinary reply work has no durable WorkState until it settles. The
    // admitted follow-up owns its live identity throughout that interval.
    if app.now_what.pending_reply.is_some()
        && app
            .now_what
            .lineage
            .as_ref()
            .is_some_and(|(_, action)| *action == crate::now_what::Action::Patch)
        && app.reply_running()
    {
        return true;
    }
    app.session.snapshot.events.iter().any(|event| {
        let squad_protocol::EnvelopePayload::WorkState(work) = &event.content else {
            return false;
        };
        app.session.work_in_flight(work.work_id)
            && app.session.snapshot.events.iter().any(|trigger| {
                trigger.base.id == work.trigger_event_id
                    && matches!(&trigger.content,
                squad_protocol::EnvelopePayload::UserMessage(message) if
                squad_protocol::saved_followup_source(message.input.text.as_str())
                    .is_some_and(|source| source.mode == squad_protocol::FollowupMode::Patch))
            })
    })
}

/// Single lifecycle seam; replace this projection with Session's shared accessor when integrated.
pub fn task_context(app: &crate::app::App) -> Option<(HelpContext, String)> {
    use crate::widgets::contest_status::{self, RunOutcome};
    let context = app.session.command_context();
    let state = context.active_contest.as_ref().or_else(|| {
        contest_status::latest_contest(&app.session)
            .and_then(|id| app.session.contests.get(&id))
            .and_then(|c| c.state.as_ref())
    })?;
    let mode = contest_context(state);
    let (id, _, kind) = contest_status::identity(state);
    let value = serde_json::to_value(state).ok()?;
    let phase = value["state"]["state"]
        .as_str()
        .or_else(|| value["state"]["status"].as_str())
        .unwrap_or("current phase");
    let normalized: String = phase
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .flat_map(char::to_lowercase)
        .collect();
    let open = app
        .session
        .contests
        .get(&id)
        .and_then(|c| {
            c.artifacts
                .values()
                .filter(|a| {
                    a.artifact_kind.as_str() == "readback.report"
                        && a.audience == Some(squad_protocol::ArtifactAudience::Human)
                })
                .filter_map(|a| {
                    serde_json::from_value::<squad_protocol::readback::ReadbackReport>(
                        a.body.clone()?,
                    )
                    .ok()
                })
                .filter_map(|r| r.convergence.last().map(|c| c.open))
                .next_back()
        })
        .unwrap_or(0);
    let outcome = contest_status::outcome(state);
    let (label, explanation) = match outcome {
        RunOutcome::Running => ("Running", "Work is progressing; /stop stops active work."),
        RunOutcome::Complete if normalized == "completeunjudged" => {
            ("Unjudged", "Arguments finished without a ruling.")
        }
        RunOutcome::Complete if open > 0 => (
            "Complete with open items",
            "Review the OPEN entries before relying on the result.",
        ),
        RunOutcome::Complete => (
            "Complete",
            "The contest finished; review or save the result.",
        ),
        RunOutcome::Failed => (
            "Failed",
            "The contest could not finish; inspect its evidence and rerun the mode example.",
        ),
        RunOutcome::Stopped => (
            "Stopped",
            "Work was stopped; available partial evidence remains in the room.",
        ),
        RunOutcome::Cancelled => (
            "Cancelled",
            "The contest was cancelled; review retained evidence or start again.",
        ),
    };
    let phase_help = states::phase_help(mode, phase);
    let phase_label = phase_help
        .as_ref()
        .map_or("Current step", |p| p.label.as_str());
    let phase_answer = phase_help.as_ref().map_or(explanation, |p| p.answer);
    let terminal_repair = value["state"]["terminalReason"]
        .as_str()
        .filter(|reason| !reason.trim().is_empty())
        .map(|reason| format!("\n{}", recovery::terminal_explanation(reason)))
        .unwrap_or_default();
    let notice = if let squad_protocol::ContestState::Selection(selection) = state
        && selection.state == squad_protocol::ContestSelectionStatus::AwaitingPick
    {
        let count = selection.required_picks;
        format!(
            "Waiting for you: Participant selection\nChoose {count} eligible @names, names only, then Enter. /stop cancels selection."
        )
    } else if outcome == RunOutcome::Running
        && let Some(next) = crate::pause::continuation(&context)
    {
        if next.label == crate::pause::UNAVAILABLE_LABEL {
            format!(
                "Waiting for you: {phase_label}\n{phase_answer}\nReview details are unavailable. {}",
                crate::pause::UNAVAILABLE_ROW
            )
        } else if next.command == "/stop" {
            format!(
                "Waiting for you: {phase_label}\n{phase_answer}\nEnter {} (recommended) · /stop or Ctrl+C cancels",
                next.label
            )
        } else {
            format!(
                "Waiting for you: {phase_label}\n{phase_answer}\nEnter {} (recommended) · or type {} · /continue \"replacement plan\" edits the plan · /stop cancels",
                next.label, next.command
            )
        }
    } else if outcome == RunOutcome::Running {
        let next = match kind {
            squad_protocol::ContestKind::Debate | squad_protocol::ContestKind::Grill
                if matches!(state, squad_protocol::ContestState::Selection(_)) =>
            {
                "Next: choose eligible participants from the replies."
            }
            squad_protocol::ContestKind::Census => {
                "Next: review the findings and accept or revise the plan."
            }
            squad_protocol::ContestKind::Readback => {
                "Next: choose a reading or leave unanswered items open."
            }
            squad_protocol::ContestKind::Debugging => {
                "Next: report the suggested test's result or continue with an unknown result."
            }
            squad_protocol::ContestKind::BassAckwardsPrd => {
                "Next: review the requirements; answer a review prompt when enabled, then save the PRD."
            }
            _ => "Next: review the result and choose a follow-up or return to the composer.",
        };
        format!(
            "Now running: {} · {phase_label}\n{phase_answer}\n{next}\nA reply usually takes seconds to a few minutes; elapsed time and provider retry deadlines appear in the room. Enter waits; F6 reads earlier replies; /stop stops work.{}",
            topic(mode).title,
            if contest_status::has_details(state) {
                "\nF7 details"
            } else {
                ""
            }
        )
    } else {
        let judge =
            if normalized == "completeunjudged" && kind == squad_protocol::ContestKind::Debate {
                format!("\n/judge {id}: request a ruling")
            } else {
                String::new()
            };
        format!(
            "Latest result: {} · {label}\n{explanation}{terminal_repair}\n{}{judge}",
            topic(mode).title,
            contest_status::action_row(&app.session, state)
        )
    };
    Some((
        mode,
        format!(
            "{notice}\n/help {}: mode reference\nSee also: /help participants · budget and pending reserves",
            topic(mode).id
        ),
    ))
}

/// The keyboard reference consumes canonical rows, including focus-worker additions.
pub fn keyboard_reference() -> String {
    ["Left click", "Ctrl+L", "Ctrl+Z", "g", "/"]
        .iter()
        .filter_map(|key| bindings::parse(key))
        .map(|b| format!("{}: {}", b.key, b.description))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Terminal committed state fences a stale pending-human projection.
pub fn pending_human(app: &crate::app::App) -> Option<&squad_protocol::parser::PendingHuman> {
    app.session.pending_human()
}

/// Capture the precise guided surface before the event loop dismisses its menu.
/// All help entry points that have an App use this same routing seam.
pub fn surface_context(app: &crate::app::App, fallback: HelpContext) -> HelpContext {
    use crate::guided::{Door, Screen};
    if fallback == HelpContext::TooSmall {
        return fallback;
    }
    if app.quit_confirmation {
        return HelpContext::QuitConfirm;
    }
    if crate::free_quota::reset(app).is_some() {
        return HelpContext::FreeQuota;
    }
    if app.readiness_admission.pending.is_some() {
        return HelpContext::ReadinessGate;
    }
    if app.palette.is_some() {
        return HelpContext::Palette;
    }
    if app.theme_picker.is_some() {
        return HelpContext::ThemePicker;
    }
    if crate::recovery::decision(app).is_some() && app.transient.is_none() {
        return HelpContext::Error;
    }
    if let Some(picker) = &app.session_picker {
        return match picker.edit {
            crate::session_picker::PickerEdit::Rename { .. } => HelpContext::SessionRename,
            crate::session_picker::PickerEdit::Delete { .. } => HelpContext::SessionDelete,
            _ => HelpContext::Sessions,
        };
    }
    if app.search_open {
        return HelpContext::Search;
    }
    if app.debug_open {
        return HelpContext::Debug;
    }
    if app.participant_details {
        return HelpContext::Participants;
    }
    if app.now_what.reading {
        return HelpContext::ResultReader;
    }
    if app.transient.as_ref().is_some_and(|text| {
        text.starts_with("Status details\n") || text.starts_with("Saved material\n")
    }) {
        return HelpContext::StatusDetails;
    }

    if app.scrollable_details() {
        return HelpContext::StatusDetails;
    }
    if app.awaiting_ack
        && matches!(
            fallback,
            HelpContext::Composer | HelpContext::Confirm | HelpContext::GuidedMenus
        )
    {
        return HelpContext::AdmissionWaiting;
    }
    if fallback == HelpContext::Settings
        && app.transient.as_ref().is_some_and(|text| {
            text.starts_with("Status details\n")
                || text.starts_with("Saved material\n")
                || text.contains("\nSession:")
        })
    {
        return HelpContext::StatusDetails;
    }
    if fallback != HelpContext::GuidedMenus {
        return fallback;
    }
    if app.now_what.confirmation.is_some() && app.now_what.menu.is_some() {
        return HelpContext::FollowupConfirm;
    }
    if app.now_what.reading && app.now_what.menu.is_some() {
        return HelpContext::ResultReader;
    }
    match app.guided.screen.as_ref() {
        Some(Screen::Start) => HelpContext::GuidedStart,
        Some(Screen::Modes(Door::Build)) => HelpContext::GuidedBuild,
        Some(Screen::Modes(Door::Break)) => HelpContext::GuidedBreak,
        Some(Screen::Input(_, mode)) => mode_input_context(mode),
        Some(Screen::Participants(..)) => HelpContext::GuidedParticipants,
        Some(Screen::Offer) => HelpContext::GuidedOffer,
        None if app.now_what.menu.is_some() => HelpContext::ResultMenu,
        None => fallback,
    }
}

/// The same mode answer is used for typed commands and guided material entry.
pub fn mode_input_context(mode: &str) -> HelpContext {
    match mode {
        "$debate" => HelpContext::Debate,
        "$grill" => HelpContext::Grill,
        "$tournament" => HelpContext::Tournament,
        "$census" => HelpContext::Census,
        "$crosscheck" => HelpContext::Crosscheck,
        "$survey" => HelpContext::Survey,
        "$probe" => HelpContext::Probe,
        "$forge" => HelpContext::Forge,
        "$forecast" => HelpContext::Forecast,
        "$decide" => HelpContext::Decide,
        "$negotiate" => HelpContext::Negotiate,
        "$blow_it_up" => HelpContext::BlowItUp,
        "$negative_nancy" => HelpContext::NegativeNancy,
        "$readback" => HelpContext::Readback,
        "$debug" => HelpContext::Debugging,
        "$trace" => HelpContext::Trace,
        "$rank" => HelpContext::Rank,
        "$tune" => HelpContext::Tune,
        "$bass_ackwards_prd" => HelpContext::BassAckwardsPrd,
        "$why_it_fails" => HelpContext::NegativeNancy,
        _ => HelpContext::GuidedMaterial,
    }
}
