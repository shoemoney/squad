//! A quota pause is separate from failed-contest retry and approval surfaces.
use crate::{app::App, help::bindings};
use crossterm::event::{Event, KeyEventKind};
use ratatui::{
    Frame,
    widgets::{Clear, Paragraph, Widget, Wrap},
};
use squad_protocol::*;

/// Durable held identities, independent of an expired provider reset.
pub fn held(app: &App) -> Option<DateTime> {
    held_work(app).values().map(|(since, _)| *since).min()
}

fn held_work(
    app: &App,
) -> std::collections::BTreeMap<(WorkId, Cursor), (DateTime, Option<ContestId>)> {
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

fn provider_reset(app: &App) -> Option<DateTime> {
    // Project approval identities once rather than rescanning the event history
    // for every WorkState on every key and rendered frame.
    let paid: std::collections::BTreeSet<_> = app
        .session
        .snapshot
        .events
        .iter()
        .filter_map(|event| match &event.content {
            EnvelopePayload::SystemNotice(notice)
                if notice.code.as_str() == "FREE_QUOTA_PAID_APPROVED" =>
            {
                notice.contest_id
            }
            _ => None,
        })
        .collect();
    let now = squad_protocol::free_quota::now();
    app.session
        .snapshot
        .events
        .iter()
        .filter_map(|event| match &event.content {
            EnvelopePayload::WorkState(work)
                if !work.contest_id.is_some_and(|id| paid.contains(&id)) =>
            {
                work.error.as_ref().and_then(|error| {
                    squad_protocol::free_quota::reset_at(
                        error,
                        event.commit.accepted_at.timestamp_millis(),
                    )
                })
            }
            _ => None,
        })
        .filter(|reset| *reset > now)
        .max()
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
        match key.code {
            bindings::ESCAPE => {
                app.session.quota_held_back = true;
                app.session.quota_discard_confirmation = false;
            }
            crossterm::event::KeyCode::Char('d') => {
                if app.session.quota_discard_confirmation {
                    app.session.quota_discard_confirmation = false;
                    let contest = held_work(app).values().find_map(|(_, contest)| *contest);
                    app.queue(contest.map_or_else(crate::actions::stop, |contest_id| {
                        Request::ContestStop {
                            request_id: EventId::new(),
                            contest_id,
                        }
                    }));
                } else {
                    app.session.quota_discard_confirmation = true;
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

pub fn render(app: &App, frame: &mut Frame<'_>) -> bool {
    let Some(reset) = reset(app) else {
        return false;
    };
    if let Some(since) = held(app) {
        let quote = latest_quote(app).map(|(_, text)| text).unwrap_or("");
        let confirmation = if app.session.quota_discard_confirmation {
            "Discard held work? Press d again to discard; Esc keeps it saved."
        } else {
            ""
        };
        Clear.render(frame.area(), frame.buffer_mut());
        let state = if app
            .session
            .quota_reopen_cursor
            .is_some_and(|cursor| held_work(app).keys().all(|(_, seq)| *seq <= cursor))
        {
            "Reopened and waiting to start; work is saved"
        } else {
            "Work saved and waiting"
        };
        Paragraph::new(format!("{} since {}.\nAutomatic free retries stopped after 3 replacements or 25 hours. No provider work is running for this hold.\n\n> Enter: reopen with squad -r on free models when allowance returns (recommended); exit and keep saved work\n[q] Quit and keep saved work · Ctrl+C keeps saved work\n[p] Review a PAID quote (optional; never the default)\n[c] Approve only the exact displayed paid quote within your limits\n[d] Discard held work (confirmation required)\n[Esc] Back; keep saved work\n\n{}\n{}\n{}", state, since.format("%Y-%m-%d %H:%M:%S UTC"), confirmation, quote, app.notice.as_deref().or(app.session.last_error.as_deref()).unwrap_or("")))
            .block(app.theme.panel_focused("Free work saved and held"))
            .wrap(Wrap { trim: false }).render(frame.area(), frame.buffer_mut());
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
    Paragraph::new(format!("{}\n\n{}\n[p] Review paid switching{}\n[Esc] Stay here; keep session and quote\n[F1 / ?] Quota help\n\n{}\n{}", squad_protocol::free_quota::line(reset), choices, approval, quote.unwrap_or(""), app.notice.as_deref().or(app.session.last_error.as_deref()).or(app.transient.as_deref()).unwrap_or("")))
        .block(app.theme.panel_focused("Account free quota exhausted"))
        .wrap(Wrap { trim: false }).render(area, frame.buffer_mut());
    true
}

fn latest_quote(app: &App) -> Option<(EventId, &str)> {
    app.session
        .snapshot
        .events
        .iter()
        .rev()
        .find_map(|event| match &event.content {
            EnvelopePayload::SystemNotice(n) => n
                .code
                .as_str()
                .strip_prefix("FREE_QUOTA_PAID_QUOTE:")
                .and_then(|id| id.parse::<EventId>().ok())
                .map(|id| (id, n.text.as_str())),
            _ => None,
        })
}

/// Keep the saved-work state visible after Esc returns to the room.
pub fn render_status(app: &App, frame: &mut Frame<'_>) {
    if !app.session.quota_held_back
        || app.help.is_some()
        || app.palette.is_some()
        || app.quit_confirmation
        || app.cost_review().is_some()
    {
        return;
    }
    let Some(since) = held(app) else {
        return;
    };
    let area = frame.area();
    if area.width < crate::layout::MIN_WIDTH || area.height < crate::layout::MIN_HEIGHT {
        return;
    }
    let area = ratatui::layout::Rect::new(area.x, area.y, area.width, 1);
    Clear.render(area, frame.buffer_mut());
    Paragraph::new(format!(
        "Saved and waiting · held since {} UTC · free retry limit",
        since.format("%Y-%m-%d %H:%M")
    ))
    .style(app.theme.quiet_chrome())
    .render(area, frame.buffer_mut());
}
