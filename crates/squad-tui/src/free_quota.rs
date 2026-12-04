//! A quota pause is separate from failed-contest retry and approval surfaces.
use crate::{app::App, help::bindings};
use crossterm::event::{Event, KeyEventKind};
use ratatui::{
    Frame,
    widgets::{Clear, Paragraph, Widget, Wrap},
};
use squad_protocol::*;

pub fn reset(app: &App) -> Option<DateTime> {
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
