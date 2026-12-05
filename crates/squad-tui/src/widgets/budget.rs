//! Always-visible session accounting. Never sum message usage in this widget.
use crate::fx::{
    ColorTier, FxLevel, Palette,
    meter::{Heat, Meter, Palette as MeterPalette, Spend},
};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    widgets::{Paragraph, Widget, Wrap},
};
use squad_protocol::BudgetStateEvent;
use squad_protocol::human_money::{Rounding as MoneyRounding, micros as human_micros};
use std::time::Duration;
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DailySpendView {
    pub day: String,
    pub actual: Option<u64>,
    pub pending: Option<u64>,
    pub max: Option<u64>,
    pub unknown_calls: u32,
    /// Exact router refusal, including its effective-max wording; never invented locally.
    pub refusal: Option<String>,
}
pub(crate) fn micros(n: f64) -> Option<u64> {
    (n.is_finite() && n >= 0. && n < u64::MAX as f64 / 1_000_000.)
        .then(|| (n * 1_000_000.).round() as u64)
}
impl From<&BudgetStateEvent> for DailySpendView {
    fn from(event: &BudgetStateEvent) -> Self {
        Self {
            day: event.day.clone(),
            actual: micros(event.spent_usd),
            pending: micros(event.reserved_usd),
            max: micros(event.limit_usd),
            unknown_calls: event.unknown_calls,
            refusal: None,
        }
    }
}
impl DailySpendView {
    pub fn remaining(&self) -> Option<u64> {
        Some(
            self.max?
                .saturating_sub(self.actual?)
                .saturating_sub(self.pending?),
        )
    }
    pub fn spend(&self) -> Option<Spend> {
        Some(Spend {
            day: self.day.replace('-', "").parse().ok()?,
            actual: self.actual?,
            pending: self.pending?,
            max: self.max?,
            unknown_calls: u64::from(self.unknown_calls),
        })
    }
    pub fn heat(&self) -> Option<Heat> {
        self.spend().map(Spend::heat)
    }
    pub fn free_only(&self) -> bool {
        self.max == Some(0)
            && self.actual == Some(0)
            && self.pending == Some(0)
            && self.unknown_calls == 0
    }
    pub fn labels(&self) -> String {
        if self.max == Some(0)
            && self.actual == Some(0)
            && self.pending == Some(0)
            && self.unknown_calls > 0
        {
            return format!(
                "{} $0.00 · No paid budget · {} calls awaiting accounting",
                self.limit_title(),
                self.unknown_calls
            );
        }
        if self.free_only() {
            return format!(
                "{} $0.00 · paid requests disabled · request limits apply",
                self.limit_title()
            );
        }
        format!(
            "{}: {}{} / {} · pending {} · remaining {}{}",
            self.limit_title(),
            if self.unknown_calls > 0 { "~" } else { "" },
            self.amounts()[0],
            self.amounts()[1],
            self.amounts()[2],
            self.amounts()[3],
            if self.unknown_calls > 0 {
                format!(" · {} unknown", self.unknown_calls)
            } else {
                String::new()
            }
        )
    }
    fn amounts(&self) -> [String; 4] {
        let ordinary = || {
            [
                money(self.actual, MoneyRounding::Nearest),
                money(self.max, MoneyRounding::Up),
                money(self.pending, MoneyRounding::Up),
                money(self.remaining(), MoneyRounding::Down),
            ]
        };
        let (Some(actual), Some(max), Some(held), Some(left)) =
            (self.actual, self.max, self.pending, self.remaining())
        else {
            return ordinary();
        };
        if i128::from(actual) + i128::from(held) + i128::from(left) != i128::from(max) {
            let [actual_display, max_display] = squad_protocol::human_money::compare_micros(
                (i128::from(actual), MoneyRounding::Nearest),
                (i128::from(max), MoneyRounding::Up),
            );
            return [
                actual_display,
                max_display,
                money(Some(held), MoneyRounding::Up),
                money(Some(left), MoneyRounding::Down),
            ];
        }
        let (parts, total) = squad_protocol::human_money::sum_micros(
            &[
                (i128::from(actual), MoneyRounding::Nearest),
                (i128::from(held), MoneyRounding::Up),
                (i128::from(left), MoneyRounding::Down),
            ],
            (i128::from(max), MoneyRounding::Up),
        );
        [
            parts.first().cloned().unwrap_or_default(),
            total,
            parts.get(1).cloned().unwrap_or_default(),
            parts.get(2).cloned().unwrap_or_default(),
        ]
    }
    /// A blocked step can exceed available funds before actual spend hits max.
    fn limit_title(&self) -> &'static str {
        match (
            self.free_only(),
            self.heat() == Some(Heat::Max),
            self.refusal.is_some(),
        ) {
            (true, true, _) => "Free · Session limit reached",
            (false, true, _) => "Session limit reached",
            (true, false, true) => "Free · Session limit · step blocked",
            (false, false, true) => "Session limit · step blocked",
            (true, false, false) => "Free · Session limit",
            (false, false, false) => "Session limit",
        }
    }
    /// Keep every amount whole; use a compact row before requesting more width.
    fn status_label(&self, width: u16) -> String {
        let full = self.labels();
        if full.width() <= usize::from(width) {
            return full;
        }
        let compact = format!(
            "{} {}{}/{} pending {} left {}{}",
            self.limit_title(),
            if self.unknown_calls > 0 { "~" } else { "" },
            self.amounts()[0],
            self.amounts()[1],
            self.amounts()[2],
            self.amounts()[3],
            if self.unknown_calls > 0 {
                format!("; {} unknown", self.unknown_calls)
            } else {
                String::new()
            }
        );
        if compact.width() <= usize::from(width) {
            return compact;
        }
        let instruction = format!("Resize to {} cols for amounts.", compact.width());
        if instruction.width() <= usize::from(width) {
            instruction
        } else if "Resize for amounts.".width() <= usize::from(width) {
            "Resize for amounts.".into()
        } else if "Resize".width() <= usize::from(width) {
            "Resize".into()
        } else {
            String::new()
        }
    }
}
fn money(n: Option<u64>, rounding: MoneyRounding) -> String {
    n.map_or("unavailable".into(), |n| human_micros(n, rounding))
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BudgetRects {
    pub labels: Rect,
    pub meter: Rect,
    pub amounts: Rect,
    pub refusal: Rect,
    pub warning: Rect,
}
/// Exact labels stay protected. Only `meter` may be animated; caller owns placement
/// in the participants footer, narrow status line, or undersized-terminal display.
pub fn render(
    view: &DailySpendView,
    area: Rect,
    buf: &mut Buffer,
    palette: &Palette,
) -> BudgetRects {
    render_effect(view, area, buf, palette, FxLevel::Off, Duration::ZERO)
}
pub fn render_effect(
    view: &DailySpendView,
    area: Rect,
    buf: &mut Buffer,
    palette: &Palette,
    level: FxLevel,
    elapsed: Duration,
) -> BudgetRects {
    let area = area.intersection(buf.area);
    if area.is_empty() {
        return BudgetRects::default();
    }
    let mut rects = BudgetRects {
        labels: Rect::new(area.x, area.y, area.width, 1),
        ..BudgetRects::default()
    };
    if view.max == Some(0) && view.actual == Some(0) && view.pending == Some(0) {
        buf.set_stringn(
            area.x,
            area.y,
            view.status_label(area.width),
            usize::from(area.width),
            Style::default(),
        );
        return rects;
    }
    // Text owns the whole financial disclosure. A one-row graphic uses only
    // spare cells after all the amounts, so it cannot clip or overwrite them.
    let label = view.status_label(area.width);
    if label.starts_with("Resize") || label.is_empty() {
        // A partial price is not a disclosure. Keep the recovery instruction
        // and scope complete instead of clipping them into unusable fragments.
        buf.set_stringn(
            area.x,
            area.y,
            &label,
            usize::from(area.width),
            Style::default(),
        );
        if area.height > 1 {
            let scope = "Session only; local-day reset.";
            if scope.width() <= usize::from(area.width) {
                buf.set_string(area.x, area.y + 1, scope, Style::default());
            }
        }
        if area.height > 2 {
            let next = "Amounts appear after resizing.";
            if next.width() <= usize::from(area.width) {
                buf.set_string(area.x, area.y + 2, next, Style::default());
            }
        }
        return rects;
    }
    let displayed = view.amounts();
    let text_width = label.width().min(usize::from(area.width)) as u16;
    buf.set_stringn(
        area.x,
        area.y,
        label,
        usize::from(area.width),
        Style::default(),
    );
    if area.height == 1 {
        rects.labels.width = text_width;
        rects.amounts = rects.labels;
        let gap = u16::from(text_width < area.width);
        let bar_width = area.width.saturating_sub(text_width + gap).min(8);
        rects.meter = Rect::new(area.x + text_width + gap, area.y, bar_width, 1);
        for x in 0..bar_width {
            let symbol = if let Some(spend) = view.spend() {
                let scale = u128::from(bar_width);
                let denominator = u128::from(spend.max.max(1));
                let actual = u128::from(spend.actual) * scale / denominator;
                let reserved =
                    u128::from(spend.actual.saturating_add(spend.pending)) * scale / denominator;
                if u128::from(x) < actual {
                    "▰"
                } else if u128::from(x) < reserved {
                    "▒"
                } else {
                    "▱"
                }
            } else {
                "?"
            };
            buf.set_string(
                rects.meter.x + x,
                area.y,
                symbol,
                Style::default().fg(palette.chrome()),
            );
        }
        return rects;
    }
    if area.height > 1
        && let Some(spend) = view.spend()
    {
        let prefix_width = if area.width < 40 {
            format!("pending {}", money(view.pending, MoneyRounding::Up))
                .len()
                .min(usize::from(area.width)) as u16
        } else {
            0
        };
        let warning_width = match spend.heat() {
            Heat::Normal => 0,
            Heat::Warm => 2,
            Heat::Hot => 3,
            Heat::Max => 10,
        };
        let available = area.width - prefix_width;
        let bar_width = available.saturating_sub(warning_width).min(30);
        rects.amounts = Rect::new(area.x, area.y + 1, prefix_width, 1);
        rects.meter = Rect::new(area.x + prefix_width, area.y + 1, bar_width, 1);
        rects.warning = Rect::new(rects.meter.right(), area.y + 1, available - bar_width, 1);
        let meter = Meter {
            level,
            no_color: palette.tier == ColorTier::NoColor,
            palette: MeterPalette {
                gold: palette.chrome(),
                orange: palette.role(crate::fx::Role::Warning),
                red: palette.role(crate::fx::Role::Error),
                pending: crate::fx::palette::map_color(
                    crate::theme::legacy::SECONDARY,
                    palette.tier,
                ),
            },
        };
        // The existing effect renders labels on row one and graphics on row two.
        // A small scratch buffer lets us expose only its graphic as animatable.
        let mut scratch = Buffer::empty(Rect::new(0, 0, area.width, 2));
        meter.render(&mut scratch, Rect::new(0, 0, area.width, 2), spend, elapsed);
        for x in 0..area.width {
            buf[(area.x + x, area.y + 1)] = scratch[(x, 1)].clone();
        }
    }
    if area.height > 2 {
        let refusal = view.refusal.clone().or_else(|| {
            (view.heat() == Some(Heat::Max)).then(|| {
                format!(
                    "Session limit of {} reached. Applies to this session only; resets each local calendar day. New sessions have separate ledgers. Raise SQUAD_DAILY_MAX_USD or go back.",
                    displayed[1]
                )
            })
        });
        let text = refusal.as_ref().map_or_else(
            || {
                format!(
                    "{} Remaining {} · in-flight calls continue.",
                    crate::widgets::preflight::SESSION_LIMIT_SCOPE,
                    displayed[3]
                )
            },
            |s| {
                format!(
                    "{} · {} · In-flight calls continue.",
                    view.limit_title(),
                    crate::markdown::sanitize(s)
                )
            },
        );
        // Currency tokens that fit this width stay whole. The generic
        // grapheme wrapper can split a number at the right edge of a row.
        let paragraph = Paragraph::new(text).wrap(Wrap { trim: false });
        let height = paragraph
            .line_count(area.width)
            .min(usize::from(area.height - 2)) as u16;
        rects.refusal = Rect::new(area.x, area.y + 2, area.width, height);
        paragraph.render(rects.refusal, buf);
    }
    rects
}

/// Zero-price rosters show reply progress without dollar accounting.
pub fn render_free(area: Rect, buf: &mut Buffer, replies: u32) -> BudgetRects {
    let area = area.intersection(buf.area);
    buf.set_stringn(
        area.x,
        area.y,
        if replies == 0 {
            "Free models: no charge".to_owned()
        } else {
            format!("Free models: no charge · {replies} replies in progress")
        },
        usize::from(area.width),
        Style::default(),
    );
    BudgetRects {
        labels: area,
        ..Default::default()
    }
}
