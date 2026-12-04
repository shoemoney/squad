//! Standalone judge rulings and verdict-linked conversations, without winner cards.
use super::banner::Canvas;
use crate::fx::Palette;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
};
use squad_protocol::{
    CaseFollowup, CaseMaterial, CaseOpened, CaseRuling, EventId, SurveyCaseMaterial,
};

#[derive(Clone, Debug)]
pub enum CaseEntry {
    Ruling(CaseRuling),
    Followup { event: CaseFollowup, text: String },
}
#[derive(Clone, Debug)]
pub struct CaseView {
    pub opened: CaseOpened,
    pub judge_name: String,
    pub ruling_names: std::collections::BTreeMap<String, String>,
    pub original_verdict: Option<EventId>,
    pub entries: Vec<CaseEntry>,
    pub collapsed: bool,
    pub scroll: usize,
    /// Verbatim core warning, including concrete-model conflict resolution.
    pub warning: Option<String>,
    pub failure: Option<String>,
    pub debate_status: Option<squad_protocol::DebateStatus>,
    pub tournament_ranking: Option<squad_protocol::TournamentRanking>,
    pub settled: bool,
}
impl From<&CaseOpened> for CaseView {
    fn from(opened: &CaseOpened) -> Self {
        Self {
            opened: opened.clone(),
            judge_name: "judge".into(),
            ruling_names: Default::default(),
            original_verdict: None,
            entries: vec![],
            collapsed: false,
            scroll: 0,
            warning: None,
            failure: None,
            debate_status: None,
            tournament_ranking: None,
            settled: false,
        }
    }
}
impl CaseView {
    pub fn add_ruling(&mut self, ruling: &CaseRuling) -> bool {
        if ruling.case_id != self.opened.case_id {
            return false;
        }
        if let Some(entry) = self.entries.iter_mut().find(|entry| matches!(entry, CaseEntry::Ruling(r) if r.judge_invocation_id == ruling.judge_invocation_id)) {
            *entry = CaseEntry::Ruling(ruling.clone());
        } else { self.entries.push(CaseEntry::Ruling(ruling.clone())); }
        true
    }
    /// Follow-up text is resolved by the room from the event's user_event_id.
    pub fn add_followup(&mut self, event: &CaseFollowup, text: &str) -> bool {
        if event.case_id != self.opened.case_id {
            return false;
        }
        if !self.entries.iter().any(|entry| matches!(entry, CaseEntry::Followup { event: existing, .. } if existing.user_event_id == event.user_event_id)) {
            self.entries.push(CaseEntry::Followup { event: event.clone(), text: text.into() });
        }
        true
    }
}
#[derive(Clone, Debug, Default)]
pub struct CaseRects {
    pub heading: Rect,
    pub material: Vec<Rect>,
    pub rulings: Vec<Rect>,
    pub followups: Vec<Rect>,
    pub content_height: usize,
}
pub fn render(view: &CaseView, area: Rect, buf: &mut Buffer, palette: &Palette) -> CaseRects {
    let mut c = Canvas::new(area, buf, view.scroll);
    let mut out = CaseRects::default();
    let accent = Style::default()
        .fg(palette.chrome())
        .add_modifier(Modifier::BOLD);
    let body = Style::default();
    out.heading = c.line(
        &format!(
            "{} {} · @judge · Judge: {}",
            if view.collapsed { "▸" } else { "▾" },
            if view.original_verdict.is_some() {
                "Accepted verdict"
            } else if view.tournament_ranking.is_some() {
                "Judged"
            } else if view.settled {
                "Judging ended"
            } else if view.failure.is_some() {
                "Judging failed"
            } else if let Some(status) = &view.debate_status {
                match status {
                    squad_protocol::DebateStatus::Judging => "Judging",
                    squad_protocol::DebateStatus::RoundRunning
                    | squad_protocol::DebateStatus::RoundCommitting => "Debate in progress",
                    _ => "Debate",
                }
            } else {
                "Judging"
            },
            view.judge_name
        ),
        accent,
    );
    if view.collapsed {
        out.content_height = c.row;
        return out;
    }
    if let Some(warning) = &view.warning {
        c.line(warning, body);
    }
    if view.original_verdict.is_some() {
        c.line("Follow-up to accepted verdict", body);
    }
    match &view.opened.material {
        CaseMaterial::Tournament { material } => {
            c.line(
                &format!(
                    "Tournament · round {} · {}",
                    material.round, material.prompt
                ),
                body,
            );
        }
        CaseMaterial::Survey { material } => {
            let setup = match material {
                SurveyCaseMaterial::Extraction { setup }
                | SurveyCaseMaterial::Report { setup, .. } => setup,
            };
            c.line(&format!("Survey · {}", setup.question), body);
        }
        CaseMaterial::Tune(_) | CaseMaterial::BassAckwardsPrd(_) => {}
        CaseMaterial::Forge(_) => {}
        CaseMaterial::Forecast(_) => {}
        CaseMaterial::Decide(_) => {}
        CaseMaterial::Negotiate(_) => {}
        CaseMaterial::BlowItUp(_) => {}
        CaseMaterial::Readback(_) => {}
        CaseMaterial::Debugging(_) => {}
        CaseMaterial::Trace(_) => {}
        CaseMaterial::Rank(_) => {}
        CaseMaterial::Probe(material) => {
            c.line(&format!("Probe · {}", material.brief.observation), body);
        }
        CaseMaterial::Standalone { messages, question } => {
            c.line(&format!("Question: {question}"), accent);
            for quote in messages {
                out.material
                    .push(c.line(&format!("{}: {}", quote.author, quote.text), body));
            }
        }
        CaseMaterial::Debate { setup, .. } => {
            c.line(&format!("Debate · {}", setup.topic_text), body);
        }
    }
    if let Some(ranking) = &view.tournament_ranking {
        for row in &ranking.ranking {
            c.line(
                &format!(
                    "@{} · {} · score {}",
                    row.nick,
                    if row.rank < ranking.ranking.len() as u32 {
                        "advanced"
                    } else {
                        "cut"
                    },
                    row.score
                        .map_or_else(|| "forfeit".into(), |s| s.to_string())
                ),
                body,
            );
        }
    }
    for entry in &view.entries {
        match entry {
            CaseEntry::Ruling(ruling) => {
                c.line(
                    &format!(
                        "@judge · {} · {}",
                        view.ruling_names
                            .get(ruling.completed.model.as_str())
                            .unwrap_or(&view.judge_name),
                        super::debate::finish_label(&ruling.completed.finish_reason)
                    ),
                    accent,
                );
                out.rulings.push(c.line(ruling.content.as_str(), body));
            }
            CaseEntry::Followup { event, text } => {
                c.line("Follow-up", accent);
                out.followups.push(c.line(text, body));
                if !view.entries.iter().any(|e| matches!(e, CaseEntry::Ruling(r) if r.judge_invocation_id == event.judge_invocation_id)) { c.line(if view.settled || view.failure.is_some() { "Follow-up ended without a ruling · resend your @judge question" } else { "@judge · awaiting follow-up ruling" }, body); }
            }
        }
    }
    if view.entries.is_empty() && view.failure.is_none() && view.tournament_ranking.is_none() {
        if view.original_verdict.is_some() {
            c.line("Ask a follow-up with @judge", body);
        } else if view.settled {
            c.line(
                "Judging ended without an accepted ruling · F7 details",
                body,
            );
        } else {
            let status = match view.debate_status {
                Some(squad_protocol::DebateStatus::RoundRunning) => {
                    "Debate in progress; judging has not started"
                }
                Some(squad_protocol::DebateStatus::CompleteUnjudged) => {
                    "Arguments finished without a ruling · /judge requests one"
                }
                Some(squad_protocol::DebateStatus::Stopped) => {
                    "Debate stopped without a ruling · /judge requests one"
                }
                Some(squad_protocol::DebateStatus::Cancelled) => {
                    "Debate cancelled without a ruling · start a new $debate"
                }
                Some(squad_protocol::DebateStatus::Rejected) => {
                    "Debate rejected · start a new $debate"
                }
                Some(squad_protocol::DebateStatus::Expired) => {
                    "Debate confirmation expired · start a new $debate"
                }
                Some(squad_protocol::DebateStatus::RoundCommitting) => "Round scoring in progress",
                Some(squad_protocol::DebateStatus::Stopping) => "Stopping debate",
                Some(squad_protocol::DebateStatus::AwaitingConfirmation) => {
                    "Awaiting debate confirmation"
                }
                Some(squad_protocol::DebateStatus::WaitingForDebaters) => "Waiting for debaters",
                Some(squad_protocol::DebateStatus::Failed) => {
                    "Debate failed without a ruling · /judge requests one"
                }
                Some(squad_protocol::DebateStatus::Completed) => "Debate completed",
                Some(squad_protocol::DebateStatus::Judging) | None => "@judge · awaiting ruling",
                _ => "Debate preparing; judging has not started",
            };
            c.line(status, body);
        }
    }
    if view.settled && view.failure.is_none() && view.entries.iter().any(|entry| {
        matches!(entry, CaseEntry::Followup { event, .. } if !view.entries.iter().any(|other| matches!(other, CaseEntry::Ruling(ruling) if ruling.judge_invocation_id == event.judge_invocation_id)))
    }) {
        c.line(
            "> Retry (recommended): quote the source and ask @judge again",
            body,
        );
        c.line("Exit: Ctrl+C quit options", body);
    }
    if let Some(error) = &view.failure {
        c.line(&format!("Judging failed: {error}"), body);
        c.line(
            "> Retry (recommended): quote the source and ask @judge again",
            body,
        );
        c.line(
            "Debate: /judge · New debate: $debate · Exit: Ctrl+C quit options",
            body,
        );
    }
    if view.original_verdict.is_some()
        || view
            .entries
            .iter()
            .any(|entry| matches!(entry, CaseEntry::Ruling(_)))
    {
        c.line("[Follow up] · quotes this verdict to @judge only", body);
    }
    out.content_height = c.row;
    out
}
