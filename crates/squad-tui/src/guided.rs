//! Guided startup is a presentation layer over the ordinary composer and admission path.
use crate::help::bindings::{self, Action};
use crate::{app::App, widgets::input::EditorAction};
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{Clear, Paragraph, Widget, Wrap},
};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

pub const COMPACT: &str = "[p]lan  [b]reak  [c]hat  ·  Type $ to choose a mode";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Door {
    Build,
    Break,
}
impl Door {
    pub fn label(self) -> &'static str {
        match self {
            Self::Build => "Build a plan",
            Self::Break => "Break something",
        }
    }
}
/// Census creates/refines plans; Trace investigates supplied material.
pub fn door(token: &str) -> Door {
    match token.trim_start_matches('$') {
        "tournament" | "forge" | "debate" | "decide" | "forecast" | "bass_ackwards_prd"
        | "negotiate" | "rank" | "survey" | "census" => Door::Build,
        _ => Door::Break,
    }
}
pub fn modes(d: Door) -> Vec<(&'static str, &'static str)> {
    crate::typeahead::MODES
        .iter()
        .copied()
        .filter(|(m, _)| *m != "$why_it_fails" && door(m) == d && crate::typeahead::enabled(m))
        .collect()
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Screen {
    Start,
    Modes(Door),
    Input(Door, String),
    Participants(Door, String, String),
    Offer,
}
#[derive(Debug)]
pub struct Guidance {
    pub screen: Option<Screen>,
    pub selected: usize,
    selections: [usize; 3],
    explicit_start: bool,
    initial_admission: Option<(squad_protocol::EventId, squad_protocol::ContestKind)>,
    /// Typed cause for the current material notice; notice text is presentation.
    pub failure_cause: Option<squad_protocol::PublicCause>,
    pub enabled: bool,
    saved_enabled: bool,
    pub answered_offer: bool,
    pub completed: BTreeSet<String>,
    pub admission_origin: Option<(Door, String, String, String)>,
    path: Option<PathBuf>,
}
impl Default for Guidance {
    fn default() -> Self {
        Self {
            screen: None,
            selected: 0,
            selections: [0; 3],
            explicit_start: false,
            initial_admission: None,
            failure_cause: None,
            enabled: true,
            saved_enabled: true,
            answered_offer: false,
            completed: BTreeSet::new(),
            admission_origin: None,
            path: None,
        }
    }
}
impl Guidance {
    pub fn load(path: PathBuf, override_enabled: Option<bool>) -> Result<Self, String> {
        let mut out = Self {
            path: Some(path.clone()),
            ..Self::default()
        };
        match std::fs::read(&path) {
            Ok(bytes) => {
                let value: serde_json::Value = serde_json::from_slice(&bytes).map_err(|_| {
                    "Cannot read menu preferences. Ctrl+G retries saving; Ctrl+C exits.".to_owned()
                })?;
                out.enabled = value["guided"].as_bool().unwrap_or(true);
                out.saved_enabled = out.enabled;
                out.answered_offer = value["expertOfferAnswered"].as_bool().unwrap_or(false);
                if let Some(ids) = value["completedContests"].as_array() {
                    out.completed
                        .extend(ids.iter().filter_map(|v| v.as_str().map(str::to_owned)));
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(_) => {
                return Err(
                    "Cannot read menu preferences. Ctrl+G retries saving; Ctrl+C exits.".into(),
                );
            }
        }
        if let Some(enabled) = override_enabled {
            out.enabled = enabled;
        }
        Ok(out)
    }
    fn save(&self) -> std::io::Result<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let bytes = serde_json::to_vec_pretty(
            &serde_json::json!({"guided":self.saved_enabled,"expertOfferAnswered":self.answered_offer,"completedContests":self.completed}),
        )?;
        squad_store::document::write_private(path, &bytes, true)
    }
}
impl App {
    pub(crate) fn track_guided_initial_admission(&mut self, request: &squad_protocol::Request) {
        use squad_protocol::{ContestKind, ParsedInput, Request};
        self.guided.initial_admission = None;
        let Some((_, mode, _, _)) = &self.guided.admission_origin else {
            return;
        };
        let Ok(origin_kind) =
            serde_json::from_value::<ContestKind>(serde_json::json!(mode.trim_start_matches('$')))
        else {
            return;
        };
        let (Request::UserMessage { parsed, .. }
        | Request::FreshMessage { parsed, .. }
        | Request::QuestionStart { parsed, .. }) = request
        else {
            return;
        };
        let kind = match parsed {
            ParsedInput::Tune { .. } => ContestKind::Tune,
            ParsedInput::BassAckwardsPrd { .. } => ContestKind::BassAckwardsPrd,
            ParsedInput::Forge { .. } => ContestKind::Forge,
            ParsedInput::Forecast { .. } => ContestKind::Forecast,
            ParsedInput::Decide { .. } => ContestKind::Decide,
            ParsedInput::Negotiate { .. } => ContestKind::Negotiate,
            ParsedInput::BlowItUp { .. } => ContestKind::BlowItUp,
            ParsedInput::NegativeNancy { .. } => ContestKind::NegativeNancy,
            ParsedInput::Readback { .. } => ContestKind::Readback,
            ParsedInput::Debugging { .. } => ContestKind::Debugging,
            ParsedInput::Trace { .. } => ContestKind::Trace,
            ParsedInput::Rank { .. } => ContestKind::Rank,
            ParsedInput::Debate { .. } => ContestKind::Debate,
            ParsedInput::QuestionFirst { mode, .. } => match mode {
                squad_protocol::parser::QuestionFirstMode::Debate => ContestKind::Debate,
                squad_protocol::parser::QuestionFirstMode::Grill => ContestKind::Grill,
            },
            ParsedInput::Tournament { .. } => ContestKind::Tournament,
            ParsedInput::Grill { .. } => ContestKind::Grill,
            ParsedInput::Census { .. } => ContestKind::Census,
            ParsedInput::Crosscheck { .. } => ContestKind::Crosscheck,
            ParsedInput::Survey { .. } => ContestKind::Survey,
            ParsedInput::Probe { .. } => ContestKind::Probe,
            _ => return,
        };
        if kind == origin_kind {
            self.guided.initial_admission = Some((squad_core::router::request_id(request), kind));
        }
    }
    pub(crate) fn acknowledge_guided_initial_admission(
        &mut self,
        result: &squad_protocol::RequestResult,
    ) -> bool {
        use squad_protocol::{ContestKind, PendingPreflight, RequestResult};
        let (RequestResult::PendingConfirmation { request_id, .. }
        | RequestResult::Accepted { request_id, .. }
        | RequestResult::Rejected { request_id, .. }) = result
        else {
            return false;
        };
        let Some((expected_id, expected_kind)) = self.guided.initial_admission else {
            return false;
        };
        if *request_id != expected_id {
            return false;
        }
        self.guided.initial_admission = None;
        let RequestResult::PendingConfirmation { preflight, .. } = result else {
            return false;
        };
        let kind = match preflight {
            PendingPreflight::Question(_) => return false,
            PendingPreflight::Debate(_) => ContestKind::Debate,
            PendingPreflight::Contest(plan) => plan.kind,
        };
        expected_kind == kind
    }
    pub(crate) fn compact_start_menu(&self) -> bool {
        !self.guided.enabled
            || (!self.guided.explicit_start
                && self
                    .session
                    .restored_messages
                    .is_some_and(|count| count > 0))
    }
    pub fn guided_menus_enabled(&self) -> bool {
        self.guided.enabled
    }
    pub fn configure_guidance(&mut self, data_dir: &Path, override_enabled: Option<bool>) {
        self.configure_plan_chains(data_dir);
        // Interactive config points at <data>/sessions/<UUID>, while preferences
        // belong to the shared data root so new sessions inherit them.
        let root = data_dir
            .parent()
            .filter(|p| p.file_name().is_some_and(|n| n == "sessions"))
            .filter(|_| {
                data_dir
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.parse::<squad_protocol::EventId>().is_ok())
            })
            .and_then(Path::parent)
            .unwrap_or(data_dir);
        match Guidance::load(root.join("menu-preferences.json"), override_enabled) {
            Ok(guided) => self.guided = guided,
            Err(message) => {
                if let Some(enabled) = override_enabled {
                    self.guided.enabled = enabled;
                }
                self.guided.path = Some(root.join("menu-preferences.json"));
                self.notice = Some(message);
            }
        }
    }
    fn save_guidance(&mut self) -> bool {
        if self.guided.save().is_err() {
            self.notice =
                Some("Menu preference was not saved. Ctrl+G retries; Ctrl+C exits.".into());
            return false;
        }
        true
    }
    pub fn toggle_guidance(&mut self) {
        self.guided.enabled = !self.guided.enabled;
        self.guided.saved_enabled = self.guided.enabled;
        if self.guided.screen == Some(Screen::Offer) {
            self.guided.answered_offer = true;
            self.guided.screen = None;
        }
        let saved = self.save_guidance();
        if saved {
            self.notice = Some(
                if self.guided.enabled {
                    "Guided menus on · Ctrl+G switches to expert"
                } else {
                    "Expert mode on · Ctrl+G restores guidance"
                }
                .into(),
            );
        }
        self.dirty = true;
    }
    pub fn open_start_menu(&mut self) {
        if self.now_what.menu.is_none()
            && self.session.snapshot.context.pending_human.is_none()
            && self.session.snapshot.context.pending_pick.is_none()
            && self.cost_review().is_none()
            && !self.session.active_contest()
            && self.replies_in_progress() == 0
            && self
                .session
                .snapshot
                .participants
                .iter()
                .all(|p| p.queue_depth == 0)
            && (self.input.text().is_empty() || self.now_what.return_to_start)
        {
            // Returning from a completed result is an explicit guided choice,
            // even when a model-recovery restart restored this room's history.
            self.guided.explicit_start |= self.now_what.return_to_start;
            self.guided.screen = Some(Screen::Start);
            self.guided.selected = 0;
            self.now_what.return_to_start = false;
            if self
                .notice
                .as_deref()
                .is_some_and(|n| n.starts_with("> Wait: returning to start"))
            {
                self.notice = None;
            }
        }
    }
    pub fn track_completed_contests(&mut self) {
        if self.now_what.return_to_start && self.guided.enabled {
            self.open_start_menu();
        }
        let mut changed = false;
        for (id, view) in &self.session.contests {
            if view.outcome() == Some(crate::widgets::contest_status::RunOutcome::Complete) {
                changed |= self.guided.completed.insert(id.to_string());
            }
        }
        if changed {
            self.save_guidance();
        }
        if self.session.active_contest()
            || self.cost_review().is_some()
            || self.replies_in_progress() > 0
            || self
                .session
                .snapshot
                .participants
                .iter()
                .any(|p| p.queue_depth > 0)
        {
            self.guided.screen = None;
        }
        if self.now_what.menu.is_none()
            && self.guided.screen != Some(Screen::Offer)
            && !self.now_what.saving
            && self.guided.enabled
            && !self.guided.answered_offer
            && self.guided.completed.len() >= 3
            && !self.session.active_contest()
            && self.replies_in_progress() == 0
            && self
                .session
                .snapshot
                .participants
                .iter()
                .all(|p| p.queue_depth == 0)
            && self.cost_review().is_none()
            && self.session.snapshot.context.pending_human.is_none()
            && self.input.text().is_empty()
        {
            self.guided.screen = Some(Screen::Offer);
            self.guided.selected = 1;
            self.dirty = true;
        }
    }
    fn menu_screen(&mut self, screen: Option<Screen>) {
        let slot = |screen: &Option<Screen>| match screen {
            Some(Screen::Start) => Some(0),
            Some(Screen::Modes(Door::Build)) => Some(1),
            Some(Screen::Modes(Door::Break)) => Some(2),
            _ => None,
        };
        if let Some(i) = slot(&self.guided.screen) {
            self.guided.selections[i] = self.guided.selected;
        }
        self.guided.selected = slot(&screen).map_or(0, |i| self.guided.selections[i]);
        if matches!(&screen, Some(Screen::Input(..) | Screen::Participants(..))) {
            self.focus_input = true;
        }
        self.guided.screen = screen;
        self.completion_open = false;
    }
    pub fn return_to_guided_admission(&mut self, edit: bool) -> bool {
        let Some((door, mode, material, _)) = self.guided.admission_origin.take() else {
            return false;
        };
        self.input.save_for_replacement();
        let _ = self.input.apply(EditorAction::Insert(material));
        self.submitted_draft = None;
        self.session.dismiss_error();
        self.focus_input = true;
        self.menu_screen(Some(if edit {
            Screen::Input(door, mode)
        } else {
            Screen::Modes(door)
        }));
        self.notice = Some(
            "Your material is kept. Choose a mode or edit it; Esc goes back · Ctrl+C exits.".into(),
        );
        true
    }
    fn menu_back(&mut self) {
        let previous = match self.guided.screen.clone() {
            Some(Screen::Modes(_)) => Some(Screen::Start),
            Some(Screen::Input(d, _)) => Some(Screen::Modes(d)),
            Some(Screen::Participants(d, m, input)) => {
                self.input.save_for_replacement();
                let _ = self.input.apply(EditorAction::Insert(input));
                Some(Screen::Input(d, m))
            }
            _ => None,
        };
        self.menu_screen(previous);
    }
    pub(crate) fn guided_event(&mut self, event: &Event) -> bool {
        let Some(screen) = self.guided.screen.clone() else {
            return false;
        };
        if self.read_only_surface() || self.search_open || self.export_path.is_some() {
            return false;
        }

        if let Event::Paste(text) = event {
            if matches!(screen, Screen::Input(..) | Screen::Participants(..)) {
                let _ = self.input.apply(EditorAction::Paste(text.clone()));
                self.refresh_preview();
                return true;
            }
            self.menu_screen(None);
            return false;
        }
        let Event::Key(key) = event else { return false };
        if key.kind != KeyEventKind::Press {
            return false;
        }
        if bindings::matches(key, Action::Focus) {
            self.menu_screen(None);
            return false;
        }
        if matches!(key.code, KeyCode::F(_))
            || bindings::matches(key, Action::Palette)
            || bindings::matches(key, Action::Search)
        {
            return false;
        }
        if matches!(key.code, bindings::COMMAND_PREFIX | bindings::MEMBER_PREFIX)
            || (key.code == bindings::FILTER_PREFIX && self.input.text().is_empty())
        {
            self.menu_screen(None);
            return false;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            return false;
        }
        if key.code == bindings::TRANSCRIPT_QUIT && matches!(screen, Screen::Start) {
            self.request_quit();
            return true;
        }
        if bindings::matches(key, Action::Escape)
            || (key.code == bindings::QUIT_LETTER && screen == Screen::Offer)
        {
            if screen == Screen::Offer {
                self.guided.answered_offer = true;
                self.save_guidance();
            }
            self.menu_back();
            if screen == Screen::Offer && self.guided.enabled {
                self.open_start_menu();
            }
            return true;
        }
        // Startup and result menus share number/letter/arrow dispatch.
        let mut choice = (bindings::matches(key, Action::Enter)).then_some(self.guided.selected);
        if let Some(mut menu) = decision_menu(&screen) {
            menu.selected = self.guided.selected;
            if matches!(screen, Screen::Modes(_)) && key.code == bindings::BACK_NUMBER {
                choice = Some(menu.exit);
            } else {
                choice = match menu.key(*key) {
                    crate::widgets::menu::Choice::Selected(action) => Some(action),
                    crate::widgets::menu::Choice::Pending => None,
                    crate::widgets::menu::Choice::Prompt => {
                        self.menu_screen(None);
                        return false;
                    }
                };
            }
            self.guided.selected = menu.selected;
        }
        match screen {
            Screen::Start => {
                if let Some(i) = choice {
                    self.menu_screen(match i {
                        0 => Some(Screen::Modes(Door::Build)),
                        1 => Some(Screen::Modes(Door::Break)),
                        _ => None,
                    });
                }
                true
            }
            Screen::Modes(d) => {
                if let Some(i) = choice {
                    let list = modes(d);
                    if let Some((m, _)) = list.get(i) {
                        self.menu_screen(Some(Screen::Input(d, (*m).into())));
                    } else if i == list.len() {
                        self.menu_back();
                    }
                }
                true
            }
            Screen::Input(d, m) if choice.is_some() => {
                let raw = self.input.text().trim().to_owned();
                let material = if let Some(path) = raw.strip_prefix("file:") {
                    let path = Path::new(path.trim());
                    if path
                        .file_name()
                        .is_some_and(|n| n.to_string_lossy().starts_with(".env"))
                    {
                        Err(squad_protocol::Text::diagnostic(format!(
                            "Choose a plan file, not an environment file.\n{}",
                            squad_protocol::public_failure::NO_MODEL_CHARGE
                        ))
                        .with_public_cause(
                            squad_protocol::PublicCause::source(
                                "Choose a plan file, not an environment file.",
                            ),
                        ))
                    } else {
                        read_material(path)
                    }
                } else {
                    Ok(raw)
                };
                match material {
                    Ok(input) if !input.is_empty() => {
                        self.guided.failure_cause = None;
                        self.input.save_for_replacement();
                        self.notice = None;
                        self.menu_screen(Some(Screen::Participants(d, m, input)));
                    }
                    Ok(_) => self.notice = Some("Enter a question or plan; Esc goes back.".into()),
                    Err(message) => {
                        self.guided.failure_cause = message.public_cause().cloned();
                        self.notice = Some(format!(
                            "{message} Edit the path or paste text; Esc goes back."
                        ))
                    }
                }
                true
            }
            Screen::Participants(d, m, input) if choice.is_some() => {
                if matches!(m.as_str(), "$probe" | "$negotiate")
                    && self.session.snapshot.context.roster.len() < 4
                {
                    self.input.save_for_replacement();
                    let _ = self
                        .input
                        .apply(EditorAction::Insert(format!("@all {m}\n{input}")));
                    self.guided.admission_origin =
                        Some((d, m.clone(), input.clone(), "@all".into()));
                    self.request_model_picker();
                    return true;
                }
                let selection_input = self.input.text().to_owned();
                let selection_editor = self.input.clone();
                let recipients = if self.input.text().trim().is_empty() {
                    if m == "$tournament" {
                        String::new()
                    } else {
                        "@all".into()
                    }
                } else {
                    self.input
                        .text()
                        .split(|c: char| c.is_whitespace() || c == ',')
                        .filter(|n| !n.is_empty())
                        .map(|n| {
                            let nick = n
                                .parse::<usize>()
                                .ok()
                                .and_then(|i| i.checked_sub(1))
                                .and_then(|i| self.session.snapshot.context.roster.get(i))
                                .map(ToString::to_string)
                                .unwrap_or_else(|| n.trim_start_matches('@').to_owned());
                            format!("@{nick}")
                        })
                        .collect::<Vec<_>>()
                        .join(" ")
                };
                if recipients.split_whitespace().any(|n| {
                    !n.starts_with('@')
                        || !self
                            .session
                            .snapshot
                            .context
                            .roster
                            .iter()
                            .any(|r| format!("@{r}") == n)
                            && n != "@all"
                }) {
                    self.notice = Some("Use all, listed numbers or names; Esc goes back.".into());
                    return true;
                }
                self.input.save_for_replacement();
                // Use the same structural lexer/parser as typed and headless input.
                // Wrapping material here hides documented -- boundaries from it.
                let command = if recipients.is_empty() {
                    format!("{m}\n{input}")
                } else {
                    format!("{recipients} {m}\n{input}")
                };
                let _ = self.input.apply(EditorAction::Insert(command));
                self.refresh_preview();
                if let Err(error) = &self.preview {
                    self.notice = Some(format!(
                        "{} Choose other participants; Esc edits material; $ opens commands.",
                        error.message
                    ));
                    self.input.save_for_replacement();
                    let _ = self
                        .input
                        .apply(EditorAction::Insert(selection_input.clone()));
                    self.menu_screen(Some(Screen::Participants(d, m, input)));
                    return true;
                }
                if !self.begin_plan_chain() {
                    self.input.save_for_replacement();
                    let _ = self
                        .input
                        .apply(EditorAction::Insert(selection_input.clone()));
                    return true;
                }
                self.guided.admission_origin = Some((d, m.clone(), input.clone(), recipients));
                self.submitted_editor = Some(selection_editor);
                self.menu_screen(None);
                self.submit();
                true
            }
            Screen::Offer => {
                if let Some(i) = choice {
                    self.guided.answered_offer = true;
                    if i == 0 {
                        self.guided.enabled = false;
                        self.guided.saved_enabled = false;
                    }
                    self.save_guidance();
                    self.menu_screen(None);
                    if self.guided.enabled {
                        self.open_start_menu();
                    }
                }
                true
            }
            _ => false,
        }
    }
}
fn read_material(path: &Path) -> Result<String, squad_protocol::Text> {
    read_material_inner(path).map_err(|message| {
        let cause = squad_protocol::PublicCause::source(message);
        let message = if message.contains("Recommended:") { message.to_owned() } else { format!("{message}\nRecommended: choose a readable UTF-8 plan file of at most 64 KiB.\nAlternative: paste a shorter plan. Esc: cancel; keep the draft.") };
        squad_protocol::Text::diagnostic(format!(
            "{message}\n{}",
            squad_protocol::public_failure::NO_MODEL_CHARGE
        )).with_public_cause(cause)
    })
}
fn read_material_inner(path: &Path) -> Result<String, &'static str> {
    use std::io::Read;
    if !std::fs::metadata(path)
        .map_err(|error| match error.kind() {
            std::io::ErrorKind::NotFound => "The plan file does not exist.",
            std::io::ErrorKind::PermissionDenied => {
                "File permissions prevent inspecting the plan file."
            }
            _ => "The plan file could not be inspected.",
        })?
        .is_file()
    {
        return Err(
            "Choose a regular plan file.\nRecommended: choose a readable regular UTF-8 plan file of at most 64 KiB.\nAlternative: paste a shorter plan. Esc: cancel; keep the draft.",
        );
    }
    let file = std::fs::File::open(path).map_err(|_| "Cannot open that plan file.\nRecommended: choose a readable regular UTF-8 plan file of at most 64 KiB.\nAlternative: paste a shorter plan. Esc: cancel; keep the draft.")?;
    let mut text = String::new();
    file.take(65_537)
        .read_to_string(&mut text)
        .map_err(|_| "Cannot read UTF-8 plan text.\nRecommended: choose a readable regular UTF-8 plan file of at most 64 KiB.\nAlternative: paste a shorter plan. Esc: cancel; keep the draft.")?;
    if text.len() > 65_536 {
        return Err(
            "Plan file exceeds 64 KiB; paste a shorter plan.\nRecommended: choose a readable regular UTF-8 plan file of at most 64 KiB.\nAlternative: paste a shorter plan. Esc: cancel; keep the draft.",
        );
    }
    if text.trim().is_empty() {
        return Err(
            "The plan file is empty.\nRecommended: choose a readable regular UTF-8 plan file of at most 64 KiB.\nAlternative: paste a shorter plan. Esc: cancel; keep the draft.",
        );
    }
    Ok(text)
}
fn mode_label(mode: &str) -> String {
    match mode {
        "$bass_ackwards_prd" => "Write the PRD (build spec)".into(),
        "$negative_nancy" => "Negative Nancy".into(),
        "$blow_it_up" => "Blow it up".into(),
        _ => {
            let mut label = mode.trim_start_matches('$').replace('_', " ");
            if let Some(first) = label.get_mut(..1) {
                first.make_ascii_uppercase();
            }
            label
        }
    }
}
pub(crate) fn input_hint(mode: &str) -> &'static str {
    match mode {
        "$trace" => "Question, then a line --, then source text.",
        "$crosscheck" => "Plan to audit, then a line --, then your goal and constraints.",
        "$rank" => "Ranking criterion, then a line --, then one item per line.",
        "$tune" => "Your prompt, then a line --, then the task to test.",
        "$negotiate" => "Your goal, then a line --, then the counterpart's position.",
        "$blow_it_up" => "Paste the plan inside triple backticks, or file:<path>.",
        "$readback" => "Paste the spec to clarify, or file:<path>.",
        "$debug" => "Describe the failure and what you can test.",
        _ => "Enter the question or goal, paste a plan, or file:<path>.",
    }
}
pub fn render(app: &App, area: Rect, buf: &mut Buffer) {
    let Some(screen) = &app.guided.screen else {
        return;
    };
    if let Some(mut menu) = decision_menu(screen) {
        menu.selected = app.guided.selected;
        if *screen == Screen::Start && app.compact_start_menu() {
            let line = Rect::new(area.x, area.y, area.width, 1);
            Clear.render(line, buf);
            Paragraph::new(format!(
                "{}  ·  Type $ to choose a mode · [p] recommended",
                menu.compact()
            ))
            .style(app.theme.focus_label())
            .render(line, buf);
        } else {
            if matches!(screen, Screen::Modes(_)) {
                for option in &mut menu.options {
                    if option.key != 'q' {
                        let Screen::Modes(door) = screen else {
                            unreachable!()
                        };
                        let inventory = modes(*door);
                        let mode = inventory[option.action].0;
                        option.description = format!(
                            "{}\nYou provide: {}\nYou get: {}.\nCost: {}.",
                            option.description,
                            input_hint(mode),
                            mode_output(mode),
                            if app.free_room() {
                                "free with free models"
                            } else {
                                "priced when you start"
                            }
                        );
                    }
                }
            }
            if *screen == Screen::Start {
                for option in &mut menu.options {
                    option.description.push_str(match option.key {
                        'p' => "\nYou provide: a goal or question, then choose models.\nYou get: a plan you can test, improve and save as a PRD.",
                        'b' => "\nYou provide: an existing plan, spec or failure, then choose models.\nYou get: findings and a result you can read, repair and save.",
                        _ => "\nYou provide: a message and the models to answer it.\nYou get: replies in the room.",
                    });
                    option.description.push_str(if app.free_room() {
                        "\nCost: free with free models."
                    } else {
                        "\nCost: priced when you start."
                    });
                }
            }
            let area = Rect::new(
                area.x,
                area.y,
                area.width,
                area.height
                    .min(menu.content_height(area.width.saturating_sub(2)) + 2),
            );
            Clear.render(area, buf);
            let panel = app
                .theme
                .panel_focused("Start here · Ctrl+G: expert/guided");
            let inner = panel.inner(area);
            panel.render(area, buf);
            menu.render(inner, buf, &app.theme, false);
        }
        return;
    }
    let mut lines = Vec::new();
    let (mode, bytes) = match screen {
        Screen::Input(_, mode) => (mode.as_str(), app.input.text().len()),
        Screen::Participants(_, mode, material) => (mode.as_str(), material.len()),
        _ => unreachable!("decision menus rendered above"),
    };
    let price = crate::now_what::mode_price_preview(app, mode, bytes);
    match screen {
        Screen::Input(_, m) => {
            lines.push(format!("{} · {price}", mode_label(m)));
            lines.push(input_hint(m).into());
            lines.push("Type below · Ctrl+J newline".into());
            lines.push("> Enter next (recommended) · Esc back · Ctrl+C exits".into());
        }
        Screen::Participants(_, m, _) => {
            lines.push(format!("Who takes part in {}? · {price}", mode_label(m)));
            if matches!(m.as_str(), "$probe" | "$negotiate")
                && app.session.snapshot.context.roster.len() < 4
            {
                lines.push(
                    "This mode needs four participating models; the judge is separate.".into(),
                );
                lines.push("> Enter: choose a roster (recommended) · Esc back".into());
            } else if m == "$tournament" && app.input.text().trim().is_empty() {
                let available = app.session.snapshot.context.roster.len();
                let take = available.min(squad_protocol::constants::DEFAULT_TOURNAMENT_FIELD_SIZE);
                lines.push(format!(
                    "> Enter: first {take} available (recommended) · or type all, 1 2 or names",
                ));
            } else if app.input.text().trim().is_empty() {
                lines.push(
                    "> Enter: everyone (all) (recommended) · or type numbers: 1 2 or 1,2".into(),
                );
            } else {
                lines.push("> Enter: use entered models (recommended) · Esc back".into());
            }
            lines.push(format!(
                "Available: {}",
                app.session
                    .snapshot
                    .context
                    .roster
                    .iter()
                    .enumerate()
                    .map(|(i, nick)| format!(
                        "[{}] {}",
                        i + 1,
                        crate::now_what::display_member(nick.as_str())
                    ))
                    .collect::<Vec<_>>()
                    .join(" · ")
            ));
            lines.push("Enter starts via normal cost approval · Esc back · Ctrl+C exits".into());
        }
        _ => unreachable!("decision menus rendered above"),
    }
    lines.push(bindings::guided_prompt_hint(true));
    let rect = Rect::new(area.x, area.y, area.width, area.height);
    Clear.render(rect, buf);
    Paragraph::new(lines.join("\n"))
        .style(app.theme.quiet_chrome())
        .block(app.theme.panel_focused("Start here"))
        .wrap(Wrap { trim: false })
        .render(rect, buf);
}

fn mode_summary<'a>(mode: &str, fallback: &'a str) -> &'a str {
    match mode {
        "$tournament" => "Compete to choose the best plan",
        "$forge" => "Merge drafts into one strong result",
        "$debate" => "Compare opposing arguments",
        "$decide" => "Score options against a rubric",
        "$forecast" => "Estimate probability and key risks",
        "$bass_ackwards_prd" => "Work backwards into a build spec",
        "$negotiate" => "Prepare and rehearse a negotiation",
        "$rank" => "Put a list in priority order",
        "$survey" => "Compare independent answers",
        "$census" => "Collect and refine independent plans",
        "$blow_it_up" => "Attack a plan and rank its holes",
        "$negative_nancy" => "Attack, rewrite, then attack again",
        "$grill" => "Cross-examine one model's plan",
        "$debug" => "Narrow a failure with tests you run",
        "$trace" => "Check claims against source text",
        "$probe" => "Investigate evidence and hypotheses",
        "$crosscheck" => "Audit a plan for gaps and risks",
        "$readback" => "Find ambiguity in a specification",
        "$tune" => "Improve a prompt against test cases",
        _ => fallback,
    }
}

fn mode_output(mode: &str) -> &'static str {
    match mode {
        "$tournament" => "a winning plan and the comparison behind it",
        "$forge" => "one merged plan built from the drafts",
        "$debate" => "opposing arguments and a judged conclusion",
        "$decide" => "scored options and a recommended choice",
        "$forecast" => "a probability estimate with risks and assumptions",
        "$bass_ackwards_prd" => "a build specification you can save and read",
        "$negotiate" => "a rehearsed negotiation and proposed agreement",
        "$rank" => "an ordered list with reasons for its priorities",
        "$survey" => "independent answers and a comparison",
        "$census" => "independent plans refined against shared criteria",
        "$blow_it_up" => "ranked findings about holes in the plan",
        "$negative_nancy" => "a revised plan and findings that remain",
        "$grill" => "cross-examination and a revised plan",
        "$debug" => "testable hypotheses and a diagnosis",
        "$trace" => "claims checked against your source text",
        "$probe" => "an evidence-led investigation",
        "$crosscheck" => "gaps and risks checked against your goal",
        "$readback" => "ambiguities and a clearer specification",
        "$tune" => "an improved prompt tested against your task",
        _ => "a saved result to read and continue",
    }
}

fn mode_key(index: usize) -> char {
    "abcdefghilmnoprstuvwxyz".chars().nth(index).unwrap_or('z')
}
fn decision_menu(screen: &Screen) -> Option<crate::widgets::menu::Menu<usize>> {
    use crate::widgets::menu::{Menu, OptionRow};
    let (title, rows, exit, _hint) = match screen {
        Screen::Start => (
            "What are you here to do?".to_owned(),
            vec![
                (
                    'p',
                    "Build a plan".into(),
                    "Compete for the best plan; find risks, fix them, save the PRD".into(),
                    Some("lan".into()),
                ),
                (
                    'b',
                    "Break something".into(),
                    "Test, attack or improve what already exists".into(),
                    Some("reak".into()),
                ),
                (
                    'c',
                    "Just chat".into(),
                    "Open the room".into(),
                    Some("hat".into()),
                ),
            ],
            2,
            "Enter chooses · Esc opens plain chat · q quits · Ctrl+C exits",
        ),
        Screen::Offer => (
            "You seem to know your way around. Switch to expert mode?".to_owned(),
            vec![
                (
                    'y',
                    "Use expert shortcuts".into(),
                    "Menus become one-line shortcuts; Ctrl+G brings guidance back".into(),
                    None,
                ),
                (
                    'n',
                    "Keep guidance".into(),
                    "Keep labelled menus and suggested steps".into(),
                    None,
                ),
                ('d', "don't ask again".into(), String::new(), None),
            ],
            1,
            "Enter chooses · Esc keeps guidance · Ctrl+C exits",
        ),
        Screen::Modes(d) => {
            let mut rows = modes(*d)
                .iter()
                .enumerate()
                .map(|(i, (m, description))| {
                    (
                        mode_key(i),
                        mode_label(m),
                        mode_summary(m, description).to_owned(),
                        None,
                    )
                })
                .collect::<Vec<_>>();
            rows.push(('q', "Back".into(), String::new(), None));
            let exit = rows.len() - 1;
            (
                d.label().to_owned(),
                rows,
                exit,
                "0/[q] Back · Esc back · Enter chooses · Ctrl+C exits",
            )
        }
        _ => return None,
    };
    let mut menu = Menu::new(
        if *screen == Screen::Offer {
            vec![
                title,
                "Menus become one-line shortcuts. Ctrl+G brings guidance back.".into(),
            ]
        } else {
            vec![title]
        },
        rows.into_iter()
            .enumerate()
            .map(
                |(action, (key, label, description, compact_label))| OptionRow {
                    key,
                    label,
                    description,
                    compact_label,
                    price: None,
                    action,
                },
            )
            .collect(),
        exit,
    );
    let recommended = usize::from(*screen == Screen::Offer);
    menu.options[recommended].label.push_str(" (recommended)");
    menu.hint = match screen {
        Screen::Start => "↑/↓ Enter · Esc chat · q/Ctrl+C quit · F1/? help · $/@ normal prompt",
        Screen::Modes(_) => {
            "↑/↓ Enter · 0/[q] Back · Esc · Ctrl+C quit · F1/? help · $/@ normal prompt"
        }
        _ => "↑/↓ Enter · Esc back · Ctrl+C quit · F1/? help · $/@ normal prompt",
    }
    .into();
    Some(menu)
}

#[cfg(test)]
mod advertised_controls {
    use super::*;
    use crossterm::event::KeyEvent;
    use std::time::Duration;

    fn app(screen: Screen) -> App {
        let mut app =
            App::new(crate::fx::TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
        app.guided.screen = Some(screen);
        app
    }
    fn state(app: &App) -> String {
        format!(
            "{:?}|{}|{:?}|{:?}|{}|{}|{:?}",
            app.guided.screen,
            app.guided.selected,
            app.input.text(),
            app.help.as_ref().map(|h| h.opened_from()),
            app.quit,
            app.quit_confirmation,
            (
                app.notice.as_deref(),
                app.palette.is_some(),
                app.guided.enabled
            )
        )
    }
    #[test]
    fn every_guided_menu_option_and_advertised_footer_key_changes_state() {
        for screen in [
            Screen::Start,
            Screen::Modes(Door::Build),
            Screen::Modes(Door::Break),
            Screen::Offer,
        ] {
            let menu = decision_menu(&screen).unwrap();
            let mut keys = menu
                .options
                .iter()
                .map(|row| KeyEvent::new(KeyCode::Char(row.key), KeyModifiers::NONE))
                .collect::<Vec<_>>();
            for (label, code, modifiers) in [
                ("↑", KeyCode::Up, KeyModifiers::NONE),
                ("↓", KeyCode::Down, KeyModifiers::NONE),
                ("Enter", KeyCode::Enter, KeyModifiers::NONE),
                ("Esc", KeyCode::Esc, KeyModifiers::NONE),
                ("Ctrl+C", KeyCode::Char('c'), KeyModifiers::CONTROL),
                ("F1", KeyCode::F(1), KeyModifiers::NONE),
                ("?", KeyCode::Char('?'), KeyModifiers::NONE),
                ("$", KeyCode::Char('$'), KeyModifiers::NONE),
                ("@", KeyCode::Char('@'), KeyModifiers::NONE),
                ("0/", KeyCode::Char('0'), KeyModifiers::NONE),
            ] {
                if menu.hint.contains(label) {
                    keys.push(KeyEvent::new(code, modifiers));
                }
            }
            for key in keys {
                let mut app = app(screen.clone());
                let before = state(&app);
                app.handle(Event::Key(key), Duration::ZERO);
                assert_ne!(
                    state(&app),
                    before,
                    "inert hint on {screen:?}: {key:?}: {}",
                    menu.hint
                );
            }
        }
    }
    #[test]
    fn every_guided_editor_advertised_key_changes_its_owned_state() {
        for (mode, _) in crate::typeahead::MODES {
            if *mode == "$why_it_fails" {
                continue;
            }
            let material = match *mode {
                "$trace" => "Retention\n--\nRecords are retained for thirty days.",
                "$crosscheck" => {
                    "Maintain service\n--\nKeep the service available; no extra staff."
                }
                "$rank" => "user impact\n--\nRepair data loss\nImprove search\nRefresh icons",
                "$tune" => "PROMPT answer clearly\n--\nprovide helpful concise answers",
                "$negotiate" => "Reliable delivery -- Supplier needs cash",
                _ => "Build a database service",
            };
            for participants in [false, true] {
                let screen = if participants {
                    Screen::Participants(door(mode), (*mode).into(), material.into())
                } else {
                    Screen::Input(door(mode), (*mode).into())
                };
                let mut keys = vec![
                    KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
                    KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
                    KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
                    KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL),
                    KeyEvent::new(KeyCode::Char('g'), KeyModifiers::CONTROL),
                    KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE),
                    KeyEvent::new(KeyCode::Char('$'), KeyModifiers::NONE),
                    KeyEvent::new(KeyCode::Char('@'), KeyModifiers::NONE),
                ];
                if !participants {
                    keys.push(KeyEvent::new(KeyCode::Char('j'), KeyModifiers::CONTROL));
                }
                for key in keys {
                    let mut app = app(screen.clone());
                    app.session.snapshot.context.roster =
                        ["alpha", "beta", "gamma", "delta", "epsilon", "zeta"]
                            .map(|n| n.parse().unwrap())
                            .to_vec();
                    if !participants {
                        app.input
                            .apply(EditorAction::Insert(material.into()))
                            .unwrap();
                    }
                    let before = state(&app);
                    app.handle(Event::Key(key), Duration::ZERO);
                    assert_ne!(
                        state(&app),
                        before,
                        "inert editor hint on {screen:?}: {key:?}"
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod public_material_tests {
    #[test]
    fn plan_file_failures_offer_local_repair_paste_and_exit() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("plan.md");
        for contents in [None, Some(vec![255]), Some(vec![b'x'; 65537]), Some(vec![])] {
            if let Some(bytes) = contents {
                std::fs::write(&path, bytes).unwrap();
            }
            let error = super::read_material(&path).unwrap_err();
            assert!(error.public_cause().is_some());
            assert!(error.as_str().contains("Recommended:"));
            assert!(error.as_str().contains("Alternative: paste"));
            assert!(error.as_str().contains("Esc: cancel"));
            assert!(!error.as_str().contains(&path.display().to_string()));
        }
    }
}
