//! Inventory-backed discovery. No palette entry submits paid work.
use crate::{
    app::App,
    help::{
        self, HelpContext,
        bindings::{Action, BINDINGS},
    },
};
use squad_protocol::parser::{SLASH_COMMANDS, VARIABLE_INVENTORY, Verb};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    Key(usize),
    Sessions,
    Theme,
    Local(String),
    Insert(String),
    Topic(HelpContext),
}
impl Effect {
    pub fn label(&self) -> &'static str {
        if matches!(self, Self::Insert(_)) {
            "inserts"
        } else {
            "runs"
        }
    }
}
#[derive(Clone, Debug)]
pub struct Entry {
    pub title: String,
    pub description: String,
    pub key: &'static str,
    pub effect: Effect,
    pub unavailable: Option<String>,
}
#[derive(Default)]
pub struct Palette {
    pub query: String,
    pub selected: usize,
    pub entries: Vec<Entry>,
    pub notice: Option<String>,
}
impl Palette {
    pub fn from_app(app: &App) -> Self {
        let context = app.help.as_ref().map_or(app.help_context(), |h| h.context);
        let mut entries = Vec::new();
        for (i, binding) in BINDINGS.iter().enumerate() {
            if binding.context.is_some_and(|c| c != context)
                || matches!(binding.action, Action::Palette | Action::Setup)
            {
                continue;
            }
            // Help aliases share a single destination; F1 works in every editor.
            if binding.action == Action::Help && binding.key == "?" {
                continue;
            }
            // Mouse gestures are documented in help, not runnable keyboard actions.
            if binding.code == crossterm::event::KeyCode::Null {
                continue;
            }
            // Aliases are real bindings; retain their key and contextual dispatch.
            let mut unavailable = None;
            if binding.context == Some(HelpContext::ScanConsent) {
                unavailable = Some("Use squad setup to choose model scan options".into());
            } else if binding.action == Action::MenuChoice {
                unavailable = if let Some(reason) = app.palette_insert_blocked() {
                    Some(reason.into())
                } else if app.session.active_contest() {
                    Some("Finish or stop the current contest first".into())
                } else if app.export_path.is_some() || app.session_picker.is_some() {
                    Some("Finish or cancel the current selection first".into())
                } else if app.now_what.saving {
                    Some("Saving the result; wait for the saved files or close the palette".into())
                } else if app.now_what.result.is_none() {
                    Some("Complete a contest first; Esc closes the palette".into())
                } else {
                    None
                };
            } else if matches!(
                binding.action,
                Action::Retry | Action::Regenerate | Action::Confirm
            ) {
                unavailable = Some("Use the original control to authorize provider work".into());
            } else if binding.action == Action::Enter && app.text_entry_focused() {
                unavailable = Some("Submit from the composer after reviewing the draft".into());
            } else if binding.action == Action::Grid
                && !app
                    .session
                    .contests
                    .values()
                    .any(|c| c.crosscheck.grid.is_some())
            {
                unavailable = Some("Run a Crosscheck first".into());
            } else if binding.action == Action::Trace
                && !app
                    .session
                    .contests
                    .values()
                    .any(|c| !c.trace.claim_ids().is_empty())
            {
                unavailable = Some("Run a Trace first".into());
            } else if binding.action == Action::Detail
                && !crate::widgets::contest_status::any_details(&app.session)
            {
                unavailable = Some("Complete a report first".into());
            }
            let focused = app
                .msg_focus
                .and_then(|id| app.session.snapshot.context.record(id));
            if (binding.action == Action::Copy
                && !app
                    .msg_selected
                    .iter()
                    .chain(app.msg_focus.iter())
                    .any(|id| {
                        app.session
                            .snapshot
                            .context
                            .record(*id)
                            .is_some_and(|r| !r.content.is_empty())
                    }))
                || (binding.action == Action::Select && focused.is_none())
                || (binding.action == Action::Enter
                    && !app.text_entry_focused()
                    && app.help.is_none()
                    && focused.is_none()
                    && app.msg_selected.is_empty()
                    && !app
                        .focused_reply()
                        .is_some_and(|(id, _, _)| app.session.can_stop(id)))
                || (binding.action == Action::Stop
                    && app
                        .focused_reply()
                        .is_none_or(|(id, _, _)| !app.session.can_stop(id)))
            {
                unavailable = Some("Focus or select a reply first".into());
            }
            if binding.action == Action::Cancel && app.session.snapshot.preflights.is_empty() {
                unavailable = Some("No plan awaiting confirmation".into());
            }
            // Printable shortcuts are literal text in an editor.
            if app.help.is_none()
                && app.text_entry_focused()
                && matches!(
                    binding.action,
                    Action::Select | Action::Stop | Action::Filter
                )
            {
                unavailable = Some("Switch to the relevant panel first".into());
            }
            // Keys that only an editor, the composer or search consumes. Ask the
            // same translation `handle` uses what the key would do.
            let key_event = crossterm::event::KeyEvent::new(binding.code, binding.modifiers);
            let edit = app
                .input_events
                .translate(crossterm::event::Event::Key(key_event));
            let editor = app.export_path.as_ref().unwrap_or(&app.input);
            let editing = app.composer_active() || app.export_path.is_some();
            let completes = binding.action == Action::Complete
                || binding.code == crossterm::event::KeyCode::BackTab;
            let edits_text = matches!(
                binding.action,
                Action::ClearLine
                    | Action::DeleteWord
                    | Action::KillLine
                    | Action::LineEnd
                    | Action::HistoryPrevious
                    | Action::HistoryNext
                    | Action::SearchPrevious
            ) || (binding.action == Action::Editor
                && !completes
                && !matches!(binding.key, "Esc" | "Up / Down" | "Ctrl+R"));
            if completes {
                if app.export_path.is_some() {
                    if binding.action == Action::Complete && app.export_alternative.is_some() {
                        unavailable = None;
                    } else {
                        unavailable = Some("Focus the composer first".into());
                    }
                } else if !app.composer_active() {
                    unavailable = Some("Focus the composer first".into());
                }
            } else if edits_text && !(binding.action == Action::SearchPrevious && app.search_open) {
                if !editing {
                    unavailable = Some("Focus the composer first".into());
                } else {
                    match &edit {
                        None => unavailable = Some("Does nothing here".into()),
                        Some(crate::widgets::input::EditorAction::Submit) => {
                            unavailable = Some("Use Ctrl+J for a newline".into());
                        }
                        Some(action) if !editor.can_apply(action) => {
                            unavailable = Some("Nothing to recall".into());
                        }
                        Some(_) => {}
                    }
                }
            }
            if app.help.is_none() && binding.action == Action::Filter {
                unavailable = Some("Open help first".into());
            }
            if app.help.is_none()
                && app.export_path.is_none()
                && app.read_only_surface()
                && !matches!(
                    binding.action,
                    Action::Redraw | Action::Suspend | Action::Quit | Action::Escape | Action::Help
                )
                && !app.read_only_allows(&key_event)
            {
                unavailable = Some("Close the current panel first".into());
            }
            if binding.code == crossterm::event::KeyCode::Null {
                unavailable = Some("Mouse only".into());
            }
            if (app.text_entry_focused() && binding.key == "?")
                || (app.help.is_some()
                    && !help::topic(context)
                        .keys
                        .iter()
                        .any(|(k, _)| *k == binding.key)
                    && !matches!(
                        binding.action,
                        Action::Quit
                            | Action::Redraw
                            | Action::Suspend
                            | Action::Up
                            | Action::Down
                            | Action::PageUp
                            | Action::PageDown
                    )
                    && !(binding.action == Action::Filter
                        && app.help.as_ref().is_some_and(|h| !h.filtering)))
                || (app.export_path.is_some()
                    && !matches!(
                        binding.action,
                        Action::Redraw
                            | Action::Suspend
                            | Action::Escape
                            | Action::Help
                            | Action::Quit
                            | Action::Editor
                            | Action::Complete
                            | Action::ClearLine
                            | Action::DeleteWord
                            | Action::KillLine
                            | Action::LineEnd
                    ))
            {
                unavailable = Some("Close the current editor or help first".into());
            }
            entries.push(Entry {
                title: binding.description.into(),
                description: match binding.action {
                    Action::Participants => help::topic(HelpContext::Participants).summary,
                    Action::Search => help::topic(HelpContext::Search).summary,
                    Action::Debug => help::topic(HelpContext::Debug).summary,
                    Action::Grid => help::topic(HelpContext::Grid).summary,
                    Action::Detail => help::topic(HelpContext::Detail).summary,
                    _ => binding.description,
                }
                .into(),
                key: if binding.action == Action::Help {
                    "F1"
                } else {
                    binding.key
                },
                effect: Effect::Key(i),
                unavailable,
            });
        }
        entries.push(Entry {
            title: "Themes".into(),
            description: "Choose a colour theme with live preview".into(),
            key: "/theme",
            effect: Effect::Theme,
            unavailable: None,
        });
        entries.push(Entry {
            title: "Sessions".into(),
            description: "List and switch saved sessions; drafts stay with their room".into(),
            key: "/sessions",
            effect: Effect::Sessions,
            unavailable: app
                .session_navigation
                .is_none()
                .then(|| "Session navigation is unavailable here; use squad sessions".into()),
        });
        for (name, usage) in SLASH_COMMANDS {
            entries.push(Entry {
                title: (*name).into(),
                description: format!("{name} {usage}"),
                key: "",
                effect: if *name == "/help" {
                    Effect::Topic(HelpContext::Commands)
                } else if matches!(*name, "/who" | "/set" | "/clear" | "/stop" | "/save") {
                    Effect::Local((*name).into())
                } else {
                    Effect::Insert(format!("{name} "))
                },
                unavailable: if *name == "/save" {
                    crate::save::plan(
                        &app.session,
                        app.msg_focus,
                        None,
                        squad_protocol::EventId::new(),
                        Default::default(),
                    )
                    .err()
                } else if app.awaiting_ack && matches!(*name, "/who" | "/set" | "/clear" | "/stop")
                {
                    Some("Waiting for the previous request to finish".into())
                } else {
                    None
                },
            });
        }
        for name in Verb::NAMES {
            let verb = Verb::from_name(name).expect("registered verb");
            let topic = HelpContext::ALL.iter().map(|c| help::topic(*c)).find(|t| {
                t.commands
                    .iter()
                    .any(|(cmd, _)| cmd.contains(&format!("${name}")))
            });
            entries.push(Entry {
                title: format!("Start ${name} …"),
                description: topic.map_or("Reserved mode", |t| t.summary).into(),
                key: "",
                effect: Effect::Insert(if *name == "tournament" {
                    "$tournament ".into()
                } else {
                    format!("@all ${name} ")
                }),
                unavailable: verb
                    .reserved()
                    .then(|| "Reserved mode; not implemented".into()),
            });
        }
        entries.push(Entry {
            title: "Start $tournament with @judge …".into(),
            description: "Use one judge. By default Tournament uses participants judging, with an honorary judge only if needed".into(),
            key: "",
            effect: Effect::Insert("$tournament <brief> @judge".into()),
            unavailable: None,
        });
        for spec in VARIABLE_INVENTORY {
            let name = spec.name.as_str();
            entries.push(Entry {
                title: format!(
                    "Set {name} (now {}, {}–{})",
                    app.session
                        .snapshot
                        .context
                        .vars
                        .get(&spec.name)
                        .copied()
                        .unwrap_or(spec.default),
                    spec.min,
                    spec.max
                ),
                description: spec.description.into(),
                key: "",
                effect: Effect::Insert(format!("/set {name} ")),
                unavailable: None,
            });
        }
        for context in HelpContext::ALL {
            let topic = help::topic(*context);
            entries.push(Entry {
                title: format!("Help: {}", topic.title),
                description: topic.summary.into(),
                key: "",
                effect: Effect::Topic(*context),
                unavailable: None,
            });
        }
        if let Some(reason) = app.palette_insert_blocked() {
            for entry in &mut entries {
                if matches!(entry.effect, Effect::Insert(_) | Effect::Local(_)) {
                    entry.unavailable = Some(reason.into());
                }
            }
        }
        Self {
            entries,
            ..Self::default()
        }
    }
    pub fn matches(&self) -> Vec<usize> {
        let mut matches: Vec<_> = self
            .entries
            .iter()
            .enumerate()
            .filter_map(|(i, e)| {
                let key_match = !self.query.trim().is_empty()
                    && e.key
                        .split('/')
                        .any(|k| crate::help::bindings::key_alias_matches(k, &self.query));
                if key_match {
                    Some((0, i))
                } else {
                    rank(&self.query, &e.title).map(|rank| (rank + 1, i))
                }
            })
            .collect();
        matches.sort_by_key(|v| *v);
        matches.into_iter().map(|(_, i)| i).collect()
    }
    pub fn selected_entry(&self) -> Option<&Entry> {
        self.matches().get(self.selected).map(|i| &self.entries[*i])
    }
    pub fn move_by(&mut self, delta: isize) {
        self.selected = self
            .selected
            .saturating_add_signed(delta)
            .min(self.matches().len().saturating_sub(1));
    }
    pub fn filter_changed(&mut self) {
        self.selected = 0;
        self.notice = None;
    }
}
/// Prefix, word start, then case-insensitive subsequence; stable inventory ties.
pub fn rank(query: &str, text: &str) -> Option<u8> {
    let query = query.to_lowercase();
    let text = text.to_lowercase();
    if text.starts_with(&query) {
        return Some(0);
    }
    if text
        .split(|c: char| !c.is_alphanumeric())
        .any(|word| word.starts_with(&query))
    {
        return Some(1);
    }
    let mut chars = text.chars();
    query
        .chars()
        .all(|q| chars.by_ref().any(|c| c == q))
        .then_some(2)
}

impl App {
    pub(crate) fn palette_insert_blocked(&self) -> Option<&'static str> {
        if self.awaiting_ack {
            Some("Waiting for the previous request to finish")
        } else if !self.session.snapshot.preflights.is_empty() {
            Some("Confirm or cancel the pending plan first")
        } else {
            None
        }
    }
    /// The palette consumes every event while open, including paste and mouse.
    pub(crate) fn palette_event(
        &mut self,
        event: crossterm::event::Event,
        now: std::time::Duration,
    ) {
        use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
        let Some(mut palette) = self.palette.take() else {
            return;
        };
        if let Event::Key(key) = &event
            && key.kind != KeyEventKind::Release
            && help::bindings::matches(key, Action::Quit)
        {
            self.quit = true;
            self.dirty = true;
            return;
        }
        let mut activate = false;
        match event {
            Event::Paste(text) => {
                palette
                    .query
                    .push_str(&crate::widgets::input::single_line(&text));
                palette.filter_changed();
            }
            Event::Key(key) if key.kind != KeyEventKind::Release => match key.code {
                KeyCode::Esc => {
                    self.help = self.palette_return_help.take();
                    self.dirty = true;
                    return;
                }
                KeyCode::Enter if key.kind == KeyEventKind::Press => activate = true,
                KeyCode::Up => palette.move_by(-1),
                KeyCode::Down => palette.move_by(1),
                KeyCode::PageUp => palette.move_by(-10),
                KeyCode::PageDown => palette.move_by(10),
                KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    palette.query.clear();
                    palette.filter_changed();
                }
                KeyCode::Backspace => {
                    palette.query.pop();
                    palette.filter_changed();
                }
                KeyCode::Char(c)
                    if !key
                        .modifiers
                        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
                {
                    palette.query.push(c);
                    palette.filter_changed();
                }
                _ => {}
            },
            _ => {}
        }
        self.dirty = true;
        if activate && palette.matches().is_empty() {
            palette.query.clear();
            palette.filter_changed();
        } else if activate && let Some(entry) = palette.selected_entry().cloned() {
            match self.run_palette_entry(&entry, now) {
                Ok(()) => {
                    self.palette_return_help = None;
                    return;
                }
                Err(reason) => palette.notice = Some(reason),
            }
        }
        self.palette = Some(palette);
    }
    /// Run one palette entry, or say why it cannot run. Keys are replayed with
    /// `palette_replay` set, so nothing a replayed key triggers can send paid
    /// work or submit the draft, and whatever the key does to the composer text
    /// the user typed is kept in history.
    pub fn run_palette_entry(
        &mut self,
        entry: &Entry,
        now: std::time::Duration,
    ) -> Result<(), String> {
        use crossterm::event::{Event, KeyEvent};
        let blocked = if matches!(entry.effect, Effect::Insert(_) | Effect::Local(_)) {
            self.palette_insert_blocked().map(str::to_owned)
        } else {
            None
        };
        if let Some(reason) = blocked.or_else(|| entry.unavailable.clone()) {
            return Err(reason);
        }
        let run_local = matches!(entry.effect, Effect::Local(_));
        match &entry.effect {
            Effect::Key(i) => {
                let b = &BINDINGS[*i];
                if b.action == Action::MenuChoice {
                    // Reopening a paid confirmation is never its approval.
                    self.help = None;
                    self.now_what.confirmation = None;
                    self.rebuild_now_what();
                    self.choose_now_what(crate::now_what::Action::Prd);
                    return Ok(());
                }
                let before = self.input.text().to_owned();
                let previous_notice = self.notice.clone();
                let continuing = self.palette_edit_tail.as_deref() == Some(before.as_str());
                self.palette_replay = true;
                self.handle(Event::Key(KeyEvent::new(b.code, b.modifiers)), now);
                self.palette_replay = false;
                if !continuing && self.input.keep_in_history(&before) {
                    let saved = "Draft saved to history · Up recalls it.";
                    self.notice = Some(if self.notice != previous_notice {
                        format!("{} · {saved}", self.notice.as_deref().unwrap_or_default())
                    } else {
                        saved.into()
                    });
                }
                self.palette_edit_tail = Some(self.input.text().to_owned());
            }
            Effect::Sessions => self.open_sessions(),
            Effect::Theme => self.open_themes(),
            Effect::Topic(context) => {
                self.help = Some(crate::widgets::help::HelpState::new(*context));
            }
            Effect::Insert(text) | Effect::Local(text) => {
                if let Some(notice) = self.input.save_for_replacement().notice() {
                    self.notice = Some(notice.into());
                }
                self.help = None;
                self.guided.screen = None;
                self.guided.admission_origin = None;
                self.session.dismiss_error();
                self.now_what.menu = None;
                self.now_what.confirmation = None;
                self.now_what.reading = false;
                self.search_open = false;
                self.export_path = None;
                self.transient = None;
                self.participant_details = false;
                self.debug_open = false;
                self.action_menu = false;
                self.completion_open = false;
                self.focus_input = true;
                self.handle(Event::Paste(text.clone()), now);
                if run_local {
                    self.submit();
                }
            }
        }
        Ok(())
    }
}
