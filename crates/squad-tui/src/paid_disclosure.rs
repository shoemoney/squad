//! Approval belongs to an exact quote rendered at the current terminal size.
use crate::app::App;
use squad_protocol::{EventId, PlanId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReviewId {
    Preflight(PlanId),
    Guided(PlanId),
    Quota(EventId),
    Followup {
        quote: Option<EventId>,
        result: Option<squad_protocol::ContestId>,
        action: crate::now_what::Action,
        costs: [u64; 3],
        calls: u32,
    },
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Receipt {
    id: ReviewId,
    size: ratatui::layout::Size,
}
impl App {
    /// Higher modal surfaces own their keys and invalidate hidden paid reviews.
    pub(crate) fn paid_review_covered(&self) -> bool {
        self.help.is_some()
            || self.quit_confirmation
            || self.transient.is_some()
            || self.palette.is_some()
            || self.theme_picker.is_some()
            || self.session_picker.is_some()
            || self.participant_details
            || self.debug_open
            || self.export_path.is_some()
            || self.readiness_admission.pending.is_some()
            || self.debate_repair.is_some()
            || crate::recovery::decision(self).is_some()
    }
    pub(crate) fn mark_price_drawn(&mut self, id: ReviewId) {
        self.paid_disclosure = Some(Receipt {
            id,
            size: self.viewport_size,
        });
    }
    pub(crate) fn price_was_drawn(&self, id: ReviewId) -> bool {
        self.paid_disclosure
            .is_some_and(|receipt| receipt.id == id && receipt.size == self.viewport_size)
    }
}

/// A financial fallback offers only safe actions and names the supported size.
pub(crate) fn render_too_small(area: ratatui::layout::Rect, buffer: &mut ratatui::buffer::Buffer) {
    use ratatui::widgets::{Paragraph, Widget, Wrap};
    Paragraph::new(format!("Window too small for paid approval: needs {}×{}; has {}×{}.\nResize to read the complete price.\n> [Enter/Esc/q] Back (recommended)\n[F1] Help · [Ctrl+C] Cancel preview",crate::layout::MIN_WIDTH,crate::layout::MIN_HEIGHT,area.width,area.height))
      .wrap(Wrap{trim:false}).render(area,buffer);
}

pub(crate) fn cost_is_valid(cost: &squad_protocol::DebateEstimate) -> bool {
    [cost.estimated_usd, cost.reserved_usd, cost.remaining_usd]
        .into_iter()
        .all(|n| n.is_finite() && n >= 0.)
}
pub(crate) fn within_limit(cost: &squad_protocol::DebateEstimate, limit: f64) -> bool {
    limit.is_finite()
        && limit > 0.
        && cost_is_valid(cost)
        && cost.estimated_usd <= limit
        && cost.reserved_usd <= cost.remaining_usd
}
impl App {
    pub(crate) fn followup_disclosure_id(&self) -> Option<ReviewId> {
        let action = self.now_what.confirmation?;
        let cost = self.now_what.quoted_cost.as_ref()?;
        if !cost_is_valid(cost) {
            return None;
        }
        Some(ReviewId::Followup {
            quote: self.now_what.quoted_stage.as_ref().map(|q| q.request_id),
            result: self.now_what.result.as_ref().map(|r| r.id),
            action,
            costs: [
                cost.estimated_usd.to_bits(),
                cost.reserved_usd.to_bits(),
                cost.remaining_usd.to_bits(),
            ],
            calls: cost.model_calls,
        })
    }
    /// This financial-only gate runs before the unchanged result-menu controller.
    pub(crate) fn paid_followup_event(&mut self, event: &crossterm::event::Event) -> bool {
        use crate::{now_what::Action, widgets::menu::Choice};
        use crossterm::event::{Event, KeyCode, KeyEventKind};
        let Some(action) = self.now_what.confirmation else {
            return false;
        };
        // Unquoted legacy actions request fresh core admission; they do not
        // possess a paid-quote authority to approve here.
        if self.now_what.quoted_cost.is_none() {
            return false;
        }
        if self.read_only_surface()
            || self.now_what.reading
            || self.search_open
            || self.export_path.is_some()
        {
            return false;
        }
        let Event::Key(key) = event else {
            return false;
        };
        if key.kind == KeyEventKind::Release {
            return false;
        }
        let Some(menu) = self.now_what.menu.as_ref() else {
            return false;
        };
        let selected = menu.clone().key(*key);
        if !matches!(selected,Choice::Selected(selected) if selected==action) {
            return false;
        }
        let drawn = self
            .followup_disclosure_id()
            .is_some_and(|id| self.price_was_drawn(id));
        let allowed = self
            .now_what
            .quoted_cost
            .as_ref()
            .is_some_and(|cost| within_limit(cost, self.confirmation_limit_usd));
        if key.code == KeyCode::Enter && (!allowed || !drawn) {
            self.choose_now_what(Action::Back);
            self.dirty = true;
            return true;
        }
        if !drawn {
            self.notice=Some("Read the complete quote before approving. Resize if prompted; Enter/Esc/q Back · F1 Help.".into());
            self.dirty = true;
            return true;
        }
        false
    }
}

/// Saved-result approval uses the same complete-disclosure rule as other reviews.
pub(crate) fn render_followup(
    app: &App,
    area: ratatui::layout::Rect,
    buffer: &mut ratatui::buffer::Buffer,
    theme: &crate::theme::Theme,
) -> bool {
    use ratatui::{
        text::Line,
        widgets::{Clear, Paragraph, Widget, Wrap},
    };
    use unicode_width::UnicodeWidthStr;
    let Some(cost) = app.now_what.quoted_cost.as_ref() else {
        return false;
    };
    let Some(menu) = app.now_what.menu.as_ref() else {
        return false;
    };
    Clear.render(area, buffer);
    let allowed = within_limit(cost, app.confirmation_limit_usd);
    let approve = menu
        .options
        .iter()
        .find(|o| Some(o.action) == app.now_what.confirmation)
        .map(|o| o.key.to_string())
        .unwrap_or_else(|| "y".into());
    let footer = [
        ("↑/↓", "Choose"),
        ("Enter", if allowed { "Use selected" } else { "Back" }),
        (approve.as_str(), "Approve"),
        ("Esc/q", "Back"),
        ("F1", "Help"),
    ];
    let body = crate::wizard::frame_body(theme, area, &footer);
    let mut lines = vec![Line::raw(format!(
        "Likely ${:.6}; at most ${:.6}; session remaining ${:.6}.",
        cost.estimated_usd, cost.reserved_usd, cost.remaining_usd
    ))];
    lines.extend(menu.title.iter().map(|s| Line::raw(s.clone())));
    for (index, option) in menu.options.iter().enumerate() {
        lines.push(Line::styled(
            format!(
                "{} [{}] {}{}{}",
                if index == menu.selected { ">" } else { " " },
                option.key,
                option.label,
                option
                    .price
                    .as_ref()
                    .map(|p| format!(" · {p}"))
                    .unwrap_or_default(),
                if index == if allowed { 0 } else { menu.exit } {
                    " (recommended)"
                } else {
                    ""
                }
            ),
            if index == menu.selected {
                theme.selected()
            } else {
                theme.chrome()
            },
        ));
    }
    let longest = lines
        .iter()
        .map(ToString::to_string)
        .flat_map(|line| {
            line.split_whitespace()
                .filter(|word| word.contains('$'))
                .map(UnicodeWidthStr::width)
                .collect::<Vec<_>>()
        })
        .max()
        .unwrap_or(0);
    let needed_width = longest
        .saturating_add(usize::from(area.width.saturating_sub(body.width)))
        .max(usize::from(crate::layout::MIN_WIDTH))
        .min(usize::from(u16::MAX)) as u16;
    let paragraph = Paragraph::new(lines).wrap(Wrap { trim: false });
    let rows = paragraph.line_count(body.width.max(1));
    if app.followup_disclosure_id().is_none()
        || area.width < needed_width
        || area.height < crate::layout::MIN_HEIGHT
        || rows > usize::from(body.height)
    {
        let height = rows
            .saturating_add(usize::from(area.height.saturating_sub(body.height)) + 1)
            .max(usize::from(crate::layout::MIN_HEIGHT))
            .min(usize::from(u16::MAX));
        let body = crate::wizard::frame(
            theme,
            area,
            buffer,
            "Paid quote needs more room",
            &[("Enter/Esc/q", "Back (recommended)"), ("F1", "Help")],
        );
        Paragraph::new(format!("Window needs {needed_width}×{height} to show the complete quote. Resize to read it; paid approval is disabled."))
            .wrap(Wrap{trim:false}).render(body,buffer);
        return false;
    }
    let body = crate::wizard::frame(
        theme,
        area,
        buffer,
        "Review the paid follow-up quote",
        &footer,
    );
    paragraph.render(body, buffer);
    true
}
