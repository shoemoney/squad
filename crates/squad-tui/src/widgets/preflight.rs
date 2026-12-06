//! Authoritative estimates; the UI does not calculate a competing plan.
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    text::Line,
    widgets::{Paragraph, Widget, Wrap},
};
use squad_protocol::human_money::{Rounding as MoneyRounding, usd as human_usd};
use squad_protocol::*;
/// Contests (Tournament, Attack, Patch, Nancy, PRD...) and debates are gated by
/// `SQUAD_DEBATE_CONFIRM_USD`, not by the ordinary-question `SQUAD_CONFIRM_USD`.
pub const CONTEST_LIMIT_ENV: &str = "SQUAD_DEBATE_CONFIRM_USD";

pub fn limit_display(limit: f64) -> String {
    if limit.is_finite() && limit > 0.0 {
        human_usd(limit, MoneyRounding::Up)
    } else {
        "not set".into()
    }
}

/// The spending ledger belongs to one session store, with a local-day reset.
pub const SESSION_LIMIT_SCOPE: &str = "Applies to this session only; resets each local calendar day. New sessions have separate ledgers.";
#[derive(Debug, Clone)]
pub struct PreflightView {
    pub plan: PendingPreflight,
    pub pending: bool,
}
/// Question-first context shown after a pick (M4.P3.L7.T4). All values come from
/// the core's pick acknowledgement; none is chosen or counted here.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PostPick {
    /// Nicks whose answers became the debate solutions, or the grill leader first.
    pub picked: Vec<String>,
    pub grill: bool,
    /// Question-first debates request judging by default.
    pub judge_default: bool,
    /// Collection answers already billed and therefore excluded from the estimate.
    pub billed_collection_answers: u32,
}
impl PostPick {
    pub fn text(&self) -> String {
        let mut lines = vec![if self.grill {
            format!(
                "Grill leader {} · every other answering member grills",
                self.picked.first().map_or("?", String::as_str)
            )
        } else {
            format!("Solutions from {}", self.picked.join(" and "))
        }];
        if !self.grill && self.judge_default {
            lines.push("Judging requested by default".into());
        }
        if self.billed_collection_answers > 0 {
            lines.push(format!(
                "{} collection answers already billed · excluded from this estimate",
                self.billed_collection_answers
            ));
        }
        lines.join("\n")
    }
}
/// What the room shows again once a plan is cancelled or expires.
pub fn restored_status<'a>(status: &PreflightStatus, prior: &'a str) -> Option<&'a str> {
    matches!(
        status,
        PreflightStatus::Cancelled | PreflightStatus::Expired
    )
    .then_some(prior)
}
/// Project known session-ledger phrases without changing stored evidence.
pub(crate) fn session_limit_words(text: &str) -> String {
    text.replace("Today's remaining budget", "Session remaining")
        .replace("daily spending limit", "session limit")
        .replace("daily cap", "session limit")
        .replace("Daily cap", "Session limit")
}

fn stale_reason(question: &QuestionPreflight) -> bool {
    matches!(
        question.reason,
        QuestionReviewReason::Changed | QuestionReviewReason::Expired
    )
}

pub(crate) fn question_is_stale(question: &QuestionPreflight) -> bool {
    stale_reason(question) || question.expires_at <= DateTime::from(std::time::SystemTime::now())
}

/// Older fixed-reservation plans use the same amount for funding and exposure.
pub(crate) fn contest_ceiling(plan: &ContestPreflight) -> Option<f64> {
    if plan.kind != ContestKind::Tournament {
        return Some(plan.estimate.reserved_usd);
    }
    match plan.settings.get("worstCaseUsd") {
        Some(value) => value
            .as_f64()
            .filter(|ceiling| ceiling.is_finite() && *ceiling >= plan.estimate.reserved_usd),
        None if plan.settings["rollingReservation"] != true => Some(plan.estimate.reserved_usd),
        None => None,
    }
}

impl PreflightView {
    pub(crate) fn sampled(mut plan: PendingPreflight, pending: bool, now: DateTime) -> Self {
        if let PendingPreflight::Question(question) = &mut plan
            && !stale_reason(question)
            && question.expires_at <= now
        {
            question.reason = QuestionReviewReason::Expired;
        }
        Self { plan, pending }
    }

    pub(crate) fn disclosure_id(&self) -> crate::paid_disclosure::ReviewId {
        use crate::paid_disclosure::ReviewId;
        match &self.plan {
            PendingPreflight::Question(p) => ReviewId::Question(
                p.run_id,
                p.receipt_id.clone(),
                p.quote.fingerprint.clone(),
                stale_reason(p),
            ),
            PendingPreflight::Debate(p) => ReviewId::Preflight(p.plan_id),
            PendingPreflight::Contest(p) => ReviewId::Preflight(p.plan_id),
        }
    }
    pub fn model_calls(&self) -> u32 {
        match &self.plan {
            PendingPreflight::Question(p) => p.work_ids.len().try_into().unwrap_or(u32::MAX),
            PendingPreflight::Debate(p) => p.estimate.model_calls,
            PendingPreflight::Contest(p) => p.estimate.model_calls,
        }
    }
    pub fn confirmation_required(&self) -> bool {
        match &self.plan {
            PendingPreflight::Question(_) => true,
            PendingPreflight::Debate(p) => p.confirmation_required,
            PendingPreflight::Contest(p) => p.confirmation_required,
        }
    }
    pub(crate) fn tournament_ceiling(&self) -> Option<f64> {
        match &self.plan {
            PendingPreflight::Contest(plan) if plan.kind == ContestKind::Tournament => {
                contest_ceiling(plan)
            }
            _ => None,
        }
    }

    /// Enter may accept only this exact plan within a positive configured allowance.
    /// The session reservation guard still applies; this never selects another price class.
    pub fn enter_runs(&self, limit: f64) -> bool {
        if self.pending {
            return false;
        }
        match &self.plan {
            PendingPreflight::Question(_) => false,
            PendingPreflight::Debate(plan) => {
                crate::paid_disclosure::within_limit(&plan.estimate, limit)
            }
            PendingPreflight::Contest(plan) => {
                !(plan.kind == ContestKind::Tournament && plan.confirmation_required)
                    && contest_ceiling(plan).is_some_and(|ceiling| {
                        crate::paid_disclosure::within_ceiling(&plan.estimate, ceiling, limit)
                    })
            }
        }
    }

    pub(crate) fn approval_ceiling(&self) -> Option<f64> {
        match &self.plan {
            PendingPreflight::Question(_) => None,
            PendingPreflight::Debate(plan) => Some(plan.estimate.reserved_usd),
            PendingPreflight::Contest(plan) => contest_ceiling(plan),
        }
    }

    fn tournament(&self) -> bool {
        matches!(&self.plan, PendingPreflight::Contest(plan) if plan.kind == ContestKind::Tournament)
    }

    pub fn approval_reason(&self, limit: f64) -> String {
        if let PendingPreflight::Question(question) = &self.plan {
            return if stale_reason(question) {
                "Get a new quote to review the current maximum."
            } else {
                "Y approves this exact quote. Enter goes back."
            }
            .into();
        }
        let Some(ceiling) = self.approval_ceiling() else {
            return "The Tournament ceiling is unavailable. Enter goes back.".into();
        };
        if !limit.is_finite() || limit <= 0.0 {
            "No confirmation limit set: choose Y Run explicitly, or Enter to go back.".into()
        } else if ceiling > limit {
            let [ceiling_display, limit_display] = squad_protocol::human_money::compare_usd(
                (ceiling, MoneyRounding::Up),
                (limit, MoneyRounding::Up),
            );
            if ceiling_display != human_usd(ceiling, MoneyRounding::Up)
                || limit_display != human_usd(limit, MoneyRounding::Up)
            {
                format!(
                    "Y approval needed: ceiling {ceiling_display} is above your {limit_display} contest confirmation limit ({CONTEST_LIMIT_ENV})."
                )
            } else {
                format!(
                    "Y approval needed: above your {limit_display} contest confirmation limit ({CONTEST_LIMIT_ENV})."
                )
            }
        } else if self.tournament() && self.confirmation_required() {
            "This Tournament requires explicit approval. Y approves this exact plan. Enter goes back.".into()
        } else {
            "Review this exact plan; approval cannot bypass the session limit.".into()
        }
    }

    /// Composition of the authoritative count, derived from the plan's own fields.
    /// It explains the core's number and never replaces it.
    pub fn breakdown(&self) -> String {
        match &self.plan {
            PendingPreflight::Question(_) => "Exact room quote".into(),
            PendingPreflight::Debate(p) => {
                if p.judge_only {
                    return "judge only · 1 final judging call · no round scoring".into();
                }
                let turns = 2 * (p.rounds + u32::from(p.opening_round_required));
                if p.judge_requested {
                    format!(
                        "{turns} debate turns · {} round-scoring judge calls · 1 final judging call",
                        p.rounds
                    )
                } else {
                    format!("{turns} debate turns · no judge calls")
                }
            }
            PendingPreflight::Contest(p) => {
                let n = p.participants.len() as u32;
                match p.kind {
                    ContestKind::Tournament => {
                        let answers: u32 = (2..=n).sum();
                        let field =
                            tournament_field(p).map_or_else(String::new, |(picked, available)| {
                                format!(" · default: first {picked} of your {available} members")
                            });
                        if p.settings["jury"] == "peers" {
                            return format!(
                                "Participants judging · {answers} answer calls · {} voting calls · honorary judge only if needed ({} reserved attempts){field}",
                                p.settings["votingCalls"],
                                p.settings["honoraryJudgeReservedCalls"]
                                    .as_u64()
                                    .unwrap_or(u64::from(n.saturating_sub(1)) * 3)
                            );
                        }
                        format!(
                            "{n} entrants · {answers} answer calls · {} judge calls{field}",
                            n.saturating_sub(1)
                        )
                    }
                    ContestKind::Grill => {
                        let grillers = n.saturating_sub(1);
                        match p.settings["totalRounds"]
                            .as_u64()
                            .or_else(|| p.settings["setup"]["totalRounds"].as_u64())
                        {
                            Some(r) => format!(
                                "{r} rounds × ({grillers} grillers × 2 + 1) calls · leader {}",
                                p.participants
                                    .first()
                                    .map_or("?".into(), ToString::to_string)
                            ),
                            None => format!("{grillers} grillers × 2 + 1 calls per round"),
                        }
                    }
                    ContestKind::Census => format!(
                        "{} passes × ({n} members × 2 + 2) calls · {} reserved attempts",
                        p.settings["passes"], p.settings["reservedCalls"]
                    ),
                    ContestKind::Crosscheck => {
                        let extraction =
                            p.settings["extractionRequired"].as_bool().unwrap_or(false);
                        format!(
                            "{n} members · optional extraction call {}",
                            if extraction { "included" } else { "not needed" }
                        )
                    }
                    ContestKind::Survey => match p.settings["collect"]
                        .as_array()
                        .map(|a| a.len() as u64)
                        .or_else(|| p.settings["collect"].as_u64())
                        .or_else(|| {
                            p.settings["collect"]
                                .as_bool()
                                .map(|collect| if collect { u64::from(n) } else { 0 })
                        }) {
                        Some(0) | None => format!("{n} members · using existing answers"),
                        Some(k) => format!("{n} members · collecting {k} new answers"),
                    },
                    ContestKind::Tune => format!(
                        "{n} members · {} member calls · {} executor calls · {} judge calls",
                        p.settings["memberCalls"],
                        p.settings["executorCalls"],
                        p.settings["judgeCalls"]
                    ),
                    ContestKind::BassAckwardsPrd => format!(
                        "{n} members · {} member calls · 0 executor calls · {} judge calls",
                        p.settings["memberCalls"], p.settings["judgeCalls"]
                    ),
                    ContestKind::Forge => {
                        format!(
                            "{n} participants · {} model calls · {} reserved attempts",
                            p.estimate.model_calls,
                            p.settings["reservedAttempts"]
                                .as_u64()
                                .map_or("pending".into(), |v| v.to_string())
                        )
                    }
                    ContestKind::Forecast => format!(
                        "{n} participants · {} model calls · {} reserved attempts",
                        p.estimate.model_calls,
                        p.settings["reservedAttempts"]
                            .as_u64()
                            .map_or("pending".into(), |v| v.to_string())
                    ),
                    ContestKind::Decide => format!(
                        "{n} participants · {} model calls · {} reserved attempts",
                        p.estimate.model_calls,
                        p.settings["reservedAttempts"]
                            .as_u64()
                            .map_or("pending".into(), |v| v.to_string())
                    ),
                    ContestKind::Negotiate => format!(
                        "{n} participants · {} model calls · {} reserved attempts",
                        p.estimate.model_calls,
                        p.settings["reservedAttempts"]
                            .as_u64()
                            .map_or("pending".into(), |v| v.to_string())
                    ),
                    ContestKind::BlowItUp => format!(
                        "{n} participants · {} model calls · {} reserved attempts",
                        p.estimate.model_calls,
                        p.settings["reservedAttempts"]
                            .as_u64()
                            .map_or("pending".into(), |v| v.to_string())
                    ),
                    ContestKind::NegativeNancy => format!(
                        "{n} participants · {} model calls · {} reserved attempts",
                        p.estimate.model_calls,
                        p.settings["reservedAttempts"]
                            .as_u64()
                            .map_or("pending".into(), |v| v.to_string())
                    ),
                    ContestKind::Readback => format!(
                        "{n} participants · {} model calls · {} reserved attempts",
                        p.estimate.model_calls,
                        p.settings["reservedAttempts"]
                            .as_u64()
                            .map_or("pending".into(), |v| v.to_string())
                    ),
                    ContestKind::Debugging => format!(
                        "{n} participants · {} model calls · {} reserved attempts",
                        p.estimate.model_calls,
                        p.settings["reservedAttempts"]
                            .as_u64()
                            .map_or("pending".into(), |v| v.to_string())
                    ),
                    ContestKind::Trace => format!(
                        "{n} participants · {} model calls · {} reserved attempts",
                        p.estimate.model_calls,
                        p.settings["reservedAttempts"]
                            .as_u64()
                            .map_or("pending".into(), |v| v.to_string())
                    ),
                    ContestKind::Rank => format!(
                        "{n} participants · {} model calls · {} reserved attempts",
                        p.estimate.model_calls,
                        p.settings["reservedAttempts"]
                            .as_u64()
                            .map_or("pending".into(), |v| v.to_string())
                    ),
                    ContestKind::Probe => format!("{n} participants after adjustment"),
                    ContestKind::Debate => "debate".into(),
                }
            }
        }
    }
    fn sources(&self) -> Option<String> {
        let PendingPreflight::Contest(p) = &self.plan else {
            return None;
        };
        if p.kind == ContestKind::Grill
            && let Some(plan) = p.settings["setup"]["initialPlan"].as_str()
        {
            return Some(format!(
                "Plan from @{}:\n{}",
                p.participants.first().map_or("?", Nick::as_str),
                crate::markdown::sanitize(plan)
            ));
        }
        let list = p.settings.get("sourceEventIds")?.as_array()?;
        (!list.is_empty()).then(|| {
            format!(
                "sources: {} · {}",
                list.len(),
                list.iter()
                    .filter_map(|id| id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
    }
    /// Tournaments are blind and never swap judges, so a substitution warning is
    /// never displayed for them even if one arrives.
    fn visible_warning(&self, warning: Option<&Text>) -> String {
        let text = warning.map(Text::as_str).unwrap_or("");
        let tournament = matches!(
            &self.plan,
            PendingPreflight::Contest(p) if p.kind == ContestKind::Tournament
        );
        let lower = text.to_ascii_lowercase();
        if tournament && (lower.contains("substitut") || lower.contains("swap")) {
            String::new()
        } else {
            // Core stores this diagnostic with its own key advice. Keep the
            // warning fact, but let this panel's allowance-aware footer supply
            // the answering keys; Core cannot know the TUI's current selection.
            session_limit_words(text).replace(
                "Review this current frozen plan; Enter confirms, Esc cancels.",
                "Review this current frozen plan.",
            )
        }
    }
    pub fn text(&self) -> String {
        self.text_with(None)
    }
    pub fn text_with(&self, post_pick: Option<&PostPick>) -> String {
        let (e, people, extra, warning) = match &self.plan {
            PendingPreflight::Question(p) => {
                let micros = p.quote.upper_bound_micros;
                let mut ceiling = format!("${}.{:06}", micros / 1_000_000, micros % 1_000_000);
                while ceiling.len() - ceiling.find('.').expect("formatted money") > 3
                    && ceiling.ends_with('0')
                {
                    ceiling.pop();
                }
                return format!(
                    "\nExact room quote\nUpper bound: {ceiling}\n\n\n{SESSION_LIMIT_SCOPE}\n{}",
                    if self.pending {
                        "Wait for the room (recommended)"
                    } else if stale_reason(p) {
                        "Enter/r Get a new quote (recommended) · Esc Cancel"
                    } else {
                        "Enter/Esc Back (recommended) · Y Run"
                    }
                );
            }
            PendingPreflight::Debate(p) => (
                &p.estimate,
                p.debaters
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>(),
                format!(
                    "{} rounds · judge {} · opening {}",
                    p.rounds,
                    p.judge_model.as_deref().unwrap_or("none"),
                    p.opening_round_required
                ),
                p.warning.as_ref(),
            ),
            PendingPreflight::Contest(p) => (
                &p.estimate,
                p.participants.iter().map(ToString::to_string).collect(),
                if p.kind == ContestKind::Census {
                    format!(
                        "census · {} passes · {} reserved attempts",
                        p.settings["passes"], p.settings["reservedCalls"]
                    )
                } else {
                    p.kind.as_str().to_owned()
                },
                p.warning.as_ref(),
            ),
        };
        let ceiling = self.approval_ceiling();
        let prices = squad_protocol::human_money::quote_usd(
            e.estimated_usd,
            e.reserved_usd,
            e.remaining_usd,
        );
        let mut cost = if e.estimated_usd == 0.0 && e.reserved_usd == 0.0 && ceiling == Some(0.0) {
            format!(
                "{} calls · Free (provider request limits apply)",
                e.model_calls
            )
        } else {
            format!(
                "{} calls · estimate {} · reserve {} · session remaining {}",
                e.model_calls, prices[0], prices[1], prices[2]
            )
        };
        if self.tournament() && ceiling != Some(0.0) {
            let worst = ceiling.map_or_else(
                || "unavailable".into(),
                |ceiling| human_usd(ceiling, MoneyRounding::Up),
            );
            cost = format!("worst case {worst} · {cost}");
        }
        let mut lines = vec![
            people.join(" vs "),
            extra,
            cost,
            "Search fees: Sonar Pro Search per request; unbounded fees refused.".into(),
            self.breakdown(),
            SESSION_LIMIT_SCOPE.into(),
        ];
        if let Some(ceiling) = self.tournament_ceiling() {
            lines[2] = format!("Full ceiling ${ceiling:.6} · {}", lines[2]);
        }
        lines.extend(self.sources());
        lines.extend(post_pick.map(PostPick::text));
        lines.push(self.visible_warning(warning));
        lines.push(
            if self.pending {
                "Waiting for acknowledgement…"
            } else if self.tournament() && ceiling.is_none() {
                "▶ [Enter: Back (recommended)] · Esc/n/q Back"
            } else if !self.confirmation_required() && !self.tournament() {
                "Core auto-confirmed"
            } else {
                "▶ [Enter: Back (recommended)] · Y Run · Esc/n/q Back"
            }
            .to_owned(),
        );
        lines.join("\n")
    }
}
pub fn render(view: &PreflightView, area: Rect, buffer: &mut Buffer) {
    render_with_source(view, "", area, buffer);
}

/// Frozen human-visible source context from the same committed setup as the plan.
pub fn source_preview(plan: &PendingPreflight, session: &crate::session::Session) -> String {
    let PendingPreflight::Contest(plan) = plan else {
        return String::new();
    };
    let id = plan.contest_id;
    let text = match plan.kind {
        ContestKind::Census => session
            .census
            .get(&id)
            .and_then(|v| v.setup.as_ref())
            .map(|s| {
                format!(
                    "Plan v{} · sources {} · {}",
                    s.plan.version,
                    s.plan
                        .source_event_ids
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(", "),
                    s.plan.text
                )
            }),
        ContestKind::Crosscheck => session
            .contests
            .get(&id)
            .and_then(|v| v.crosscheck.setup.as_ref())
            .map(|s| format!("Plan {} v{} · {}", s.plan_id, s.plan_version, s.plan)),
        ContestKind::Survey => session
            .contests
            .get(&id)
            .and_then(|v| v.survey.as_ref())
            .and_then(|v| {
                v.artifacts.iter().find_map(|a| {
                    if let EnvelopePayload::SurveySetup(s) = a {
                        Some(format!(
                            "Question: {} · answers {}",
                            s.question,
                            s.answers
                                .iter()
                                .map(|a| a.message_id.to_string())
                                .collect::<Vec<_>>()
                                .join(", ")
                        ))
                    } else {
                        None
                    }
                })
            }),
        ContestKind::Probe => session
            .probes
            .get(&id)
            .and_then(|v| v.setup.as_ref())
            .map(|s| format!("Brief: {}", s.brief.observation)),
        _ => None,
    };
    super::menu::compact_text(
        &crate::markdown::sanitize(text.as_deref().unwrap_or("")),
        240,
    )
}

pub fn render_with_source(view: &PreflightView, source: &str, area: Rect, buffer: &mut Buffer) {
    // Without a palette there is nothing to colour: the plain, monochrome panel.
    let plain = crate::theme::Theme::new(crate::fx::ColorTier::NoColor);
    render_themed(view, source, area, buffer, &plain);
}

/// Label column of the confirmation table; values start two columns after it.
const LABEL_WIDTH: usize = 13;
const LABELS: [&str; 6] = [
    "Members",
    "Mode",
    "Cost",
    "Search",
    "Breakdown",
    "Session limit",
];

/// Greedy fill that only breaks between the phrases of a line (` · ` or ` vs `), so a figure
/// is never cut in half. A phrase wider than the line falls back to word wrapping.
fn wrap_phrases(text: &str, width: usize) -> Vec<String> {
    use unicode_width::UnicodeWidthStr;
    let width = width.max(1);
    let separator = if text.contains(" · ") {
        " · "
    } else {
        " vs "
    };
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    for phrase in text.split(separator) {
        let joined = if current.is_empty() {
            phrase.to_owned()
        } else {
            format!("{current}{separator}{phrase}")
        };
        if current.is_empty() || joined.width() <= width {
            current = joined;
        } else {
            lines.push(format!("{}{}", current.trim_end(), separator.trim_end()));
            current = phrase.to_owned();
        }
        while current.width() > width {
            let mut cut = 0;
            let mut seen = 0;
            for (index, ch) in current.char_indices() {
                seen += unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0);
                if seen > width {
                    break;
                }
                if ch == ' ' {
                    cut = index;
                }
            }
            if cut == 0 {
                cut = current
                    .char_indices()
                    .take_while(|(i, _)| *i < width)
                    .last()
                    .map_or(current.len(), |(i, c)| i + c.len_utf8());
            }
            lines.push(current[..cut].trim_end().to_owned());
            current = current[cut..].trim_start().to_owned();
        }
    }
    lines.push(current);
    lines
}

/// The plan as an aligned table: quiet labels down the left, the plan's own sentences in the
/// value column, wrapped between phrases. Returns the rows and the line of answering keys.
fn table(
    view: &PreflightView,
    source: &str,
    width: u16,
    theme: &crate::theme::Theme,
) -> (Vec<Line<'static>>, String) {
    let text = view.text();
    let (body, controls) = text.rsplit_once('\n').unwrap_or((&text, ""));
    let value_width = usize::from(width).saturating_sub(LABEL_WIDTH + 2).max(8);
    let mut rows: Vec<Line<'static>> = Vec::new();
    let mut extra = 0;
    let all = body.lines().chain((!source.is_empty()).then_some(source));
    let mut fields: Vec<_> = all.enumerate().collect();
    // Price and limit scope precede optional roster/source detail.
    fields.sort_by_key(|(index, _)| match *index {
        2 => 0,
        5 => 1,
        0 if view.tournament_ceiling().is_some() => 2,
        4 if view.tournament_ceiling().is_some() => 3,
        _ => index + 4,
    });
    for (index, line) in fields {
        if line.is_empty() {
            continue;
        }
        let label = if let Some(label) = LABELS.get(index) {
            (*label).to_owned()
        } else {
            extra += 1;
            if extra == 1 {
                "Context".to_owned()
            } else {
                String::new()
            }
        };
        let value_style = if index == 0 {
            theme.chrome()
        } else {
            ratatui::style::Style::default()
        };
        for (n, piece) in wrap_phrases(line, value_width).into_iter().enumerate() {
            let label = if n == 0 { label.clone() } else { String::new() };
            rows.push(Line::from(vec![
                ratatui::text::Span::styled(
                    format!("{label:<LABEL_WIDTH$}  "),
                    theme.quiet_chrome(),
                ),
                ratatui::text::Span::styled(piece, value_style),
            ]));
        }
    }
    if !view.pending
        && let PendingPreflight::Contest(plan) = &view.plan
        && let Some((picked, available)) = tournament_field(plan)
    {
        let choices = format!("{picked} models (selected) · 2 All {available} models · 3 Choose…");
        let choice_rows = wrap_phrases(&choices, value_width)
            .into_iter()
            .enumerate()
            .map(|(index, piece)| {
                let label = if index == 0 { "Field" } else { "" };
                Line::from(vec![
                    ratatui::text::Span::styled(
                        format!("{label:<LABEL_WIDTH$}  "),
                        theme.quiet_chrome(),
                    ),
                    ratatui::text::Span::raw(piece),
                ])
            });
        let mandatory = [2, 5, 0, 4]
            .into_iter()
            .filter_map(|index| text.lines().nth(index))
            .map(|line| wrap_phrases(line, value_width).len())
            .sum::<usize>()
            .min(rows.len());
        rows.splice(mandatory..mandatory, choice_rows);
    }
    (rows, controls.to_owned())
}

/// Minimum geometry for unbroken price tokens plus full reason/answer controls.
fn price_space(
    view: &PreflightView,
    width: u16,
    limit: f64,
    theme: &crate::theme::Theme,
) -> (u16, u16) {
    use unicode_width::UnicodeWidthStr;
    let text = view.text();
    let cost = text.lines().nth(2).unwrap_or_default();
    let reason = view.approval_reason(limit);
    let token = cost
        .split_whitespace()
        .chain(reason.split_whitespace())
        .filter(|word| word.contains('$'))
        .map(UnicodeWidthStr::width)
        .max()
        .unwrap_or(0);
    let outer = Rect::new(0, 0, width, crate::layout::MIN_HEIGHT);
    let inner = theme.overlay("Preflight").inner(outer);
    let needed_width =
        (token + LABEL_WIDTH + 2 + usize::from(outer.width.saturating_sub(inner.width)))
            .min(usize::from(u16::MAX)) as u16;
    let value_width = usize::from(inner.width)
        .saturating_sub(LABEL_WIDTH + 2)
        .max(8);
    let price_rows = wrap_phrases(cost, value_width).len();
    let scope_rows = wrap_phrases(SESSION_LIMIT_SCOPE, value_width).len();
    let tournament_rows = view.tournament_ceiling().map_or(0, |_| {
        [0, 4]
            .into_iter()
            .filter_map(|index| text.lines().nth(index))
            .map(|line| wrap_phrases(line, value_width).len())
            .sum::<usize>()
    });
    let controls = text.lines().last().unwrap_or_default();
    let controls_rows = Paragraph::new(controls)
        .wrap(Wrap { trim: false })
        .line_count(inner.width.max(1));
    let reason_rows = Paragraph::new(reason)
        .wrap(Wrap { trim: false })
        .line_count(inner.width.max(1));
    (
        needed_width.max(crate::layout::MIN_WIDTH),
        (price_rows
            + scope_rows
            + tournament_rows
            + reason_rows
            + controls_rows
            + usize::from(outer.height.saturating_sub(inner.height)))
        .min(usize::from(u16::MAX)) as u16,
    )
}
fn price_fits(view: &PreflightView, area: Rect, limit: f64, theme: &crate::theme::Theme) -> bool {
    let (width, height) = price_space(view, area.width, limit, theme);
    let e = match &view.plan {
        PendingPreflight::Question(_) => return area.width >= width && area.height >= height,
        PendingPreflight::Debate(p) => &p.estimate,
        PendingPreflight::Contest(p) => &p.estimate,
    };
    area.width >= width && area.height >= height && crate::paid_disclosure::cost_is_valid(e)
}

/// The centred dialog normally uses at most 100 columns, expanding for complete
/// price tokens. The rest of the screen stays quieted behind it.
pub fn dialog_rect(
    view: &PreflightView,
    source: &str,
    area: Rect,
    theme: &crate::theme::Theme,
) -> Rect {
    dialog_rect_with_limit(
        view,
        source,
        area,
        theme,
        squad_protocol::constants::DEFAULT_DEBATE_CONFIRM_USD,
    )
}

/// Size the actual confirmation reason as well as every price token.
pub fn dialog_rect_with_limit(
    view: &PreflightView,
    source: &str,
    area: Rect,
    theme: &crate::theme::Theme,
    limit: f64,
) -> Rect {
    let width = area.width.min(100).max(
        price_space(view, area.width, limit, theme)
            .0
            .min(area.width),
    );
    let required_height = usize::from(price_space(view, width, limit, theme).1);
    let table_width = theme
        .overlay("Preflight")
        .inner(Rect::new(0, 0, width, crate::layout::MIN_HEIGHT))
        .width;
    let (rows, controls) = table(view, source, table_width, theme);
    let reason_rows = if !view.pending && view.confirmation_required() {
        Paragraph::new(view.approval_reason(limit))
            .wrap(Wrap { trim: false })
            .line_count(table_width.max(1))
    } else {
        0
    };
    let footer_rows = 2
        + reason_rows
        + Paragraph::new(controls)
            .wrap(Wrap { trim: false })
            .line_count(table_width.max(1));
    let height = rows
        .len()
        .saturating_add(footer_rows)
        .max(required_height)
        .min(usize::from(area.height)) as u16;
    Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    )
}

/// The confirmation panel in the room's own theme: the overlay frame, the plan as an aligned
/// table with its headline in bold, and the keys that answer it on a line of their own.
pub fn render_themed(
    view: &PreflightView,
    source: &str,
    area: Rect,
    buffer: &mut Buffer,
    theme: &crate::theme::Theme,
) {
    render_themed_with_default(view, source, area, buffer, theme, false);
}
pub fn render_themed_with_default(
    view: &PreflightView,
    source: &str,
    area: Rect,
    buffer: &mut Buffer,
    theme: &crate::theme::Theme,
    confirm_selected: bool,
) {
    render_themed_with_limit(
        view,
        source,
        area,
        buffer,
        theme,
        confirm_selected,
        squad_protocol::constants::DEFAULT_DEBATE_CONFIRM_USD,
    );
}
pub fn render_themed_with_limit(
    view: &PreflightView,
    source: &str,
    area: Rect,
    buffer: &mut Buffer,
    theme: &crate::theme::Theme,
    confirm_selected: bool,
    limit: f64,
) -> bool {
    let block = theme.overlay("Preflight");
    let inner = block.inner(area);
    block.render(area, buffer);
    if inner.height == 0 {
        return false;
    }
    if !price_fits(view, area, limit, theme) {
        let (width, height) = price_space(view, area.width, limit, theme);
        Paragraph::new(format!("Price cannot be approved: window needs {width}×{}.\nResize to read it.\n▶ [Enter/Esc/n] Back (recommended) · F1 Help",height.max(crate::layout::MIN_HEIGHT)))
            .wrap(Wrap{trim:false}).render(inner,buffer);
        return false;
    }
    let (rows, mut controls) = table(view, source, inner.width, theme);
    let needs_controls = view.confirmation_required() || view.tournament();
    if confirm_selected && !view.pending && needs_controls {
        controls = "▶ [Enter/Y: Run (recommended)] · N Cancel · Esc Back".into();
    }
    if unicode_width::UnicodeWidthStr::width(controls.as_str()) > usize::from(inner.width) {
        controls = controls.replace("Y Confirm", "Y Run");
    }
    // The composer can occupy eight rows. Keep plan-bound controls visible even
    // when the table exceeds the remaining height.
    let reason =
        (!view.pending && needs_controls && !confirm_selected).then(|| view.approval_reason(limit));
    let reason_rows = reason.as_ref().map_or(0, |text| {
        Paragraph::new(text.as_str())
            .wrap(Wrap { trim: false })
            .line_count(inner.width)
    }) as u16;
    let controls = Paragraph::new(controls)
        .style(theme.accent())
        .wrap(Wrap { trim: false });
    let control_rows = controls.line_count(inner.width) as u16;
    let footer_rows = control_rows + reason_rows;
    if let Some(reason) = reason {
        Paragraph::new(reason).wrap(Wrap { trim: false }).render(
            Rect::new(
                inner.x,
                inner.bottom().saturating_sub(footer_rows),
                inner.width,
                reason_rows,
            ),
            buffer,
        );
    }
    Paragraph::new(rows).render(
        Rect::new(
            inner.x,
            inner.y,
            inner.width,
            inner.height.saturating_sub(footer_rows),
        ),
        buffer,
    );
    controls.render(
        Rect::new(
            inner.x,
            inner.bottom().saturating_sub(control_rows),
            inner.width,
            control_rows,
        ),
        buffer,
    );
    !view.tournament() || view.approval_ceiling().is_some()
}

fn tournament_field(plan: &ContestPreflight) -> Option<(u64, u64)> {
    let field = &plan.settings["defaultField"];
    Some((field["selected"].as_u64()?, field["available"].as_u64()?))
}

#[cfg(test)]
mod question_frame_tests {
    use super::*;

    #[test]
    fn sampled_question_keeps_the_drawn_enter_action_across_expiry() {
        use crate::paid_disclosure::ReviewId;
        let question = PendingPreflight::Question(QuestionPreflight {
            run_id: EventId::new(),
            receipt_id: "test-receipt".into(),
            quote: AdmissionQuoteView {
                fingerprint: "test-quote".into(),
                upper_bound_micros: 1_250_000,
                price_class: AdmissionPriceClass::Paid,
            },
            work_ids: vec![],
            expires_at: "2000-01-01T00:00:00Z".parse().unwrap(),
            reason: QuestionReviewReason::Requested,
        });
        let theme = crate::theme::Theme::new(crate::fx::ColorTier::NoColor);
        for area in [Rect::new(0, 0, 80, 24), Rect::new(0, 0, 120, 40)] {
            for (now, label, stale) in [
                (
                    "1999-12-31T23:59:59Z",
                    "Enter/Esc Back (recommended)",
                    false,
                ),
                (
                    "2000-01-01T00:00:00Z",
                    "Enter/r Get a new quote (recommended)",
                    true,
                ),
            ] {
                let view = PreflightView::sampled(question.clone(), false, now.parse().unwrap());
                let mut buffer = Buffer::empty(area);
                assert!(render_themed_with_limit(
                    &view,
                    "",
                    area,
                    &mut buffer,
                    &theme,
                    false,
                    1.0
                ));
                let footer: String = (1..area.width - 1)
                    .map(|x| buffer[(x, area.height - 2)].symbol())
                    .collect();
                assert!(footer.contains(label), "{footer}");
                assert!(
                    matches!(view.disclosure_id(), ReviewId::Question(_, _, _, value) if value == stale)
                );
            }
        }
    }
}
