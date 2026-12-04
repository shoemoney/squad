//! Approval belongs to an exact quote rendered at the current terminal size.
use crate::app::App;
use squad_protocol::{EventId, PlanId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReviewId {
    Preflight(PlanId),
    Guided(PlanId),
    Quota(EventId),
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Receipt {
    id: ReviewId,
    size: ratatui::layout::Size,
}
impl App {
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
    Paragraph::new(format!("Window too small for paid approval: needs {}×{}; has {}×{}.\nResize to read the complete price.\n> [Enter/Esc/n/q] Back (recommended)\n[F1] Help · [Ctrl+C] Cancel preview",crate::layout::MIN_WIDTH,crate::layout::MIN_HEIGHT,area.width,area.height))
      .wrap(Wrap{trim:false}).render(area,buffer);
}
