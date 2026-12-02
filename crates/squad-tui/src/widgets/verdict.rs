//! Accepted verdict presentation. Rubric arithmetic is delegated to protocol.
use super::banner::Canvas;
use crate::fx::{ColorTier, Palette, Role, ThemeMode};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
};
use squad_protocol::{
    CriterionId, DebateRoundScore, DebateVerdict, MemberNick, Verdict, validation::ValidationError,
};

#[derive(Clone, Debug)]
pub struct VerdictView {
    pub verdict: Verdict,
    pub debaters: [MemberNick; 2],
    pub judge_model: String,
    pub substitution_warning: Option<String>,
    pub round_scores: Vec<DebateRoundScore>,
    pub show_criterion_reasons: bool,
    pub show_hints: bool,
    pub scroll: usize,
    pub winner_art: Option<std::sync::Arc<squad_core::banner::RenderedBanner>>,
}
impl VerdictView {
    /// Input is an accepted protocol value. Revalidate its arithmetic instead of
    /// maintaining a second set of rubric weights or trusting model-made totals.
    pub fn new(verdict: &Verdict, debaters: &[MemberNick; 2]) -> Result<Self, ValidationError> {
        squad_protocol::verdict::validate_committed_verdict(
            verdict,
            debaters,
            &verdict.round_tally,
        )?;
        Ok(Self {
            verdict: verdict.clone(),
            debaters: debaters.clone(),
            judge_model: String::new(),
            substitution_warning: None,
            round_scores: vec![],
            show_criterion_reasons: false,
            show_hints: true,
            scroll: 0,
            winner_art: None,
        })
    }
    pub fn from_debate(
        value: &DebateVerdict,
        debaters: &[MemberNick; 2],
    ) -> Result<Self, ValidationError> {
        let mut view = Self::new(&value.verdict, debaters)?;
        view.judge_model = "judge".into();
        Ok(view)
    }
    /// The winner is named on its own line in its own colour; the block-letter rendering of
    /// the name is gone, so there is nothing to prepare. Kept so callers need no change.
    pub fn prepare_banner(&mut self, _width: u16, _cache: &mut super::banner::BannerCache) {
        self.winner_art = None;
    }
    pub fn tied(&self) -> bool {
        score_tied(&self.verdict)
    }
}
/// Accepted weighted totals can tie even though the judge must name a pick.
pub fn score_tied(verdict: &Verdict) -> bool {
    let totals = &verdict.weighted_totals;
    totals.len() == 2 && (totals[0].total - totals[1].total).abs() < 1e-9
}
#[derive(Clone, Debug, Default)]
pub struct VerdictRects {
    pub card: Rect,
    pub rows: Vec<Rect>,
    pub score_cells: Vec<(MemberNick, CriterionId, Rect)>,
    pub totals: Vec<Rect>,
    pub winner: Rect,
    pub respect: Rect,
    pub content_height: usize,
}
pub fn render(view: &VerdictView, area: Rect, buf: &mut Buffer, palette: &Palette) -> VerdictRects {
    let outer = area.intersection(buf.area);
    let inner = Rect::new(
        outer.x + u16::from(outer.width > 0),
        outer.y,
        outer.width.saturating_sub(2),
        outer.height,
    );
    let mut c = Canvas::new(inner, buf, view.scroll);
    c.line("", Style::default());
    let mut out = VerdictRects::default();
    let body = Style::default();
    // Section labels take the accent at normal weight (bold only where there is no colour), the
    // frame is the quiet rule colour, and the winner's line alone is bold in its own colour.
    let accent = heading_style(palette);
    let frame = match palette.role(Role::Rule) {
        Color::Reset => Style::default().add_modifier(Modifier::ITALIC),
        rule => Style::default().fg(rule),
    };
    let winner = &view.verdict.verdict.winner;
    let winner_slot = usize::from(winner == &view.debaters[1]);
    let tied = view.tied();
    let winner_style = if tied {
        accent
    } else {
        Style::default()
            .fg(palette.member(winner.as_str(), winner_slot))
            .add_modifier(Modifier::BOLD)
    };
    c.line("VERDICT", quiet_style(palette));
    let winner_start = c.row;
    if !tied && let Some(art) = &view.winner_art {
        c.art(art, winner_style);
    }
    c.line(
        &if tied {
            format!("Tie on score · judge picked @{winner}")
        } else {
            format!("Winner: @{winner}")
        },
        winner_style,
    );
    if !tied {
        out.winner = c.span(winner_start, c.row);
    }
    let totals = view.debaters.each_ref().map(|nick| {
        view.verdict
            .weighted_totals
            .iter()
            .find(|t| &t.nick == nick)
            .map_or(0., |t| t.total)
    });
    let paired = format!(
        "{} {:.2} : {:.2} {}",
        view.debaters[0], totals[0], totals[1], view.debaters[1]
    );
    c.line("Weighted score", quiet_style(palette));
    let total_row = c.line(&paired, body);
    let offsets = [
        view.debaters[0].as_str().len() + 1,
        view.debaters[0].as_str().len() + 1 + format!("{:.2}", totals[0]).len() + 3,
    ];
    let segments = [
        (0, offsets[0] + format!("{:.2}", totals[0]).len()),
        (offsets[1], paired.len().saturating_sub(offsets[1])),
    ];
    for (i, (offset, width)) in segments.into_iter().enumerate() {
        c.buf.set_style(
            Rect::new(total_row.x + offset as u16, total_row.y, width as u16, 1)
                .intersection(total_row),
            Style::default().fg(palette.member(view.debaters[i].as_str(), i)),
        );
    }
    for (i, offset) in offsets.into_iter().enumerate() {
        let cell = Rect::new(
            total_row.x + offset as u16,
            total_row.y,
            format!("{:.2}", totals[i]).len() as u16,
            1,
        )
        .intersection(total_row);
        c.buf.set_style(
            cell,
            Style::default().fg(palette.member(view.debaters[i].as_str(), i)),
        );
        out.totals.push(cell);
    }
    c.line(
        &format!(
            "Round tally {} : {} · Judge: {}",
            view.verdict
                .round_tally
                .get(&view.debaters[0])
                .copied()
                .unwrap_or(0),
            view.verdict
                .round_tally
                .get(&view.debaters[1])
                .copied()
                .unwrap_or(0),
            view.judge_model
        ),
        quiet_style(palette),
    );
    if let Some(warning) = &view.substitution_warning {
        c.line(warning, body);
    }
    if let Some(reason) = &view.verdict.verdict.tally_override_reason {
        c.line(&format!("Tally override: {reason}"), body);
    }
    c.line("Decision", accent);
    c.line(&view.verdict.verdict.reasoning, body);
    let start = c.row;
    c.line("Takeaway · What to steal from the loser", accent);
    for takeaway in &view.verdict.verdict.what_to_steal_from_loser {
        c.line(&format!("• {takeaway}"), body);
    }
    out.respect = c.span(start, c.row);
    if view.show_criterion_reasons {
        let wide = c.area.width >= 72 && view.debaters.iter().all(|n| n.as_str().len() <= 17);
        if wide {
            c.line(
                &format!(
                    "{:<24} {:>18} {:>18}",
                    "Criteria · scale 1–10",
                    view.debaters[0].as_str(),
                    view.debaters[1].as_str()
                ),
                accent,
            );
        }
        for (id, label) in [
            (CriterionId::Fit, "Fit"),
            (CriterionId::Feasibility, "Feasibility"),
            (CriterionId::Originality, "Originality"),
            (CriterionId::SurvivedAttacks, "Survived attacks"),
        ] {
            let scores = view.debaters.each_ref().map(|nick| {
                view.verdict
                    .verdict
                    .scores
                    .iter()
                    .find(|s| &s.nick == nick)
                    .and_then(|s| s.criteria.iter().find(|v| v.criterion_id == id))
            });
            let row_start = c.row;
            if wide {
                // Fixed numeric columns keep identities aligned even with long nicks.
                // Long names use the stacked layout below rather than being truncated.
                if view.debaters.iter().all(|n| n.as_str().len() <= 17) {
                    let rect = c.line(
                        &format!(
                            "{label:<24} {:>18} {:>18}",
                            scores[0].map_or("unavailable".into(), |s| format!("{}/10", s.score)),
                            scores[1].map_or("unavailable".into(), |s| format!("{}/10", s.score))
                        ),
                        body,
                    );
                    for (i, nick) in view.debaters.iter().enumerate() {
                        let cell =
                            Rect::new(c.area.x + 25 + i as u16 * 19, rect.y, 18, rect.height)
                                .intersection(rect);
                        for y in cell.y..cell.bottom() {
                            for x in cell.x..cell.right() {
                                c.buf[(x, y)].set_fg(palette.member(nick.as_str(), i));
                            }
                        }
                        out.score_cells.push((nick.clone(), id.clone(), cell));
                    }
                } else {
                    stacked_scores(&mut c, &mut out, view, &id, label, palette);
                }
            } else {
                stacked_scores(&mut c, &mut out, view, &id, label, palette);
            }
            if view.show_criterion_reasons {
                for (nick, score) in view.debaters.iter().zip(scores) {
                    if let Some(score) = score {
                        c.line(&format!("@{nick}: {}", score.reasoning), body);
                    }
                }
            }
            out.rows.push(c.span(row_start, c.row));
        }
        for round in &view.round_scores {
            if let Some(scores) = &round.scores {
                c.line(&format!("Round {}", round.round), accent);
                for nick in &view.debaters {
                    if let Some(score) = scores.get(nick) {
                        c.line(
                            &format!("@{nick}: {}/10 · {}", score.score, score.reason),
                            body,
                        );
                    }
                }
            } else {
                c.line(&format!("Round {} · unscored", round.round), body);
            }
        }
    }
    if view.show_hints {
        c.line(
            if view.show_criterion_reasons {
                "F7 Collapse details · Follow up with @judge"
            } else {
                "F7 Expand scores & reasons · Follow up with @judge"
            },
            body,
        );
    }
    c.line("", body);
    out.content_height = c.row;
    out.card = Rect::new(
        outer.x,
        c.span(0, c.row).y,
        outer.width,
        c.span(0, c.row).height,
    );
    // Draw only visible logical edges; scrolling must not manufacture new borders.
    for logical in 0..c.row {
        let visible = c.span(logical, logical + 1);
        if visible.is_empty() || outer.width < 2 {
            continue;
        }
        let y = visible.y;
        let top = logical == 0;
        let bottom = logical + 1 == c.row;
        c.buf.set_string(
            outer.x,
            y,
            if top {
                "╭"
            } else if bottom {
                "╰"
            } else {
                "│"
            },
            frame,
        );
        c.buf.set_string(
            outer.right() - 1,
            y,
            if top {
                "╮"
            } else if bottom {
                "╯"
            } else {
                "│"
            },
            frame,
        );
        if top || bottom {
            c.buf.set_stringn(
                inner.x,
                y,
                "─".repeat(inner.width as usize),
                inner.width as usize,
                frame,
            );
        }
    }
    out
}
/// A section label: the accent at normal weight, or bold when the terminal has no colour.
fn heading_style(palette: &Palette) -> Style {
    match palette.chrome() {
        Color::Reset => Style::default().add_modifier(Modifier::BOLD),
        // Normal-weight tan on white reads pale beside black body text; bold carries it. Not in
        // the 16-colour tier, where bold turns blue into the lighter bright blue.
        accent if palette.mode == ThemeMode::Light && palette.tier != ColorTier::Ansi16 => {
            Style::default().fg(accent).add_modifier(Modifier::BOLD)
        }
        accent => Style::default().fg(accent),
    }
}
/// Quiet labels. Dark and mono dim the default foreground; light themes use a real grey (or
/// slant in the 16-colour tier), because dimmed black on white falls under text contrast.
fn quiet_style(palette: &Palette) -> Style {
    match palette.role(Role::Muted) {
        Color::Reset if palette.mode == ThemeMode::Light => {
            Style::default().add_modifier(Modifier::ITALIC)
        }
        Color::Reset => Style::default().add_modifier(Modifier::ITALIC),
        muted => Style::default().fg(muted),
    }
}
fn stacked_scores(
    c: &mut Canvas<'_>,
    out: &mut VerdictRects,
    view: &VerdictView,
    id: &CriterionId,
    label: &str,
    palette: &Palette,
) {
    c.line(label, heading_style(palette));
    for (i, nick) in view.debaters.iter().enumerate() {
        let score = view
            .verdict
            .verdict
            .scores
            .iter()
            .find(|s| &s.nick == nick)
            .and_then(|s| s.criteria.iter().find(|s| &s.criterion_id == id));
        let rect = c.line(
            &format!(
                "@{nick}: {}",
                score.map_or("unavailable".into(), |s| format!("{}/10", s.score))
            ),
            Style::default().fg(palette.member(nick.as_str(), i)),
        );
        out.score_cells.push((nick.clone(), id.clone(), rect));
    }
}

#[cfg(test)]
mod label_style_tests {
    use super::*;

    fn palette(tier: ColorTier, mode: ThemeMode) -> Palette {
        Palette::with_mode(tier, mode)
    }

    #[test]
    fn light_labels_are_bold_except_in_the_sixteen_colour_tier() {
        for tier in [ColorTier::TrueColor, ColorTier::Indexed256] {
            let style = heading_style(&palette(tier, ThemeMode::Light));
            assert!(style.add_modifier.contains(Modifier::BOLD), "{tier:?}");
        }
        let ansi = heading_style(&palette(ColorTier::Ansi16, ThemeMode::Light));
        assert!(!ansi.add_modifier.contains(Modifier::BOLD));
    }

    #[test]
    fn dark_labels_keep_their_weight_and_readable_muted_colour() {
        for tier in [
            ColorTier::TrueColor,
            ColorTier::Indexed256,
            ColorTier::Ansi16,
        ] {
            let dark = palette(tier, ThemeMode::Dark);
            assert!(!heading_style(&dark).add_modifier.contains(Modifier::BOLD));
            assert!(!quiet_style(&dark).add_modifier.contains(Modifier::DIM));
            assert_ne!(quiet_style(&dark).fg, Some(Color::Reset));
        }
    }

    #[test]
    fn light_quiet_text_is_a_real_grey_or_slanted_never_dim() {
        let grey = quiet_style(&palette(ColorTier::TrueColor, ThemeMode::Light));
        assert_eq!(grey.fg, Some(Color::Rgb(89, 89, 89)));
        assert!(!grey.add_modifier.contains(Modifier::DIM));
        let ansi = quiet_style(&palette(ColorTier::Ansi16, ThemeMode::Light));
        assert!(ansi.add_modifier.contains(Modifier::ITALIC));
        assert!(!ansi.add_modifier.contains(Modifier::DIM));
    }
}
