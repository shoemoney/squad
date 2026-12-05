//! A quota pause is separate from failed-contest retry and approval surfaces.
use crate::{app::App, help::bindings, paid_disclosure::ReviewId};
use crossterm::event::{Event, KeyEventKind};
use ratatui::{
    Frame,
    layout::{Rect, Size},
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
            let quote = latest_quote(app).and_then(|(quote_id, text)| {
                let reset = reset(app)?;
                (disclosure_fits(app, reset, Some(text), app.viewport_size)
                    && app.price_was_drawn(ReviewId::Quota(quote_id)))
                .then_some(quote_id)
            });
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

/// The same wrapped content is measured before drawing and before accepting c.
/// A larger-window refusal never paints a partial monetary disclosure.
fn content(app: &App, reset: DateTime, quote: Option<&str>) -> String {
    let choices = if running(app) {
        "> Enter: cancel active work; keep this room open (recommended)\n[q] Cancel active work; keep this room open · Ctrl+C cancels"
    } else {
        "> Enter: wait and resume this saved session later (exit now) (recommended)\n[q] Quit; keep the saved session · Ctrl+C quits when idle"
    };
    let approval = if quote.is_some() {
        "\n[c] Run the exact displayed paid quote"
    } else {
        ""
    };
    let quote = quote
        .map(|quote| format!("{quote}\n\n"))
        .unwrap_or_default();
    let notice = app
        .notice
        .as_deref()
        .or(app.session.last_error.as_deref())
        .or(app.transient.as_deref())
        .unwrap_or("");
    format!(
        "{quote}{notice}\n\n{}\n\n{choices}\n[p] Review paid switching{approval}\n[Esc] Stay here; keep session and quote\n[F1 / ?] Quota help",
        squad_protocol::free_quota::line(reset)
    )
}

// Do not wrap a dollar token onto another row, even for unusual long numbers.
fn money_width(text: &str) -> usize {
    use unicode_width::UnicodeWidthStr;
    text.split_whitespace()
        .filter(|word| word.contains('$'))
        .map(UnicodeWidthStr::width)
        .max()
        .unwrap_or(0)
}

// The themed frame has padding as well as borders. Share its exact geometry
// with both the renderer and the approval guard, so no money token can split.
fn quote_body(app: &App, size: Size) -> Rect {
    app.theme
        .panel_focused("Account free quota exhausted")
        .inner(Rect::new(0, 0, size.width, size.height))
}

fn required_size(app: &App, reset: DateTime, quote: Option<&str>, width: u16) -> Size {
    let content = content(app, reset, quote);
    let size = Size::new(
        width.max(crate::layout::MIN_WIDTH),
        crate::layout::MIN_HEIGHT,
    );
    let body = quote_body(app, size);
    let width = usize::from(size.width)
        .max(
            money_width(&content)
                .saturating_add(usize::from(size.width.saturating_sub(body.width))),
        )
        .min(usize::from(u16::MAX)) as u16;
    let size = Size::new(width, crate::layout::MIN_HEIGHT);
    let body = quote_body(app, size);
    let rows = Paragraph::new(content)
        .wrap(Wrap { trim: false })
        .line_count(body.width.max(1));
    Size::new(
        width,
        rows.saturating_add(usize::from(size.height.saturating_sub(body.height)))
            .max(usize::from(crate::layout::MIN_HEIGHT))
            .min(usize::from(u16::MAX)) as u16,
    )
}

fn disclosure_fits(app: &App, reset: DateTime, quote: Option<&str>, size: Size) -> bool {
    let content = content(app, reset, quote);
    let body = quote_body(app, size);
    size.width >= crate::layout::MIN_WIDTH
        && size.height >= crate::layout::MIN_HEIGHT
        && money_width(&content) <= usize::from(body.width)
        && Paragraph::new(content)
            .wrap(Wrap { trim: false })
            .line_count(body.width.max(1))
            <= usize::from(body.height)
}

pub fn render(app: &mut App, frame: &mut Frame<'_>) -> bool {
    let Some(reset) = reset(app) else {
        return false;
    };
    let area = frame.area();
    app.viewport_size = area.as_size();
    Clear.render(area, frame.buffer_mut());
    let quote = latest_quote(app).map(|(id, text)| (id, text.to_owned()));
    let text = quote.as_ref().map(|(_, text)| text.as_str());
    if !disclosure_fits(app, reset, text, area.as_size()) {
        let needed = required_size(app, reset, text, area.width);
        let block = app.theme.panel_focused("Paid quote paused");
        let body = block.inner(area);
        block.render(area, frame.buffer_mut());
        let footer_rows = body.height.min(4);
        let reason = format!(
            "Window too small: needs {}×{}; has {}×{}.\nResize to read the complete quote. Paid approval is disabled.",
            needed.width, needed.height, area.width, area.height
        );
        Paragraph::new(reason).wrap(Wrap { trim: false }).render(
            Rect::new(
                body.x,
                body.y,
                body.width,
                body.height.saturating_sub(footer_rows),
            ),
            frame.buffer_mut(),
        );
        let actions = if running(app) {
            "> Enter/q: Cancel work (recommended)\n[p] Review paid switching\n[Esc] Stay here\n[F1/?] Help · Ctrl+C cancel"
        } else {
            "> Enter/q: Exit (recommended)\n[p] Review paid switching\n[Esc] Stay here\n[F1/?] Help · Ctrl+C quit"
        };
        Paragraph::new(actions).render(
            Rect::new(
                body.x,
                body.bottom().saturating_sub(footer_rows),
                body.width,
                footer_rows,
            ),
            frame.buffer_mut(),
        );
        return true;
    }
    let body = content(app, reset, text);
    Paragraph::new(body)
        .block(app.theme.panel_focused("Account free quota exhausted"))
        .wrap(Wrap { trim: false })
        .render(area, frame.buffer_mut());
    if let Some((id, _)) = quote {
        app.mark_price_drawn(ReviewId::Quota(id));
    }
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
