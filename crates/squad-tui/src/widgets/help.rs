//! Built only while open; long content is wrapped and scrollable at 80×24.
use crate::help::{
    self, HelpContext,
    bindings::{self, Action},
};
use crate::{fx::ColorTier, theme::Theme};
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    text::{Line, Span},
    widgets::{Clear, Paragraph, Widget, Wrap},
};
const ARMED_STOP: help::HelpTopic = help::HelpTopic {
    id: "armed-stop",
    title: "Stop armed",
    summary: "Stop confirmation is pending. Help preserves the original two-second deadline. Close help to return; stopping keeps partial results in the room.",
    keys: &[
        bindings::hint(Action::Escape),
        bindings::hint(Action::Help),
        bindings::hint(Action::Quit),
    ],
    commands: &[("/stop", "Stop active work from the composer")],
    tips: &[],
    see_also: &[HelpContext::Confirm],
};
const RECOVERY_CHOICES: help::HelpTopic = help::HelpTopic {
    id: "recovery-choices",
    title: "Recovery choices",
    summary: "Only the labelled recovery choices apply here. Enter chooses the highlighted option. Esc cancels and keeps your draft. Ctrl+C cancels work or a plan first; otherwise quits, asking about an unsaved draft.",
    keys: &[],
    commands: &[],
    tips: &["Esc or F1 closes help and returns to recovery."],
    see_also: &[],
};
const CHAIN_RECOVERY: help::HelpTopic = help::HelpTopic {
    id: "chain-recovery",
    title: "Saved chain recovery",
    summary: "The saved chain could not be loaded. Choose Fresh chain to preserve the bad file and start again, Folder to show its path, or Leave to return to the room. Enter chooses the highlighted option; Esc leaves. Ctrl+C cancels work or a plan first; otherwise quits, asking about an unsaved draft.",
    keys: &[],
    commands: &[],
    tips: &["Esc or F1 closes help and returns to recovery."],
    see_also: &[],
};
#[derive(Clone, Debug)]
pub struct HelpState {
    /// Requested key-reference context. Use display_context() for the visible topic.
    pub context: HelpContext,
    binding_context: HelpContext,
    origin_topic: Option<(HelpContext, &'static help::HelpTopic)>,
    examples_enabled: bool,
    history: Vec<HelpState>,
    origin: HelpContext,
    routed_context: Option<HelpContext>,
    return_page: Option<Box<HelpState>>,
    pub filter: String,
    private_filter_blocked: bool,
    pub filtering: bool,
    pub globals: bool,
    pub index_open: bool,
    pub selected: usize,
    pub scroll: u16,
    pub notice: Option<String>,
    pub mode: Option<HelpContext>,
    pub vars: std::collections::BTreeMap<squad_protocol::parser::VariableName, u8>,
}
impl HelpState {
    pub fn new(context: HelpContext) -> Self {
        Self {
            context,
            binding_context: context,
            origin_topic: None,
            examples_enabled: true,
            history: Vec::new(),
            origin: context,
            routed_context: None,
            return_page: None,
            filter: String::new(),
            private_filter_blocked: false,
            filtering: false,
            globals: false,
            index_open: false,
            selected: 0,
            scroll: 0,
            notice: None,
            mode: None,
            vars: Default::default(),
        }
    }
    /// Keep overlay order tied to its origin while browsing other topics.
    pub fn opened_from(&self) -> HelpContext {
        self.origin
    }
    /// Setup and modal choices have no available room prompt for a starter.
    pub fn read_only(context: HelpContext) -> Self {
        let mut state = Self::new(context);
        state.examples_enabled = false;
        state
    }
    /// Update asynchronous results without replacing a topic the user browsed to.
    pub fn set_origin_notice(&mut self, notice: String) {
        if self.display_context() == self.origin {
            self.notice = Some(notice.clone());
        }
        for page in &mut self.history {
            if page.display_context() == self.origin {
                page.notice = Some(notice.clone());
            }
        }
        if let Some(page) = &mut self.return_page
            && page.display_context() == self.origin
        {
            page.notice = Some(notice);
        }
    }
    // Match the result menu's retained-output outcomes. Earlier failed attempts
    // are history after successful failover, not the current recovery cause.
    fn retained_outcome(status: crate::session::LifecycleStatus) -> bool {
        use crate::session::LifecycleStatus;
        matches!(
            status,
            LifecycleStatus::Complete
                | LifecycleStatus::CompleteWithOpenItems
                | LifecycleStatus::Unjudged
        )
    }
    fn prompt_available(app: &crate::app::App) -> bool {
        !(crate::free_quota::reset(app).is_some()
            || app.awaiting_ack
            || !app.session.snapshot.preflights.is_empty()
            || app.guided.screen.is_some()
            || app.now_what.menu.is_some()
            || app.session_picker.is_some()
            || app.theme_picker.is_some()
            || app.palette.is_some()
            || app.readiness_admission.pending.is_some()
            || app.export_path.is_some()
            || app.transient.is_some()
            || app.debug_open
            || app.search_open
            || app.action_menu
            || app.session.pick.is_some()
            || app.stop_confirmation.is_some()
            || help::pending_human(app).is_some()
            || crate::recovery::decision(app).is_some())
    }
    pub(crate) fn sync_prompt(app: &mut crate::app::App) {
        let available = Self::prompt_available(app);
        if let Some(reader) = &mut app.help {
            reader.examples_enabled = available;
        }
    }
    pub fn from_app(app: &crate::app::App, context: HelpContext) -> Self {
        let routed = help::surface_context(app, context);
        let mut help = if Self::prompt_available(app) {
            Self::new(context)
        } else {
            Self::read_only(context)
        };
        help.binding_context = if !app.focus_input
            && !app.read_only_surface()
            && app.now_what.menu.is_none()
            && !app.now_what.reading
            && app.guided.screen.is_none()
            && app.palette.is_none()
            && app.theme_picker.is_none()
            && !app.quit_confirmation
            && routed != HelpContext::FreeQuota
        {
            HelpContext::Transcript
        } else {
            routed
        };
        help.routed_context = (routed != context).then_some(routed);
        help.origin = routed;
        help.vars = app.session.snapshot.context.vars.clone();
        help.notice = app
            .notice
            .clone()
            .or_else(|| app.session.last_error.clone());
        if matches!(
            routed,
            HelpContext::ResultReader
                | HelpContext::Debug
                | HelpContext::Participants
                | HelpContext::TooSmall
                | HelpContext::GuidedStart
                | HelpContext::GuidedBuild
                | HelpContext::GuidedBreak
                | HelpContext::GuidedOffer
        ) {
            help.notice = None;
        }
        if routed == HelpContext::Palette
            && let Some(palette) = &app.palette
        {
            let selected = palette.selected_entry().map_or_else(
                || "No matching action. Edit the filter or Esc to return.".to_owned(),
                |entry| {
                    format!(
                        "Selected: {} ({}). {}{}",
                        entry.title,
                        entry.effect.label(),
                        entry.description,
                        entry
                            .unavailable
                            .as_ref()
                            .map_or_else(String::new, |cause| format!(" Unavailable: {cause}"))
                    )
                },
            );
            help.notice = Some(format!(
                "Find a command or topic without leaving your current task.\nFilter: {}\n{}\nClose help to keep filtering or choosing. Enter activates an available row, explains an unavailable row, or clears the filter when there are no matches. Esc closes the palette; no action runs by opening help.",
                palette.query, selected
            ));
        }
        if let Some(crate::guided::Screen::Input(_, mode)) = &app.guided.screen
            && help::costs::is_mode(routed)
        {
            let prerequisites = match mode.as_str() {
                "$debate" => {
                    "Choose two speakers and a separate judge; three different models are needed."
                }
                "$tournament" => {
                    "Choose at least three entrants. Peer voting or a separate judge chooses winners."
                }
                _ => {
                    "Choose the participants after entering the material. The next preview checks the format and cost."
                }
            };
            help.notice = Some(format!(
                "Enter material for {}.\n{}\nCtrl+J: insert a newline, or paste multiple lines.\n{}\nEnter: review participants next. Esc: return to mode selection with your material kept. Close help first to edit; opening help never submits.\nIf the format is refused, keep the draft and correct the named missing section.",
                help::topic(routed).title,
                crate::guided::input_hint(mode),
                prerequisites
            ));
        }
        if let Some(crate::guided::Screen::Participants(_, mode, _)) = &app.guided.screen
            && routed == HelpContext::GuidedParticipants
        {
            let choices = app
                .session
                .snapshot
                .context
                .roster
                .iter()
                .enumerate()
                .map(|(i, nick)| format!("{}: {}", i + 1, nick))
                .collect::<Vec<_>>()
                .join(" · ");
            help.notice = Some(format!(
                "Choose participants for {}.\nAvailable: {}\nCurrent choice: {}\nEnter: use these participants and review normal cost approval. Esc: return to the material. Close help first; this page never starts work.",
                help::topic(help::mode_input_context(mode)).title,
                choices,
                if app.input.text().trim().is_empty() {
                    "Everyone (default)"
                } else {
                    app.input.text()
                }
            ));
        }
        if context == HelpContext::Confirm
            && !app.awaiting_ack
            && let Some(plan) = app.session.snapshot.preflights.first()
        {
            let (kind, participants, estimate) = match plan {
                squad_protocol::PendingPreflight::Debate(plan) => (
                    squad_protocol::ContestKind::Debate,
                    plan.debaters
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>(),
                    &plan.estimate,
                ),
                squad_protocol::PendingPreflight::Contest(plan) => (
                    plan.kind,
                    plan.participants
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>(),
                    &plan.estimate,
                ),
            };
            let topic = help::topic(help::kind_context(kind));
            help.notice = Some(format!(
                "Review {} before starting.\nMembers: {}\nExpected cost: ${:.4}; upper bound: ${:.4}; remaining daily budget: ${:.4}.\nBack to edit the request is preselected: Enter / Esc / n / q goes back; y approves.",
                topic.title,
                participants.join(", "),
                estimate.estimated_usd,
                estimate.reserved_usd,
                estimate.remaining_usd
            ));
        }
        if routed == HelpContext::ReadinessGate && app.readiness_admission.pending.is_some() {
            let admission = &app.readiness_admission;
            let mut lines = vec!["Choose how to continue this contest. Opening help does not send it. Close help to use the options; Ctrl+C cancels work; idle Ctrl+C quits (unsaved draft asks).".to_owned()];
            for name in &admission.members {
                let cause = app
                    .session
                    .snapshot
                    .models
                    .iter()
                    .find(|model| model.nick.to_string() == *name)
                    .and_then(|model| admission.checks.get(model.resolved_slug.as_str()))
                    .map_or(
                        "No current readiness detail; cancel and recheck this model.",
                        |check| check.reason.as_str(),
                    );
                lines.push(format!("@{name}: {}", crate::markdown::sanitize(cause)));
            }
            lines.extend(crate::readiness_admission::CHOICES.iter().enumerate().map(
                |(index, (key, label))| {
                    format!(
                        "{} {}{key}: {label}",
                        if index == admission.selected {
                            ">"
                        } else {
                            " "
                        },
                        if index == admission.selected {
                            "Enter / "
                        } else {
                            ""
                        }
                    )
                },
            ));
            help.notice = Some(lines.join("\n"));
        }
        if matches!(
            routed,
            HelpContext::FollowupConfirm | HelpContext::ResultMenu
        ) && let Some(menu) = &app.now_what.menu
        {
            let mut lines = vec![if let Some(action) = app.now_what.confirmation {
                format!(
                    "Approve the next step: {}. {}; q/Esc goes back; Ctrl+C cancels work; idle Ctrl+C quits (unsaved draft asks).",
                    help::menus::action_label(action),
                    if app
                        .now_what
                        .quoted_cost
                        .as_ref()
                        .is_some_and(|cost| cost.estimated_usd > app.confirmation_limit_usd)
                    {
                        "Enter goes back to the result; Y approves above your limit"
                    } else {
                        "Enter chooses the highlighted option"
                    }
                )
            } else {
                "Choose your next step. Enter chooses the highlighted option; Esc leaves the result; Ctrl+C cancels work; idle Ctrl+C quits (unsaved draft asks).".into()
            }];
            if let Some(result) = &app.now_what.result {
                use crate::session::LifecycleStatus;
                let repair = if result.status == LifecycleStatus::Cancelled {
                    Some(
                        "This run was cancelled. Keep its partial evidence; starting again makes a new run. Use the offered return option to leave this result.",
                    )
                } else if Self::retained_outcome(result.status)
                    && result.error.is_some()
                    && app.now_what.blocked_action.is_none()
                    && menu
                        .options
                        .iter()
                        .any(|option| option.action == crate::now_what::Action::Save)
                {
                    Some(
                        "The result is kept, but saving failed. Choose the offered save repair, use a new filename in a writable directory, or return with the result retained.",
                    )
                } else {
                    None
                };
                if let Some(repair) = repair {
                    lines.insert(0, repair.into());
                }
                if let Some(cause) = &result.error {
                    lines.insert(1.min(lines.len()), crate::markdown::sanitize(cause));
                }
            }
            if let Some(result) = &app.now_what.result
                && let Some(error) = &app.session.error_payload
                && error.contest_id == Some(result.id)
                && (!Self::retained_outcome(result.status) || app.now_what.blocked_action.is_some())
            {
                lines.insert(0, help::recovery::provider_repair(error).into());
            }
            if let Some(result) = &app.now_what.result
                && !Self::retained_outcome(result.status)
                && let Some((cause, repair)) = app.session.provider_failure_summary(result.id)
            {
                lines.insert(0, format!("{repair}\n{cause}"));
            }
            lines.extend(menu.title.clone());
            lines.extend(menu.options.iter().enumerate().map(|(index, option)| {
                let unavailable = menu
                    .unavailable
                    .get(&index)
                    .map_or_else(String::new, |cause| {
                        format!(" · Unavailable: {}", crate::markdown::sanitize(cause))
                    });
                format!(
                    "{} {}{}: {}{}{}",
                    if index == menu.selected { ">" } else { " " },
                    if index == menu.selected {
                        "Enter / "
                    } else {
                        ""
                    },
                    option.key,
                    option.label,
                    option
                        .price
                        .as_ref()
                        .map_or_else(String::new, |price| format!(" · {price}")),
                    unavailable
                )
            }));
            help.notice = Some(lines.join("\n"));
        }

        if routed == HelpContext::AdmissionWaiting {
            help.notice = None;
        }
        if context == HelpContext::Confirm
            && app.recovery_review
            && let Some(notice) = &mut help.notice
        {
            *notice = notice.replace("Back to edit the request is preselected: Enter / Esc / n / q goes back; y approves.", "Recovery review: do not use Enter above your confirmation limit; with composer focus it currently approves even above that limit. y approves; Esc / n / q cancels.");
        }
        if context == HelpContext::Confirm
            && !app.focus_input
            && !app.participant_details
            && let Some(notice) = &mut help.notice
        {
            *notice = "Transcript owns Enter. Cancel this review before changing focus. Esc/n/q cancels; y explicitly approves the displayed plan. Do not use Enter to approve this review.".into();
        }
        if app.stop_confirmation.is_some() && context == HelpContext::Confirm {
            help.notice = Some("Stop armed: a second Esc within two seconds stops active work. F1 opens this explanation without cancelling the arm; the original deadline still applies. Close help to return to the room.".into());
        }
        if context == HelpContext::ExportPath {
            let repair = if app.export_alternative.is_some() {
                "Press Tab to use the unused filename, then Enter to write."
            } else {
                "Edit the destination to a new filename in a writable directory, then Enter to write."
            };
            help.notice = app
                .export_error
                .as_ref()
                .map(|error| format!("{repair}\n{error}"));
        }
        if matches!(routed, HelpContext::Settings | HelpContext::StatusDetails) {
            help.notice = app.transient.clone();
        }
        if routed == context
            && let Some((mode, notice)) = help::task_context(app)
            && (context == HelpContext::Composer || context == mode)
        {
            help.mode = Some(mode);
            help.notice = Some(notice);
        }
        if context == HelpContext::Pick
            && let Some(answer) = help::states::selection_surface(app)
        {
            help.notice = Some(answer);
        }
        if context == HelpContext::HumanStep
            && let Some(pending) = help::pending_human(app)
        {
            help.notice = Some(Self::human_prompt(pending));
        }
        if context == HelpContext::Error
            && let Some(dead_end) = help::dead_end(app)
        {
            let fix = if help.notice.as_deref().is_some_and(|message| {
                let message = message.to_lowercase();
                message.contains("export")
                    && (message.contains("contest") || message.contains("mode"))
            }) {
                "Correct the export target or run that mode first, then retry. Bare mode exports use the latest contest of that mode; explicit IDs must belong to it. /export room exports the room instead.".into()
            } else {
                help::recovery_message(app, dead_end)
            };
            let fix = if let Some(error) = &app.session.error_payload {
                let repair = help::recovery::repair(error.code);
                if !fix.contains(repair) {
                    format!("{fix}\n{repair}")
                } else {
                    fix
                }
            } else {
                fix
            };
            help.notice = Some(match help.notice.take() {
                Some(diagnostic) => format!("{fix}\n{diagnostic}"),
                None => fix,
            });
        }
        if context == HelpContext::Error
            && let Some(decision) = crate::recovery::decision(app)
        {
            let mut choices = vec!["Choose a repair: Up/Down changes the highlighted option; Enter chooses it. Esc cancels and keeps the draft.".to_owned()];
            choices.extend(decision.options.iter().map(|option| {
                format!(
                    "{} {}{}: {}",
                    if option.selected { ">" } else { " " },
                    if option.selected { "Enter / " } else { "" },
                    option.key,
                    option.label
                )
            }));
            let choices = choices.join("\n");
            help.notice = Some(match help.notice.take() {
                Some(cause) => format!("{cause}\n{choices}"),
                None => choices,
            });
        }
        let details = help::details::current(app, context);
        if !details.is_empty() {
            help.notice = Some(match help.notice.take() {
                Some(notice) => format!("{details}\n{notice}"),
                None => details,
            });
        }
        let limits = app.session.provider_limit_details();
        if !limits.is_empty()
            && !matches!(
                routed,
                HelpContext::AdmissionWaiting | HelpContext::ReadinessGate
            )
        {
            let summary = "Provider calls have time and silence limits. F7 opens per-member call details; Esc closes help.";
            help.notice = Some(match help.notice.take() {
                Some(text) => format!("{text}\n{summary}"),
                None => summary.into(),
            });
        }
        if crate::recovery::decision(app).is_some()
            && routed != HelpContext::FreeQuota
            && app.guided_chain_review.is_none()
            && app.guided.screen.is_none()
            && app.now_what.menu.is_none()
            && app.session_picker.is_none()
            && app.readiness_admission.pending.is_none()
            && app.palette.is_none()
            && app.theme_picker.is_none()
            && !app.quit_confirmation
        {
            help.origin_topic = Some((help.context, &RECOVERY_CHOICES));
            let decision = crate::recovery::decision(app).unwrap();
            if context != HelpContext::Error {
                let mut lines = vec![
                    app.session
                        .error_payload
                        .as_ref()
                        .map_or_else(String::new, |e| e.text.to_string()),
                    "Choose a repair. Esc cancels and keeps the draft.".into(),
                ];
                lines.extend(decision.options.iter().map(|o| {
                    format!(
                        "{}{}: {}",
                        if o.selected { "> Enter / " } else { "" },
                        o.key,
                        o.label
                    )
                }));
                help.notice = Some(lines.join("\n"));
            }
        } else if app.now_what.chain_error.is_some() && app.now_what.menu.is_some() {
            help.origin_topic = Some((help.context, &CHAIN_RECOVERY));
        }
        help
    }
    /// Refresh dynamic context only; browsing, filters and scroll remain owned by the reader.
    pub fn refresh(&mut self, app: &crate::app::App, context: HelpContext) -> bool {
        if !matches!(self.context, HelpContext::Composer | HelpContext::HumanStep)
            && self.mode != Some(self.context)
            && !help::task_context(app).is_some_and(|(mode, _)| mode == self.context)
        {
            return false;
        }
        let next_context =
            if self.context == HelpContext::HumanStep && context != HelpContext::HumanStep {
                context
            } else {
                self.context
            };
        let fresh = Self::from_app(app, next_context);
        let changed = self.context != next_context
            || self.routed_context != fresh.routed_context
            || self.notice != fresh.notice;
        self.context = next_context;
        self.routed_context = fresh.routed_context;
        self.origin_topic = fresh.origin_topic;
        self.binding_context = fresh.binding_context;
        self.notice = fresh.notice;
        self.mode = fresh.mode;
        self.vars = fresh.vars;
        changed
    }
    pub fn human_prompt(p: &squad_protocol::parser::PendingHuman) -> String {
        use squad_protocol::ContestKind as K;
        let mut lines = vec![p.prompt.lines().next().unwrap_or("Human review").to_owned()];
        let answer = match p.kind {
            K::Readback => format!(
                "{}: your own reading",
                (1..=p.items.len() as u32)
                    .find(|n| !p.answers.contains_key(n))
                    .unwrap_or(1)
            ),
            K::Debugging => format!(
                "{} the test returned no output",
                p.outcome_labels
                    .first()
                    .map(String::as_str)
                    .unwrap_or("other")
            ),
            _ => "Keep the existing constraints".into(),
        };
        lines.push(format!("/answer {answer}"));
        let context = squad_protocol::parser::ParseContext {
            pending_human: Some(p.clone()),
            ..Default::default()
        };
        if let Some(row) = crate::pause::default_row(&context) {
            lines.push(row);
        }
        lines.push("Example above: replace the text with your own observation or decision.".into());
        lines.push(match p.kind {
            K::Readback => "/continue leaves unanswered entries OPEN and proceeds with the review.",
            K::Debugging => "/continue records an unknown test result and advances the investigation.",
            K::BassAckwardsPrd => "/continue advances this review; at final review it saves the PRD. /answer adds your constraints first.",
            _ => "/continue resumes the pending step.",
        }.into());
        lines.push(format!(
            "/stop stops this contest · {} exits the room",
            bindings::key(Action::Quit)
        ));
        if p.prompt.contains('\n') {
            lines.extend(p.prompt.lines().skip(1).map(str::to_owned));
        }
        for (i, item) in p.items.iter().enumerate() {
            lines.push(format!("{}. {}", i + 1, item));
            if let Some(choices) = p.choices.get(i) {
                for (j, choice) in choices.iter().enumerate() {
                    lines.push(format!("  {}: {}", (b'a' + j as u8) as char, choice));
                }
            }
        }
        if !p.outcome_labels.is_empty() {
            lines.push(format!("Outcomes: {}", p.outcome_labels.join(", ")));
        }
        lines.push(format!(
            "{} · step {} · version {}",
            p.kind.as_str(),
            p.step_id,
            p.state_version
        ));
        lines.join("\n")
    }
    /// Keep the originating surface context stable for callers while rendering
    /// the precise step captured before the event loop dismisses its menu.
    pub fn display_context(&self) -> HelpContext {
        self.routed_context.unwrap_or(self.context)
    }
    pub fn example(&self) -> Option<&'static str> {
        if !self.examples_enabled {
            return None;
        }
        help::topic(self.display_context())
            .commands
            .iter()
            .find(|(c, _)| c.contains('$'))
            .map(|(c, _)| *c)
    }
    pub fn topics(&self) -> Vec<HelpContext> {
        let raw_query = self
            .filter
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        let query = bindings::BINDINGS
            .iter()
            .find(|b| bindings::key_alias_matches(b.key, &raw_query))
            .map_or(raw_query.clone(), |b| b.key.to_lowercase());
        let mut topics: Vec<_> = HelpContext::ALL
            .iter()
            .copied()
            .filter(|c| {
                let t = help::topic(*c);
                let mut body = format!(
                    "{} {} {} {:?} {:?} {:?} {} {}",
                    t.id,
                    t.title,
                    t.summary,
                    t.keys,
                    t.commands,
                    t.tips,
                    help::reference(*c, &self.vars),
                    if *c == HelpContext::Composer {
                        bindings::composer_rows()
                            .map(|b| format!("{} {}", b.key, b.description))
                            .collect::<Vec<_>>()
                            .join(" ")
                    } else {
                        String::new()
                    }
                );
                if *c == HelpContext::Composer {
                    body.push_str(&help::keyboard_reference());
                }
                if t.commands.iter().any(|(c, _)| c.contains('\n')) {
                    body.push_str(&bindings::newline_hint());
                }
                let body = body.to_lowercase();
                if query.len() > 1 && query.starts_with(['/', '$']) && !query.contains(' ') {
                    body.split(|c: char| !c.is_alphanumeric() && !matches!(c, '/' | '$' | '_'))
                        .any(|token| token == query)
                } else {
                    body.split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ")
                        .contains(&query)
                }
            })
            .collect();
        if query.is_empty() {
            topics.sort_by_key(|context| *context != self.origin);
        }
        if !query.is_empty() {
            topics.sort_by_key(|c| {
                let t = help::topic(*c);
                if t.title.eq_ignore_ascii_case(&query) {
                    return 0;
                }
                if t.id.eq_ignore_ascii_case(&query) {
                    return 1;
                }
                if t.title.to_lowercase().starts_with(&query) {
                    return 2;
                }
                let exact = |s: &str| s.eq_ignore_ascii_case(&query);
                if bindings::BINDINGS
                    .iter()
                    .any(|b| b.context == Some(*c) && exact(b.key))
                    || t.keys.iter().any(|(key, _)| exact(key))
                    || (*c == HelpContext::Composer
                        && bindings::composer_rows().any(|b| exact(b.key)))
                {
                    return 3;
                }
                if t.commands.iter().any(|(command, _)| {
                    command
                        .split_whitespace()
                        .any(|token| exact(token) || exact(token.trim_start_matches(['/', '$'])))
                }) {
                    return 4;
                }
                5
            });
        }
        topics
    }
    /// Literal bracketed paste belongs to this widget, never the room composer.
    /// Newlines become spaces and other control characters are dropped.
    pub fn paste(&mut self, text: &str) {
        if self.private_origin() {
            self.refuse_private_paste();
            return;
        }
        let incoming: String = super::input::single_line(text)
            .chars()
            .filter(|c| !c.is_control())
            .collect();
        let candidate = format!("{}{incoming}", self.filter);
        if Self::contains_private_key(&candidate) {
            self.refuse_private_paste();
            return;
        }
        if self.private_filter_blocked {
            return;
        }
        self.remember_reader();
        self.filtering = true;
        self.index_open = true;
        self.filter = candidate;
        self.selected = 0;
        self.scroll = 0;
    }
    fn contains_private_key(text: &str) -> bool {
        // Invisible separators must not disguise a credential as help prose.
        // Normalize only for detection; keep ordinary Unicode search text intact.
        let visible: String = text
            .chars()
            .filter(|c| unicode_width::UnicodeWidthChar::width(*c).is_some_and(|width| width > 0))
            .collect();
        visible
            .as_bytes()
            .windows(6)
            .any(|part| part.eq_ignore_ascii_case(b"sk-or-"))
    }
    fn private_origin(&self) -> bool {
        matches!(self.origin, HelpContext::WizardKey | HelpContext::KeyCheck)
    }
    /// Secret-field owners must not send paste into the help search box.
    pub fn refuse_private_paste(&mut self) {
        self.filter.clear();
        self.private_filter_blocked = !self.private_origin();
        self.filtering = !self.private_origin();
        self.notice = Some(if self.private_origin() {
            "Paste blocked in help. Typing and search are disabled while entering a private key. F1 or Esc closes help; then type or paste into the masked key field. Use arrows, Tab and Enter to browse help topics.".into()
        } else {
            "Paste blocked in help. Close help with F1 or Esc, then paste into the masked key field. Backspace clears this warning and starts a new help search.".into()
        });
    }
    fn remember_reader(&mut self) {
        if !self.index_open && !self.filtering {
            let mut page = self.clone();
            page.history.clear();
            page.return_page = None;
            self.return_page = Some(Box::new(page));
        }
    }
    /// Returns true when the modal should close.
    pub fn key(&mut self, key: &KeyEvent) -> bool {
        if bindings::matches(key, Action::Escape)
            || (!self.filtering && key.code == KeyCode::Char('q') && key.modifiers.is_empty())
            || (bindings::matches(key, Action::Help)
                && (!self.filtering || key.code == KeyCode::F(1)))
        {
            return true;
        }
        // A terminal can deliver a paste as ordinary character events. On a
        // credential screen no input may become visible help-search text,
        // regardless of the provider's key format or the topic browsed to.
        if self.private_origin() && matches!(key.code, KeyCode::Char(c) if c != 'g') {
            self.refuse_private_paste();
            return false;
        }
        if self.private_filter_blocked {
            if key.code == KeyCode::Backspace {
                self.private_filter_blocked = false;
                self.notice = None;
                self.filter.clear();
            }
            return false;
        }
        if !self.filtering && key.code == bindings::parse("g").unwrap().code {
            self.globals = !self.globals;
            self.scroll = 0;
            return false;
        }
        if key.code == KeyCode::Backspace && !self.filtering && !self.index_open {
            if let Some(mut previous) = self.history.pop() {
                previous.history = std::mem::take(&mut self.history);
                *self = previous;
            }
            return false;
        }
        if key.code == KeyCode::Tab
            || bindings::matches(key, Action::Filter)
            || bindings::matches(key, Action::Up)
            || bindings::matches(key, Action::Down)
        {
            self.remember_reader();
        }
        match key.code {
            _ if bindings::matches(key, Action::Filter) && !self.filtering => {
                self.filtering = true;
                self.index_open = true;
                self.selected = 0;
                self.scroll = 0;
            }
            _ if bindings::matches(key, Action::Up) => {
                self.index_open = true;
                self.selected = self.selected.saturating_sub(1);
                self.scroll = 0;
            }
            _ if bindings::matches(key, Action::Down) => {
                self.index_open = true;
                self.selected = (self.selected + 1).min(self.topics().len().saturating_sub(1));
                self.scroll = 0;
            }
            _ if bindings::matches(key, Action::PageUp) => {
                self.scroll = self.scroll.saturating_sub(10)
            }
            _ if bindings::matches(key, Action::PageDown) => {
                self.scroll = self.scroll.saturating_add(10)
            }
            KeyCode::Tab => {
                self.index_open = !self.index_open;
                self.filtering = false;
            }
            _ if bindings::matches(key, Action::Enter) && (self.index_open || self.filtering) => {
                if self.topics().is_empty() {
                    self.filter.clear();
                    self.selected = 0;
                    self.scroll = 0;
                    return false;
                }
                if let Some(ctx) = self.topics().get(self.selected).copied() {
                    if self.context != ctx {
                        let mut previous = self
                            .return_page
                            .take()
                            .map(|page| *page)
                            .unwrap_or_else(|| self.clone());
                        previous.history.clear();
                        previous.return_page = None;
                        self.history.push(previous);
                        self.notice = None;
                        self.mode = None;
                    }
                    self.context = ctx;
                    self.routed_context = None;
                }
                self.scroll = 0;
                self.filtering = false;
                self.index_open = false;
                self.globals = false;
            }
            KeyCode::Backspace
                if self.filtering || (self.index_open && !self.filter.is_empty()) =>
            {
                self.filtering = true;
                self.filter.pop();
                self.selected = 0;
                self.scroll = 0;
            }
            KeyCode::Char(c) if self.filtering => {
                if c == '-' && Self::contains_private_key(&format!("{}{c}", self.filter)) {
                    self.refuse_private_paste();
                    return false;
                }
                self.filter.push(c);
                self.selected = 0;
                self.scroll = 0;
            }
            _ => {}
        }
        false
    }
}
/// Where the help overlay sits, or `None` when the terminal is too small to draw it.
pub fn modal_rect(area: Rect) -> Option<Rect> {
    (area.width >= 60 && area.height >= 16).then(|| {
        Rect::new(
            area.x + (area.width - area.width.min(100)) / 2,
            area.y + 1,
            area.width.min(100),
            area.height - 2,
        )
    })
}
pub fn render(state: &HelpState, area: Rect, buf: &mut Buffer) {
    render_themed(state, area, buf, &Theme::new(ColorTier::TrueColor));
}
pub fn render_themed(state: &HelpState, area: Rect, buf: &mut Buffer, theme: &Theme) {
    let Some(modal) = modal_rect(area) else {
        Clear.render(area, buf);
        Paragraph::new("Resize to read help. Esc/F1 closes help.")
            .wrap(Wrap { trim: true })
            .render(area, buf);
        return;
    };
    Clear.render(modal, buf);
    let has_topics = !state.topics().is_empty();
    let block = theme
        .overlay(if state.filtering {
            "Help · Esc / F1 close"
        } else {
            "Help · Esc / q / ? / F1 close"
        })
        .title_bottom(Span::styled(
            if state.private_origin() {
                " PgUp/PgDn scroll · Tab topics · ↑/↓ select · Enter open topic · g globals "
            } else if state.filtering && !has_topics {
                " Type to search · Backspace edit · Tab reader "
            } else if state.filtering {
                " Type to search · Backspace edit · Enter open topic · Tab reader "
            } else if state.index_open && !has_topics {
                " Backspace edit · / search · Tab reader · g globals "
            } else if state.index_open {
                " / search · Up/Down select · Enter open topic · Tab reader · g globals "
            } else if state.globals {
                " PgUp/PgDn scroll · Tab index · / search · g topic "
            } else if state.example().is_some() {
                " Enter insert example · Backspace back · PgUp/PgDn · Tab index · / search "
            } else {
                " Backspace back · PgUp/PgDn scroll · Tab index · / search · g globals "
            },
            theme.quiet_chrome(),
        ));
    let inner = block.inner(modal);
    block.render(modal, buf);
    let scoped_origin = state
        .origin_topic
        .is_some_and(|(origin, _)| state.context == origin);
    let t = if state.context == HelpContext::Confirm
        && state
            .notice
            .as_deref()
            .is_some_and(|n| n.starts_with("Stop armed:"))
    {
        &ARMED_STOP
    } else if let Some((origin, topic)) = state.origin_topic
        && state.context == origin
    {
        topic
    } else {
        help::topic(state.display_context())
    };
    let mut lines = vec![
        Line::styled(t.title, theme.chrome()),
        Line::styled("What can I do here?", theme.chrome()),
    ];
    let mut details = Vec::new();
    if state.display_context() != HelpContext::ResultReader
        && let Some(notice) = &state.notice
    {
        let mut notice_lines = notice.lines().peekable();
        while let Some(line) = notice_lines.next() {
            if state.context == HelpContext::HumanStep
                && notice_lines.peek().is_none()
                && line.contains(" · step ")
            {
                details.push(Line::raw(line.to_owned()));
            } else {
                lines.push(Line::raw(line.to_owned()));
            }
        }
    }
    lines.push(Line::raw(t.summary));
    if !t.keys.is_empty()
        || !t.commands.is_empty()
        || (state.context == HelpContext::GuidedMenus
            && help::costs::is_mode(state.display_context()))
    {
        lines.push(Line::styled("Local keys", theme.chrome()));
    }
    if !scoped_origin
        && state.context == HelpContext::GuidedMenus
        && help::costs::is_mode(state.display_context())
    {
        for (key, action) in [
            ("Enter", "Continue to participants"),
            ("Ctrl+J", "Insert a newline"),
            ("Esc", "Return to mode selection"),
            ("F1", "Help"),
        ] {
            lines.push(Line::raw(format!("{key}: {action}")));
        }
    } else {
        for (k, d) in t.keys {
            lines.push(Line::raw(format!("{k}: {d}")));
        }
    }
    if !scoped_origin
        && state.context == HelpContext::GuidedMenus
        && help::costs::is_mode(state.display_context())
    {
        lines.push(Line::raw("Command-prompt examples below include the mode command. In this guided step, enter only the material described above."));
    }
    for (command, description) in t.commands {
        // The concrete answer and continuation consequence already lead this task.
        if state.context == HelpContext::HumanStep
            && state.notice.is_some()
            && (command.starts_with("/answer") || *command == "/continue")
        {
            continue;
        }
        let answer = format!("{command}: {description}");
        lines.extend(answer.lines().map(|line| Line::raw(line.to_owned())));
    }

    if t.tips.iter().any(|tip| !tip.trim().is_empty()) {
        lines.push(Line::styled("If this went wrong", theme.chrome()));
        for tip in t.tips.iter().filter(|tip| !tip.trim().is_empty()) {
            lines.push(Line::raw(*tip));
        }
    }
    if state.context == HelpContext::Composer && !scoped_origin {
        lines.push(Line::raw(bindings::newline_hint()));
        for b in bindings::composer_rows()
            .filter(|b| !matches!(b.key, "Ctrl+L" | "Ctrl+Z" | "Left click" | "Tab"))
        {
            lines.push(Line::raw(format!("{}: {}", b.key, b.description)));
        }
        lines.extend(
            help::keyboard_reference()
                .lines()
                .map(|s| Line::raw(s.to_owned())),
        );
    }
    if state.example().is_some() && !state.index_open && !state.filtering {
        lines.push(Line::raw(format!(
            "{} inserts this example as a draft; review before sending.",
            bindings::key(Action::Enter)
        )));
    }
    if !scoped_origin {
        lines.extend(
            help::reference(state.display_context(), &state.vars)
                .lines()
                .map(|line| Line::raw(line.to_owned())),
        );
    }
    lines.extend(details);
    if state.display_context() == HelpContext::ResultReader
        && let Some(notice) = &state.notice
        && !notice.trim().is_empty()
    {
        lines.push(Line::styled(
            "After returning to result options",
            theme.chrome(),
        ));
        lines.push(Line::raw("Close help, then Esc returns to the menu. These actions belong to that menu; their keys do not run them in the reader."));
        // The app supplies the live menu inventory. Its menu-only introduction
        // must not suggest that those shortcuts act in this reader.
        lines.extend(
            notice
                .lines()
                .filter(|line| {
                    !line.trim().is_empty()
                        && !line.starts_with("Tab expands or folds More actions.")
                })
                .map(|line| Line::raw(line.to_owned())),
        );
    }
    lines.push(Line::styled("Related topics", theme.chrome()));
    for related in t.see_also {
        lines.push(Line::raw(format!(
            "/help {}: {}",
            help::topic(*related).id,
            help::topic(*related).title
        )));
    }
    lines.push(Line::raw(format!(
        "{}: Global keys",
        bindings::key(Action::Globals)
    )));
    if state.globals {
        lines.clear();
        lines.push(Line::styled(
            if state.examples_enabled {
                "Global keys"
            } else {
                "Room key reference"
            },
            theme.chrome(),
        ));
        if !state.examples_enabled {
            lines.push(Line::raw(
                "Finish setup or close the current view before using room-only keys.",
            ));
        }
        for b in bindings::reference_rows(state.binding_context)
            .into_iter()
            .filter(|b| {
                matches!(
                    b.action,
                    Action::Help
                        | Action::Escape
                        | Action::PageUp
                        | Action::PageDown
                        | Action::End
                        | Action::Focus
                        | Action::Participants
                        | Action::Detail
                        | Action::Grid
                        | Action::Trace
                        | Action::Debug
                        | Action::Search
                        | Action::Copy
                        | Action::Quit
                )
            })
        {
            lines.push(Line::raw(format!("{}: {}", b.key, b.description)));
        }
    }
    let index_height = if state.index_open || state.filtering {
        inner.height.min(6)
    } else {
        1
    };
    // One row for the wrapped content position, independent of the topic index.
    let reader = Rect {
        height: inner.height.saturating_sub(1),
        ..inner
    };

    let content_area = Rect {
        height: reader.height.saturating_sub(index_height),
        ..reader
    };
    let index_area = Rect::new(inner.x, content_area.bottom(), inner.width, index_height);
    let paragraph = Paragraph::new(lines).wrap(Wrap { trim: false });
    let total = paragraph.line_count(content_area.width);
    let max = total.saturating_sub(usize::from(content_area.height));
    let offset = usize::from(state.scroll).min(max);
    paragraph
        .scroll((offset.min(u16::MAX as usize) as u16, 0))
        .render(content_area, buf);
    Paragraph::new(format!(
        "{}-{} of {} · {}",
        offset + 1,
        (offset + usize::from(content_area.height)).min(total),
        total,
        if offset < max { "PgDn more" } else { "end" }
    ))
    .style(theme.quiet_chrome())
    .render(Rect::new(inner.x, inner.bottom() - 1, inner.width, 1), buf);
    if !state.index_open && !state.filtering {
        Paragraph::new(if state.private_origin() {
            format!("Topics: {} · Tab index · key input stays private", t.title)
        } else {
            format!("Topics: {} · / search · Tab index", t.title)
        })
        .style(theme.quiet_chrome())
        .render(index_area, buf);
        return;
    }
    let mut index = vec![Line::raw(format!(
        "What can I do here? · Tab reader · {}/{}{}",
        if state.topics().is_empty() {
            0
        } else {
            state.selected + 1
        },
        state.topics().len(),
        if state.private_origin() {
            String::new()
        } else {
            format!(" · / filter: {}", state.filter)
        }
    ))];
    let topics = state.topics();
    let visible = usize::from(index_height.saturating_sub(1));
    let start = state.selected.saturating_sub(visible.saturating_sub(1));
    for (i, c) in topics.iter().enumerate().skip(start).take(visible) {
        index.push(Line::raw(format!(
            "{} {}",
            if i == state.selected { ">" } else { " " },
            if *c == state.origin && state.filter.is_empty() {
                "What can I do here?"
            } else {
                help::topic(*c).title
            }
        )));
    }
    if topics.is_empty() {
        index.push(Line::raw("> [Enter] Clear search · Backspace to edit"));
    }
    Paragraph::new(index).render(index_area, buf);
}
