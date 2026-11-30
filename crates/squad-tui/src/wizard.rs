//! Pure first-run views; key input is represented only by its length.
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{Paragraph, Widget, Wrap},
};
use squad_core::ping::{FREE_NOTICE, PingReport, PingResult};
use squad_protocol::roster::PickerCandidate;
pub const KEY_URL: &str = "https://openrouter.ai/keys";
pub const KEY_INTRO: &str =
    "Squad needs one OpenRouter key for free and paid models.\nCreating a key is free.";

pub fn render_key(area: Rect, buffer: &mut Buffer, length: usize, status: &str) {
    Paragraph::new(format!(" Squad setup · OpenRouter key\n\n {KEY_INTRO}\n\n {KEY_URL}\n\n Key: {}\n\n {status}\n\n o Open key page · Enter Check key · Esc Quit · ? Help", "•".repeat(length.min(48))))
        .wrap(Wrap { trim: false }).render(area,buffer);
}
pub struct Picker {
    pub candidates: Vec<PickerCandidate>,
    pub results: Vec<PingResult>,
    pub judge: Option<PingResult>,
    pub checked: Vec<bool>,
    pub selected: usize,
    pub message: String,
    pub free_only: bool,
}
impl Picker {
    pub fn new(mut candidates: Vec<PickerCandidate>, report: PingReport, free_only: bool) -> Self {
        candidates.retain(|c| !c.hidden);
        candidates.sort_by_key(|c| c.order);
        let results: Vec<_> = candidates
            .iter_mut()
            .map(|c| {
                let r = report
                    .models
                    .iter()
                    .find(|r| r.nick == c.nick)
                    .cloned()
                    .unwrap_or(PingResult {
                        nick: c.nick.clone(),
                        model: c.id.clone(),
                        free: false,
                        price_known: false,
                        ok: false,
                        detail: "provider error; retry scan".into(),
                        response: None,
                        latency_ms: 0,
                        cached_age_seconds: None,
                    });
                // An unresolved seat has no authoritative price. Keep the catalog
                // eligibility hint, but never make it selectable from that hint.
                if r.price_known {
                    c.free = r.free;
                }
                r
            })
            .collect();
        let checked = results
            .iter()
            .map(|r| r.ok && (!free_only || r.free))
            .collect();
        Self {
            judge: report.models.iter().find(|r| r.nick == "judge").cloned(),
            candidates,
            results,
            checked,
            selected: 0,
            message: String::new(),
            free_only,
        }
    }
    pub fn toggle(&mut self) {
        if let Some(result) = self.results.get(self.selected) {
            if result.ok || result.detail.starts_with("rate limited") {
                self.checked[self.selected] = !self.checked[self.selected];
            } else {
                self.message =
                    "That model did not answer. Retry the scan or choose another.".into();
            }
        }
    }
    pub fn select_free(&mut self) {
        for (checked, result) in self.checked.iter_mut().zip(&self.results) {
            *checked = result.free && result.ok;
        }
    }
    pub fn valid(&mut self) -> bool {
        let count = self.checked.iter().filter(|v| **v).count();
        if !(1..=12).contains(&count) {
            self.message = format!(
                "Selected {count}; choose 1 to 12 members. Space toggles; f selects free models."
            );
            return false;
        }
        true
    }
    pub fn render(&self, area: Rect, buffer: &mut Buffer) {
        let available = usize::from(area.height.saturating_sub(9));
        let start = self.selected.saturating_sub(available.saturating_sub(1));
        let mut lines = vec![" Squad setup · Choose models".into(), "".into()];
        if self.free_only {
            lines.push(" Free-tier key: paid models need credits and start unticked.".into());
        }
        for i in start..self.candidates.len().min(start + available) {
            let c = &self.candidates[i];
            let r = &self.results[i];
            let state = if r.ok {
                r.detail.clone()
            } else if r.detail == "no access; needs credits" {
                "needs credits".into()
            } else {
                r.detail
                    .split([';', '('])
                    .next()
                    .unwrap_or(&r.detail)
                    .trim()
                    .into()
            };
            let note = c.note.as_deref().unwrap_or("");
            let prefix = format!(
                "{}({}) {:10} {:4} {} ",
                if i == self.selected { ">" } else { " " },
                if self.checked[i] { "x" } else { " " },
                c.nick,
                if r.price_known {
                    if r.free { "FREE" } else { "PAID" }
                } else {
                    if c.free { "FREE?" } else { "?" }
                },
                state
            );
            let space = usize::from(area.width)
                .saturating_sub(prefix.chars().count() + note.chars().count() + 2);
            let id: String = c.id.chars().take(space).collect();
            lines.push(format!("{prefix}{id} {note}"));
        }
        lines.push("".into());
        if self
            .checked
            .iter()
            .zip(&self.results)
            .any(|(checked, r)| *checked && r.free)
        {
            lines.push(FREE_NOTICE.into());
        }
        lines.push(
            if self.message.is_empty() && self.results.iter().any(|r| !r.price_known) {
                " ? = price unresolved; FREE? = catalog free, availability unconfirmed.".into()
            } else {
                self.message.clone()
            },
        );
        lines.push(" ↑/↓ or j/k Move · Space Toggle · f All free · Enter Save and open".into());
        lines.push(" r Retry scan · Esc Back · q Quit · ? Help".into());
        Paragraph::new(lines.join("\n"))
            .wrap(Wrap { trim: false })
            .render(area, buffer);
    }
}
