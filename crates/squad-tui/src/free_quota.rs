//! A quota pause is separate from failed-contest retry and approval surfaces.
use crate::app::App;
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
    Frame,
    widgets::{Clear, Paragraph, Widget, Wrap},
};
use squad_protocol::*;

pub fn reset(app: &App) -> Option<DateTime> {
    app.session.snapshot.events.iter().filter_map(|event| match &event.content {
        EnvelopePayload::WorkState(work) => {
            let paid = app.session.snapshot.events.iter().any(|e| matches!(&e.content, EnvelopePayload::SystemNotice(n) if n.code.as_str() == "FREE_QUOTA_PAID_APPROVED" && n.contest_id.is_some() && n.contest_id == work.contest_id));
            if paid { None } else { work.error.as_ref().and_then(squad_protocol::free_quota::reset) }
        }
        _ => None,
    })
        .filter(|reset| *reset > squad_protocol::free_quota::now())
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
    if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
        app.quit = true;
        return true;
    }
    match key.code {
        KeyCode::Enter | KeyCode::Char('q') | KeyCode::Esc => {
            app.quit = true;
        }
        KeyCode::Char('p') => {
            app.queue(Request::FreeQuotaPaid {
                request_id: EventId::new(),
                confirm_micros: None,
            });
        }
        KeyCode::Char('c') => {
            let quote =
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
                            .and_then(|v| v.parse().ok()),
                        _ => None,
                    });
            if let Some(quote) = quote {
                app.queue(Request::FreeQuotaPaid {
                    request_id: EventId::new(),
                    confirm_micros: Some(quote),
                });
            }
        }
        _ => {}
    }
    true
}

pub fn render(app: &App, frame: &mut Frame<'_>) -> bool {
    let Some(reset) = reset(app) else {
        return false;
    };
    let area = frame.area();
    Clear.render(area, frame.buffer_mut());
    let quote = app
        .session
        .snapshot
        .events
        .iter()
        .rev()
        .find_map(|event| match &event.content {
            EnvelopePayload::SystemNotice(n)
                if n.code.as_str().starts_with("FREE_QUOTA_PAID_QUOTE:") =>
            {
                Some(n.text.as_str())
            }
            _ => None,
        });
    Paragraph::new(format!("{}\n\n> Enter: wait and resume this saved session later\n[p] Review paid switching\n[q] Quit; keep the saved session\n\n{}\n{}", squad_protocol::free_quota::line(reset), quote.unwrap_or(""), app.session.last_error.as_deref().or(app.transient.as_deref()).unwrap_or("")))
        .block(app.theme.panel_focused("Account free quota exhausted"))
        .wrap(Wrap { trim: false }).render(area, frame.buffer_mut());
    true
}
