//! Prepared inline widgets share the transcript's height index and source anchors.
use crate::{
    fx::Palette,
    session::Session,
    widgets::{
        self,
        transcript::{TranscriptMessage, TranscriptView},
    },
};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    text::{Line, Span},
};
use squad_protocol::*;
use std::collections::BTreeMap;

/// The same display name for verdict cards and their linked judge conversations.
fn judge_name(session: &Session, slug: &str) -> String {
    session
        .snapshot
        .models
        .iter()
        .find(|model| {
            model.resolved_slug.as_str() == slug && matches!(model.nick, Actor::Member(_))
        })
        .map(|model| model.nick.to_string())
        .or_else(|| {
            squad_protocol::roster::picker_candidates()
                .into_iter()
                .find(|candidate| {
                    candidate.id == slug
                        || session.snapshot.models.iter().any(|model| {
                            model.resolved_slug.as_str() == slug
                                && model.requested_slug.as_str() == candidate.id
                        })
                })
                .map(|candidate| candidate.nick)
        })
        .unwrap_or_else(|| "judge".into())
}

#[derive(Default)]
pub struct Composed {
    pub transcript: TranscriptView,
    pub outcome_bar: Vec<String>,
    pub completion_footer: bool,
    outcome_width: Option<u16>,
    outcome_dirty: bool,
    dismissed_outcome: Option<(ContestId, u64)>,
    terminal_cache: BTreeMap<ContestId, (TerminalKey, TranscriptMessage)>,
    terminal_signature: Vec<(ContestId, TerminalKey)>,
    failure_groups: crate::failure_groups::FailureGroups,
    palette_tier: Option<crate::fx::ColorTier>,
    /// Terminal export preparations, exposed for regression and performance probes.
    pub terminal_exports: usize,
    pub participants: widgets::participants::ParticipantsState,
    pub banners: widgets::banner::BannerCache,
    pub graphics: BTreeMap<MessageId, Graphics>,
    signature: Option<(usize, usize, usize, u16, Option<Cursor>)>,
    /// Number of reply cards inspected, independent of widget/anchor work.
    pub prepared_cards: usize,
    pub prepared_tournament_cards: usize,
    card_revision: u64,
    pub started: bool,
    pub verdict_expanded: bool,
    pub session_id: Option<String>,
    pub active_cues: Vec<crate::fx::TimedCue>,
    pub anchor: Option<widgets::transcript::TranscriptAnchor>,
    pub top: usize,
    pub viewport: Rect,
    pub roster_area: Rect,
    pub roster_rows: usize,
    pub logo: Rect,
    pick_id: Option<MessageId>,
    epoch: u64,
    transcript_epoch: u64,
    artifact_signature: Option<(usize, usize, u16, Option<Cursor>)>,
    exchange_ids: std::collections::BTreeSet<MessageId>,
    live_checkpoints: BTreeMap<(WorkId, u32), MessageId>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
struct TerminalKey {
    version: u64,
    artifacts: usize,
    reports: usize,
    width: u16,
    expanded: bool,
    grid_collapsed: bool,
    export_with_id: bool,
    palette: crate::fx::ColorTier,
}
#[derive(Clone, Default)]
pub struct Graphics {
    pub tournament: Option<widgets::tournament::TournamentRects>,
    pub banners: Vec<(squad_core::banner::Banner, Rect)>,
    pub probe_connectors: Vec<(u16, u16)>,
    pub versus: Rect,
    pub scores: Vec<(u32, MemberNick, Rect)>,
    pub tug: Rect,
    pub verdict: Rect,
    pub winner: Rect,
    pub totals: Vec<Rect>,
    pub census_estimate: Rect,
    pub crosscheck_cells: Vec<(CellId, usize, Rect)>,
    pub survey: Vec<(String, Rect)>,
}
fn identity(id: impl ToString) -> MessageId {
    id.to_string().parse().expect("protocol UUID")
}
fn debate_title(session: &Session, owner: ContestId) -> Option<String> {
    let setup = session
        .snapshot
        .events
        .iter()
        .rev()
        .find_map(|event| match &event.content {
            EnvelopePayload::DebateSetup(s) if s.debate_id == owner => Some(s),
            _ => None,
        });
    setup
        .filter(|s| !s.instruction.trim().is_empty())
        .map(|s| s.instruction.clone())
        .or_else(|| {
            session
                .snapshot
                .events
                .iter()
                .rev()
                .find_map(|event| match &event.content {
                    EnvelopePayload::DebateOpening(s) if s.debate_id == owner => {
                        Some(s.topic_text.to_string())
                    }
                    _ => None,
                })
        })
        .or_else(|| setup.map(|s| s.topic_text.clone()))
}
fn rows(buffer: &Buffer, height: usize) -> Vec<Line<'static>> {
    let mut clean = buffer.clone();
    crate::markdown::sanitize_buffer(&mut clean);
    let buffer = &clean;
    (0..height.min(usize::from(buffer.area.height)))
        .map(|y| {
            let mut spans = Vec::new();
            for x in 0..buffer.area.width {
                let cell = &buffer[(x, y as u16)];
                // Wide glyph continuation cells are represented by the glyph itself.
                if x > 0
                    && unicode_width::UnicodeWidthStr::width(buffer[(x - 1, y as u16)].symbol()) > 1
                {
                    continue;
                }
                spans.push(Span::styled(cell.symbol().to_owned(), cell.style()));
            }
            Line::from(spans)
        })
        .collect()
}
impl Composed {
    /// The pinned bar spans the room, independently of the transcript sidebar.
    pub fn set_outcome_width(&mut self, width: u16) {
        if self.outcome_width != Some(width) {
            self.outcome_width = Some(width);
            self.outcome_dirty = true;
        }
    }
    pub fn dismiss_outcome(&mut self, id: Option<ContestId>) {
        self.dismissed_outcome = id.map(|id| {
            (
                id,
                self.terminal_signature
                    .iter()
                    .find(|(candidate, _)| *candidate == id)
                    .map_or(0, |(_, key)| key.version),
            )
        });
        self.outcome_bar.clear();
        self.signature = None;
    }
    /// Theme-switch-only invalidation: retained report rows contain concrete colours.
    pub(crate) fn invalidate_theme(&mut self) {
        self.terminal_cache.clear();
        self.invalidate_artifacts();
    }
    pub fn invalidate_artifacts(&mut self) {
        self.signature = None;
        self.artifact_signature = None;
    }
    pub fn toggle_verdict(&mut self) {
        self.verdict_expanded = !self.verdict_expanded;
        if self.anchor.is_none() {
            self.anchor = self.transcript.anchor_at(self.top);
        }
        if let Some((&id, _)) = self
            .graphics
            .iter()
            .rev()
            .find(|(_, g)| !g.verdict.is_empty())
        {
            self.anchor = Some(widgets::transcript::TranscriptAnchor {
                id,
                source_grapheme: 0,
                row_in_header: Some(0),
            });
        }
        self.signature = None;
        self.artifact_signature = None;
    }
    /// Moves the viewport by `delta` rows and returns true when it reached the live bottom.
    pub fn scroll(&mut self, delta: isize) -> bool {
        let bottom = self
            .transcript
            .total_rows()
            .saturating_sub(usize::from(self.viewport.height));
        let top = self.top.saturating_add_signed(delta).min(bottom);
        self.anchor = self.transcript.anchor_at(top);
        top >= bottom
    }
    pub fn prepare(&mut self, session: &Session, width: u16, palette: &Palette) {
        if self.epoch != session.presentation_epoch
            || self.transcript_epoch != session.transcript.epoch
        {
            self.transcript = TranscriptView::new(width);
            self.graphics.clear();
            self.terminal_cache.clear();
            self.signature = None;
            self.artifact_signature = None;
            self.pick_id = None;
            self.epoch = session.presentation_epoch;
            self.transcript_epoch = session.transcript.epoch;
        }
        let terminal_signature: Vec<_> = session
            .contests
            .iter()
            .filter_map(|(id, contest)| {
                let state = contest.state.as_ref()?;
                Some((
                    *id,
                    TerminalKey {
                        version: widgets::contest_status::identity(state).1,
                        artifacts: contest.artifacts.len(),
                        reports: contest.reports.len(),
                        width,
                        expanded: self.verdict_expanded,
                        grid_collapsed: contest.crosscheck.report_collapsed,
                        export_with_id: widgets::contest_status::export_needs_id(session, state),
                        palette: palette.tier,
                    },
                ))
            })
            .collect();
        if self.terminal_signature != terminal_signature || self.palette_tier != Some(palette.tier)
        {
            self.invalidate_artifacts();
            self.terminal_signature = terminal_signature;
            self.palette_tier = Some(palette.tier);
        }
        let signature = (
            session.snapshot.events.len(),
            session.transcript.cards.len(),
            session.transcript.revision as usize,
            width,
            session.snapshot.cursor,
        );
        if self.signature == Some(signature) && !self.outcome_dirty {
            return;
        }
        if !self.outcome_dirty
            && let Some((old_count, cards, revision, old_width, old_cursor)) = self.signature
            && signature.0 > old_count
            && (cards, revision, old_width) == (signature.1, signature.2, width)
            && session
                .snapshot
                .events
                .get(old_count.wrapping_sub(1))
                .map(|event| event.commit.seq)
                == old_cursor
        {
            let updates = session.snapshot.events[old_count..]
                .iter()
                .map(|event| {
                    let EnvelopePayload::ContestReport(report) = &event.content else {
                        return None;
                    };
                    let chunk = report.entry_checkpoint()?;
                    let id = *self
                        .live_checkpoints
                        .get(&(chunk.generation.work_id, chunk.generation.attempt))?;
                    self.transcript.message(id)?;
                    Some((id, chunk.text))
                })
                .collect::<Option<Vec<_>>>();
            if let Some(updates) = updates {
                for (id, text) in updates {
                    self.transcript.append_checkpoint(id, &text);
                }
                self.signature = Some(signature);
                return;
            }
        }
        self.outcome_dirty = false;
        let full = self.signature.is_none_or(|old| old.1 > signature.1);
        if full {
            let mut retained = std::collections::BTreeSet::new();
            retained.extend(
                session
                    .transcript
                    .cards
                    .keys()
                    .filter(|id| !session.debate_messages.contains(id))
                    .copied(),
            );
            retained.extend(session.contests.keys().map(identity));
            retained.extend(session.contests.values().filter_map(|v| {
                v.verdict
                    .as_ref()
                    .map(|v| v.completed.generation.message_id)
            }));
            retained.extend(session.cases.keys().map(identity));
            self.transcript.retain(|id| retained.contains(&id));
        }
        let pick_id = session
            .pick
            .as_ref()
            .map(|pick| identity(pick.request.contest_id));
        if self.pick_id != pick_id
            && let Some(previous) = self.pick_id
        {
            self.transcript.retain(|id| id != previous);
        }
        self.pick_id = pick_id;
        self.outcome_bar.clear();
        if let Some(lifecycle) = session.latest_lifecycle()
            && (lifecycle.status == crate::session::LifecycleStatus::HumanWaiting
                || self.dismissed_outcome
                    != Some((
                        lifecycle.id,
                        session
                            .contests
                            .get(&lifecycle.id)
                            .and_then(|v| v.state.as_ref())
                            .map_or(0, |s| widgets::contest_status::identity(s).1),
                    )))
            && lifecycle.status != crate::session::LifecycleStatus::Running
        {
            self.outcome_bar = vec![
                if lifecycle.status == crate::session::LifecycleStatus::HumanWaiting {
                    let prompt = session
                        .snapshot
                        .context
                        .pending_human
                        .as_ref()
                        .filter(|p| p.contest_id == lifecycle.id)
                        .map(|p| p.prompt.as_str())
                        .unwrap_or_else(|| {
                            if session
                                .pick
                                .as_ref()
                                .is_some_and(|p| p.request.contest_id == lifecycle.id)
                            {
                                "Choose participants"
                            } else {
                                crate::pause::review_prompt(lifecycle.kind)
                            }
                        });
                    format!(
                        "{} · {} · {}",
                        lifecycle.kind.as_str(),
                        lifecycle.status.label(),
                        prompt.split_whitespace().collect::<Vec<_>>().join(" ")
                    )
                } else {
                    format!("{} · {}", lifecycle.kind.as_str(), lifecycle.status.label())
                },
                if lifecycle.status.is_terminal() {
                    format!(
                        "{} · {} dismiss",
                        lifecycle.next_actions,
                        crate::help::bindings::key(crate::help::bindings::Action::Escape)
                    )
                } else {
                    let suffix = format!(
                        " · {} help",
                        crate::help::bindings::key(crate::help::bindings::Action::Help)
                    );
                    let actions = crate::pause::default_row(&session.command_context())
                        .unwrap_or_else(|| lifecycle.next_actions.clone());
                    let available = usize::from(self.outcome_width.unwrap_or(width))
                        .saturating_sub(crate::text::display_width(&suffix));
                    format!(
                        "{}{suffix}",
                        widgets::contest_status::fit_summary(&actions, available)
                    )
                },
            ];
        }
        self.signature = Some(signature);
        self.transcript.resize(width);
        let body_width = width.saturating_sub(1);
        let mut models = Vec::new();
        let mut tournament_order = None;
        let mut ids = if full {
            session.transcript.cards.keys().copied().collect::<Vec<_>>()
        } else {
            session
                .transcript
                .changed_since(self.card_revision)
                .collect::<Vec<_>>()
        };
        self.card_revision = session.transcript.revision;
        // Replies that failed the same way share one card; a card whose group changed is redone.
        let failures = crate::failure_groups::collapse(session, self.verdict_expanded);
        if failures != self.failure_groups {
            ids.extend(self.failure_groups.members.iter().chain(&failures.members));
            ids.sort_unstable();
            ids.dedup();
        }
        self.failure_groups = failures;
        for id in ids {
            self.prepared_cards += 1;
            let Some(card) = session.transcript.cards.get(&id) else {
                continue;
            };
            let live_tournament = !card.complete
                && session.debate_streams.get(&card.id).is_some_and(|delta| {
                    delta.case_id.is_none()
                        && delta.contest_id.is_some_and(|id| {
                            session
                                .tournaments
                                .get(&id)
                                .is_some_and(|view| view.state == "ANSWERING")
                        })
                });
            if live_tournament && !self.verdict_expanded {
                let mut model =
                    TranscriptMessage::new(card.id, format!("{} · submitting", card.author), "");
                model.complete = false;
                model.push_literal(&card.text);
                models.push(model);
                continue;
            }
            if session.debate_messages.contains(&card.id) {
                if self.transcript.message(card.id).is_some() {
                    self.transcript.retain(|id| id != card.id);
                }
                continue;
            }
            if self.failure_groups.hidden.contains(&card.id) {
                self.transcript.retain(|id| id != card.id);
                continue;
            }
            let replacement = session.transcript.superseded.get(&card.id).copied();
            let state = card.state(replacement.is_some());
            let author = match &card.author {
                Actor::Member(n) => n.to_string(),
                Actor::Me => "me".into(),
                Actor::Judge => "judge".into(),
                Actor::System => "system".into(),
            };
            let structured = crate::transcript::structured_body(&card.text);
            let body = if !self.verdict_expanded && card.author != Actor::Me && structured {
                if card.complete {
                    "Structured reply received · F7 shows the full reply."
                } else {
                    "Preparing a structured reply · F7 details."
                }
            } else {
                &card.text
            };
            let mut model = TranscriptMessage::new(card.id, author, body);
            let grill_source = session
                .snapshot
                .events
                .iter()
                .rev()
                .find_map(|event| match &event.content {
                    EnvelopePayload::ContestState(ContestState::Selection(selection))
                        if selection.kind == ContestKind::Grill
                            && selection
                                .answers
                                .iter()
                                .any(|answer| answer.message_id == card.id) =>
                    {
                        Some(selection.contest_id)
                    }
                    _ => None,
                });
            if let Some(contest) = grill_source {
                let selected =
                    session
                        .snapshot
                        .events
                        .iter()
                        .find_map(|event| match &event.content {
                            EnvelopePayload::GrillSetup(setup) if setup.contest_id == contest => {
                                Some(setup.source_message_id == card.id)
                            }
                            _ => None,
                        });
                model.before_body.push(Line::raw(match selected {
                    Some(true) => "Selected source proposal; not the selected final plan.",
                    Some(false) => {
                        "Unselected source proposal; later questioning did not validate it."
                    }
                    None => "Source proposal; selection pending.",
                }));
                model
                    .before_body
                    .push(Line::raw(squad_core::export::advice::GRILL));
            }

            if card.complete
                && card.author != Actor::Me
                && model.source.contains('#')
                && model.source.contains(':')
            {
                model.source =
                    squad_protocol::human::deduplicate_finding_descriptions(&model.source);
            }
            if let Some(display) = session.followup_cards.get(&card.id) {
                let attachment = if session.execution_in_flight() {
                    let title = display
                        .attachment
                        .split_once(" · ")
                        .map_or(display.attachment.as_str(), |(title, _)| title);
                    format!(
                        "{title} · {} to view",
                        crate::help::bindings::key(crate::help::bindings::Action::Detail)
                    )
                } else {
                    display.attachment.clone()
                };
                model.after_body.push(Line::raw(attachment));
            }
            model.slot = session
                .snapshot
                .context
                .roster
                .iter()
                .position(|n| n.as_str() == model.author)
                .unwrap_or(0);
            model.attempt = card.attempt;
            model.complete = card.complete;
            model.status = state.label().into();
            match state {
                crate::transcript::CardState::Superseded => {
                    let by = replacement
                        .and_then(|id| session.transcript.cards.get(&id))
                        .map_or_else(
                            || "a replacement reply".to_owned(),
                            |c| match &c.author {
                                Actor::Member(n) => format!("@{n}"),
                                _ => "a replacement reply".to_owned(),
                            },
                        );
                    model.before_body.push(Line::raw(format!(
                        "⟳ Replaced by {by}. This earlier attempt is kept for reference."
                    )));
                }
                crate::transcript::CardState::Incomplete(cancelled) => {
                    if let Some(others) = self.failure_groups.leaders.get(&card.id) {
                        let key = crate::help::bindings::key(crate::help::bindings::Action::Detail);
                        model.status = format!("{} · {} members", model.status, others.len() + 1);
                        model.after_body.push(Line::raw(format!(
                            "Failed the same way: {} · {key} {}",
                            others.join(", "),
                            if self.verdict_expanded {
                                "collapses"
                            } else {
                                "shows each"
                            },
                        )));
                    }
                    model.after_body.push(Line::raw(if cancelled {
                        "— Output stopped: cancelled before it finished."
                    } else {
                        "— Output stopped: this reply did not finish."
                    }));
                }
                _ => {}
            }
            models.push(model);
        }
        let artifact_signature = (
            session.snapshot.events.len(),
            session
                .debate_messages
                .iter()
                .filter_map(|id| session.transcript.cards.get(id))
                .map(|c| c.text.len())
                .sum(),
            width,
            session.snapshot.cursor,
        );
        if self.artifact_signature != Some(artifact_signature) {
            self.artifact_signature = Some(artifact_signature);
            self.graphics.clear();
            let expanded = self.verdict_expanded;
            let revision = session.snapshot.events.len() as u64;
            for (index, (id, source)) in session.debates.iter().enumerate() {
                let mut view = source.clone();
                view.number = index + 1;
                view.rounds
                    .iter_mut()
                    .for_each(|round| round.reasons_expanded = expanded);
                view.topic = debate_title(session, *id);
                if let (Some(setup), Some(topic)) = (&mut view.setup, &view.topic) {
                    setup.topic_text = topic.clone();
                }
                view.records = view.state.debaters.each_ref().map(|nick| {
                    session
                        .snapshot
                        .scoreboard
                        .iter()
                        .find(|s| &s.nick == nick)
                        .map_or((0, 0), |s| (s.wins as u32, s.losses as u32))
                });
                for (message, delta) in &session.debate_streams {
                    if let Some(card) = session.transcript.cards.get(message)
                        && let Actor::Member(nick) = &card.author
                    {
                        view.update_stream(nick, delta, &card.text);
                    }
                }
                view.prepare_banners(body_width, &mut self.banners);
                let mut scratch = Buffer::empty(Rect::new(0, 0, body_width, 512));
                let rect = scratch.area;
                let mut geometry = widgets::debate::render(&view, rect, &mut scratch, palette);
                if geometry.content_height > usize::from(scratch.area.height) {
                    scratch = Buffer::empty(Rect::new(
                        0,
                        0,
                        body_width,
                        u16::try_from(geometry.content_height).unwrap_or(u16::MAX),
                    ));
                    geometry = widgets::debate::render(&view, scratch.area, &mut scratch, palette);
                }
                let mut model = TranscriptMessage::new(identity(id), "DEBATE", "");
                model.widget_rows = rows(&scratch, geometry.content_height);
                model.presentation.revision = session.snapshot.events.len() as u64;
                self.graphics.insert(
                    model.id,
                    Graphics {
                        banners: geometry.banners,
                        versus: geometry.versus_card,
                        scores: geometry.score_cells,
                        tug: geometry.tug_bar,
                        ..Default::default()
                    },
                );
                models.push(model);
                if let Some(value) = session.contests.get(id).and_then(|c| c.verdict.as_ref()) {
                    let mut verdict = match widgets::verdict::VerdictView::from_debate(
                        value,
                        &view.state.debaters,
                    ) {
                        Ok(verdict) => verdict,
                        Err(_) => {
                            let mut model = TranscriptMessage::new(
                                value.completed.generation.message_id,
                                "JUDGE",
                                "Verdict could not be verified.\nUse /export debate to inspect the evidence, then start a new $debate.",
                            );
                            model.presentation.revision = revision;
                            models.push(model);
                            continue;
                        }
                    };
                    verdict.substitution_warning =
                        session.snapshot.events.iter().rev().find_map(|event| {
                            match &event.content {
                                EnvelopePayload::DebatePreflight(p) if p.debate_id == *id => {
                                    p.warning.as_ref().map(ToString::to_string)
                                }
                                _ => None,
                            }
                        });
                    let judge_name = judge_name(session, value.completed.model.as_str());
                    verdict.judge_model = judge_name.clone();
                    if let Some(warning) = &mut verdict.substitution_warning {
                        *warning = warning.replace(value.completed.model.as_str(), &judge_name);
                    }
                    if self.verdict_expanded {
                        verdict.judge_model = format!("{judge_name} ({})", value.completed.model);
                    }
                    verdict.show_criterion_reasons = self.verdict_expanded;
                    verdict.show_hints = !self.completion_footer;
                    verdict.prepare_banner(body_width.saturating_sub(2), &mut self.banners);
                    verdict.round_scores = session.contests[id].scores.values().cloned().collect();
                    let rect = scratch.area;
                    let geometry = widgets::verdict::render(&verdict, rect, &mut scratch, palette);
                    let mut model =
                        TranscriptMessage::new(value.completed.generation.message_id, "JUDGE", "");
                    model.widget_rows = rows(&scratch, geometry.content_height);
                    self.graphics.insert(
                        model.id,
                        Graphics {
                            verdict: geometry.card,
                            winner: geometry.winner,
                            totals: geometry.totals,
                            ..Default::default()
                        },
                    );
                    models.push(model);
                }
            }
            for (id, source) in &session.census {
                if session
                    .contests
                    .get(id)
                    .and_then(|c| c.outcome())
                    .is_some_and(|o| o != widgets::contest_status::RunOutcome::Running)
                {
                    continue;
                }
                let mut view = source.clone();
                view.details_expanded = self.verdict_expanded;
                let mut scratch = Buffer::empty(Rect::new(0, 0, body_width, 2048));
                let shapes = widgets::census::render(&view, scratch.area, &mut scratch, palette);
                self.graphics.insert(
                    identity(id),
                    Graphics {
                        banners: vec![(squad_core::banner::Banner::Census, shapes.banner)],
                        census_estimate: shapes.estimate_graphic,
                        ..Default::default()
                    },
                );
                let height = (0..2048)
                    .rfind(|y| (0..body_width).any(|x| scratch[(x, *y)].symbol() != " "))
                    .map_or(0, |y| usize::from(y) + 1);
                let mut model = TranscriptMessage::new(identity(id), "CENSUS", "");
                model.widget_rows = rows(&scratch, height);
                models.push(model);
            }
            for (id, source) in &session.cases {
                if matches!(
                    source.opened.material,
                    squad_protocol::CaseMaterial::Tournament { .. }
                ) {
                    continue;
                }
                let mut view = source.clone();
                if let Some(owner) = view.opened.contest_id.or(view.opened.debate_id) {
                    view.settled |= session
                        .contest_lifecycle(owner)
                        .is_some_and(|s| s.status.is_terminal());
                }
                if let Some(owner) = view.opened.contest_id.or(view.opened.debate_id)
                    && let CaseMaterial::Debate { setup, .. } = &mut view.opened.material
                    && let Some(topic) = debate_title(session, owner)
                {
                    setup.topic_text = topic;
                }
                view.debate_status = view
                    .opened
                    .debate_id
                    .or(view.opened.contest_id)
                    .and_then(|id| session.contests.get(&id))
                    .and_then(|c| c.debate.as_ref())
                    .map(|s| s.state.clone());
                view.judge_name = judge_name(session, view.opened.judge_model.as_str());
                if let Some(warning) = &mut view.warning {
                    *warning = warning.replace(view.opened.judge_model.as_str(), &view.judge_name);
                }
                if expanded {
                    view.judge_name = format!("{} ({})", view.judge_name, view.opened.judge_model);
                }
                for entry in &view.entries {
                    if let widgets::case::CaseEntry::Ruling(ruling) = entry {
                        let name = judge_name(session, ruling.completed.model.as_str());
                        let label = if expanded {
                            format!("{name} ({})", ruling.completed.model)
                        } else {
                            name
                        };
                        view.ruling_names
                            .insert(ruling.completed.model.to_string(), label);
                    }
                }
                let view = &view;
                let mut scratch = Buffer::empty(Rect::new(0, 0, body_width, 512));
                let rect = scratch.area;
                let mut geometry = widgets::case::render(view, rect, &mut scratch, palette);
                if geometry.content_height > usize::from(scratch.area.height) {
                    scratch = Buffer::empty(Rect::new(
                        0,
                        0,
                        body_width,
                        u16::try_from(geometry.content_height).unwrap_or(u16::MAX),
                    ));
                    geometry = widgets::case::render(view, scratch.area, &mut scratch, palette);
                }
                let mut model = TranscriptMessage::new(identity(id), "CASE", "");
                model.widget_rows = rows(&scratch, geometry.content_height);
                model.presentation.expanded = !view.collapsed;
                model.presentation.report_revision = revision;
                models.push(model);
            }
            if expanded {
                let hidden = session
                    .snapshot
                    .events
                    .iter()
                    .filter_map(|event| match &event.content {
                        EnvelopePayload::TournamentEntry(_) => {
                            Some(MessageId::from_event(event.base.id))
                        }
                        EnvelopePayload::ContestReport(report)
                            if report.data.get("peerBallot").is_some() =>
                        {
                            Some(MessageId::from_event(event.base.id))
                        }
                        _ => None,
                    })
                    .collect::<std::collections::BTreeSet<_>>();
                self.transcript.retain(|id| !hidden.contains(&id));
            }
            let exchange = widgets::tournament::exchange::cards(
                &session.snapshot.events,
                expanded,
                session.full_log_path.as_deref(),
                &session.tournament_entry_changes,
                session.archived_tournament_through,
            );
            self.live_checkpoints = exchange
                .iter()
                .filter_map(|card| card.checkpoint.map(|key| (key, card.id)))
                .collect();
            self.prepared_tournament_cards += exchange.len();
            let exchange_ids = exchange
                .iter()
                .map(|card| card.id)
                .collect::<std::collections::BTreeSet<_>>();
            if self.exchange_ids != exchange_ids {
                self.transcript
                    .retain(|id| !self.exchange_ids.contains(&id) || exchange_ids.contains(&id));
                self.exchange_ids = exchange_ids;
            }
            if !exchange.is_empty() {
                let mut order = std::collections::BTreeMap::new();
                let mut work_order = std::collections::BTreeMap::new();
                for event in &session.snapshot.events {
                    order.insert(MessageId::from_event(event.base.id), event.commit.seq);
                    match &event.content {
                        EnvelopePayload::UserMessage(message) => {
                            order.insert(message.input.message_id, event.commit.seq);
                        }
                        EnvelopePayload::MessageFinal(message) => {
                            order.insert(message.completed.generation.message_id, event.commit.seq);
                        }
                        EnvelopePayload::WorkState(work) => {
                            work_order.insert(work.work_id, event.commit.seq);
                        }
                        _ => {}
                    }
                }
                for reply in session.transcript.cards.values() {
                    if let Some(seq) = reply.work_id.and_then(|id| work_order.get(&id)) {
                        order.entry(reply.id).or_insert(*seq);
                    }
                }
                tournament_order = Some(order);
                models.extend(exchange);
            }
            for (id, source) in &session.grills {
                if session
                    .contests
                    .get(id)
                    .and_then(|c| c.outcome())
                    .is_some_and(|o| o != widgets::contest_status::RunOutcome::Running)
                {
                    continue;
                }
                let mut view = source.clone();
                if expanded {
                    view.appendix_expanded = true;
                    view.plans
                        .iter_mut()
                        .for_each(|plan| plan.expanded = Some(true));
                }
                let view = &view;
                let mut scratch = Buffer::empty(Rect::new(0, 0, body_width, 4096));
                let area = scratch.area;
                widgets::grill::render(view, area, &mut scratch, palette);
                let height = (0..area.height)
                    .rfind(|y| (0..body_width).any(|x| scratch[(x, *y)].symbol() != " "))
                    .map_or(0, |y| usize::from(y) + 1);
                let mut model = TranscriptMessage::new(identity(id), "GRILL", "");
                model.widget_rows = rows(&scratch, height);
                model.presentation.revision = revision;
                model.presentation.expanded = view.expanded;
                model.presentation.appendix_expanded = view.appendix_expanded;
                model.presentation.rankings_expanded =
                    view.plans.iter().all(|p| p.expanded == Some(true));
                models.push(model);
            }
            for (id, source) in &session.probes {
                if session
                    .contests
                    .get(id)
                    .and_then(|c| c.outcome())
                    .is_some_and(|o| o != widgets::contest_status::RunOutcome::Running)
                {
                    continue;
                }
                let mut view = source.clone();
                view.banner_art = Some(
                    self.banners.get(
                        "PROBE",
                        view.banner_mode
                            .unwrap_or(squad_core::banner::BannerMode::On),
                        body_width,
                    ),
                );
                let mut scratch = Buffer::empty(Rect::new(0, 0, body_width, 4096));
                let geometry = widgets::probe::render(&view, scratch.area, &mut scratch, palette);
                let mut model = TranscriptMessage::new(identity(id), "PROBE", "");
                model.widget_rows = rows(&scratch, geometry.content_height);
                model.presentation.expanded = !view.matrix_collapsed;
                model.presentation.report_revision = revision;
                self.graphics.insert(
                    model.id,
                    Graphics {
                        banners: vec![(squad_core::banner::Banner::Probe, geometry.banner)],
                        probe_connectors: geometry.connectors,
                        ..Default::default()
                    },
                );
                models.push(model);
            }
            for (id, contest) in &session.contests {
                if contest
                    .outcome()
                    .is_some_and(|o| o != widgets::contest_status::RunOutcome::Running)
                {
                    continue;
                }
                if contest.crosscheck.state.is_some() {
                    let height = contest
                        .crosscheck
                        .lines()
                        .iter()
                        .map(|line| line.width().div_ceil(usize::from(body_width.max(1))) * 2 + 1)
                        .sum::<usize>()
                        .min(usize::from(u16::MAX)) as u16;
                    let mut scratch = Buffer::empty(Rect::new(0, 0, body_width, height));
                    widgets::crosscheck::render(
                        &contest.crosscheck,
                        scratch.area,
                        &mut scratch,
                        palette,
                    );
                    let height = (0..scratch.area.height)
                        .rfind(|y| (0..body_width).any(|x| scratch[(x, *y)].symbol() != " "))
                        .map_or(0, |y| usize::from(y) + 1);
                    let mut cells = vec![];
                    if body_width >= 36
                        && let Some(grid) = &contest.crosscheck.grid
                    {
                        let headers = (0..scratch.area.height)
                            .filter_map(|y| {
                                let key = (0..36)
                                    .map(|x| scratch[(x, y)].symbol())
                                    .collect::<String>();
                                key.parse::<CellId>().ok().map(|id| (id, y))
                            })
                            .collect::<BTreeMap<_, _>>();
                        for (index, cell) in grid.cells.iter().enumerate() {
                            if let Some(y) = headers.get(&cell.cell_id) {
                                cells.push((cell.cell_id, index, Rect::new(0, *y, body_width, 1)));
                            }
                        }
                    }
                    self.graphics.insert(
                        identity(id),
                        Graphics {
                            crosscheck_cells: cells,
                            ..Default::default()
                        },
                    );
                    let mut model = TranscriptMessage::new(identity(id), "CROSSCHECK", "");
                    model.widget_rows = rows(&scratch, height);
                    model.presentation.expanded = contest.crosscheck.collapsed_cells.is_empty();
                    model.presentation.report_revision = revision;
                    models.push(model);
                    continue;
                }
                if let Some(view) = &contest.survey {
                    let mut scratch = Buffer::empty(Rect::new(0, 0, body_width, 4096));
                    let area = scratch.area;
                    let (height, banner, survey) =
                        widgets::survey::render_geometry(view, area, &mut scratch);
                    self.graphics.insert(
                        identity(id),
                        Graphics {
                            banners: vec![(squad_core::banner::Banner::Survey, banner)],
                            survey,
                            ..Default::default()
                        },
                    );
                    let mut model = TranscriptMessage::new(identity(id), "SURVEY", "");
                    model.widget_rows = rows(&scratch, height);
                    model.presentation.expanded = !view.collapsed;
                    model.presentation.report_revision = revision;
                    models.push(model);
                    continue;
                }
                let styled = match &contest.state {
                    Some(ContestState::BlowItUp(_)) => {
                        let mut view = contest.blow_it_up.clone();
                        view.killed_expanded = expanded;
                        Some(("BLOW IT UP", widgets::blow_it_up::styled_lines(&view)))
                    }
                    Some(ContestState::NegativeNancy(_)) => {
                        let mut view = contest.negative_nancy.clone();
                        view.details_expanded = expanded;
                        Some((
                            "Reasons this will fail",
                            widgets::negative_nancy::styled_lines(&view),
                        ))
                    }
                    Some(ContestState::Debugging(_)) => Some((
                        "DEBUG",
                        widgets::debugging::styled_lines(&contest.debugging),
                    )),
                    _ => None,
                };
                if let Some((title, lines)) = styled {
                    let mut model = TranscriptMessage::new(identity(id), title, "");
                    let height = lines
                        .iter()
                        .map(|l| l.width().div_ceil(usize::from(body_width.max(1))) * 2 + 1)
                        .sum::<usize>()
                        .min(usize::from(u16::MAX)) as u16;
                    let mut scratch = Buffer::empty(Rect::new(0, 0, body_width, height));
                    ratatui::widgets::Widget::render(
                        ratatui::widgets::Paragraph::new(lines)
                            .wrap(ratatui::widgets::Wrap { trim: false }),
                        scratch.area,
                        &mut scratch,
                    );
                    let height = (0..scratch.area.height)
                        .rfind(|y| (0..body_width).any(|x| scratch[(x, *y)].symbol() != " "))
                        .map_or(0, |y| usize::from(y) + 1);
                    model.widget_rows = rows(&scratch, height);
                    model.presentation.expanded = expanded;
                    model.presentation.report_revision = revision;
                    models.push(model);
                    continue;
                }
                let mode_lines = match &contest.state {
                    Some(ContestState::Forge(_)) => widgets::forge::render(&contest.forge),
                    Some(ContestState::Tune(_)) => widgets::tune::render(&contest.tune),
                    Some(ContestState::BassAckwardsPrd(_)) => {
                        widgets::bass_ackwards_prd::render(&contest.bass_ackwards_prd)
                    }
                    Some(ContestState::Forecast(_)) => widgets::forecast::render(&contest.forecast),
                    Some(ContestState::Decide(_)) => widgets::decide::render(&contest.decide),
                    Some(ContestState::Negotiate(_)) => widgets::negotiate::render_width(
                        &contest.negotiate,
                        usize::from(body_width),
                    ),
                    Some(ContestState::BlowItUp(_)) => {
                        widgets::blow_it_up::render(&contest.blow_it_up)
                    }
                    Some(ContestState::NegativeNancy(_)) => {
                        widgets::negative_nancy::render(&contest.negative_nancy)
                    }
                    Some(ContestState::Readback(_)) => widgets::readback::render(&contest.readback),
                    Some(ContestState::Debugging(_)) => {
                        widgets::debugging::render(&contest.debugging)
                    }
                    Some(ContestState::Trace(_)) => widgets::trace::render(&contest.trace),
                    Some(ContestState::Rank(_)) => widgets::rank::render(&contest.rank),
                    _ => vec![],
                };
                if !mode_lines.is_empty() {
                    let mut model =
                        TranscriptMessage::new(identity(id), "CONTEST", mode_lines.join("\n"));
                    model.presentation.report_revision = revision;
                    models.push(model);
                    continue;
                }
                if let Some(ContestState::Generic(state)) = &contest.state {
                    let mut scratch = Buffer::empty(Rect::new(0, 0, body_width, 128));
                    let rect = scratch.area;
                    match state.kind {
                        ContestKind::Grill => {
                            let mut view = widgets::grill::GrillView::new("", vec![]);
                            view.apply_state(state);
                            widgets::grill::render(&view, rect, &mut scratch, palette);
                        }
                        ContestKind::Tournament => {
                            let mut view = widgets::tournament::TournamentView::new("", vec![]);
                            view.apply_state(state);
                            widgets::tournament::render(&view, rect, &mut scratch, palette);
                        }
                        _ => continue,
                    }
                    let height = (0..128)
                        .rfind(|y| (0..body_width).any(|x| scratch[(x, *y)].symbol() != " "))
                        .map_or(0, |y| usize::from(y) + 1);
                    let mut model = TranscriptMessage::new(
                        identity(id),
                        squad_protocol::human::label(&state.kind),
                        "",
                    );
                    model.widget_rows = rows(&scratch, height);
                    models.push(model);
                }
            }
            if let Some(pending) = session.pending_human() {
                let model = TranscriptMessage::new(
                    identity(pending.contest_id),
                    pending.kind.as_str().to_uppercase(),
                    widgets::human_step::lines(pending).join("\n"),
                );
                models.push(model);
            }
            if let Some(pick) = &session.pick {
                let mut view = widgets::pick::PickView::new(
                    if pick.request.kind == ContestKind::Grill {
                        widgets::pick::PickKind::Grill
                    } else {
                        widgets::pick::PickKind::Debate
                    },
                    // The banner is the card's heading already; it is not the question.
                    "",
                    pick.request
                        .eligible
                        .iter()
                        .map(|nick| widgets::pick::Candidate {
                            nick: nick.to_string(),
                            eligible: true,
                            status: "answered".into(),
                            answer: String::new(),
                        })
                        .collect(),
                );
                view.id = Some(pick.request.contest_id);
                view.status = widgets::pick::PickStatus::Pending;
                let mut scratch = Buffer::empty(Rect::new(0, 0, body_width, 64));
                let rect = scratch.area;
                widgets::pick::render(&view, rect, &mut scratch, palette);
                let height = (0..64)
                    .rfind(|y| (0..body_width).any(|x| scratch[(x, *y)].symbol() != " "))
                    .map_or(0, |y| usize::from(y) + 1);
                let mut model =
                    TranscriptMessage::new(identity(pick.request.contest_id), "PICK", "");
                model.widget_rows = rows(&scratch, height);
                model.presentation.pick_revision = revision + pick.request.eligible.len() as u64;
                models.push(model);
            }
            // Terminal state owns the card, regardless of which mode last painted a phase.
            // Keep reports, but never carry pending rounds, work rows or judge placeholders
            // across this boundary. This also covers cancelled preflight/selection cards.
            for (id, contest) in &session.contests {
                let Some(state) = &contest.state else {
                    continue;
                };
                if contest.outcome() == Some(widgets::contest_status::RunOutcome::Running) {
                    continue;
                }
                if matches!(state, ContestState::Tournament(_))
                    && session
                        .tournaments
                        .get(id)
                        .is_some_and(|view| !view.prompt.is_empty())
                {
                    continue;
                }
                let cache_key = TerminalKey {
                    version: widgets::contest_status::identity(state).1,
                    artifacts: contest.artifacts.len(),
                    reports: contest.reports.len(),
                    width,
                    expanded,
                    grid_collapsed: contest.crosscheck.report_collapsed,
                    export_with_id: widgets::contest_status::export_needs_id(session, state),
                    palette: palette.tier,
                };
                if let Some((key, model)) = self.terminal_cache.get(id)
                    && *key == cache_key
                {
                    models.retain(|m| m.id != identity(id));
                    self.graphics.remove(&identity(id));
                    models.push(model.clone());
                    continue;
                }
                let Some(mut lines) = widgets::contest_status::terminal_lines(state) else {
                    continue;
                };
                let lifecycle = session.contest_lifecycle(*id);
                let superseded = lifecycle.as_ref().filter(|lifecycle| {
                    lifecycle.status == crate::session::LifecycleStatus::Superseded
                });
                if let Some(lifecycle) = &lifecycle {
                    lines[0] = lifecycle.status.label().into();
                }
                if superseded.is_some() {
                    // The recorded refusal stays visible, but its old retry
                    // instruction no longer describes the active stage.
                    lines.truncate(2);
                }
                if matches!(state, ContestState::Debate(s) if matches!(s.state, DebateStatus::Stopped | DebateStatus::CompleteUnjudged | DebateStatus::Failed))
                    && contest.verdict.is_none()
                {
                    lines.push("[/judge] Final verdict using existing scores".into());
                }
                let mut styled_report = match state {
                    ContestState::BlowItUp(_) => {
                        let mut view = contest.blow_it_up.clone();
                        view.killed_expanded = expanded;
                        widgets::blow_it_up::terminal_report(&view)
                    }
                    ContestState::NegativeNancy(_) => {
                        let mut view = contest.negative_nancy.clone();
                        view.details_expanded = expanded;
                        widgets::negative_nancy::terminal_report(&view)
                    }
                    ContestState::Negotiate(_) => {
                        let mut report = contest.negotiate.clone();
                        report.artifacts.retain(|_, artifact| {
                            artifact.artifact_kind.as_str() == "negotiate.report"
                        });
                        widgets::negotiate::terminal_report(&report, usize::from(body_width))
                            .into_iter()
                            .map(Line::from)
                            .collect()
                    }
                    ContestState::Debugging(s)
                        if !expanded
                            || !contest.artifacts.values().any(|a| {
                                a.audience == Some(ArtifactAudience::Human)
                                    && a.artifact_kind.as_str() == "debug.report"
                                    && a.body.as_ref().is_some_and(|body| {
                                        squad_protocol::validation::decode::<
                                            squad_protocol::debugging::DebuggingReport,
                                        >(body)
                                        .is_ok()
                                    })
                            }) =>
                    {
                        let mut view = contest.debugging.clone();
                        view.state = Some(s.clone());
                        view.artifacts = contest
                            .artifacts
                            .iter()
                            .filter(|(_, a)| {
                                widgets::contest_status::artifact_mode(a)
                                    == Some(ContestKind::Debugging)
                                    && a.audience == Some(ArtifactAudience::Human)
                            })
                            .map(|(id, a)| (*id, a.clone()))
                            .collect();
                        widgets::debugging::terminal_report(&view)
                    }
                    _ => vec![],
                };
                self.terminal_exports += 1;
                let mut reports = squad_core::export::ExportSnapshot::default();
                let mut has_final_report = false;
                for event in &session.snapshot.events {
                    let belongs = match &event.content {
                        EnvelopePayload::ContestArtifact(a) => a.contest_id == *id,
                        EnvelopePayload::SurveyReport(r) => r.contest_id == *id,
                        EnvelopePayload::CensusReport(r) => r.contest_id == *id,
                        EnvelopePayload::CrosscheckReport(r) => r.contest_id == *id,
                        EnvelopePayload::ProbeReport(r) => r.contest_id == *id,
                        EnvelopePayload::GrillComplete(r) => r.contest_id == *id,
                        EnvelopePayload::GrillPlan(r) => r.contest_id == *id,
                        _ => false,
                    };
                    if !belongs {
                        continue;
                    }
                    match &event.content {
                        EnvelopePayload::CrosscheckReport(r) => {
                            lines.push(format!("Coverage: {} cases", r.ledger.len()))
                        }
                        EnvelopePayload::SurveyReport(r) => lines.push(format!(
                            "Claim map: {} consensus · {} contested",
                            r.report.consensus.len(),
                            r.report.contested.len()
                        )),
                        _ => {}
                    }
                    if let Some(report) =
                        widgets::contest_status::terminal_report_details(&event.content, expanded)
                    {
                        has_final_report |= matches!(&event.content, EnvelopePayload::ContestArtifact(a) if a.artifact_kind.as_str().ends_with(".report"));
                        if styled_report.is_empty() {
                            lines.push(report);
                        }
                    } else if !matches!(event.content, EnvelopePayload::ContestArtifact(_)) {
                        reports.events.push(event.clone());
                    }
                }
                if !expanded {
                    let final_plan = reports.events.iter().rev().find_map(|event| {
                        matches!(event.content, EnvelopePayload::GrillPlan(_))
                            .then_some(event.base.id)
                    });
                    reports.events.retain(|event| {
                        !matches!(event.content, EnvelopePayload::GrillPlan(_))
                            || Some(event.base.id) == final_plan
                    });
                }
                if !reports.events.is_empty()
                    && let Ok(report) =
                        squad_core::export::render(&reports, ExportScope::Room, None)
                {
                    lines.push(widgets::contest_status::presentation_report_for(
                        Some(widgets::contest_status::identity(state).2),
                        report.trim_start_matches("# Squad transcript\n\n"),
                    ));
                }
                if let Some(view) = session.debates.get(id) {
                    if let Some(topic) = debate_title(session, *id) {
                        lines.push(topic);
                    }
                    for round in &view.rounds {
                        for turn in &round.turns {
                            if turn.is_final {
                                lines.push(format!(
                                    "Round {} · @{}\n{}",
                                    round.round, turn.nick, turn.text
                                ));
                            }
                        }
                    }
                }
                if !has_final_report && lines.len() == 3 {
                    let summary = widgets::contest_status::result_summary(session, state);
                    if !summary.starts_with("No ") {
                        lines.push(summary);
                    }
                }
                if let Some(tournament) = session.tournaments.get(id)
                    && !tournament.placements.is_empty()
                {
                    lines.push("Final placements".into());
                    lines.extend(
                        tournament
                            .placements
                            .iter()
                            .enumerate()
                            .map(|(index, nick)| format!("{}. @{nick}", index + 1)),
                    );
                }
                if self.completion_footer
                    && widgets::contest_status::outcome(state)
                        == widgets::contest_status::RunOutcome::Complete
                {
                    for line in &mut lines {
                        *line = line
                            .lines()
                            .filter(|row| {
                                !row.starts_with("Next:") && *row != "Save the result: /save"
                            })
                            .collect::<Vec<_>>()
                            .join("\n");
                    }
                }
                let key = identity(id);
                models.retain(|model| model.id != key);
                self.graphics.remove(&key);
                let kind = serde_json::to_value(state).expect("serializable state");
                let title =
                    if matches!(state, ContestState::Generic(_) | ContestState::Selection(_)) {
                        kind["state"]["kind"].as_str()
                    } else {
                        kind["kind"].as_str()
                    }
                    .unwrap_or("contest")
                    .to_uppercase();
                if !expanded {
                    lines = lines
                        .into_iter()
                        .map(|s| {
                            widgets::contest_status::compact_report_for_width(
                                &s,
                                usize::from(body_width),
                            )
                        })
                        .collect();
                }
                let action = if let Some(lifecycle) = superseded {
                    lifecycle.next_actions.clone()
                } else if !expanded && widgets::contest_status::export_needs_id(session, state) {
                    "F7 details: export this earlier result".into()
                } else {
                    widgets::contest_status::action_row(session, state)
                };
                let show_action = !self.completion_footer
                    || widgets::contest_status::outcome(state)
                        != widgets::contest_status::RunOutcome::Complete;
                if show_action {
                    lines.push(action.clone());
                }
                if self.completion_footer && !show_action {
                    styled_report.retain(|line| {
                        let text = line.to_string();
                        !text.contains("F7 Expand scores")
                            && !text.contains("F7 Collapse details")
                            && !text.trim_start().starts_with("Next:")
                    });
                }
                let mut model = TranscriptMessage::new(key, title, lines.join("\n"));
                model.presentation.report_revision = self.terminal_exports as u64;
                if !styled_report.is_empty()
                    || matches!(
                        state,
                        ContestState::Census(_) | ContestState::Survey(_) | ContestState::Probe(_)
                    )
                    || matches!(state, ContestState::Generic(s) if s.kind == ContestKind::Crosscheck)
                {
                    let mut styled: Vec<Line<'static>> = lines
                        .iter()
                        .take(lines.len().saturating_sub(usize::from(show_action)))
                        .flat_map(|text| {
                            crate::markdown::rendered_lines(text, usize::from(body_width))
                        })
                        .collect();
                    if expanded {
                        styled.extend(crate::markdown::rendered_report_lines(
                            &styled_report,
                            usize::from(body_width),
                        ));
                    } else {
                        let compact = widgets::contest_status::compact_styled_report_for_width(
                            &styled_report,
                            usize::from(body_width),
                        )
                        .into_iter()
                        .filter(|line| {
                            show_action || !line.to_string().trim_start().starts_with("Next:")
                        })
                        .collect::<Vec<_>>();
                        styled.extend(crate::markdown::rendered_report_lines(
                            &compact,
                            usize::from(body_width),
                        ));
                    }
                    if show_action {
                        styled.push(Line::from(format!("  {action}")));
                    }
                    let height = styled
                        .iter()
                        .map(|line| line.width().div_ceil(usize::from(body_width.max(1))) * 2 + 1)
                        .sum::<usize>()
                        .min(usize::from(u16::MAX)) as u16;
                    let mut scratch = Buffer::empty(Rect::new(0, 0, body_width, height));
                    ratatui::widgets::Widget::render(
                        ratatui::widgets::Paragraph::new(styled)
                            .wrap(ratatui::widgets::Wrap { trim: false }),
                        scratch.area,
                        &mut scratch,
                    );
                    let height = (0..scratch.area.height)
                        .rfind(|y| (0..body_width).any(|x| scratch[(x, *y)].symbol() != " "))
                        .map_or(0, |y| usize::from(y) + 1);
                    model.source.clear();
                    model.widget_rows = rows(&scratch, height);
                    model.presentation.expanded = expanded;
                }
                if contest.crosscheck.report_collapsed {
                    let count = contest
                        .crosscheck
                        .grid
                        .as_ref()
                        .map_or(0, |grid| grid.cells.len());
                    model.source = format!(
                        "{}\nGrid: {count} cells collapsed · F5 Expand cells",
                        widgets::contest_status::terminal_lines(state)
                            .unwrap_or_default()
                            .join("\n")
                    );
                    model.widget_rows.clear();
                    model.presentation.expanded = false;
                }
                self.terminal_cache.insert(*id, (cache_key, model.clone()));
                models.push(model);
            }
        }
        if let Some(id) = widgets::contest_status::latest_contest(session)
            && self.terminal_cache.contains_key(&id)
            && !self.outcome_bar.is_empty()
            && let Some(state) = session.contests.get(&id).and_then(|c| c.state.as_ref())
        {
            let result = widgets::contest_status::result_summary(session, state);
            self.outcome_bar[0].push_str(&format!(" · {result}"));
        }

        for line in &mut self.outcome_bar {
            *line = widgets::contest_status::fit_summary(
                line,
                usize::from(self.outcome_width.unwrap_or(width)),
            );
        }

        // Shared script progress belongs inside the same anchored, cached card.
        for model in &mut models {
            let id: ContestId = model.id.to_string().parse().expect("protocol UUID");
            if let Some(contest) = session.contests.get(&id)
                && contest
                    .state
                    .as_ref()
                    .is_none_or(crate::session::contest_active)
                && (!contest.steps.is_empty() || !contest.work.is_empty())
                && matches!(
                    model.author.as_str(),
                    "CENSUS" | "CROSSCHECK" | "SURVEY" | "PROBE"
                )
            {
                let mut progress = vec![Line::from(crate::markdown::sanitize(
                    &contest.report_header(),
                ))];
                if let Some(step) = contest.steps.values().next_back() {
                    progress.push(Line::from(widgets::contest_status::step_label(step)));
                    let kind = match model.author.as_str() {
                        "CENSUS" => ContestKind::Census,
                        "CROSSCHECK" => ContestKind::Crosscheck,
                        "SURVEY" => ContestKind::Survey,
                        _ => ContestKind::Probe,
                    };
                    if let Some(label) = widgets::contest_status::visibility_label(kind, step) {
                        progress.push(Line::from(label));
                    }
                }
                progress.extend(
                    contest
                        .work
                        .values()
                        .map(|work| Line::from(crate::markdown::sanitize(&work.line()))),
                );
                // Append below the report so effect geometry remains relative to its static rows.
                model.widget_rows.extend(progress);
            }
        }
        if !self.verdict_expanded {
            for model in &mut models {
                model.widget_rows = widgets::contest_status::human_styled_rows(&model.widget_rows);
                if model.author == "CONTEST" {
                    let lines = model
                        .source
                        .lines()
                        .map(|line| Line::raw(line.to_owned()))
                        .collect::<Vec<_>>();
                    model.source = widgets::contest_status::human_styled_rows(&lines)
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join("\n");
                }
            }
        }
        if self.verdict_expanded {
            let mut details = session.contest_call_details();
            if let Some(id) = &self.session_id {
                details = format!("Session: {id}\n{details}");
            }
            if !details.is_empty() {
                models.push(TranscriptMessage::new(
                    identity("ffffffff-ffff-7fff-bfff-ffffffffffff"),
                    "Call details · F7 closes",
                    &details,
                ));
            }
        }
        models.sort_by_key(|m| (m.author == "PICK", m.id));
        if let Some(first) = self.transcript.first_id() {
            let older = models
                .iter()
                .filter(|m| m.id < first && self.transcript.message(m.id).is_none())
                .cloned()
                .collect::<Vec<_>>();
            if !older.is_empty() {
                self.transcript.prepend(older);
            }
        }
        for mut model in models {
            let contest = session
                .contests
                .keys()
                .chain(session.debates.keys())
                .chain(session.tournaments.keys())
                .chain(session.grills.keys())
                .chain(session.census.keys())
                .chain(session.probes.keys())
                .find(|id| identity(**id) == model.id)
                .copied();
            let authored_reply = session
                .transcript
                .cards
                .get(&model.id)
                .is_some_and(|card| matches!(card.author, Actor::Member(_) | Actor::Judge));
            let awaiting_preflight =
                session
                    .snapshot
                    .preflights
                    .iter()
                    .any(|pending| match pending {
                        PendingPreflight::Contest(p) => contest == Some(p.contest_id),
                        PendingPreflight::Debate(p) => contest == Some(p.debate_id),
                        PendingPreflight::Question(p) => model.id == identity(p.run_id),
                    });
            if !awaiting_preflight
                && (contest.is_some() || authored_reply || model.author == "JUDGE")
            {
                let provenance = squad_core::export::advice::provenance_with_prices(
                    &session.snapshot.events,
                    contest,
                    (authored_reply || model.author == "JUDGE").then_some(model.id),
                    &session.snapshot.document_prices,
                );
                model.before_body.insert(0, Line::raw(provenance.line()));
            }
            if let Some(case) = session.cases.keys().find(|id| identity(**id) == model.id) {
                model.before_body.insert(
                    0,
                    Line::raw(
                        squad_core::export::advice::case_provenance(
                            &session.snapshot.events,
                            *case,
                            &session.snapshot.document_prices,
                        )
                        .line(),
                    ),
                );
            }
            model.before_body =
                crate::markdown::wrap_lines(&model.before_body, usize::from(body_width));
            self.transcript.upsert(model);
        }
        if let Some(order) = tournament_order {
            self.transcript.order_by_key(|model| {
                (
                    model.author == "PICK",
                    !order.contains_key(&model.id),
                    order.get(&model.id).copied(),
                    model.id,
                )
            });
        }
    }
    pub fn prefix_rows(&self, id: MessageId) -> usize {
        let width = self
            .signature
            .map_or(self.viewport.width, |signature| signature.3)
            .saturating_sub(1);
        self.transcript.message(id).map_or(0, |message| {
            crate::markdown::wrap_lines(&message.before_body, usize::from(width)).len()
        })
    }
    pub fn graphic_rect(&self, id: MessageId, local: Rect, top: usize, area: Rect) -> Rect {
        if local.is_empty() {
            return Rect::default();
        }
        let Some(start) = self.transcript.start_row(id) else {
            return Rect::default();
        };
        let y = start + self.prefix_rows(id) + usize::from(local.y);
        let bottom = y + usize::from(local.height);
        let clipped_top = y.max(top);
        let clipped_bottom = bottom.min(top + usize::from(area.height));
        if clipped_bottom <= clipped_top {
            return Rect::default();
        }
        Rect::new(
            area.x + 1 + local.x,
            area.y + (clipped_top - top) as u16,
            local.width,
            (clipped_bottom - clipped_top) as u16,
        )
        .intersection(area)
    }
}
