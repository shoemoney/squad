//! Visible alternatives when an offered stored-result action cannot start.
use crate::{
    app::App,
    now_what::Action,
    widgets::menu::{Menu, OptionRow},
};
use squad_protocol::*;
use std::collections::BTreeSet;
#[derive(Clone, Debug)]
pub struct Overrides {
    pub action: Action,
    pub excluded: BTreeSet<MemberNick>,
    pub summary: bool,
}
impl App {
    pub fn apply_followup_overrides(&self, action: Action, source: &mut SavedFollowup) {
        if let Some(o) = &self.now_what.overrides
            && o.action == action
        {
            source.participants.retain(|n| !o.excluded.contains(n));
            source.summary = o.summary;
        }
        if source.mode != FollowupMode::Ask
            && source
                .leader
                .as_ref()
                .is_none_or(|n| !source.participants.contains(n))
        {
            source.leader = source.participants.first().cloned();
        }
    }
    fn recovery_participants(&self) -> Vec<MemberNick> {
        self.now_what
            .blocked_action
            .and_then(|action| {
                let mut source = crate::followup_sources::source(
                    self.now_what.result.as_ref()?,
                    action,
                    &self.session.snapshot.context,
                )
                .ok()?;
                self.apply_followup_overrides(action, &mut source);
                Some(source.participants)
            })
            .unwrap_or_default()
    }
    pub fn smallest_followup_member(&self) -> Option<MemberNick> {
        let participants = self.recovery_participants();
        self.session
            .snapshot
            .models
            .iter()
            .filter_map(|model| match &model.nick {
                Actor::Member(nick) if participants.contains(nick) && model.context_length > 0 => {
                    Some((model.context_length, nick))
                }
                _ => None,
            })
            .min_by_key(|(size, _)| *size)
            .map(|(_, nick)| nick.clone())
    }
    pub fn show_followup_recovery(&mut self, action: Action, reason: String) {
        self.now_what.blocked_action = Some(action);
        self.now_what.confirmation = None;
        let contextual = reason.to_ascii_lowercase().contains("context")
            || reason.to_ascii_lowercase().contains("token")
            || reason.to_ascii_lowercase().contains("too large")
            || reason.to_ascii_lowercase().contains("does not fit");
        let mut options = Vec::new();
        if contextual {
            if self.recovery_participants().len() > 1
                && let Some(member) = self.smallest_followup_member()
            {
                options.push(choice(
                    'x',
                    format!(
                        "Run without {}",
                        crate::now_what::display_member(member.as_str())
                    ),
                    Action::WithoutSmallest,
                ));
            }
            if action != Action::Rematch
                && self.now_what.overrides.as_ref().is_none_or(|o| !o.summary)
            {
                options.push(choice(
                    'u',
                    "Use an extractive summary (partial coverage)".into(),
                    Action::UseSummary,
                ));
            }
        }
        options.push(choice(
            'm',
            "Choose different models".into(),
            Action::Models,
        ));
        options.push(choice('q', "Back to this result".into(), Action::Back));
        let exit = options.len() - 1;
        let mut menu = Menu::new(
            vec!["This step cannot start as configured".into(), reason],
            options,
            exit,
        );
        menu.groups = vec![(0, "Ways forward".into())];
        menu.hint =
            "↑/↓ choose · Enter select · q/Esc: back to the result · Ctrl+C: exit Squad\nCtrl+P palette · $ modes / @ model / F1 help: prompt"
                .into();
        self.session.dismiss_error();
        self.now_what.menu = Some(menu);
        self.dirty = true;
    }
    pub fn change_followup_input(&mut self, summary: bool) {
        let Some(action) = self.now_what.blocked_action else {
            return;
        };
        let excluded = (!summary)
            .then(|| self.smallest_followup_member())
            .flatten();
        let o = self.now_what.overrides.get_or_insert_with(|| Overrides {
            action,
            excluded: BTreeSet::new(),
            summary: false,
        });
        o.action = action;
        if summary {
            o.summary = true;
        } else if let Some(member) = excluded {
            o.excluded.insert(member);
        }
        self.now_what.unavailable_actions.remove(&action);
        self.now_what.blocked_action = None;
        self.now_what.confirmation = None;
        self.choose_now_what(action);
    }
}
fn choice(key: char, label: String, action: Action) -> OptionRow<Action> {
    OptionRow {
        key,
        label,
        compact_label: None,
        description: String::new(),
        price: None,
        action,
    }
}
