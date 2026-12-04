//! A quota pause is separate from failed-contest retry and approval surfaces.
use crate::{app::App, help::bindings};
use crossterm::event::{Event, KeyEventKind};
use ratatui::{
    Frame,
    widgets::{Clear, Paragraph, Widget, Wrap},
};
use squad_protocol::*;

type HeldKey = (WorkId, Cursor);
type HeldData = (DateTime, Option<ContestId>);
type HeldRow = (HeldKey, HeldData);

/// Durable held identities, independent of an expired provider reset.
pub fn held(app: &App) -> Option<DateTime> {
    held_work(app).values().map(|(since, _)| *since).min()
}

fn held_work(app: &App) -> std::collections::BTreeMap<HeldKey, HeldData> {
    let mut held = std::collections::BTreeMap::new();
    // Release follows committed order, not delivery order or elapsed time.
    // A work id can be held again after an earlier start, even in the same room.
    let mut events = app.session.snapshot.events.iter().collect::<Vec<_>>();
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
                if let Some(work) = n.work_id {
                    held.retain(|(id, _), _| *id != work);
                    held.insert(
                        (work, event.commit.seq),
                        (event.commit.accepted_at, n.contest_id),
                    );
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
            }
            EnvelopePayload::SystemNotice(n)
                if n.code.as_str() == "FREE_QUOTA_PAID_APPROVED" && n.contest_id.is_some() =>
            {
                held.retain(|(_, seq), (_, contest)| {
                    *contest != n.contest_id || event.commit.seq <= *seq
                });
            }
            EnvelopePayload::RoomCleared(_) => held.clear(),
            _ => {}
        }
    }
    held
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

// One selectable job is one contest; cancelling it must never imply that only
// one of that contest's sibling provider calls will be discarded.
fn rows(app: &App) -> Vec<HeldRow> {
    let mut rows = Vec::<HeldRow>::new();
    for row in held_work(app) {
        if let Some(existing) = rows
            .iter_mut()
            .find(|(_, (_, contest))| contest.is_some() && *contest == row.1.1)
        {
            let since = existing.1.0.min(row.1.0);
            if row.0.1 > existing.0.1 {
                *existing = row;
            }
            existing.1.0 = since;
        } else {
            rows.push(row);
        }
    }
    rows.sort_by_key(|((_, seq), _)| *seq);
    rows
}

fn selected(app: &App) -> Option<HeldRow> {
    let rows = rows(app);
    rows.iter()
        .find(|((id, _), (_, contest))| {
            app.session
                .quota_held_selection
                .is_some_and(|(chosen, work)| match chosen {
                    Some(chosen) => *contest == Some(chosen),
                    None => contest.is_none() && *id == work,
                })
        })
        .or(rows.first())
        .copied()
}
fn expected_reset(app: &App, marker: Cursor) -> Option<DateTime> {
    // The allowance belongs to the account. Replacement work may have a new ID
    // and no contest; use the latest saved daily refusal, never marker time/now.
    events(app)
        .filter(|event| event.commit.seq < marker)
        .filter_map(|event| match &event.content {
            EnvelopePayload::WorkState(work) => work
                .error
                .as_ref()
                .filter(|error| squad_protocol::free_quota::is_allowance_refusal(error))
                .map(|error| (event, error)),
            _ => None,
        })
        .max_by_key(|(event, _)| event.commit.seq)
        .and_then(|(event, error)| {
            squad_protocol::free_quota::reset_at(error, event.commit.accepted_at.timestamp_millis())
        })
}

fn job_label(app: &App, work: WorkId, contest: Option<ContestId>) -> String {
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
        .unwrap_or_else(|| "Free work".into());
    let question = contest.and_then(|contest| {
        events(app)
            .filter_map(|e| match &e.content {
                EnvelopePayload::UserMessage(m)
                    if m.contest_id == Some(contest)
                        || m.case_id
                            .is_some_and(|id| id.to_string() == contest.to_string())
                        || m.debate_id == Some(contest) =>
                {
                    Some((e.commit.seq, m.input.text.as_str()))
                }
                _ => None,
            })
            .min_by_key(|(seq, _)| *seq)
            .map(|(_, text)| text)
    });
    let label = question
        .map(str::to_owned)
        .or_else(|| {
            events(app)
                .filter_map(|e| match &e.content {
                    EnvelopePayload::WorkState(w) if w.work_id == work => {
                        Some((e.commit.seq, format!("{} · {}", w.target, w.context_id.0)))
                    }
                    _ => None,
                })
                .max_by_key(|(seq, _)| *seq)
                .map(|(_, label)| label)
        })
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

pub fn handle(app: &mut App, event: &Event) -> bool {
    if reset(app).is_none() {
        return false;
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
    if held(app).is_some() {
        if let Some(row) = selected(app) {
            app.session.quota_held_selection = Some((row.1.1, row.0.0));
        }
        match key.code {
            crossterm::event::KeyCode::Up | crossterm::event::KeyCode::Down => {
                let rows = rows(app);
                let current = selected(app).unwrap().0.0;
                let i = rows
                    .iter()
                    .position(|((id, _), _)| *id == current)
                    .unwrap_or(0);
                let next = if key.code == crossterm::event::KeyCode::Down {
                    (i + 1) % rows.len()
                } else {
                    (i + rows.len() - 1) % rows.len()
                };
                app.session.quota_held_selection = Some((rows[next].1.1, rows[next].0.0));
                app.session.quota_discard_confirmation = false;
                return true;
            }
            bindings::ESCAPE => {
                app.session.quota_held_back = true;
                app.session.quota_discard_confirmation = false;
            }
            crossterm::event::KeyCode::Char('d') => {
                if selected(app).is_some_and(|(_, (_, contest))| contest.is_none()) {
                    app.notice = Some(
                        "This job cannot be discarded individually yet. Esc or q keeps it saved."
                            .into(),
                    );
                    return true;
                }
                let target = selected(app).map(|row| row.0);
                if app.session.quota_discard_confirmation
                    && app.session.quota_discard_target == target
                {
                    app.session.quota_discard_confirmation = false;
                    let contest = selected(app).and_then(|(_, (_, contest))| contest);
                    if let Some(contest_id) = contest {
                        app.queue(Request::ContestStop {
                            request_id: EventId::new(),
                            contest_id,
                        });
                    } else {
                        app.notice=Some("This saved job has no contest cancel control. Esc keeps it saved; quit and reopen to manage it.".into());
                    }
                } else {
                    app.session.quota_discard_confirmation = true;
                    app.session.quota_discard_target = target;
                }
            }
            _ => {}
        }
        if matches!(
            key.code,
            bindings::ESCAPE | crossterm::event::KeyCode::Char('d')
        ) {
            return true;
        }
    }
    match key.code {
        bindings::ENTER | bindings::QUIT_LETTER => app.interrupt(),
        // Esc never exits Squad, abandons a quote, or approves paid work.
        bindings::ESCAPE => {}
        bindings::FREE_QUOTA_REVIEW => {
            let contests = rows(app)
                .into_iter()
                .filter_map(|(_, (_, id))| id)
                .collect::<std::collections::BTreeSet<_>>();
            if contests.len() > 1 {
                app.notice=Some("Paid review cannot yet target one of several held contests. Keep them saved; reopen the intended job for its quote.".into());
                return true;
            }
            app.queue(Request::FreeQuotaPaid {
                request_id: EventId::new(),
                quote_id: None,
            });
        }
        bindings::FREE_QUOTA_APPROVE => {
            let quote = latest_quote(app).map(|(quote_id, _)| quote_id);
            if let Some(quote) = quote {
                app.queue(Request::FreeQuotaPaid {
                    request_id: EventId::new(),
                    quote_id: Some(quote),
                });
            }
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

pub fn render(app: &App, frame: &mut Frame<'_>) -> bool {
    let Some(reset) = reset(app) else {
        return false;
    };
    if let Some(since) = held(app) {
        let held_rows = rows(app);
        let selected = selected(app).unwrap();
        let quote = latest_quote(app).map(|(_, text)| text).unwrap_or("");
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
        let reset = expected_reset(app, selected.0.1)
            .map(|reset| {
                format!(
                    "Free allowance expected back: {}",
                    reset
                        .with_timezone(&chrono::Local)
                        .format("%Y-%m-%d %H:%M:%S %Z (%:z)")
                )
            })
            .unwrap_or_else(|| "Free allowance: reset time unknown".into());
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
        let notice = app
            .notice
            .as_deref()
            .or(app.session.last_error.as_deref())
            .unwrap_or("");
        let discard = if selected.1.1.is_some() {
            "[d] Discard selected job (confirmation required) · [Esc] Back"
        } else {
            "Discard unavailable for this job · [Esc] Back; keep saved work"
        };
        let text = format!(
            "{state} · {count} held job{plural}\n{jobs}\n{reset}\nHeld since {since}\n\
             Free retry limit reached (3 replacements or 25 hours).\n\
             If you do nothing, this job stays saved; reopen after the reset to resume.\n\
             {chain}\n\
             > Enter: reopen with squad -r on free models (recommended); exit and keep saved work\n\
             [q] Quit · Ctrl+C keeps saved work · [↑/↓] Select job\n\
             [p] Review a PAID quote (optional; never the default)\n\
             [c] Approve only this job's open paid quote within your limits\n\
             {discard}\n\
             {confirmation}\n{quote}\n{notice}"
        );
        Clear.render(frame.area(), frame.buffer_mut());
        Paragraph::new(text)
            .block(app.theme.panel_focused("Free work saved and held"))
            .wrap(Wrap { trim: false })
            .render(frame.area(), frame.buffer_mut());
        return true;
    }
    let area = frame.area();
    Clear.render(area, frame.buffer_mut());
    let quote = latest_quote(app).map(|(_, text)| text);
    let running = running(app);
    let choices = if running {
        "> Enter: cancel active work; keep this room open\n[q] Cancel active work; keep this room open · Ctrl+C cancels"
    } else {
        "> Enter: wait and resume this saved session later (exit now)\n[q] Quit; keep the saved session · Ctrl+C quits when idle"
    };
    let approval = if quote.is_some() {
        "\n[c] Approve the exact displayed paid quote"
    } else {
        ""
    };
    Paragraph::new(format!("{}\n\n{}\n[p] Review paid switching{}\n[Esc] Stay and wait for the free reset (recommended); keep session and quote\n[F1 / ?] Quota help\n\n{}\n{}", squad_protocol::free_quota::line(reset), choices, approval, quote.unwrap_or(""), app.notice.as_deref().or(app.session.last_error.as_deref()).or(app.transient.as_deref()).unwrap_or("")))
        .block(app.theme.panel_focused("Account free quota exhausted"))
        .wrap(Wrap { trim: false }).render(area, frame.buffer_mut());
    true
}

fn latest_quote(app: &App) -> Option<(EventId, &str)> {
    let held = selected(app);
    let generic = events(app)
        .filter(|e| matches!(e.content, EnvelopePayload::WorkState(_)))
        .max_by_key(|e| e.commit.seq);
    let (after, contest) = if let Some(((_, seq), (_, contest))) = held {
        (seq, contest)
    } else {
        let e = generic?;
        let EnvelopePayload::WorkState(w) = &e.content else {
            return None;
        };
        (e.commit.seq, w.contest_id)
    };
    events(app).filter(|e|e.commit.seq>after).filter_map(|e|match &e.content {
        EnvelopePayload::SystemNotice(n) if n.contest_id==contest=>n.code.as_str().strip_prefix("FREE_QUOTA_PAID_QUOTE:").and_then(|id|id.parse::<EventId>().ok()).map(|id|(e,id,n.text.as_str())),_=>None
    }).filter(|(quote,_,_)| !events(app).any(|e|e.commit.seq>quote.commit.seq && matches!(&e.content,EnvelopePayload::SystemNotice(n) if n.contest_id==contest && n.code.as_str()=="FREE_QUOTA_PAID_APPROVED"))).max_by_key(|(e,_,_)|e.commit.seq).map(|(_,id,text)|(id,text))
}

/// Keep the saved-work state visible after Esc returns to the room.
pub fn render_status(app: &App, frame: &mut Frame<'_>) {
    let legacy = legacy_held(app);
    if !(app.session.quota_held_back || legacy)
        || app.help.is_some()
        || app.palette.is_some()
        || app.quit_confirmation
        || app.cost_review().is_some()
    {
        return;
    }
    let since = held(app);
    if since.is_none() && !legacy {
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
            "Older saved work · Ctrl+C quits and keeps work · reopen with squad -r".into()
        });
    Paragraph::new(text)
        .style(app.theme.quiet_chrome())
        .render(area, frame.buffer_mut());
}
