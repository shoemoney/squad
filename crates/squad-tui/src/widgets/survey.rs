//! Survey presentation uses committed core classifications and counts only.
use crate::fx::survey::{Level, Motion, SurveyEffect, Votes};
use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};
use squad_protocol::*;
use std::time::Duration;
#[derive(Debug, Clone, Default)]
pub struct SurveyView {
    pub artifacts: Vec<EnvelopePayload>,
    pub collapsed: bool,
    pub work: std::collections::BTreeMap<WorkId, WorkStateEvent>,
}
impl SurveyView {
    pub fn apply(&mut self, payload: &EnvelopePayload) {
        // Replay deduplication belongs to the reducer's event identity gate.
        if let EnvelopePayload::WorkState(w) = payload {
            self.work.insert(w.work_id, w.clone());
        } else {
            self.artifacts.push(payload.clone());
        }
    }
    pub fn report(&self) -> Option<&SurveyReport> {
        self.artifacts.iter().rev().find_map(|p| {
            if let EnvelopePayload::SurveyReport(r) = p {
                Some(r)
            } else {
                None
            }
        })
    }
    pub fn tallies(&self) -> &[SurveyClaimMap] {
        if let Some(r) = self.report() {
            return &r.map;
        }
        self.artifacts
            .iter()
            .rev()
            .find_map(|p| {
                if let EnvelopePayload::SurveySelection(s) = p {
                    Some(s.tallies.as_slice())
                } else {
                    None
                }
            })
            .unwrap_or(&[])
    }
    pub fn text(&self) -> String {
        let mut text = self
            .work
            .values()
            .map(|w| {
                format!(
                    "{} · {} · attempt {}",
                    w.target,
                    squad_protocol::human::label(&w.status),
                    w.attempt
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        if !text.is_empty() {
            text.push_str("\n\n");
        }
        let claims = self
            .artifacts
            .iter()
            .rev()
            .find_map(|payload| match payload {
                EnvelopePayload::SurveyClaims(claims) => Some(claims.extraction.claims.as_slice()),
                _ => None,
            })
            .unwrap_or(&[]);
        if self.report().is_some() {
            text.insert_str(0, &format!("{}\n\n", squad_core::export::advice::SURVEY));
        }
        if let Some(summary) = self.report().and_then(SurveyReport::participation_summary) {
            text.insert_str(0, &format!("{summary}\n\n"));
        }
        let ballots = self
            .artifacts
            .iter()
            .filter_map(|payload| match payload {
                EnvelopePayload::SurveyVote(vote) => Some((false, vote)),
                EnvelopePayload::SurveyRevote(vote) => Some((true, vote)),
                _ => None,
            })
            .collect::<Vec<_>>();
        text.push_str(
            &self
                .artifacts
                .iter()
                .filter(|p| {
                    !self.collapsed
                        || matches!(
                            p,
                            EnvelopePayload::SurveyState(_)
                                | EnvelopePayload::SurveyReport(_)
                                | EnvelopePayload::SurveyClaims(_)
                        )
                })
                .filter_map(|payload| {
                    squad_core::export::survey::render_with_ballots(payload, claims, &ballots)
                })
                .collect::<Vec<_>>()
                .join("\n"),
        );
        text
    }
}
pub fn render(view: &SurveyView, area: Rect, buffer: &mut Buffer) -> usize {
    render_geometry(view, area, buffer).0
}
pub fn render_geometry(
    view: &SurveyView,
    area: Rect,
    buffer: &mut Buffer,
) -> (usize, Rect, Vec<(String, Rect)>) {
    render_geometry_with_palette(view, area, buffer, palette())
}
pub fn render_geometry_with_palette(
    view: &SurveyView,
    area: Rect,
    buffer: &mut Buffer,
    palette: &crate::fx::Palette,
) -> (usize, Rect, Vec<(String, Rect)>) {
    static MODE: std::sync::LazyLock<squad_core::banner::BannerMode> =
        std::sync::LazyLock::new(|| match std::env::var("SQUAD_BANNERS").as_deref() {
            Ok("off") => squad_core::banner::BannerMode::Off,
            Ok("compact") => squad_core::banner::BannerMode::Compact,
            _ => squad_core::banner::BannerMode::On,
        });
    let mode = *MODE;
    let banner = crate::fx::banner::heading("SURVEY", area.width as usize, mode);
    let bh = banner.height().min(area.height as usize) as u16;
    for (i, line) in banner.lines.iter().take(bh as usize).enumerate() {
        let (label, rule) = crate::fx::banner::split_heading(line);
        let (x, _) = buffer.set_stringn(
            area.x,
            area.y + i as u16,
            label,
            area.width as usize,
            ratatui::style::Style::default().add_modifier(ratatui::style::Modifier::BOLD),
        );
        if !rule.is_empty() && x < area.right() {
            buffer.set_stringn(
                x,
                area.y + i as u16,
                rule,
                usize::from(area.right() - x),
                ratatui::style::Style::default().add_modifier(ratatui::style::Modifier::DIM),
            );
        }
    }
    // The report is Markdown, drawn as such: headings, emphasis and lists, never literal `#` and `**`.
    let mut renderer = crate::markdown::MarkdownRenderer::new();
    renderer.update("survey", &view.text(), true, usize::from(area.width));
    let lines = renderer.row_count();
    let shown = lines.min(usize::from(area.height - bh));
    for (i, line) in renderer
        .visible_rows_themed(0..shown, palette)
        .lines
        .into_iter()
        .enumerate()
    {
        line.render(
            Rect::new(area.x, area.y + bh + i as u16, area.width, 1),
            buffer,
        );
    }
    let mut y = area
        .y
        .saturating_add(bh)
        .saturating_add(lines.min(u16::MAX as usize) as u16);
    let mut graphics = vec![];
    for (i, m) in view.tallies().iter().enumerate() {
        if y >= area.bottom() {
            break;
        }
        buffer.set_stringn(
            area.x,
            y,
            &m.claim_id,
            area.width as usize,
            ratatui::style::Style::default(),
        );
        y += 1;
        let effect = SurveyEffect::new(
            Motion::new(Level::Off, false, true),
            i as u64,
            Some(votes(&m.first)),
            votes(&m.final_tally),
        );
        let narrow = area.width < 48;
        let height = if narrow { 4 } else { 2 };
        let rect = Rect::new(area.x, y, area.width, height.min(area.bottom() - y));
        effect.render_graphic(
            buffer,
            rect,
            Duration::ZERO,
            narrow,
            [
                palette.role(crate::fx::Role::Success),
                palette.role(crate::fx::Role::Error),
                palette.role(crate::fx::Role::Warning),
            ],
        );
        graphics.push((m.claim_id.clone(), rect));
        y = y.saturating_add(height);
    }
    (
        bh as usize + lines + view.tallies().len() * if area.width < 48 { 5 } else { 3 },
        Rect::new(area.x, area.y, area.width, bh),
        graphics,
    )
}
pub fn votes(t: &SurveyTally) -> Votes {
    Votes {
        agree: t.agree,
        disagree: t.disagree,
        unsure: t.unsure,
        missing: t.missing,
    }
}

// Compatibility entry points have no palette argument. Resolve their fallback once;
// composition also maps the final frame through the room's active palette.
pub(crate) fn palette() -> &'static crate::fx::Palette {
    static PALETTE: std::sync::LazyLock<crate::fx::Palette> = std::sync::LazyLock::new(|| {
        let caps = crate::fx::TerminalCaps::detect(false).ok();
        crate::fx::Palette::with_mode(
            caps.as_ref()
                .map_or(crate::fx::ColorTier::NoColor, |c| c.color),
            caps.map_or(crate::fx::ThemeMode::Mono, |c| c.theme),
        )
    });
    &PALETTE
}
