//! Contest-end guidance and fresh-context follow-ups. The room still owns admission.
use crate::{
    app::App,
    save::{self, SaveJob, SavedResult},
    session::LifecycleStatus,
    widgets::menu::{Choice, Menu, OptionRow},
};
use crossterm::event::{Event, KeyCode, KeyEventKind};
use squad_protocol::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    BlowUp,
    Nancy,
    Patch,
    Forge,
    Prd,
    Rematch,
    Ask,
    Models,
    Save,
    Leave,
    Back,
}
impl Action {
    pub fn suffix(self) -> &'static str {
        match self {
            Self::BlowUp => "blown-up",
            Self::Nancy => "nancy",
            Self::Patch => "patched",
            Self::Forge => "forged",
            Self::Prd => "prd",
            Self::Ask => "chat",
            _ => "rematch",
        }
    }
}
#[derive(Clone, Debug)]
pub struct ResultPlan {
    pub id: ContestId,
    pub kind: ContestKind,
    pub question: String,
    pub rematch_prompt: String,
    pub rematch_command: Option<String>,
    pub plan: Option<String>,
    pub action: Option<Action>,
    pub champion: Option<String>,
    pub members: Vec<String>,
    pub saved: Option<SavedResult>,
    pub root: Option<PathBuf>,
    pub findings: Option<String>,
    pub status: LifecycleStatus,
    pub error: Option<String>,
    pub can_save: bool,
}
#[derive(Default)]
pub struct NowWhat {
    pub menu: Option<Menu<Action>>,
    pub result: Option<ResultPlan>,
    pub seen: BTreeSet<(ContestId, u64)>,
    pub saved: BTreeMap<ContestId, SavedResult>,
    pub lineage: Option<(ResultPlan, Action)>,
    pub confirmation: Option<Action>,
    pub saving: bool,
    pub return_to_start: bool,
    pub pending_reply: Option<(MessageId, EventId)>,
    pub retry_save: Option<(ContestId, SaveJob)>,
    pub retry_save_requested: bool,
}
/// Both startup and result menus use the persisted guidance preference.
pub fn expert_mode(app: &App) -> bool {
    !app.guided_menus_enabled()
}

fn row(
    key: char,
    label: &str,
    description: &str,
    price: Option<String>,
    action: Action,
) -> OptionRow<Action> {
    OptionRow {
        key,
        label: label.into(),
        compact_label: Some(
            match action {
                Action::BlowUp => "low it up",
                Action::Nancy => "ancy",
                Action::Patch => "atch",
                Action::Forge => "orge",
                Action::Prd => "PRD",
                Action::Rematch => "ematch",
                Action::Ask => "sk",
                Action::Models => "odels",
                Action::Save => "ave",
                Action::Leave => "uit",
                Action::Back => "back",
            }
            .into(),
        ),
        description: description.into(),
        price,
        action,
    }
}
/// Catalog-based preview, not a reservation. Normal core admission supplies the hard bound.
pub fn price_preview(app: &App, action: Action, bytes: usize) -> String {
    if app.free_room() {
        return "free".into();
    }
    let calls = match action {
        Action::BlowUp => 3.,
        Action::Nancy => 8.,
        Action::Forge => 5.,
        Action::Prd => 8.,
        Action::Rematch => 6.,
        _ => 1.,
    };
    let mut total = 0.;
    for model in &app.session.snapshot.models {
        let price = |key: &str| {
            model
                .pricing
                .get(key)
                .and_then(|v| v.as_f64().or_else(|| v.as_str()?.parse().ok()))
        };
        let (Some(input), Some(output)) = (price("prompt"), price("completion")) else {
            return "quote at start".into();
        };
        total += (bytes as f64 / 4. + 4096.) * input + 8192. * output;
    }
    if total.is_finite() && total > 0. {
        format!("~${:.2}", (total * calls * 100.).ceil() / 100.)
    } else {
        "quote at start".into()
    }
}
/// Startup and result actions use the same catalog-preview calculation.
/// Core admission still computes the authoritative forecast and hard reservation.
pub fn mode_price_preview(app: &App, mode: &str, bytes: usize) -> String {
    let action = match mode.trim_start_matches('$') {
        "blow_it_up" => Action::BlowUp,
        "negative_nancy" | "why_it_fails" => Action::Nancy,
        "forge" => Action::Forge,
        "bass_ackwards_prd" => Action::Prd,
        _ => Action::Rematch,
    };
    price_preview(app, action, bytes)
}
impl App {
    /// Called after committed feed reduction, also on resume. Exactly once per contest.
    pub fn prepare_now_what(&mut self) -> Option<(ContestId, SaveJob)> {
        if self.awaiting_ack || self.now_what.saving || self.session.active_contest() {
            return None;
        }
        if self.now_what.retry_save_requested {
            self.now_what.retry_save_requested = false;
            if let Some(job) = self.now_what.retry_save.clone() {
                self.now_what.saving = true;
                self.rebuild_now_what();
                return Some(job);
            }
        }
        if self.now_what.pending_reply.is_some() {
            return self.prepare_reply_result();
        }
        let lifecycle = self.session.latest_lifecycle()?;
        let version = self
            .session
            .contests
            .get(&lifecycle.id)
            .and_then(|v| v.state.as_ref())
            .map_or(0, |s| crate::widgets::contest_status::identity(s).1);
        if !lifecycle.status.is_terminal() || self.now_what.seen.contains(&(lifecycle.id, version))
        {
            return None;
        }
        if self.now_what.seen.iter().any(|(id, _)| *id == lifecycle.id) {
            self.now_what.saved.remove(&lifecycle.id);
        }
        self.now_what.seen.insert((lifecycle.id, version));
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let job = save::plan(&self.session, None, None, EventId::new(), cwd);
        let champion = self
            .session
            .tournaments
            .get(&lifecycle.id)
            .and_then(|v| v.champion.clone())
            .or_else(|| {
                self.session
                    .contests
                    .get(&lifecycle.id)?
                    .verdict
                    .as_ref()
                    .map(|v| v.verdict.verdict.winner.to_string())
            })
            .or_else(|| self.now_what.lineage.as_ref()?.0.champion.clone());
        let members = self
            .session
            .tournaments
            .get(&lifecycle.id)
            .map(|v| v.entrants.iter().map(|e| e.nick.clone()).collect())
            .or_else(|| {
                self.session
                    .debates
                    .get(&lifecycle.id)
                    .map(|v| v.state.debaters.iter().map(ToString::to_string).collect())
            })
            .unwrap_or_else(|| {
                self.session
                    .snapshot
                    .context
                    .roster
                    .iter()
                    .map(ToString::to_string)
                    .collect()
            });
        let (root, findings, question) = if let Some((prior, _)) = &self.now_what.lineage {
            (
                prior
                    .root
                    .clone()
                    .or_else(|| prior.saved.as_ref().map(|s| s.path.clone())),
                prior.findings.clone(),
                prior.question.clone(),
            )
        } else {
            (
                None,
                None,
                job.as_ref()
                    .map(|j| j.prompt.clone())
                    .unwrap_or_else(|_| lifecycle.kind.as_str().into()),
            )
        };
        let rematch_command = self
            .session
            .snapshot
            .events
            .iter()
            .find_map(|e| match &e.content {
                EnvelopePayload::UserMessage(m)
                    if m.contest_id == Some(lifecycle.id)
                        && m.input.quote.as_ref().is_none_or(Vec::is_empty)
                        && m.input.reply_to.as_ref().is_none_or(Vec::is_empty) =>
                {
                    Some(m.input.text.to_string())
                }
                _ => None,
            });
        let rematch_prompt = job
            .as_ref()
            .map(|j| j.prompt.clone())
            .unwrap_or_else(|_| question.clone());
        let plan = self.now_what.lineage.as_ref().and_then(|(prior, action)| {
            if matches!(action, Action::BlowUp | Action::Nancy) {
                prior.saved.as_ref().map(|s| s.markdown.clone())
            } else {
                prior
                    .plan
                    .clone()
                    .or_else(|| prior.saved.as_ref().map(|s| s.markdown.clone()))
            }
        });
        let action = self.now_what.lineage.as_ref().map(|(_, a)| *a);
        self.now_what.result = Some(ResultPlan {
            id: lifecycle.id,
            kind: lifecycle.kind,
            question,
            rematch_prompt,
            rematch_command,
            plan,
            action,
            champion,
            members,
            saved: self.now_what.saved.get(&lifecycle.id).cloned(),
            root,
            findings,
            status: lifecycle.status,
            error: None,
            can_save: job.is_ok(),
        });
        if let Some(saved) = self.now_what.result.as_ref().unwrap().saved.clone() {
            self.rebuild_now_what();
            self.finish_now_what_save(lifecycle.id, Ok(saved));
            return None;
        }
        match job {
            Ok(mut job) => {
                if let Some((prior, action)) = self.now_what.lineage.take()
                    && let Some(path) = prior
                        .root
                        .as_ref()
                        .or_else(|| prior.saved.as_ref().map(|s| &s.path))
                {
                    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
                    let mut next = path.with_file_name(format!("{stem}-{}.md", action.suffix()));
                    if next.exists() {
                        next = crate::actions::next_export_path(&next);
                    }
                    job.explicit = Some(next);
                }
                self.now_what.retry_save = Some((lifecycle.id, job.clone()));
                self.now_what.saving = true;
                self.rebuild_now_what();
                Some((lifecycle.id, job))
            }
            Err(message) => {
                self.now_what.result.as_mut().unwrap().error = Some(message);
                self.rebuild_now_what();
                None
            }
        }
    }
    fn prepare_reply_result(&mut self) -> Option<(ContestId, SaveJob)> {
        let (message, trigger) = self.now_what.pending_reply?;
        let mut work = BTreeMap::new();
        for event in &self.session.snapshot.events {
            if let EnvelopePayload::WorkState(w) = &event.content
                && w.trigger_event_id == trigger
            {
                work.insert(w.work_id, w.status.clone());
            }
        }
        if work.is_empty()
            || work
                .values()
                .any(|s| matches!(s, WorkStatus::Queued | WorkStatus::Running))
        {
            return None;
        }
        let (prior, action) = self.now_what.lineage.take()?;
        let text = self
            .session
            .snapshot
            .context
            .records
            .iter()
            .filter(|r| {
                r.in_reply_to_message_id == Some(message) && matches!(r.author, Actor::Member(_))
            })
            .map(|r| r.content.as_str())
            .collect::<Vec<_>>()
            .join("\n\n");
        self.now_what.pending_reply = None;
        let id: ContestId = message.to_string().parse().expect("same UUID");
        let status = if text.is_empty() {
            if work.values().all(|s| *s == WorkStatus::Cancelled) {
                LifecycleStatus::Cancelled
            } else {
                LifecycleStatus::Failed
            }
        } else {
            LifecycleStatus::Complete
        };
        let mut result = prior.clone();
        result.id = id;
        result.saved = None;
        result.action = Some(action);
        result.status = status;
        result.can_save = !text.is_empty();
        self.now_what.result = Some(result);
        if text.is_empty() {
            self.rebuild_now_what();
            return None;
        }
        let path = prior
            .root
            .as_ref()
            .or_else(|| prior.saved.as_ref().map(|s| &s.path))?;
        let mut next = path.with_file_name(format!(
            "{}-{}.md",
            path.file_stem().unwrap_or_default().to_string_lossy(),
            action.suffix()
        ));
        if next.exists() {
            next = crate::actions::next_export_path(&next);
        }
        let job = SaveJob {
            request_id: EventId::new(),
            source: save::SaveSource::Text(text),
            mode: "message".into(),
            kind: None,
            prompt: prior.question,
            cwd: path.parent()?.to_path_buf(),
            explicit: Some(next),
            meta: Default::default(),
        };
        self.now_what.retry_save = Some((id, job.clone()));
        self.now_what.saving = true;
        self.rebuild_now_what();
        Some((id, job))
    }
    pub fn finish_now_what_save(&mut self, id: ContestId, saved: Result<SavedResult, String>) {
        let nancy_finished = self
            .session
            .contests
            .get(&id)
            .and_then(|view| match &view.state {
                Some(ContestState::NegativeNancy(state)) => state.finished.clone(),
                _ => None,
            });
        let visible = self.now_what.menu.is_some();
        let guided_screen = self.guided.screen.clone();
        self.now_what.saving = false;
        if let Some(result) = &mut self.now_what.result
            && result.id == id
        {
            match saved {
                Ok(saved) => {
                    self.now_what.retry_save = None;
                    if result.root.is_none() {
                        result.root = Some(saved.path.clone());
                    }
                    let attack_result = (result.kind == ContestKind::BlowItUp
                        || result.kind.as_str() == "negative_nancy")
                        && !matches!(result.action, Some(Action::Ask | Action::Patch));
                    if attack_result {
                        result.findings = None;
                    }
                    if attack_result
                        && (matches!(result.kind, ContestKind::BlowItUp)
                            && self.session.contests.get(&id).is_some_and(|v| {
                                v.artifacts.values().any(|a| {
                                    a.body
                                        .as_ref()
                                        .and_then(|b| {
                                            serde_json::from_value::<blow_it_up::BlowItUpReport>(
                                                b.clone(),
                                            )
                                            .ok()
                                        })
                                        .is_some_and(|r| !r.findings.is_empty())
                                })
                            }))
                    {
                        result.findings = Some(saved.markdown.clone());
                    }
                    if attack_result && let Some(finished) = nancy_finished {
                        result.plan = Some(finished.revised_plan);
                        result.findings = (!finished.surviving_reasons.is_empty()).then(|| {
                            serde_json::to_string_pretty(&finished.surviving_reasons)
                                .expect("serializable Nancy findings")
                        });
                    }
                    self.now_what.saved.insert(id, saved.clone());
                    result.saved = Some(saved);
                    result.error = None;
                    let new_plan = !attack_result && result.action != Some(Action::Ask);
                    if result.plan.is_none() || new_plan {
                        result.plan = result.saved.as_ref().map(|s| s.markdown.clone());
                    }
                    if new_plan {
                        result.findings = None;
                    }
                }
                Err(message) => result.error = Some(message),
            }
        }
        self.rebuild_now_what();
        if !visible {
            self.now_what.menu = None;
            self.guided.screen = guided_screen;
        }
    }
    pub fn rebuild_now_what(&mut self) {
        let Some(result) = self.now_what.result.as_ref() else {
            return;
        };
        let good = matches!(
            result.status,
            LifecycleStatus::Complete
                | LifecycleStatus::CompleteWithOpenItems
                | LifecycleStatus::Unjudged
        );
        let headline = if good && result.action == Some(Action::Patch) {
            "Champion patched the plan".into()
        } else if good && result.action == Some(Action::Ask) {
            "Champion reply complete".into()
        } else if !good && matches!(result.action, Some(Action::Ask | Action::Patch)) {
            format!(
                "Champion {} · {}",
                if result.action == Some(Action::Ask) {
                    "reply"
                } else {
                    "revision"
                },
                result.status.label()
            )
        } else {
            match (result.kind, result.champion.as_deref(), good) {
                (ContestKind::Tournament, Some(n), true) => {
                    format!("🏆 Congratulations! {n} is your champion.")
                }
                (ContestKind::Debate, Some(n), true) => {
                    format!("🏆 Debate complete! {n} is your winner.")
                }
                (_, _, _) => format!(
                    "{} · {}",
                    squad_protocol::human::label(&result.kind),
                    result.status.label()
                ),
            }
        };
        let save_line = if self.now_what.saving {
            "Saving result…".into()
        } else if let Some(saved) = &result.saved {
            format!(
                "Saved to {}",
                saved.path.file_name().unwrap_or_default().to_string_lossy()
            )
        } else if result.can_save {
            "No saved result yet · [s] save · [q] leave".into()
        } else {
            "No result produced · retry, change models or leave".into()
        };
        let mut title = vec![headline, save_line];
        if !good
            && let Some(state) = self
                .session
                .contests
                .get(&result.id)
                .and_then(|v| v.state.as_ref())
            && let Some(lines) = crate::widgets::contest_status::terminal_lines(state)
        {
            title.extend(lines.into_iter().skip(1));
            if !self.input.text().is_empty() {
                let draft = self
                    .input
                    .text()
                    .lines()
                    .next()
                    .unwrap_or_default()
                    .chars()
                    .take(60)
                    .collect::<String>();
                title.push(format!("> {draft}"));
            }
        }
        title.push("Now what?".into());
        if let Some(error) = &result.error {
            let first = error.lines().next().unwrap_or(error);
            let mut summary = first.chars().take(120).collect::<String>();
            if first.chars().count() > 120 {
                summary.push('…');
            }
            title.push(summary);
        }
        let mut options = vec![];
        let bytes = result.saved.as_ref().map_or(0, |s| s.markdown.len());
        let price = |a| Some(price_preview(self, a, bytes));
        if good && result.saved.is_some() {
            options.push(row(
                'b',
                "Blow it up 💣",
                "Everyone attacks the plan; keep the holes that survive",
                price(Action::BlowUp),
                Action::BlowUp,
            ));
            if parser::Verb::from_name("negative_nancy").is_some() {
                options.push(row(
                    'n',
                    "Negative Nancy",
                    "3 attack rounds, revise, then 3 more",
                    price(Action::Nancy),
                    Action::Nancy,
                ));
            }
            if result.findings.is_some() && result.champion.is_some() {
                options.push(row(
                    'p',
                    "Patch the holes",
                    "Champion rewrites the plan against the findings",
                    price(Action::Patch),
                    Action::Patch,
                ));
            }
            if squad_protocol::forge::ENABLED {
                options.push(row(
                    'f',
                    "Forge it",
                    "Merge the best of every entry into one plan",
                    price(Action::Forge),
                    Action::Forge,
                ));
            }
            if squad_protocol::bass_ackwards_prd::ENABLED {
                options.push(row(
                    'd',
                    "Turn it into a PRD",
                    "Work backwards from the plan to a build spec",
                    price(Action::Prd),
                    Action::Prd,
                ));
            }
        }
        let retry = if !good {
            result
                .action
                .filter(|a| matches!(a, Action::Ask | Action::Patch))
                .unwrap_or(Action::Rematch)
        } else {
            Action::Rematch
        };
        options.push(row(
            'r',
            if good { "Rematch" } else { "Retry" },
            "Same prompt, same models, run it again",
            price(retry),
            retry,
        ));
        if !good {
            options.push(row(
                'm',
                "Change models",
                "Open the model picker",
                None,
                Action::Models,
            ));
        }
        if good && result.saved.is_some() && result.champion.is_some() {
            options.push(row(
                'a',
                "Ask the champion",
                "One-on-one chat about the plan",
                price(Action::Ask),
                Action::Ask,
            ));
        }
        if result.can_save
            && (result.error.is_some() || (!good && result.saved.is_some()))
            && !self.now_what.saving
        {
            options.push(row(
                's',
                "Save what exists",
                "Retry saving the result to disk",
                None,
                Action::Save,
            ));
        }
        options.push(row(
            'q',
            if good && result.action == Some(Action::Patch) {
                "I'm leaving with my patched plan"
            } else if good && result.action == Some(Action::Ask) {
                "I'm leaving with my champion's reply"
            } else if good && matches!(result.kind, ContestKind::Tournament | ContestKind::Debate) {
                "I'm leaving with my winner as is"
            } else if good
                && (result.kind == ContestKind::BlowItUp
                    || result.kind.as_str() == "negative_nancy")
            {
                "I'm leaving with my findings as is"
            } else if good {
                "I'm leaving with my result as is"
            } else {
                "Leave with what exists"
            },
            "",
            None,
            Action::Leave,
        ));
        options.retain(|o| {
            matches!(o.action, Action::Leave | Action::Models | Action::Save)
                || followup_request(result, o.action, &self.session.snapshot.context).is_ok()
        });
        let exit = options.len() - 1;
        let mut menu = Menu::new(title, options, exit);
        menu.hint="↑/↓ j/k · number/letter · Enter · Esc leave\n$ / @ / F1 / palette: normal prompt; result kept".into();
        self.guided.screen = None;
        self.now_what.menu = Some(menu);
        self.dirty = true;
    }
    pub fn now_what_event(&mut self, event: &Event) -> bool {
        if self.now_what.menu.is_none() {
            return false;
        }
        let Event::Key(key) = event else {
            if matches!(event, Event::Paste(_)) {
                self.now_what.menu = None;
            }
            return false;
        };
        if key.kind == KeyEventKind::Release {
            return true;
        }
        if matches!(key.code, KeyCode::Char('$' | '@' | '/') | KeyCode::F(1))
            || !key.modifiers.is_empty()
        {
            self.now_what.menu = None;
            self.now_what.confirmation = None;
            self.focus_input = true;
            self.dirty = true;
            return false;
        }
        match self.now_what.menu.as_mut().unwrap().key(*key) {
            Choice::Pending => {
                self.dirty = true;
                true
            }
            Choice::Prompt => {
                self.now_what.menu = None;
                self.focus_input = true;
                false
            }
            Choice::Selected(action) => {
                self.choose_now_what(action);
                true
            }
        }
    }
    fn choose_now_what(&mut self, action: Action) {
        if action == Action::Back {
            self.now_what.confirmation = None;
            self.rebuild_now_what();
            return;
        }
        if action == Action::Leave {
            self.focus_input = true;
            self.now_what.menu = None;
            self.now_what.confirmation = None;
            if self.guided_menus_enabled() {
                self.now_what.return_to_start = true;
                self.open_start_menu();
                if self.guided.screen.is_none() {
                    self.notice = Some(
                        "> Wait: returning to start when the room is idle · $ prompt · Ctrl+C exit"
                            .into(),
                    );
                }
            } else {
                self.focus_input = true;
            }
            self.track_completed_contests();
            self.dirty = true;
            return;
        }
        if action == Action::Models {
            self.picker_requested = true;
            self.quit = true;
            return;
        }
        if action == Action::Save {
            if self.now_what.retry_save.is_some() {
                self.now_what.retry_save_requested = true;
                self.dirty = true;
            } else {
                self.notice =
                    Some("Result already saved · choose another step or Esc leave".into());
                self.dirty = true;
            }
            return;
        }
        if self.now_what.saving {
            self.notice = Some("Saving result… · Esc leave · $ normal prompt".into());
            return;
        }
        if !self.free_room() && self.now_what.confirmation != Some(action) {
            let estimate = price_preview(
                self,
                action,
                self.now_what
                    .result
                    .as_ref()
                    .and_then(|r| r.saved.as_ref())
                    .map_or(0, |s| s.markdown.len()),
            );
            self.now_what.confirmation = Some(action);
            self.now_what.menu = Some(Menu::new(
                vec![
                    format!("Follow-up estimate: {estimate}"),
                    "Normal budget admission still applies.".into(),
                ],
                vec![
                    row(
                        'y',
                        "Continue to admission",
                        "",
                        Some(estimate.clone()),
                        action,
                    ),
                    row('q', "Back to my result", "", None, Action::Back),
                ],
                1,
            ));
            self.now_what.menu.as_mut().unwrap().options[0].compact_label =
                Some("Continue to admission".into());
            self.dirty = true;
            return;
        }
        let result = self.now_what.result.as_ref().unwrap().clone();
        match followup_request(&result, action, &self.session.snapshot.context) {
            Ok(request) => {
                if let Request::FreshMessage {
                    input,
                    parsed: ParsedInput::Message { .. },
                } = &request
                {
                    self.now_what.pending_reply = Some((
                        input.message_id,
                        input.message_id.to_string().parse().expect("same UUID"),
                    ));
                }
                self.now_what.lineage = Some((result, action));
                self.now_what.menu = None;
                self.now_what.confirmation = None;
                self.queue(request);
            }
            Err(message) => {
                self.now_what.result.as_mut().unwrap().error = Some(message);
                self.now_what.confirmation = None;
                self.rebuild_now_what();
            }
        }
    }
}
/// Only the original question and saved bytes enter a new mode, never room history.
pub fn followup_request(
    result: &ResultPlan,
    action: Action,
    context: &parser::ParseContext,
) -> Result<Request, String> {
    let content = result
        .saved
        .as_ref()
        .map(|s| s.markdown.as_str())
        .or(result.plan.as_deref())
        .unwrap_or("");
    let content = if matches!(action, Action::Patch | Action::Nancy) {
        result.plan.as_deref().unwrap_or(content)
    } else {
        content
    };
    let material = literal(&format!(
        "Original question:\n{}\n\nSaved result:\n{}",
        result.question, content
    ));
    let members = result
        .members
        .iter()
        .map(|n| format!("@{n}"))
        .collect::<Vec<_>>()
        .join(" ");
    let command = match action {
        Action::BlowUp => format!("@all $blow_it_up {material}"),
        Action::Nancy => format!("@all $negative_nancy {material} --rounds 3"),
        Action::Forge => format!("@all $forge {material}"),
        Action::Prd => format!("@all $bass_ackwards_prd {material}"),
        Action::Rematch
            if result.kind != ContestKind::Debate && result.rematch_command.is_some() =>
        {
            result.rematch_command.clone().unwrap()
        }
        Action::Rematch => {
            let selector = if result.kind == ContestKind::Debate {
                format!(
                    "@all {}",
                    context
                        .roster
                        .iter()
                        .filter(|n| !result.members.contains(&n.to_string()))
                        .map(|n| format!("-{n}"))
                        .collect::<Vec<_>>()
                        .join(" ")
                )
            } else {
                members
            };
            format!(
                "{selector} ${} {}",
                result.kind.as_str(),
                literal(&result.rematch_prompt)
            )
        }
        Action::Ask | Action::Patch => format!(
            "@{} {}\n{material}{}",
            result
                .champion
                .as_deref()
                .ok_or("No champion is available")?,
            if action == Action::Patch {
                "Rewrite the plan to fix these findings."
            } else {
                "Discuss this plan with me. Explain the next useful step."
            },
            result
                .findings
                .as_ref()
                .filter(|_| action == Action::Patch)
                .map(|f| format!("\n\nFindings:\n{}", literal(f)))
                .unwrap_or_default()
        ),
        _ => return Err("Choose a follow-up or leave".into()),
    };
    let request =
        crate::validation::request(&command, &Default::default(), context, EventId::new())
            .map_err(|e| e.message)?;
    if let Request::UserMessage { input, parsed, .. } = request {
        return Ok(Request::FreshMessage { input, parsed });
    }
    Ok(request)
}

/// Escape command syntax in pasted Markdown. The parser restores the exact bytes.
pub fn literal(text: &str) -> String {
    text.chars()
        .flat_map(|c| {
            if matches!(c, '\\' | '`' | '@' | '$') {
                vec!['\\', c]
            } else {
                vec![c]
            }
        })
        .collect()
}
