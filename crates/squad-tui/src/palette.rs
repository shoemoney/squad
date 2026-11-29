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
            if binding.context.is_some_and(|c| c != context) || binding.action == Action::Palette {
                continue;
            }
            // Aliases are real bindings; retain their key and contextual dispatch.
            let mut unavailable = None;
            if matches!(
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
                    .any(|c| c.trace.selected_claim.is_some())
            {
                unavailable = Some("Select a Trace claim first".into());
            } else if binding.action == Action::Detail
                && app.session.debates.is_empty()
                && app.session.grills.is_empty()
                && app.session.tournaments.is_empty()
                && app.session.probes.is_empty()
                && !app.session.contests.values().any(|c| {
                    c.survey.is_some()
                        || matches!(c.state, Some(squad_protocol::ContestState::Decide(_)))
                })
            {
                unavailable = Some("Complete a report first".into());
            } else if !help::topic(context)
                .keys
                .iter()
                .any(|(key, _)| *key == binding.key)
                && !matches!(
                    binding.action,
                    Action::Help
                        | Action::Escape
                        | Action::Focus
                        | Action::Participants
                        | Action::Detail
                        | Action::Grid
                        | Action::Trace
                        | Action::Debug
                        | Action::PageUp
                        | Action::PageDown
                        | Action::End
                        | Action::Search
                        | Action::Copy
                        | Action::Quit
                )
            {
                unavailable = Some("Unavailable in the current context".into());
            }
            // Printable shortcuts are literal text in an editor.
            if app.text_entry_focused()
                && matches!(
                    binding.action,
                    Action::Select | Action::Stop | Action::Cancel | Action::Filter
                )
            {
                unavailable = Some("Switch to the relevant panel first".into());
            }
            entries.push(Entry {
                title: binding.description.into(),
                description: binding.description.into(),
                key: binding.key,
                effect: Effect::Key(i),
                unavailable,
            });
        }
        for (name, usage) in SLASH_COMMANDS {
            entries.push(Entry {
                title: (*name).into(),
                description: format!("{name} {usage}"),
                key: "",
                effect: if *name == "/help" {
                    Effect::Topic(HelpContext::Commands)
                } else {
                    Effect::Insert(format!("{name} "))
                },
                unavailable: None,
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
                effect: Effect::Insert(format!("@all ${name} ")),
                unavailable: verb
                    .reserved()
                    .then(|| "Reserved mode; not implemented".into()),
            });
        }
        for spec in VARIABLE_INVENTORY {
            let name = spec.name.as_str();
            entries.push(Entry {
                title: format!(
                    "Set {name} (now {}, {}–{})",
                    spec.name.value(&app.session.snapshot.context.variables),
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
            .filter_map(|(i, e)| rank(&self.query, &e.title).map(|rank| (rank, i)))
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
