//! A quota pause is separate from failed-contest retry and approval surfaces.
use crate::app::App;
use crossterm::event::{Event, KeyCode, KeyEventKind};
use ratatui::{
    Frame,
    widgets::{Clear, Paragraph, Widget, Wrap},
};
use squad_protocol::*;

pub fn reset(app: &App) -> Option<DateTime> {
    let approved = app.session.snapshot.events.iter().rev().find(|event| matches!(&event.content, EnvelopePayload::SystemNotice(n) if n.code.as_str() == "FREE_QUOTA_PAID_APPROVED")).map(|e| e.commit.seq);
    app.session
        .snapshot
        .events
        .iter()
        .filter(|event| approved.is_none_or(|seq| event.commit.seq > seq))
        .filter_map(|event| match &event.content {
            EnvelopePayload::WorkState(work) => work
                .error
                .as_ref()
                .and_then(squad_protocol::free_quota::reset),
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
    Paragraph::new(format!("{}\n\n> Enter: wait and resume this saved session later\n[p] Review paid switching\n[q] Quit; keep the saved session\n\n{}", squad_protocol::free_quota::line(reset), quote.or(app.session.last_error.as_deref()).or(app.transient.as_deref()).unwrap_or("")))
        .block(app.theme.panel_focused("Account free quota exhausted"))
        .wrap(Wrap { trim: false }).render(area, frame.buffer_mut());
    true
}
