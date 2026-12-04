//! Independently scrollable roster. All accounting is supplied as authoritative snapshots.
use crate::{fx::Palette, markdown::sanitize};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    text::Line,
    widgets::Widget,
};
use squad_protocol::human_money::{Rounding as MoneyRounding, usd as human_usd};
use squad_protocol::{Actor, Model, Presence, PresenceStatus};

/// Accounting updates replace the same attempt; contest replies need not emit
/// an ordinary MessageFinal. Use durable usage records for the session totals.
pub(crate) fn recorded_usage(
    events: &[squad_protocol::CommittedEnvelope],
    nick: &squad_protocol::MemberNick,
) -> (Option<u64>, Option<f64>, u32) {
    let mut attempts = std::collections::BTreeMap::new();
    for event in events {
        if let squad_protocol::EnvelopePayload::UsageRecord(record) = &event.content
            && (record.target == squad_protocol::Target::Member(nick.clone())
                || event.base.sender == Actor::Member(nick.clone()))
        {
            attempts.insert((record.work_id, record.attempt), record);
        }
    }
    if attempts.is_empty() {
        return (None, None, 0);
    }
    let tokens = attempts
        .values()
        .filter_map(|record| record.usage.as_ref())
        .fold(None, |total, usage| {
            Some(
                total
                    .unwrap_or(0u64)
                    .saturating_add(usage.input_tokens.saturating_add(usage.output_tokens)),
            )
        });
    let cost = attempts
        .values()
        .filter_map(|record| record.usage.as_ref().and_then(|usage| usage.cost_usd))
        .filter(|cost| cost.is_finite() && *cost >= 0.0)
        .fold(None, |total, cost| Some(total.unwrap_or(0.0) + cost));
    let unreported = attempts
        .values()
        .filter(|record| {
            record
                .usage
                .as_ref()
                .is_none_or(|usage| usage.cost_usd.is_none())
        })
        .count() as u32;
    (tokens, cost, unreported)
}

#[derive(Clone, Debug)]
pub struct ParticipantView {
    pub nick: String,
    pub version: String,
    pub model: String,
    pub slot: usize,
    pub presence: PresenceStatus,
    pub replaced_by: Option<String>,
    pub queue_depth: u32,
    pub contest: Option<String>,
    pub tokens: Option<u64>,
    pub cost_usd: Option<f64>,
    pub unreported_calls: u32,
    pub tokens_per_second: Option<f64>,
    pub wins: u32,
    pub losses: u32,
    pub trophies: u32,
    pub eliminated: bool,
}
impl ParticipantView {
    /// Judges and system actors never enter the room roster.
    pub fn from_model(model: &Model, version: impl Into<String>) -> Option<Self> {
        let Actor::Member(nick) = &model.nick else {
            return None;
        };
        Some(Self {
            nick: nick.to_string(),
            version: if model.free() {
                "FREE".into()
            } else {
                version.into()
            },
            model: model.resolved_slug.to_string(),
            slot: model.roster_order.unwrap_or(0) as usize,
            presence: PresenceStatus::Offline,
            replaced_by: None,
            queue_depth: 0,
            contest: None,
            tokens: None,
            cost_usd: None,
            unreported_calls: 0,
            tokens_per_second: None,
            wins: 0,
            losses: 0,
            trophies: 0,
            eliminated: false,
        })
    }
    pub fn apply_presence(&mut self, presence: &Presence) {
        if self.nick == presence.nick.as_str() {
            self.presence = presence.status.clone();
            self.queue_depth = presence.queue_depth;
        }
    }
    pub fn detail(&self) -> String {
        sanitize(&self.model)
    }
    pub fn lines(&self, palette: &Palette) -> Vec<Line<'static>> {
        let status = self
            .replaced_by
            .as_ref()
            .map(|member| format!("replaced by {member}"))
            .unwrap_or_else(|| {
                match self.presence {
                    PresenceStatus::Idle => "ready",
                    PresenceStatus::Thinking => "thinking",
                    PresenceStatus::Streaming => "streaming",
                    PresenceStatus::Error => "reply failed",
                    PresenceStatus::Offline => "offline",
                }
                .to_owned()
            });
        let mut lines = vec![
            Line::styled(
                format!(
                    "{}{}",
                    sanitize(&self.nick),
                    if self.version.is_empty() {
                        String::new()
                    } else {
                        format!(" · {}", sanitize(&self.version))
                    }
                ),
                Style::default()
                    .fg(palette.member(&self.nick, self.slot))
                    .add_modifier(Modifier::BOLD),
            ),
            Line::raw(format!(
                "{status}{}{}",
                if self.queue_depth > 0 {
                    format!(" · q{}", self.queue_depth)
                } else {
                    String::new()
                },
                self.contest
                    .as_ref()
                    .map_or(String::new(), |c| format!(" · {}", sanitize(c)))
            )),
            Line::raw(format!(
                "{}-{} · trophies {}{}",
                self.wins,
                self.losses,
                self.trophies,
                if self.eliminated {
                    " · eliminated"
                } else {
                    ""
                }
            )),
            Line::styled(
                self.tokens_per_second
                    .filter(|n| n.is_finite() && *n >= 0.)
                    .map_or_else(|| "rate n/a".into(), |n| format!("~{n:.1} tok/s")),
                Style::default().add_modifier(if self.presence == PresenceStatus::Streaming {
                    Modifier::empty()
                } else {
                    Modifier::ITALIC
                }),
            ),
            Line::styled(
                format!(
                    "model {}",
                    if self.model.is_empty() {
                        "n/a"
                    } else {
                        &self.model
                    }
                ),
                Style::default().add_modifier(Modifier::ITALIC),
            ),
            Line::styled(
                if self.tokens.is_none() && self.cost_usd.is_none() {
                    "Usage: not reported by the provider".into()
                } else {
                    format!(
                        "Reported session tokens: {} · cost: {}",
                        self.tokens
                            .map_or("not reported by the provider".into(), |n| n.to_string()),
                        self.cost_usd
                            .map_or("not reported by the provider".into(), |n| human_usd(
                                n,
                                MoneyRounding::Nearest
                            ))
                    )
                },
                Style::default().add_modifier(Modifier::ITALIC),
            ),
        ];
        if self.unreported_calls > 0 {
            lines.push(Line::raw(format!(
                "Usage or cost not reported by the provider for {} call{}.",
                self.unreported_calls,
                if self.unreported_calls == 1 { "" } else { "s" }
            )));
        }
        lines
    }
    fn compact_rows(&self, width: u16, palette: &Palette) -> Vec<Line<'static>> {
        let status = self
            .replaced_by
            .as_ref()
            .map(|member| format!("replaced by {member}"))
            .unwrap_or_else(|| {
                match self.presence {
                    PresenceStatus::Idle => "ready",
                    PresenceStatus::Thinking => "thinking",
                    PresenceStatus::Streaming => "replying",
                    PresenceStatus::Error => "reply failed",
                    PresenceStatus::Offline => "not connected",
                }
                .to_owned()
            });
        let heading = format!(
            "{}{}",
            sanitize(&self.nick),
            if self.version.is_empty() {
                String::new()
            } else {
                format!(" · {}", self.version)
            }
        );
        let mut rows = vec![Line::styled(
            heading,
            Style::default()
                .fg(palette.member(&self.nick, self.slot))
                .add_modifier(Modifier::BOLD),
        )];
        rows.push(Line::styled(
            status,
            match self.presence {
                PresenceStatus::Thinking | PresenceStatus::Streaming => Style::default()
                    .fg(palette.member(&self.nick, self.slot))
                    .add_modifier(Modifier::BOLD),
                PresenceStatus::Error => Style::default()
                    .fg(palette.role(crate::fx::Role::Error))
                    .add_modifier(Modifier::BOLD),
                _ => Style::default().add_modifier(Modifier::ITALIC),
            },
        ));
        if self.wins > 0 || self.losses > 0 {
            rows.push(Line::styled(
                format!(
                    "{} {}, {} {}",
                    self.wins,
                    if self.wins == 1 { "win" } else { "wins" },
                    self.losses,
                    if self.losses == 1 { "loss" } else { "losses" }
                ),
                Style::default().add_modifier(Modifier::ITALIC),
            ));
        }
        if self.eliminated {
            rows.push(Line::raw("out of contest"));
        }
        if width >= 20
            && (self.presence == PresenceStatus::Streaming
                || self.queue_depth > 0
                || self.tokens.is_some()
                || self.cost_usd.is_some())
        {
            let rate = self.tokens_per_second.filter(|n| n.is_finite() && *n >= 0.);
            let metric = if self.presence == PresenceStatus::Streaming || self.queue_depth > 0 {
                format!(
                    "{} · q{}",
                    rate.map_or("rate n/a".into(), |n| format!("{n:.1} tok/s")),
                    self.queue_depth
                )
            } else {
                format!(
                    "{} tok · {}",
                    self.tokens.map_or("n/a".into(), |n| n.to_string()),
                    self.cost_usd
                        .map_or("n/a".into(), |n| human_usd(n, MoneyRounding::Nearest))
                )
            };
            rows.push(Line::styled(
                metric,
                Style::default().add_modifier(Modifier::ITALIC),
            ));
        }
        rows
    }
}
pub struct ParticipantsView<'a> {
    pub members: &'a [ParticipantView],
    pub palette: &'a Palette,
    pub scroll: usize,
}
#[derive(Clone, Debug, Default)]
pub struct ParticipantsRects {
    pub names: Vec<(String, Rect)>,
    pub protected: Vec<Rect>,
    pub animatable: Vec<Rect>,
    pub total_rows: usize,
}
/// Fixed metric rows preserve density. `scroll` is a visual row offset.
pub fn render(view: &ParticipantsView<'_>, area: Rect, buf: &mut Buffer) -> ParticipantsRects {
    let area = area.intersection(buf.area);
    let mut geometry = ParticipantsRects::default();
    if area.is_empty() {
        return geometry;
    }
    let mut offset = 0;
    let mut hidden = 0;
    let total: usize = view
        .members
        .iter()
        .map(|m| m.compact_rows(area.width, view.palette).len())
        .sum();
    for member in view.members {
        let rows = member.compact_rows(area.width, view.palette);
        let overflow = total > usize::from(area.height);
        let available = usize::from(area.height).saturating_sub(usize::from(overflow));
        if offset + rows.len() > view.scroll + available {
            hidden += 1;
            offset += rows.len();
            continue;
        }
        let record_start = rows.len() - 1;
        let record_end = rows.len();
        for (i, row) in rows.iter().enumerate() {
            let absolute = offset + i;
            if absolute >= view.scroll && absolute - view.scroll < usize::from(area.height) {
                let y = area.y + (absolute - view.scroll) as u16;
                let text = if row.width() > area.width as usize {
                    Line::styled(
                        super::menu::compact_text(&row.to_string(), area.width as usize),
                        row.style
                            .patch(row.spans.first().map(|s| s.style).unwrap_or_default()),
                    )
                } else {
                    row.clone()
                };
                text.render(Rect::new(area.x, y, area.width, 1), buf);
                let rect = Rect::new(area.x, y, area.width, 1);
                if i == 0 {
                    geometry.names.push((member.nick.clone(), rect));
                }
                if (record_start..record_end).contains(&i) {
                    geometry.animatable.push(rect);
                } else {
                    geometry.protected.push(rect);
                }
            }
        }
        offset += rows.len();
    }
    geometry.total_rows = offset;
    if hidden > 0 {
        buf.set_stringn(
            area.x,
            area.bottom() - 1,
            super::menu::compact_text(&format!("+{hidden} more · scroll"), area.width as usize),
            usize::from(area.width),
            Style::default().fg(view.palette.chrome()),
        );
    }
    geometry
}

/// Focus follows the roster rather than a model slug (personas may share a model).
#[derive(Clone, Debug, Default)]
pub struct ParticipantsState {
    pub focused: usize,
    pub scroll: usize,
}
impl ParticipantsState {
    pub fn navigate(
        &mut self,
        delta: isize,
        members: &[ParticipantView],
        width: u16,
        height: u16,
        palette: &Palette,
    ) {
        if members.is_empty() {
            *self = Self::default();
            return;
        }
        self.focused = self
            .focused
            .saturating_add_signed(delta)
            .min(members.len() - 1);
        let rows = |member: &ParticipantView| member.compact_rows(width, palette).len();
        let start: usize = members[..self.focused].iter().map(rows).sum();
        let end = start + rows(&members[self.focused]);
        if start < self.scroll {
            self.scroll = start;
        } else if end > self.scroll + usize::from(height) {
            self.scroll = if end - start > usize::from(height) {
                start
            } else {
                end.saturating_sub(usize::from(height))
            };
        }
    }
}

/// Preserve the distinguishing version from the concrete startup identity.
pub fn short_version(slug: &str) -> String {
    let name = slug.rsplit('/').next().unwrap_or(slug);
    let start = name
        .char_indices()
        .find(|(_, c)| c.is_ascii_digit())
        .map(|(i, _)| i);
    start.map_or_else(|| name.to_owned(), |i| name[i..].to_owned())
}

/// Roster rows of members who may be picked, for candidate-row effects. The row
/// text is unchanged; eligibility is always available as text via `pick_marker`.
pub fn pick_candidate_rows(rects: &ParticipantsRects, eligible: &[String]) -> Vec<(String, Rect)> {
    rects
        .names
        .iter()
        .filter(|(nick, _)| eligible.iter().any(|e| e == nick))
        .cloned()
        .collect()
}
/// Text eligibility marker; complete with effects off.
pub fn pick_marker(nick: &str, eligible: &[String]) -> &'static str {
    if eligible.iter().any(|e| e == nick) {
        "eligible to pick"
    } else {
        ""
    }
}

/// A queued future job does not replace the seat's last started reply. Once
/// that job runs (or completes/fails), its own identity supersedes the old label.
pub(crate) fn latest_started_member_work<'a>(
    events: &'a [squad_protocol::CommittedEnvelope],
    nick: &squad_protocol::MemberNick,
) -> Option<&'a squad_protocol::WorkStateEvent> {
    events.iter().rev().find_map(|event| match &event.content {
        squad_protocol::EnvelopePayload::WorkState(work)
            if work.target == squad_protocol::Target::Member(nick.clone())
                && work.status != squad_protocol::WorkStatus::Queued =>
        {
            Some(work)
        }
        _ => None,
    })
}

/// Project durable automatic replacements without changing session accounting
/// or reducing historical failures. The notice and queued successor are emitted
/// together by Core failover; Patch may change the physical target and context.
pub(crate) fn replacement_work(
    events: &[squad_protocol::CommittedEnvelope],
    predecessor: squad_protocol::WorkId,
) -> Option<&squad_protocol::WorkStateEvent> {
    use squad_protocol::{EnvelopePayload, WorkStatus};
    let mut current = predecessor;
    let mut result = None;
    let mut visited = std::collections::BTreeSet::new();
    while visited.insert(current) {
        let Some((index, notice)) = events.iter().enumerate().rev().find(|(_, event)| {
            matches!(&event.content, EnvelopePayload::SystemNotice(n)
                if n.code.as_str() == "MODEL_FAILOVER" && n.work_id == Some(current))
        }) else {
            return result;
        };
        let group = notice.commit.seq.get() - i64::from(notice.commit.commit_index);
        let same_commit = |event: &&squad_protocol::CommittedEnvelope| {
            event.commit.seq.get() - i64::from(event.commit.commit_index) == group
                && event.commit.commit_size == notice.commit.commit_size
                && event.base.sender == squad_protocol::Actor::System
        };
        let failed = events[..index]
            .iter()
            .filter(same_commit)
            .find_map(|event| match &event.content {
                EnvelopePayload::WorkState(work)
                    if work.work_id == current && work.status == WorkStatus::Failed =>
                {
                    Some(work)
                }
                _ => None,
            })?;
        let mut queued =
            events[..index]
                .iter()
                .filter(same_commit)
                .filter_map(|event| match &event.content {
                    EnvelopePayload::WorkState(work)
                        if work.work_id != current
                            && work.status == WorkStatus::Queued
                            && work.trigger_event_id == failed.trigger_event_id
                            && work.contest_id == failed.contest_id
                            && work.case_id == failed.case_id
                            && work.debate_id == failed.debate_id =>
                    {
                        Some(work)
                    }
                    _ => None,
                });
        let successor = queued.next()?;
        if queued.next().is_some() {
            return None;
        }
        current = successor.work_id;
        result = events.iter().rev().find_map(|event| match &event.content {
            EnvelopePayload::WorkState(work) if work.work_id == current => Some(work),
            _ => None,
        });
    }
    None
}

#[cfg(test)]
mod usage_tests {
    use super::*;
    use squad_protocol::*;

    fn usage(
        work: WorkId,
        attempt: u32,
        target: &str,
        reported: Option<Usage>,
    ) -> CommittedEnvelope {
        CommittedEnvelope {
            base: EnvelopeBase {
                version: 1,
                id: EventId::new(),
                room_id: MainRoom::Main,
                correlation_id: EventId::new(),
                causation_id: None,
                sender: Actor::System,
                recipients: vec![Recipient::Me],
                created_at: std::time::SystemTime::now().into(),
            },
            content: EnvelopePayload::UsageRecord(UsageRecord {
                work_id: work,
                attempt,
                target: Target::Member(target.parse().unwrap()),
                context_id: ContextId("contest:fixture".into()),
                provider_request_id: None,
                provider_metadata: Default::default(),
                model: Text::new("fixture/member").unwrap(),
                started_at: std::time::SystemTime::now().into(),
                ended_at: None,
                outcome: UsageOutcome::Completed,
                usage: reported,
                estimated_cost_usd: None,
                debate_id: None,
                case_id: None,
                contest_id: Some(ContestId::new()),
                response_model: None,
                day: "2026-12-03".into(),
            }),
            commit: CommitFields {
                seq: Cursor::new(1).unwrap(),
                accepted_at: std::time::SystemTime::now().into(),
                commit_index: 0,
                commit_size: 1,
            },
        }
    }

    #[test]
    fn contest_usage_counts_attempts_once_and_late_settlement_replaces_unknown() {
        let work = WorkId::new();
        let nick = "member1".parse().unwrap();
        let known = Some(Usage {
            input_tokens: 11,
            output_tokens: 17,
            cost_usd: Some(0.000045),
        });
        let events = vec![
            usage(work, 1, "member1", None),
            usage(work, 1, "member1", known.clone()),
            usage(work, 1, "member1", known.clone()),
            usage(work, 2, "member1", known.clone()),
            usage(WorkId::new(), 1, "member2", known),
        ];
        // No MessageFinal or AgentReply exists: contest calls still appear in F8.
        assert_eq!(recorded_usage(&events, &nick), (Some(56), Some(0.00009), 0));
        assert_eq!(
            recorded_usage(&events, &"absent".parse().unwrap()),
            (None, None, 0)
        );
        let missing_cost = usage(
            WorkId::new(),
            1,
            "member1",
            Some(Usage {
                input_tokens: 1,
                output_tokens: 1,
                cost_usd: None,
            }),
        );
        let mut incomplete = events;
        incomplete.push(missing_cost);
        assert_eq!(
            recorded_usage(&incomplete, &nick),
            (Some(58), Some(0.00009), 1)
        );
    }

    #[test]
    fn absent_provider_usage_is_written_in_words_and_subcent_cost_is_visible() {
        let model = Model {
            nick: Actor::Member("member1".parse().unwrap()),
            requested_slug: Text::new("fixture/member").unwrap(),
            resolved_slug: Text::new("fixture/member").unwrap(),
            roster_order: Some(0),
            context_length: 128000,
            pricing: Default::default(),
            resolved_at: std::time::SystemTime::now().into(),
        };
        let mut member = ParticipantView::from_model(&model, "test").unwrap();
        let palette = Palette::new(crate::fx::ColorTier::NoColor);
        let render = |member: &ParticipantView| {
            member
                .lines(&palette)
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n")
        };
        assert!(render(&member).contains("not reported by the provider"));
        member.tokens = Some(28);
        member.cost_usd = Some(0.000045);
        assert!(render(&member).contains("Reported session tokens: 28 · cost: $0.000045"));
    }
}
