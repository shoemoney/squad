//! A quota pause is separate from failed-contest retry and approval surfaces.
use crate::{app::App, help::bindings, paid_disclosure::ReviewId, session::Session};
use crossterm::event::{Event, KeyEventKind};
use ratatui::{
    Frame,
    widgets::{Clear, Paragraph, Widget, Wrap},
};
use squad_protocol::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum HeldJob {
    Contest(ContestId),
    Debate(DebateId),
    Work(WorkId),
}

/// Decode additive facts without letting a future release reason hide the job.
/// Keep the original raw reason for its neutral presentation fallback.
pub(crate) fn hold_facts(
    error: &ErrorPayload,
) -> Option<squad_protocol::free_quota::FreeQuotaHoldFacts> {
    let mut value = error
        .recovery
        .as_ref()?
        .details
        .get("freeQuotaHold")?
        .clone();
    value.as_object_mut()?.remove("releaseReason");
    serde_json::from_value(value).ok()
}

type HeldKey = (WorkId, Cursor);
type HeldData = (DateTime, Option<ContestId>);
type HeldRow = (HeldKey, HeldData);

/// Durable held identities, independent of an expired provider reset.
pub fn held(app: &App) -> Option<DateTime> {
    held_work(app).values().map(|(since, _)| *since).min()
}

fn held_work(app: &App) -> std::collections::BTreeMap<HeldKey, HeldData> {
    hold_state(&app.session).0
}

pub fn rearmed_waiting(app: &App) -> bool {
    !hold_state(&app.session).1.is_empty()
}

pub(crate) fn marker_for(session: &Session, work: WorkId) -> Option<Cursor> {
    hold_state(session)
        .0
        .keys()
        .find(|(id, _)| *id == work)
        .map(|(_, seq)| *seq)
}

fn hold_state(
    session: &Session,
) -> (
    std::collections::BTreeMap<HeldKey, HeldData>,
    std::collections::BTreeMap<HeldKey, HeldData>,
) {
    let mut held = std::collections::BTreeMap::new();
    let mut rearmed = std::collections::BTreeMap::new();
    // Release follows committed order, not delivery order or elapsed time.
    // A work id can be held again after an earlier start, even in the same room.
    let mut events = session.snapshot.events.iter().collect::<Vec<_>>();
    events.sort_by_key(|e| e.commit.seq);
    let cleared = events
        .iter()
        .filter(|e| matches!(e.content, EnvelopePayload::RoomCleared(_)))
        .map(|e| e.commit.seq)
        .max();
    for event in events
        .into_iter()
        .filter(|e| cleared.is_none_or(|seq| e.commit.seq > seq))
    {
        match &event.content {
            EnvelopePayload::SystemNotice(n) if n.code.as_str() == "FREE_QUOTA_AUTOMATIC_LIMIT" => {
                if event.base.sender != Actor::System {
                    continue;
                }
                if let Some(work) = n.work_id {
                    rearmed.retain(|(id, _), _| *id != work);
                    held.retain(|(id, _), _| *id != work);
                    held.insert(
                        (work, event.commit.seq),
                        (event.commit.accepted_at, n.contest_id),
                    );
                }
            }
            EnvelopePayload::SystemNotice(n)
                if n.code.as_str() == "FREE_QUOTA_REARMED"
                    && event.base.sender == Actor::System =>
            {
                if let Some(work) = n.work_id
                    && let Some((key, data)) = held
                        .iter()
                        .find(|((id, seq), _)| *id == work && *seq < event.commit.seq)
                        .map(|(key, data)| (*key, *data))
                {
                    held.remove(&key);
                    rearmed.insert(key, data);
                }
            }
            EnvelopePayload::Error(error) if event.base.sender == Actor::System => {
                use squad_protocol::free_quota::FreeQuotaHoldState;
                if let Some(facts) = hold_facts(error)
                    && facts.marker_epoch == current_epoch(session)
                    && facts.marker_seq < event.commit.seq
                    && facts.state == FreeQuotaHoldState::Rearmed
                {
                    let key = (facts.work_id, facts.marker_seq);
                    if let Some(data) = held.remove(&key) {
                        rearmed.insert(key, data);
                    }
                }
            }
            EnvelopePayload::WorkState(w)
                if matches!(
                    w.status,
                    WorkStatus::Running
                        | WorkStatus::Completed
                        | WorkStatus::Failed
                        | WorkStatus::Cancelled
                ) =>
            {
                held.retain(|(id, seq), _| *id != w.work_id || event.commit.seq <= *seq);
                rearmed.retain(|(id, seq), _| *id != w.work_id || event.commit.seq <= *seq);
            }
            EnvelopePayload::SystemNotice(n)
                if n.code.as_str() == "FREE_QUOTA_PAID_APPROVED" && n.contest_id.is_some() =>
            {
                held.retain(|(_, seq), (_, contest)| {
                    *contest != n.contest_id || event.commit.seq <= *seq
                });
                rearmed.retain(|(_, seq), (_, contest)| {
                    *contest != n.contest_id || event.commit.seq <= *seq
                });
            }
            EnvelopePayload::RoomCleared(_) => {
                held.clear();
                rearmed.clear();
            }
            _ => {}
        }
    }
    (held, rearmed)
}

pub(crate) fn current_epoch(session: &Session) -> u64 {
    session
        .snapshot
        .events
        .iter()
        .filter_map(|event| match &event.content {
            EnvelopePayload::RoomCleared(clear) => Some((event.commit.seq, clear.epoch)),
            _ => None,
        })
        .max_by_key(|(seq, _)| *seq)
        .map_or(1, |(_, epoch)| epoch)
}

pub(crate) fn is_current_hold_error(session: &Session, error: &ErrorPayload) -> bool {
    use squad_protocol::free_quota::FreeQuotaHoldState;
    hold_facts(error).is_some_and(|facts| {
        facts.state == FreeQuotaHoldState::Held
            && facts.marker_epoch == current_epoch(session)
            && hold_state(session)
                .0
                .contains_key(&(facts.work_id, facts.marker_seq))
    })
}

pub(crate) fn resolves_hold_error(
    error: &ErrorPayload,
    work: WorkId,
    seq: Cursor,
    epoch: u64,
) -> bool {
    hold_facts(error).is_some_and(|facts| {
        facts.work_id == work && facts.marker_epoch == epoch && facts.marker_seq < seq
    })
}

/// Compatibility surface predicate used by the existing dispatcher. A held
/// timestamp identifies a durable surface; it is never presented as a reset.
pub fn reset(app: &App) -> Option<DateTime> {
    if let Some(since) = held(app) {
        return (!app.session.quota_held_back).then_some(since);
    }
    provider_reset(app)
}

fn boundary(app: &App) -> Option<Cursor> {
    app.session
        .snapshot
        .events
        .iter()
        .filter(|e| matches!(e.content, EnvelopePayload::RoomCleared(_)))
        .map(|e| e.commit.seq)
        .max()
}
fn events(app: &App) -> impl Iterator<Item = &CommittedEnvelope> {
    let clear = boundary(app);
    app.session
        .snapshot
        .events
        .iter()
        .filter(move |e| clear.is_none_or(|seq| e.commit.seq > seq))
}
/// Older markers remain plain notices, with a safe quit route. Context identity
/// releases that protection when a later start/terminal event proves progress.
pub fn legacy_held(app: &App) -> bool {
    events(app).any(|marker| {
        let EnvelopePayload::SystemNotice(notice) = &marker.content else {
            return false;
        };
        if notice.code.as_str() != "FREE_QUOTA_AUTOMATIC_LIMIT" || notice.work_id.is_some() {
            return false;
        }
        !events(app).any(|later| {
            if later.commit.seq <= marker.commit.seq {
                return false;
            }
            match &later.content {
                EnvelopePayload::WorkState(work) => {
                    matches!(
                        work.status,
                        WorkStatus::Running
                            | WorkStatus::Completed
                            | WorkStatus::Failed
                            | WorkStatus::Cancelled
                    ) && (notice.contest_id.is_some() && notice.contest_id == work.contest_id
                        || notice.case_id.is_some() && notice.case_id == work.case_id
                        || notice.debate_id.is_some() && notice.debate_id == work.debate_id)
                }
                EnvelopePayload::SystemNotice(paid)
                    if paid.code.as_str() == "FREE_QUOTA_PAID_APPROVED" =>
                {
                    paid.contest_id.is_some()
                        && (paid.contest_id == notice.contest_id
                            || paid.contest_id == notice.debate_id)
                }
                _ => false,
            }
        })
    })
}

fn provider_reset(app: &App) -> Option<DateTime> {
    let mut marker = None;
    let mut marked = std::collections::BTreeSet::new();
    let mut paid = std::collections::BTreeMap::<ContestId, Cursor>::new();
    let mut latest = std::collections::BTreeMap::<WorkId, &CommittedEnvelope>::new();
    for event in events(app) {
        match &event.content {
            EnvelopePayload::SystemNotice(n) if n.code.as_str() == "FREE_QUOTA_AUTOMATIC_LIMIT" => {
                if let Some(work) = n.work_id {
                    marked.insert(work);
                }
                marker =
                    Some(marker.map_or(event.commit.seq, |seq: Cursor| seq.max(event.commit.seq)));
            }
            EnvelopePayload::SystemNotice(n) if n.code.as_str() == "FREE_QUOTA_PAID_APPROVED" => {
                if let Some(contest) = n.contest_id {
                    paid.entry(contest)
                        .and_modify(|seq| *seq = (*seq).max(event.commit.seq))
                        .or_insert(event.commit.seq);
                }
            }
            EnvelopePayload::WorkState(w) => {
                let entry = latest.entry(w.work_id).or_insert(event);
                if event.commit.seq > entry.commit.seq {
                    *entry = event;
                }
            }
            _ => {}
        }
    }
    let now = squad_protocol::free_quota::now();
    latest
        .values()
        .filter_map(|event| {
            let EnvelopePayload::WorkState(work) = &event.content else {
                return None;
            };
            // Durable markers own their recovery surface, even after resolution;
            // never fall back to the pre-marker account error after that surface closes.
            if marked.contains(&work.work_id)
                || marker.is_some_and(|seq| event.commit.seq <= seq)
                || work
                    .contest_id
                    .and_then(|id| paid.get(&id))
                    .is_some_and(|seq| *seq > event.commit.seq)
            {
                return None;
            }
            work.error.as_ref().and_then(|error| {
                squad_protocol::free_quota::reset_at(
                    error,
                    event.commit.accepted_at.timestamp_millis(),
                )
            })
        })
        .filter(|reset| *reset > now)
        .max()
}

fn marker_notice(app: &App, row: HeldRow) -> Option<&SystemNotice> {
    events(app).find_map(|event| match &event.content {
        EnvelopePayload::SystemNotice(n)
            if event.commit.seq == row.0.1
                && n.work_id == Some(row.0.0)
                && n.code.as_str() == "FREE_QUOTA_AUTOMATIC_LIMIT" =>
        {
            Some(n)
        }
        _ => None,
    })
}

fn job_id(app: &App, row: HeldRow) -> HeldJob {
    let notice = marker_notice(app, row);
    if let Some(debate) = notice.and_then(|n| n.debate_id)
        && (row.1.1.is_none() || row.1.1 == Some(debate))
    {
        return HeldJob::Debate(debate);
    }
    row.1.1.map_or(HeldJob::Work(row.0.0), HeldJob::Contest)
}

// A contest or debate is one logical cancellation unit, even with several
// held provider calls. Ordinary replies and standalone cases remain scoped work.
fn rows(app: &App) -> Vec<HeldRow> {
    let mut grouped = std::collections::BTreeMap::<HeldJob, HeldRow>::new();
    for row in held_work(app) {
        grouped
            .entry(job_id(app, row))
            .and_modify(|existing| {
                let since = existing.1.0.min(row.1.0);
                if row.0.1 > existing.0.1 {
                    *existing = row;
                }
                existing.1.0 = since;
            })
            .or_insert(row);
    }
    let mut rows = grouped.into_values().collect::<Vec<_>>();
    rows.sort_by_key(|row| row.0.1);
    rows
}
fn selected(app: &App) -> Option<HeldRow> {
    let rows = rows(app);
    rows.iter()
        .find(|row| Some(job_id(app, **row)) == app.session.quota_held_selection)
        .or(rows.first())
        .copied()
}
fn paid_refusal(app: &App, row: HeldRow) -> Option<&str> {
    app.session
        .quota_paid_refusals
        .get(&row.0)
        .map(String::as_str)
}
fn paid_available(app: &App, row: HeldRow) -> bool {
    matches!(job_id(app, row), HeldJob::Contest(_)) && paid_refusal(app, row).is_none()
}

#[derive(Clone, Copy)]
enum ResetGuidance {
    Provider(DateTime),
    Fallback(DateTime),
    Unknown,
}
impl ResetGuidance {
    fn line(self) -> String {
        let local = |at: DateTime| {
            at.with_timezone(&chrono::Local)
                .format("%Y-%m-%d %H:%M:%S %Z (%:z)")
                .to_string()
        };
        match self {
            Self::Provider(at) => format!("Free allowance expected back at {}", local(at)),
            Self::Fallback(at) => format!("Squad will check again at {}", local(at)),
            Self::Unknown => "The free allowance reset time is unknown.".into(),
        }
    }
    fn next(self) -> &'static str {
        match self {
            Self::Provider(_) => "Saved work resumes by itself after the recorded provider reset.",
            Self::Fallback(_) => "Squad checks again then; this is not a provider reset promise.",
            Self::Unknown => "If you do nothing, the work stays saved and waiting.",
        }
    }
}
fn reset_guidance(app: &App, row: HeldRow) -> ResetGuidance {
    use squad_protocol::free_quota::FreeQuotaResetKind;
    let fact = events(app)
        .filter(|e| e.base.sender == Actor::System)
        .filter_map(|e| match &e.content {
            EnvelopePayload::Error(error) => hold_facts(error)
                .filter(|f| {
                    f.work_id == row.0.0
                        && f.marker_seq == row.0.1
                        && f.marker_epoch == current_epoch(&app.session)
                })
                .map(|facts| (e.commit.seq, facts)),
            _ => None,
        })
        .max_by_key(|(seq, _)| *seq)
        .map(|(_, facts)| facts);
    if let Some(fact) = fact {
        return match fact.reset_kind {
            FreeQuotaResetKind::Provider => {
                match (fact.expected_reset_at, fact.reset_received_at) {
                    (Some(at), Some(received))
                        if at.timestamp_millis() > 0
                            && at.timestamp_millis()
                                <= received.timestamp_millis().saturating_add(
                                    squad_protocol::free_quota::DAILY_RESET_HORIZON_MS,
                                ) =>
                    {
                        ResetGuidance::Provider(at)
                    }
                    _ => ResetGuidance::Unknown,
                }
            }
            FreeQuotaResetKind::Fallback => fact
                .check_after
                .map_or(ResetGuidance::Unknown, ResetGuidance::Fallback),
            FreeQuotaResetKind::Unknown => ResetGuidance::Unknown,
        };
    }
    // Backward compatibility: a saved provider refusal is still evidence, with
    // the original receipt anchor. Never substitute marker or replay time.
    events(app)
        .filter(|e| e.commit.seq < row.0.1)
        .filter_map(|e| match &e.content {
            EnvelopePayload::WorkState(w) => w
                .error
                .as_ref()
                .filter(|error| squad_protocol::free_quota::is_allowance_refusal(error))
                .map(|error| (e, error)),
            _ => None,
        })
        .max_by_key(|(e, _)| e.commit.seq)
        .and_then(|(e, error)| {
            squad_protocol::free_quota::reset_at(error, e.commit.accepted_at.timestamp_millis())
        })
        .map_or(ResetGuidance::Unknown, ResetGuidance::Provider)
}
fn job_label(app: &App, work: WorkId, contest: Option<ContestId>) -> String {
    let row = rows_for_work(app, work);
    let notice = row.and_then(|row| marker_notice(app, row));
    let case = notice.and_then(|n| n.case_id);
    let debate = notice.and_then(|n| n.debate_id);
    let state = contest
        .and_then(|id| app.session.contests.get(&id))
        .and_then(|v| v.state.as_ref())
        .or_else(|| {
            app.session
                .snapshot
                .context
                .active_contest
                .as_ref()
                .filter(|s| Some(crate::widgets::contest_status::identity(s).0) == contest)
        });
    let mode = state
        .map(|s| squad_protocol::human::label(&crate::widgets::contest_status::identity(s).2))
        .unwrap_or_else(|| {
            if contest.is_some() {
                "Contest"
            } else if debate.is_some() {
                "Debate"
            } else if case.is_some() {
                "Case"
            } else {
                "Reply"
            }
            .into()
        });
    let work_event = events(app)
        .filter_map(|e| match &e.content {
            EnvelopePayload::WorkState(w) if w.work_id == work => Some((e.commit.seq, w)),
            _ => None,
        })
        .max_by_key(|(seq, _)| *seq)
        .map(|(_, work)| work);
    let question = events(app)
        .filter_map(|e| match &e.content {
            EnvelopePayload::UserMessage(m)
                if contest.is_some() && m.contest_id == contest
                    || case.is_some() && m.case_id == case
                    || debate.is_some() && m.debate_id == debate
                    || work_event.is_some_and(|w| w.trigger_event_id == e.base.id) =>
            {
                Some((e.commit.seq, m.input.text.as_str()))
            }
            _ => None,
        })
        .min_by_key(|(seq, _)| *seq)
        .map(|(_, text)| text.to_owned());
    let label = question
        .or_else(|| work_event.map(|w| format!("{} · {}", w.target, w.context_id.0)))
        .unwrap_or_else(|| format!("job {}", &work.to_string()[28..]));
    format!(
        "{mode} · {}",
        label
            .lines()
            .next()
            .unwrap_or("")
            .chars()
            .take(48)
            .collect::<String>()
    )
}
fn rows_for_work(app: &App, work: WorkId) -> Option<HeldRow> {
    held_work(app).into_iter().find(|((id, _), _)| *id == work)
}

#[derive(Clone)]
pub(crate) enum QuotaChoice {
    Stay,
    Leave,
    Review,
    Approve(EventId),
}
pub(crate) fn pause_menu(app: &App, reset: DateTime) -> crate::widgets::menu::Menu<QuotaChoice> {
    use crate::widgets::menu::{Menu, OptionRow};
    let row = |key, label: &str, description: &str, action| OptionRow {
        key,
        label: label.into(),
        compact_label: None,
        description: description.into(),
        price: None,
        action,
    };
    let active = running(app);
    let mut title = vec![squad_protocol::free_quota::line(reset)];
    if let Some((_, quote)) = latest_quote(app) {
        title.push(quote.into());
    }
    if let Some(notice) = app.notice.as_deref().or(app.session.last_error.as_deref()) {
        title.push(notice.into());
    }
    let mut options = vec![
        row(
            's',
            "Stay; wait for the free reset",
            "Keep this room and exact quote. No paid work is approved; costs nothing.",
            QuotaChoice::Stay,
        ),
        row(
            'q',
            if active {
                "Cancel active work; keep room open"
            } else {
                "Quit; keep saved session"
            },
            if active {
                "Cancel the active work and keep this room open."
            } else {
                "Exit now; retain saved work and the exact quote."
            },
            QuotaChoice::Leave,
        ),
        row(
            'p',
            "Review PAID switching",
            "Request a read-only quote; review its exact price before approval.",
            QuotaChoice::Review,
        ),
    ];
    if let Some((id, _)) = latest_quote(app) {
        options.push(row(
            'c',
            "Run the exact displayed PAID quote",
            "Explicit paid approval; the current spending limit still applies.",
            QuotaChoice::Approve(id),
        ));
    }
    let mut menu = Menu::new(title, options, 0);
    menu.selected = app.session.quota_choice.min(menu.options.len() - 1);
    menu.recommended = Some(0);
    menu.hint = "↑/↓ select · Enter choose · Esc Stay · q/Ctrl+C quit/cancel · F1 help".into();
    menu
}

pub fn handle(app: &mut App, event: &Event) -> bool {
    if reset(app).is_none() {
        return false;
    }
    if let Event::Resize(width, height) = event {
        app.viewport_size = (*width, *height).into();
        app.dirty = true;
        return true;
    }
    let Event::Key(key) = event else {
        return true;
    };
    if key.kind != KeyEventKind::Press {
        return true;
    }
    if !key.modifiers.is_empty() {
        return true;
    }
    if let Some(row) = selected(app) {
        app.session.quota_held_selection = Some(job_id(app, row));
        match key.code {
            bindings::ENTER => {
                return true;
            }
            bindings::QUIT_LETTER => {
                app.interrupt();
                return true;
            }
            crossterm::event::KeyCode::Up | crossterm::event::KeyCode::Down => {
                let rows = rows(app);
                let i = rows.iter().position(|r| r.0 == row.0).unwrap_or(0);
                let next = if key.code == crossterm::event::KeyCode::Down {
                    (i + 1) % rows.len()
                } else {
                    (i + rows.len() - 1) % rows.len()
                };
                app.session.quota_held_selection = Some(job_id(app, rows[next]));
                app.session.quota_discard_confirmation = false;
                return true;
            }
            bindings::ESCAPE => {
                app.session.quota_held_back = true;
                app.session.quota_discard_confirmation = false;
                return true;
            }
            crossterm::event::KeyCode::Char('d') => {
                if app.session.quota_discard_confirmation
                    && app.session.quota_discard_target == Some(row.0)
                {
                    app.session.quota_discard_confirmation = false;
                    let request = match job_id(app, row) {
                        HeldJob::Contest(contest_id) => Request::ContestStop {
                            request_id: EventId::new(),
                            contest_id,
                        },
                        _ => Request::CancelHeldWork {
                            request_id: EventId::new(),
                            work_id: row.0.0,
                            marker_seq: row.0.1,
                        },
                    };
                    app.queue(request);
                } else {
                    app.session.quota_discard_confirmation = true;
                    app.session.quota_discard_target = Some(row.0);
                }
                return true;
            }
            bindings::FREE_QUOTA_REVIEW | bindings::FREE_QUOTA_APPROVE => {
                if paid_available(app, row) {
                    let quote_id = if key.code == bindings::FREE_QUOTA_APPROVE {
                        let Some((id, _)) = latest_quote(app) else {
                            return true;
                        };
                        if !app.price_was_drawn(ReviewId::Quota(id)) {
                            return true;
                        }
                        Some(id)
                    } else {
                        None
                    };
                    app.queue(Request::FreeQuotaPaidFor {
                        request_id: EventId::new(),
                        quote_id,
                        contest_id: row.1.1,
                        work_id: Some(row.0.0),
                    });
                }
                return true;
            }
            _ => {}
        }
    }
    let mut menu = pause_menu(app, reset(app).expect("quota surface"));
    let choice = menu.key(*key);
    app.session.quota_choice = menu.selected;
    match choice {
        crate::widgets::menu::Choice::Selected(QuotaChoice::Stay) => app.session.quota_choice = 0,
        crate::widgets::menu::Choice::Selected(QuotaChoice::Leave) => app.interrupt(),
        crate::widgets::menu::Choice::Selected(QuotaChoice::Review) => {
            app.queue(Request::FreeQuotaPaid {
                request_id: EventId::new(),
                quote_id: None,
            })
        }
        crate::widgets::menu::Choice::Selected(QuotaChoice::Approve(id)) => {
            if key.code != bindings::FREE_QUOTA_APPROVE || !app.price_was_drawn(ReviewId::Quota(id))
            {
                return true;
            }
            app.queue(Request::FreeQuotaPaid {
                request_id: EventId::new(),
                quote_id: Some(id),
            })
        }
        _ => {}
    }
    true
}

pub(crate) fn running(app: &App) -> bool {
    app.session.provider_execution_in_flight() || (app.awaiting_ack && !app.quota_quote_pending)
}

fn chain_line(app: &App, contest: Option<ContestId>) -> String {
    let belongs = app
        .session
        .snapshot
        .context
        .active_contest
        .as_ref()
        .is_some_and(|state| Some(crate::widgets::contest_status::identity(state).0) == contest);
    if !belongs {
        return String::new();
    }
    app.now_what
        .lineage
        .as_ref()
        .and_then(|(result, action)| {
            result.chain.as_ref().map(|chain| {
                format!(
                    "Chain: {} · stage: {}. Earlier output saved; this stage continues on reopen.",
                    chain.plan_label.chars().take(40).collect::<String>(),
                    action.suffix()
                )
            })
        })
        .unwrap_or_default()
}

fn money_fits(text: &str, width: u16) -> bool {
    use unicode_width::UnicodeWidthStr;
    text.split_whitespace()
        .filter(|word| word.contains('$'))
        .all(|word| word.width() <= usize::from(width))
}
fn complete_text_fits(text: &str, area: ratatui::layout::Rect) -> bool {
    money_fits(text, area.width)
        && Paragraph::new(text)
            .wrap(Wrap { trim: false })
            .line_count(area.width.max(1))
            <= usize::from(area.height)
}
// Preserve complete model identities: Menu normally compacts oversized words.
fn wrap_quote_words(menu: &mut crate::widgets::menu::Menu<QuotaChoice>, width: u16) {
    use unicode_width::UnicodeWidthChar;
    for line in &mut menu.title {
        let mut wrapped = String::new();
        for word in line.split_whitespace() {
            if !wrapped.is_empty() {
                wrapped.push(' ');
            }
            let mut used = 0;
            for ch in word.chars() {
                let cells = ch.width().unwrap_or(0);
                if !word.contains('$') && used + cells > usize::from(width.max(1)) {
                    wrapped.push(' ');
                    used = 0;
                }
                wrapped.push(ch);
                used += cells;
            }
        }
        *line = wrapped;
    }
}
fn quote_width(app: &App, text: &str, width: u16) -> u16 {
    use unicode_width::UnicodeWidthStr;
    let size = ratatui::layout::Rect::new(0, 0, width.max(crate::layout::MIN_WIDTH), 24);
    let inner = app
        .theme
        .panel_focused("Account free quota exhausted")
        .inner(size);
    let money = text
        .split_whitespace()
        .filter(|word| word.contains('$'))
        .map(UnicodeWidthStr::width)
        .max()
        .unwrap_or(0);
    usize::from(size.width)
        .max(money + usize::from(size.width - inner.width))
        .min(usize::from(u16::MAX)) as u16
}
fn render_quote_too_small(app: &App, frame: &mut Frame<'_>, needed: ratatui::layout::Size) {
    Clear.render(frame.area(), frame.buffer_mut());
    Paragraph::new(format!("Window too small: needs {}×{}; has {}×{}.\nResize to read the complete paid quote. Paid approval is disabled.\nStay and wait for free allowance (recommended).\nEnter/Esc Stay · q/Ctrl+C quit/cancel · F1 Help",needed.width,needed.height,frame.area().width,frame.area().height))
      .block(app.theme.panel_focused("Paid quote paused")).wrap(Wrap{trim:false}).render(frame.area(),frame.buffer_mut());
}

pub fn render(app: &mut App, frame: &mut Frame<'_>) -> bool {
    let Some(reset) = reset(app) else {
        return false;
    };
    if let Some(since) = held(app) {
        let held_rows = rows(app);
        let selected = selected(app).unwrap();
        let refusal = paid_refusal(app, selected).unwrap_or("");
        let available = paid_available(app, selected);
        let quote = if available {
            latest_quote(app).map(|(_, text)| text).unwrap_or("")
        } else {
            ""
        };
        let position = held_rows
            .iter()
            .position(|row| row.0 == selected.0)
            .unwrap_or(0);
        let visible = usize::from(frame.area().height.saturating_sub(22).clamp(1, 5));
        let start = position.saturating_sub(visible - 1);
        let jobs = held_rows
            .iter()
            .enumerate()
            .skip(start)
            .take(visible)
            .map(|(i, ((work, _), (_, contest)))| {
                format!(
                    "{} {}. {}",
                    if *work == selected.0.0 { ">" } else { " " },
                    i + 1,
                    job_label(app, *work, *contest)
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        let guidance = reset_guidance(app, selected);
        let reset = guidance.line();
        let state = if app
            .session
            .quota_reopen_cursor
            .is_some_and(|cursor| held_rows.iter().all(|((_, seq), _)| *seq <= cursor))
        {
            "Reopened and waiting to start; work is saved"
        } else {
            "Work saved and waiting"
        };
        let chain = chain_line(app, selected.1.1);
        let confirmation = if app.session.quota_discard_confirmation
            && app.session.quota_discard_target == Some(selected.0)
        {
            "Discard selected job and its held calls? Press d again; Esc keeps it saved."
        } else {
            ""
        };
        let since = since
            .with_timezone(&chrono::Local)
            .format("%Y-%m-%d %H:%M %Z");
        let count = held_rows.len();
        let plural = if count == 1 { "" } else { "s" };
        let notice = if !refusal.is_empty() {
            ""
        } else {
            app.notice
                .as_deref()
                .or_else(|| {
                    app.session.last_error.as_deref().filter(|_| {
                        app.session.quota_paid_error_row.is_none()
                            && app
                                .session
                                .error_payload
                                .as_ref()
                                .and_then(hold_facts)
                                .is_none()
                    })
                })
                .unwrap_or("")
        };
        let paid = if available {
            "[p] Pay to continue: review this contest's PAID quote (optional)\n[c] Run this contest at its displayed quote within your limits"
        } else if matches!(job_id(app, selected), HeldJob::Contest(_)) {
            ""
        } else {
            "Paying to continue is not available for this kind of job."
        };
        let (cancel, scope) = if matches!(job_id(app, selected), HeldJob::Debate(_)) {
            (
                "[d] Cancel debate (confirmation required)",
                "Stops the debate's pending turns and judges.",
            )
        } else {
            ("[d] Cancel selected job (confirmation required)", "")
        };
        let recommendation = if refusal.contains("(recommended)") {
            ""
        } else {
            " (recommended)"
        };
        let next = guidance.next();
        let text = format!(
            "{state} · {count} held job{plural}\n{jobs}\n{reset}\nHeld since {since}\n\
             Free retry limit reached (3 replacements or 25 hours).\n{next}\n{chain}\n{refusal}\n\
             > Enter: Stay; wait for free allowance{recommendation}; keep room and quote\n\
             [q] Quit · Ctrl+C keeps saved work · [↑/↓] Select job\n{paid}\n\
             {cancel} · [Esc] Back\n{scope}\n{confirmation}\n{quote}\n{notice}"
        );
        let quote_id = latest_quote(app).map(|(id, _)| id);
        let area = frame.area();
        let body = app
            .theme
            .panel_focused("Free work saved and held")
            .inner(area);
        let fits = complete_text_fits(&text, body);
        if !quote.is_empty() && !fits {
            app.paid_disclosure = None;
            let width = quote_width(app, &text, area.width);
            let outer = ratatui::layout::Rect::new(0, 0, width, crate::layout::MIN_HEIGHT);
            let inner = app
                .theme
                .panel_focused("Free work saved and held")
                .inner(outer);
            let rows = Paragraph::new(text)
                .wrap(Wrap { trim: false })
                .line_count(inner.width.max(1));
            let height = (rows + usize::from(outer.height - inner.height))
                .max(usize::from(crate::layout::MIN_HEIGHT))
                .min(usize::from(u16::MAX)) as u16;
            render_quote_too_small(app, frame, ratatui::layout::Size::new(width, height));
            return true;
        }
        Clear.render(frame.area(), frame.buffer_mut());
        Paragraph::new(text)
            .block(app.theme.panel_focused("Free work saved and held"))
            .wrap(Wrap { trim: false })
            .render(frame.area(), frame.buffer_mut());
        if let Some(id) = quote_id {
            app.mark_price_drawn(ReviewId::Quota(id));
        }
        return true;
    }
    let area = frame.area();
    app.viewport_size = area.as_size();
    Clear.render(area, frame.buffer_mut());
    let block = app.theme.panel_focused("Account free quota exhausted");
    let inner = block.inner(area);
    block.clone().render(area, frame.buffer_mut());
    let mut menu = pause_menu(app, reset);
    wrap_quote_words(&mut menu, inner.width);
    let quote_id = latest_quote(app).map(|(id, _)| id);
    if quote_id.is_some()
        && (menu.content_height(inner.width) > inner.height
            || !menu.title.iter().all(|line| money_fits(line, inner.width)))
    {
        app.paid_disclosure = None;
        let width = quote_width(app, &menu.title.join("\n"), area.width);
        let outer = ratatui::layout::Rect::new(0, 0, width, crate::layout::MIN_HEIGHT);
        let inner = block.inner(outer);
        let mut menu = pause_menu(app, reset);
        wrap_quote_words(&mut menu, inner.width);
        let height = menu
            .content_height(inner.width)
            .saturating_add(outer.height - inner.height)
            .max(crate::layout::MIN_HEIGHT);
        render_quote_too_small(app, frame, ratatui::layout::Size::new(width, height));
        return true;
    }
    menu.render(inner, frame.buffer_mut(), &app.theme, false);
    if let Some(id) = quote_id {
        app.mark_price_drawn(ReviewId::Quota(id));
    }
    true
}

fn latest_quote(app: &App) -> Option<(EventId, &str)> {
    let selected = selected(app);
    let (after, contest, work) = if let Some(row) = selected {
        if !paid_available(app, row) {
            return None;
        }
        (row.0.1, row.1.1, Some(row.0.0))
    } else {
        let event = events(app)
            .filter(|e| matches!(e.content, EnvelopePayload::WorkState(_)))
            .max_by_key(|e| e.commit.seq)?;
        let EnvelopePayload::WorkState(w) = &event.content else {
            return None;
        };
        (event.commit.seq, w.contest_id, None)
    };
    let approved = events(app)
        .filter_map(|e| match &e.content {
            EnvelopePayload::SystemNotice(n)
                if n.code.as_str() == "FREE_QUOTA_PAID_APPROVED" && n.contest_id == contest =>
            {
                Some(e.commit.seq)
            }
            _ => None,
        })
        .max();
    events(app)
        .filter(|e| {
            e.base.sender == Actor::System
                && e.commit.seq > after
                && approved.is_none_or(|seq| e.commit.seq > seq)
        })
        .filter_map(|e| match &e.content {
            EnvelopePayload::SystemNotice(n)
                if n.contest_id == contest && (selected.is_none() || n.work_id == work) =>
            {
                n.code
                    .as_str()
                    .strip_prefix("FREE_QUOTA_PAID_QUOTE:")
                    .and_then(|id| id.parse::<EventId>().ok())
                    .map(|id| (e.commit.seq, id, n.text.as_str()))
            }
            _ => None,
        })
        .max_by_key(|(seq, _, _)| *seq)
        .map(|(_, id, text)| (id, text))
}

fn release_sentence(app: &App) -> &'static str {
    let waiting = hold_state(&app.session).1;
    let reason = events(app)
        .filter(|event| event.base.sender == Actor::System)
        .filter_map(|event| match &event.content {
            EnvelopePayload::Error(error) => hold_facts(error)
                .filter(|facts| {
                    facts.marker_epoch == current_epoch(&app.session)
                        && waiting.contains_key(&(facts.work_id, facts.marker_seq))
                        && facts.state == squad_protocol::free_quota::FreeQuotaHoldState::Rearmed
                })
                .map(|_| {
                    (
                        event.commit.seq,
                        error
                            .recovery
                            .as_ref()
                            .and_then(|r| r.details.pointer("/freeQuotaHold/releaseReason"))
                            .and_then(serde_json::Value::as_str),
                    )
                }),
            _ => None,
        })
        .max_by_key(|(seq, _)| *seq)
        .and_then(|(_, reason)| reason);
    match reason {
        Some("providerReset") => "Free allowance reset reached; saved work waiting to start",
        Some("manualReopen") => "Reopened; saved work waiting to start",
        Some("paidApproval") => "Paid approval for this contest; saved work waiting to start",
        _ => "Saved work released; waiting to start",
    }
}

/// Keep the saved-work state visible after Esc returns to the room.
pub fn render_status(app: &App, frame: &mut Frame<'_>) {
    let legacy = legacy_held(app);
    let rearmed = rearmed_waiting(app);
    if !(app.session.quota_held_back || legacy || rearmed)
        || app.help.is_some()
        || app.palette.is_some()
        || app.quit_confirmation
        || app.cost_review().is_some()
    {
        return;
    }
    let since = held(app);
    if since.is_none() && !legacy && !rearmed {
        return;
    }
    let area = frame.area();
    if area.width < crate::layout::MIN_WIDTH || area.height < crate::layout::MIN_HEIGHT {
        return;
    }
    let area = ratatui::layout::Rect::new(area.x, area.y, area.width, 1);
    Clear.render(area, frame.buffer_mut());
    let text = since
        .map(|since| {
            format!(
                "Saved and waiting · free retry limit · held since {}",
                since
                    .with_timezone(&chrono::Local)
                    .format("%Y-%m-%d %H:%M %Z")
            )
        })
        .unwrap_or_else(|| {
            if rearmed {
                release_sentence(app).into()
            } else {
                "Older saved work · Ctrl+C quits and keeps work · reopen with squad -r".into()
            }
        });
    Paragraph::new(text)
        .style(app.theme.quiet_chrome())
        .render(area, frame.buffer_mut());
}
