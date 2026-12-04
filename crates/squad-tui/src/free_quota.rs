//! A quota pause is separate from failed-contest retry and approval surfaces.
use crate::{app::App, help::bindings};
use crossterm::event::{Event, KeyEventKind};
use ratatui::{
    Frame,
    layout::{Rect, Size},
    widgets::{Clear, Paragraph, Widget, Wrap},
};
use squad_protocol::*;

#[derive(Default, Debug)]
pub struct View {
    scroll: u16,
    dismissed: Option<EventId>,
    review: Option<Review>,
}
#[derive(Debug)]
struct Review {
    id: EventId,
    body: String,
    size: ratatui::layout::Size,
    seen: std::collections::BTreeSet<usize>,
    lines: usize,
}
fn pause(app: &App) -> Option<(DateTime, EventId)> {
    let paid: std::collections::BTreeSet<_> = app
        .session
        .snapshot
        .events
        .iter()
        .filter_map(|event| match &event.content {
            EnvelopePayload::SystemNotice(n) if n.code.as_str() == "FREE_QUOTA_PAID_APPROVED" => {
                n.contest_id
            }
            _ => None,
        })
        .collect();
    let now = squad_protocol::free_quota::now();
    let mut reset = None;
    let mut latest = None;
    for event in &app.session.snapshot.events {
        if let EnvelopePayload::WorkState(w) = &event.content
            && !w.contest_id.is_some_and(|id| paid.contains(&id))
            && let Some(until) = w.error.as_ref().and_then(|error| {
                squad_protocol::free_quota::reset_at(
                    error,
                    event.commit.accepted_at.timestamp_millis(),
                )
            })
            && until > now
        {
            reset = Some(reset.map_or(until, |old: DateTime| old.max(until)));
            latest = Some(event.base.id);
        }
    }
    reset.zip(latest)
}
/// The durable account barrier remains in force even when the person reads the room.
pub fn reset(app: &App) -> Option<DateTime> {
    pause(app).map(|(reset, _)| reset)
}
pub fn visible(app: &App) -> bool {
    pause(app).is_some_and(|(_, id)| app.quota_view.dismissed != Some(id))
}
fn resumable(app: &App) -> bool {
    if app.session.active_contest() {
        return true;
    }
    // Retained historical failures still enforce the quota, but a terminal
    // contest has no queued continuation for a paid quote to resume.
    !app.session.snapshot.events.iter().any(|event| {
        let EnvelopePayload::WorkState(work) = &event.content else {
            return false;
        };
        work.error
            .as_ref()
            .and_then(|error| {
                squad_protocol::free_quota::reset_at(
                    error,
                    event.commit.accepted_at.timestamp_millis(),
                )
            })
            .is_some()
            && work.contest_id.is_some_and(|id| {
                app.session
                    .contest_lifecycle(id)
                    .is_some_and(|state| state.status.is_terminal())
            })
    })
}
fn reason(app: &App) -> &str {
    app.notice
        .as_deref()
        .or(app.session.last_error.as_deref())
        .unwrap_or("")
}
fn body(app: &App, quote: Option<&str>) -> String {
    let explanation = if resumable(app) {
        "No paid quote is approved. Choose p to review one without sending work."
    } else {
        "This contest has finished. Paid continuation is unavailable. Choose b to read the retained result and recovery choices."
    };
    format!("{}\n\n{}", quote.unwrap_or(explanation), reason(app))
}
fn approval_ready(app: &App, id: EventId, text: &str) -> bool {
    app.price_was_drawn(crate::paid_disclosure::ReviewId::Quota(id))
        && money_fits(app, text)
        && !app.awaiting_ack
        && resumable(app)
        && app.viewport_size.width >= 80
        && app.viewport_size.height >= 24
        && app.quota_view.review.as_ref().is_some_and(|r| {
            r.id == id
                && r.body == body(app, Some(text))
                && r.size == app.viewport_size
                && r.seen.len() == r.lines
        })
}
pub fn handle(app: &mut App, event: &Event) -> bool {
    if !visible(app) {
        return false;
    }
    if let Event::Resize(w, h) = event {
        app.viewport_size = (*w, *h).into();
        app.quota_view.review = None;
        app.quota_view.scroll = 0;
        app.dirty = true;
        return true;
    }
    let Event::Key(key) = event else { return true };
    if key.kind != KeyEventKind::Press || !key.modifiers.is_empty() {
        return true;
    }
    match key.code {
        bindings::ENTER | bindings::QUIT_LETTER => app.interrupt(),
        bindings::ESCAPE => {}
        crossterm::event::KeyCode::Char('b') => {
            app.quota_view.dismissed = pause(app).map(|(_, id)| id);
            app.session.dismiss_error();
            app.dirty = true;
        }
        bindings::FREE_QUOTA_REVIEW if resumable(app) => app.queue(Request::FreeQuotaPaid {
            request_id: EventId::new(),
            quote_id: None,
        }),
        bindings::FREE_QUOTA_APPROVE => {
            if let Some((id, text)) = latest_quote(app)
                && approval_ready(app, id, text)
            {
                app.queue(Request::FreeQuotaPaid {
                    request_id: EventId::new(),
                    quote_id: Some(id),
                });
            }
        }
        crossterm::event::KeyCode::Up => {
            app.quota_view.scroll = app.quota_view.scroll.saturating_sub(1)
        }
        crossterm::event::KeyCode::Down => {
            app.quota_view.scroll = app.quota_view.scroll.saturating_add(1)
        }
        crossterm::event::KeyCode::PageUp => {
            app.quota_view.scroll = app.quota_view.scroll.saturating_sub(page_rows(app))
        }
        crossterm::event::KeyCode::PageDown => {
            app.quota_view.scroll = app.quota_view.scroll.saturating_add(page_rows(app))
        }
        crossterm::event::KeyCode::Home => app.quota_view.scroll = 0,
        crossterm::event::KeyCode::End => app.quota_view.scroll = u16::MAX,
        _ => {}
    }
    app.dirty = true;
    true
}
fn page_rows(app: &App) -> u16 {
    app.viewport_size.height.saturating_sub(16).max(1)
}

pub(crate) fn running(app: &App) -> bool {
    app.session.provider_execution_in_flight() || (app.awaiting_ack && !app.quota_quote_pending)
}

fn controls(app: &App, has_quote: bool, ready: bool) -> String {
    let choices = if running(app) {
        "> Enter: cancel active work; keep this room open\n[q] Cancel active work; keep this room open · Ctrl+C cancels"
    } else {
        "> Enter: wait and resume this saved session later (exit now)\n[q] Quit; keep the saved session · Ctrl+C quits when idle"
    };
    let review = if !resumable(app) {
        "[p] Paid continuation unavailable: contest finished"
    } else if app.quota_quote_pending {
        "[p] Reviewing quote (read only); no approval sent"
    } else if app.awaiting_ack {
        "[p] Request pending; review disabled"
    } else {
        "[p] Review paid switching (read only)"
    };
    let approval = if ready {
        "[c] Approve the exact displayed paid quote"
    } else if has_quote {
        "[c] Read every quote page first (approval disabled)"
    } else {
        "Paid approval unavailable until a quote is shown"
    };
    format!(
        "{choices}\n{review}\n{approval}\n[b] Back to room; quota stays in force\n[Esc] Stay here; keep session and quote\n[F1 / ?] Quota help · Up/Down PgUp/PgDn Home/End read"
    )
}
pub fn render(app: &mut App, frame: &mut Frame<'_>) -> bool {
    if !visible(app) {
        return false;
    }
    let Some(reset) = reset(app) else {
        return false;
    };
    use ratatui::layout::Rect;
    let area = frame.area();
    app.viewport_size = area.as_size();
    Clear.render(area, frame.buffer_mut());
    let quote_text = latest_quote(app).map(|(_, text)| text);
    let measured = quote_body(app, area.as_size());
    let receipt = content(app, reset, quote_text);
    // An over-wide identity/term cannot be shown piecemeal as a readable receipt.
    let split_term = receipt
        .split_whitespace()
        .any(|word| unicode_width::UnicodeWidthStr::width(word) > usize::from(measured.width));
    let complete_term_fits = Paragraph::new(receipt)
        .wrap(Wrap { trim: false })
        .line_count(measured.width.max(1))
        <= usize::from(measured.height);
    if (split_term && !complete_term_fits)
        || area.width < 80
        || area.height < 24
        || !money_fits(app, latest_quote(app).map_or("", |(_, text)| text))
    {
        app.quota_view.review = None;
        let needed = required_size(
            app,
            reset,
            latest_quote(app).map(|(_, text)| text),
            area.width,
        );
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
    let panel = app.theme.panel_focused("Account free quota exhausted");
    let inner = panel.inner(area);
    panel.render(area, frame.buffer_mut());
    let quote = latest_quote(app).map(|(id, text)| (id, text.to_owned()));
    let text = body(app, quote.as_ref().map(|(_, text)| text.as_str()));
    let footer_rows = Paragraph::new(controls(app, quote.is_some(), false))
        .wrap(Wrap { trim: false })
        .line_count(inner.width)
        .max(
            Paragraph::new(controls(app, quote.is_some(), true))
                .wrap(Wrap { trim: false })
                .line_count(inner.width),
        )
        .min(usize::from(inner.height)) as u16;
    let heading = squad_protocol::free_quota::line(reset);
    let header_rows = Paragraph::new(heading.as_str())
        .wrap(Wrap { trim: false })
        .line_count(inner.width)
        .min(usize::from(inner.height.saturating_sub(footer_rows + 1)))
        as u16;
    Paragraph::new(heading).wrap(Wrap { trim: false }).render(
        Rect::new(inner.x, inner.y, inner.width, header_rows),
        frame.buffer_mut(),
    );
    let content = Rect::new(
        inner.x,
        inner.y + header_rows,
        inner.width,
        inner.height.saturating_sub(header_rows + footer_rows),
    );
    let lines = Paragraph::new(text.as_str())
        .wrap(Wrap { trim: false })
        .line_count(content.width);
    if let Some((id, _)) = &quote {
        let changed = app
            .quota_view
            .review
            .as_ref()
            .is_none_or(|r| r.id != *id || r.body != text || r.size != area.as_size());
        if changed {
            app.quota_view.scroll = 0;
            app.quota_view.review = Some(Review {
                id: *id,
                body: text.clone(),
                size: area.as_size(),
                seen: Default::default(),
                lines,
            });
        }
    } else {
        app.quota_view.review = None;
    }
    app.quota_view.scroll = app.quota_view.scroll.min(
        lines
            .saturating_sub(usize::from(content.height))
            .min(usize::from(u16::MAX)) as u16,
    );
    Paragraph::new(text.as_str())
        .wrap(Wrap { trim: false })
        .scroll((app.quota_view.scroll, 0))
        .render(content, frame.buffer_mut());
    // Help and discard dialogs cover this text. Painting behind them is not exposure.
    if app.help.is_none()
        && !app.quit_confirmation
        && let Some(review) = &mut app.quota_view.review
    {
        let first = usize::from(app.quota_view.scroll);
        review
            .seen
            .extend(first..(first + usize::from(content.height)).min(lines));
    }
    if app.help.is_none()
        && !app.quit_confirmation
        && let Some(review) = &app.quota_view.review
        && review.seen.len() == review.lines
    {
        app.mark_price_drawn(crate::paid_disclosure::ReviewId::Quota(review.id));
    }
    let ready = quote
        .as_ref()
        .is_some_and(|(id, text)| approval_ready(app, *id, text));
    Paragraph::new(controls(app, quote.is_some(), ready))
        .wrap(Wrap { trim: false })
        .render(
            Rect::new(
                inner.x,
                inner.bottom() - footer_rows,
                inner.width,
                footer_rows,
            ),
            frame.buffer_mut(),
        );
    true
}

fn latest_quote(app: &App) -> Option<(EventId, &str)> {
    app.session
        .snapshot
        .events
        .iter()
        .rev()
        .find_map(|event| match &event.content {
            EnvelopePayload::SystemNotice(n)
                if !n
                    .contest_id
                    .zip(
                        app.session
                            .snapshot
                            .context
                            .active_contest
                            .as_ref()
                            .map(|s| crate::widgets::contest_status::identity(s).0),
                    )
                    .is_some_and(|(quoted, current)| quoted != current) =>
            {
                n.code
                    .as_str()
                    .strip_prefix("FREE_QUOTA_PAID_QUOTE:")
                    .and_then(|id| id.parse::<EventId>().ok())
                    .map(|id| (id, n.text.as_str()))
            }
            _ => None,
        })
}

fn money_fits(app: &App, text: &str) -> bool {
    use unicode_width::UnicodeWidthStr;
    let inner = app
        .theme
        .panel_focused("Account free quota exhausted")
        .inner(ratatui::layout::Rect::new(
            0,
            0,
            app.viewport_size.width,
            app.viewport_size.height,
        ));
    text.split_whitespace()
        .filter(|word| word.contains('$'))
        .all(|word| word.width() <= usize::from(inner.width))
}

fn content(app: &App, reset: DateTime, quote: Option<&str>) -> String {
    let choices = if running(app) {
        "> Enter: cancel active work; keep this room open (recommended)\n[q] Cancel active work; keep this room open · Ctrl+C cancels"
    } else {
        "> Enter: wait and resume this saved session later (exit now) (recommended)\n[q] Quit; keep the saved session · Ctrl+C quits when idle"
    };
    let approval = if quote.is_some() {
        "\n[c] Approve the exact displayed paid quote"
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
