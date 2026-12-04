//! Contest-only admission safeguard; chat does not consult model readiness.
use crate::app::App;
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    text::Line,
    widgets::{Clear, Paragraph, Widget, Wrap},
};
use squad_core::ping::readiness::{Check, Readiness};
use squad_protocol::*;
use std::collections::{BTreeMap, BTreeSet};

pub const CHOICES: &[(&str, &str)] = &[
    ("s", "Swap them for ready models"),
    ("r", "Run anyway"),
    ("c", "Cancel"),
];

pub struct Admission {
    pub checks: BTreeMap<String, Check>,
    pub pending: Option<Request>,
    pub members: Vec<String>,
    pub selected: usize,
    bypass_once: bool,
}
impl Default for Admission {
    fn default() -> Self {
        Self {
            checks: Default::default(),
            pending: None,
            members: vec![],
            selected: 2,
            bypass_once: false,
        }
    }
}
fn parsed(request: &Request) -> Option<&ParsedInput> {
    match request {
        Request::UserMessage { parsed, .. } | Request::ContestPreview { parsed, .. } => {
            Some(parsed)
        }
        _ => None,
    }
}
fn participants(request: &Request) -> Vec<String> {
    if let Request::FollowupStart { source, .. } | Request::FollowupApprove { source, .. } = request
    {
        if source.mode == FollowupMode::Ask {
            return vec![];
        }
        return source
            .participants
            .iter()
            .map(ToString::to_string)
            .collect();
    }
    let Some(p) = parsed(request).filter(|p| p.is_contest()) else {
        return vec![];
    };
    let Ok(v) = serde_json::to_value(p) else {
        return vec![];
    };
    let mut names = BTreeSet::new();
    for key in [
        "participants",
        "entrants",
        "debaters",
        "grillers",
        "candidates",
    ] {
        for name in v
            .get(key)
            .and_then(|v| v.as_array())
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str())
        {
            names.insert(name.to_owned());
        }
    }
    for key in ["leader", "author", "executor"] {
        if let Some(name) = v.get(key).and_then(|v| v.as_str()) {
            names.insert(name.to_owned());
        }
    }
    names.into_iter().collect()
}
impl App {
    pub fn configure_readiness(&mut self, config: &squad_protocol::config::SquadConfig) {
        self.readiness_admission.checks = squad_core::ping::cached_readiness(config);
    }
    pub(crate) fn readiness_intercept(&mut self, request: &Request) -> bool {
        if self.readiness_admission.bypass_once {
            self.readiness_admission.bypass_once = false;
            return false;
        }
        let members = participants(request);
        let bad: Vec<_> = self
            .session
            .snapshot
            .models
            .iter()
            .filter(|m| members.contains(&m.nick.to_string()))
            .filter(|m| {
                self.readiness_admission
                    .checks
                    .get(m.resolved_slug.as_str())
                    .is_some_and(|c| c.status == Readiness::NotReady)
            })
            .map(|m| m.nick.to_string())
            .collect();
        if bad.is_empty() {
            return false;
        }
        self.readiness_admission.pending = Some(request.clone());
        self.readiness_admission.members = bad;
        self.readiness_admission.selected = 2;
        self.dirty = true;
        true
    }
    pub(crate) fn readiness_event(&mut self, event: &Event) -> bool {
        if self.readiness_admission.pending.is_none() {
            return false;
        }
        if let Event::Key(key) = event
            && key.kind != KeyEventKind::Release
        {
            if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
                self.readiness_admission.pending = None;
                self.quit = true;
                return true;
            }
            if let Some(help) = &mut self.help {
                if help.key(key) {
                    self.help = None;
                }
                self.dirty = true;
                return true;
            }
            if crate::help::bindings::matches(key, crate::help::bindings::Action::Help) {
                self.help = Some(crate::widgets::help::HelpState::from_app(
                    self,
                    self.help_context(),
                ));
                self.dirty = true;
                return true;
            }
            if key
                .modifiers
                .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
            {
                return true;
            }
            match key.code {
                KeyCode::Up => {
                    self.readiness_admission.selected =
                        self.readiness_admission.selected.saturating_sub(1)
                }
                KeyCode::Down => {
                    self.readiness_admission.selected =
                        (self.readiness_admission.selected + 1).min(CHOICES.len().saturating_sub(1))
                }
                KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('c') => {
                    self.cancel_readiness();
                }
                KeyCode::Enter | KeyCode::Char('s') | KeyCode::Char('r') => {
                    let choice = match key.code {
                        KeyCode::Char('s') => 0,
                        KeyCode::Char('r') => 1,
                        _ => self.readiness_admission.selected,
                    };
                    if choice == 2 {
                        self.cancel_readiness();
                    } else if choice == 1 {
                        let request = self.readiness_admission.pending.take().expect("pending");
                        self.readiness_admission.bypass_once = true;
                        self.queue(request);
                    } else {
                        self.swap_ready();
                    }
                }
                _ => (),
            }
        }
        if let Event::Paste(text) = event
            && let Some(help) = &mut self.help
        {
            help.paste(text);
        }
        self.dirty = true;
        true
    }
    fn cancel_readiness(&mut self) {
        let Some(request) = self.readiness_admission.pending.take() else {
            return;
        };
        if matches!(
            request,
            Request::FollowupStart { .. } | Request::FollowupApprove { .. }
        ) {
            self.now_what.pending_request = None;
            self.now_what.pending_reply = None;
            self.now_what.lineage = None;
            self.now_what.confirmation = None;
            self.now_what.blocked_action = None;
            if let Err(error) = self.persist_plan_chains() {
                self.notice = Some(error);
            }
            self.rebuild_now_what();
        }
    }
    fn swap_ready(&mut self) {
        let Some(request) = self.readiness_admission.pending.as_ref() else {
            return;
        };
        let used = participants(request);
        let replacements: Vec<_> = self
            .session
            .snapshot
            .models
            .iter()
            .filter_map(|m| match &m.nick {
                Actor::Member(n) => Some((m, n.to_string())),
                _ => None,
            })
            .filter(|(m, n)| {
                !used.contains(n)
                    && self
                        .readiness_admission
                        .checks
                        .get(m.resolved_slug.as_str())
                        .is_some_and(|c| c.status == Readiness::Ready)
            })
            .map(|(_, n)| n)
            .collect();
        if replacements.len() < self.readiness_admission.members.len() {
            self.notice = Some("Choose ready replacements in /models, then start the contest again. Enter opens the picker; Esc leaves it.".into());
            self.readiness_admission.pending = None;
            self.picker_requested = true;
            self.quit = true;
            return;
        }
        let map: BTreeMap<_, _> = self
            .readiness_admission
            .members
            .iter()
            .cloned()
            .zip(replacements)
            .collect();
        let mut request = self.readiness_admission.pending.take().expect("pending");
        if let Request::FollowupStart { source, .. } | Request::FollowupApprove { source, .. } =
            &mut request
        {
            for nick in &mut source.participants {
                if let Some(new) = map.get(nick.as_str()) {
                    *nick = new.parse().expect("member nick");
                }
            }
            if let Some(nick) = &mut source.leader
                && let Some(new) = map.get(nick.as_str())
            {
                *nick = new.parse().expect("member nick");
            }
        } else if let Request::UserMessage { parsed, .. } | Request::ContestPreview { parsed, .. } =
            &mut request
        {
            let mut value = serde_json::to_value(&*parsed).expect("parsed request");
            for key in [
                "participants",
                "entrants",
                "debaters",
                "grillers",
                "candidates",
                "leader",
                "author",
                "executor",
            ] {
                if let Some(field) = value.get_mut(key) {
                    replace_nicks(field, &map);
                }
            }
            *parsed =
                serde_json::from_value(value).expect("nick replacement preserves request shape");
        }
        self.readiness_admission.bypass_once = true;
        self.queue(request);
    }
}
fn replace_nicks(value: &mut serde_json::Value, map: &BTreeMap<String, String>) {
    match value {
        serde_json::Value::String(n) => {
            if let Some(new) = map.get(n) {
                *n = new.clone();
            }
        }
        serde_json::Value::Array(values) => {
            for v in values {
                replace_nicks(v, map);
            }
        }
        _ => (),
    }
}
pub fn render(admission: &Admission, theme: &crate::theme::Theme, area: Rect, buffer: &mut Buffer) {
    Clear.render(area, buffer);
    let body = crate::wizard::frame(
        theme,
        area,
        buffer,
        "Not ready for contests",
        &[
            ("↑/↓", "Choose"),
            ("Enter", "Select"),
            ("Esc/q", "Cancel"),
            ("F1/?", "Help"),
            ("Ctrl+C", "Exit"),
        ],
    );
    let mut lines = vec![
        Line::raw(format!(
            "{} members are not ready; F1 lists details.",
            admission.members.len()
        )),
        Line::raw("Their contest output was unusable. This contest may stall or end early."),
        Line::raw(""),
    ];
    for (i, (key, label)) in CHOICES.iter().enumerate() {
        lines.push(Line::raw(format!(
            "{} {key}  {label}{}",
            if i == admission.selected { ">" } else { " " },
            if i == 2 { " (recommended)" } else { "" }
        )));
    }
    lines.push(Line::raw(""));
    lines.push(Line::raw(format!(
        "Members: {}",
        admission.members.join(", ")
    )));
    Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .render(body, buffer);
}

#[cfg(test)]
mod long_viewport_tests {
    #[test]
    fn twelve_long_members_keep_every_choice_visible() {
        for (width, height) in [(80, 24), (120, 36)] {
            for selected in 0..3 {
                let admission = super::Admission {
                    members: (0..12).map(|i| format!("member{i:026}")).collect(),
                    selected,
                    ..Default::default()
                };
                let area = ratatui::layout::Rect::new(0, 0, width, height);
                let mut buffer = ratatui::buffer::Buffer::empty(area);
                super::render(
                    &admission,
                    &crate::theme::Theme::new(crate::fx::ColorTier::NoColor),
                    area,
                    &mut buffer,
                );
                let text = buffer
                    .content
                    .iter()
                    .map(|c| c.symbol())
                    .collect::<String>();
                for label in ["Swap them", "Run anyway", "Cancel (recommended)", "Esc/q"] {
                    assert!(text.contains(label), "{text}");
                }
            }
        }
    }
}
