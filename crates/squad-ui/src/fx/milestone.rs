//! Milestone effects: one short, non-blocking cue per real event.
//!
//! Every effect is a pure function of the app clock, so tests step frames by passing times.
//! Effects only restyle cells (tab chips, frame border), write into blank cells of free rows and
//! tab-row gaps, or replace border dashes with a short banner. Text the user needs is never
//! touched. Reduced motion and mono get a static cue: the same cells, styled, with no movement.
use std::time::Duration;

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
};

use super::{
    level::FxLevel,
    particles::{Burst, ParticlePool, Point},
};

/// The real events that get an effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Milestone {
    /// Writer `n`'s PRD landed.
    WriterLands(usize),
    /// Every writer finished or failed, and the Combine tab unlocked.
    AllDone,
    /// The Combine call started.
    CombineStart,
    /// The Ultimate PRD landed.
    UltimateDone,
    /// Blow it up started attacking.
    BlowStart,
    /// Ultimate v2 landed.
    V2Lands,
    /// The finale opened: "Your plan is ready".
    PlanReady,
}

impl Milestone {
    /// How long the cue stays on screen.
    pub fn duration(self) -> Duration {
        Duration::from_millis(match self {
            Self::WriterLands(_) => 1500,
            Self::AllDone => 2200,
            Self::CombineStart => 2200,
            Self::UltimateDone | Self::V2Lands => 2800,
            Self::PlanReady => 3000,
            Self::BlowStart => 1500,
        })
    }
    /// The banner, long form then a short form for narrow terminals.
    /// The title card written across a blank row of the screen, when there is one.
    pub fn title(self) -> Option<&'static str> {
        match self {
            Self::AllDone => Some("SQUAD ASSEMBLED"),
            Self::WriterLands(_) => Some("WRITER IN"),
            Self::CombineStart => Some("COMBINING"),
            Self::UltimateDone => Some("ULTIMATE PRD READY"),
            Self::V2Lands => Some("V2 READY"),
            _ => None,
        }
    }
    pub fn banner(self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::AllDone => Some(("Squad assembled, ready to combine", "Assembled")),
            Self::UltimateDone => Some(("Ultimate PRD ready", "PRD ready")),
            Self::BlowStart => Some(("Blow it up started", "Blowing up")),
            Self::V2Lands => Some(("v2 ready", "v2")),
            Self::PlanReady => Some(("Your plan is ready", "Plan ready")),
            Self::WriterLands(_) => Some(("A writer finished", "Writer in")),
            Self::CombineStart => Some(("Combine started", "Combining")),
        }
    }
}

/// How much motion a cue gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    /// Sweeps, pulses and particles.
    Full,
    /// Sweeps and pulses, no particles.
    Lite,
    /// A static cue: reduced motion, `SQUAD_FX=off` or mono.
    Still,
}
impl Motion {
    pub fn resolve(level: FxLevel, no_color: bool) -> Self {
        match level {
            FxLevel::Off => Self::Still,
            _ if no_color => Self::Still,
            FxLevel::Lite => Self::Lite,
            FxLevel::Full => Self::Full,
        }
    }
}

/// Colours for the cues, from the theme. `color: false` keeps every cue to weight and reverse.
#[derive(Clone, Copy, Debug)]
pub struct Cues {
    pub motion: Motion,
    pub color: bool,
    pub success: Color,
    pub accent: Color,
    pub warning: Color,
    pub gold: Color,
}

/// Where things are on screen this frame. Missing pieces just skip their part of the effect.
#[derive(Clone, Debug, Default)]
pub struct Targets {
    /// The whole framed screen; its border is the pulse and banner surface.
    pub area: Rect,
    /// The row holding the tab chips.
    pub tab_row: Option<u16>,
    /// One chip per tab, in tab order (writers, then Combine, then Blow it up).
    pub chips: Vec<Option<Rect>>,
    pub writers: usize,
}
impl Targets {
    pub fn chip(&self, tab: usize) -> Option<Rect> {
        self.chips.get(tab).copied().flatten()
    }
    fn star(&self) -> Option<Rect> {
        self.chip(self.writers)
    }
    fn blow(&self) -> Option<Rect> {
        self.chip(self.writers + 1)
    }
}

/// What has happened so far, as plain flags, so the app can diff before and after an event.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub writers: Vec<bool>,
    pub all_done: bool,
    pub combining: bool,
    pub ultimate: bool,
    pub blowing: bool,
    pub v2: bool,
}
impl Progress {
    /// The milestones crossed between `self` (before) and `after`, in story order.
    pub fn crossed(&self, after: &Self) -> Vec<Milestone> {
        let mut out = Vec::new();
        for (i, (was, now)) in self.writers.iter().zip(&after.writers).enumerate() {
            if !was && *now {
                out.push(Milestone::WriterLands(i));
            }
        }
        let rose = |before: bool, now: bool| !before && now;
        if rose(self.all_done, after.all_done) {
            out.push(Milestone::AllDone);
        }
        if rose(self.combining, after.combining) {
            out.push(Milestone::CombineStart);
        }
        if rose(self.ultimate, after.ultimate) {
            out.push(Milestone::UltimateDone);
        }
        if rose(self.blowing, after.blowing) {
            out.push(Milestone::BlowStart);
        }
        if rose(self.v2, after.v2) {
            out.push(Milestone::V2Lands);
        }
        out
    }
}

#[derive(Clone, Copy, Debug)]
struct Running {
    milestone: Milestone,
    start: Duration,
    /// Timed bursts already fired.
    waves: u8,
}

/// The queue of live cues plus the shared particle pool.
#[derive(Clone, Debug)]
pub struct MilestoneFx {
    /// A code or design review: the cues say "review" where they would say "PRD".
    pub reviews: bool,
    pending: Vec<Milestone>,
    running: Vec<Running>,
    pool: ParticlePool,
    last: Duration,
}
impl Default for MilestoneFx {
    fn default() -> Self {
        Self {
            reviews: false,
            pending: Vec::new(),
            running: Vec::new(),
            pool: ParticlePool::new(0x5eed_f00d, 0.0),
            last: Duration::ZERO,
        }
    }
}

const STEP: Duration = Duration::from_millis(16);

impl MilestoneFx {
    /// Queue a cue. It starts at the next draw, on the app clock.
    pub fn trigger(&mut self, milestone: Milestone) {
        self.pending.push(milestone);
    }
    /// True while any cue is queued or on screen, so the loop keeps drawing until it ends.
    pub fn active(&self) -> bool {
        !self.pending.is_empty() || !self.running.is_empty()
    }
    /// Cues currently on screen or queued (for tests).
    pub fn live(&self) -> Vec<Milestone> {
        self.running
            .iter()
            .map(|r| r.milestone)
            .chain(self.pending.iter().copied())
            .collect()
    }

    /// True while a title-card cue (combine start, v2 landing) is queued or still running at
    /// `now`: the screen leaves it a blank band to stand in. Decided from the clock, not from
    /// the cue list, so the band is gone on the very frame the cue ends.
    pub fn card_wanted(&self, now: Duration) -> bool {
        let wants = |m: Milestone| matches!(m, Milestone::CombineStart | Milestone::V2Lands);
        self.pending.iter().any(|m| wants(*m))
            || self
                .running
                .iter()
                .any(|r| wants(r.milestone) && now < r.start.saturating_add(r.milestone.duration()))
    }

    /// Draw every live cue at time `now` over an already rendered screen.
    pub fn draw(&mut self, now: Duration, cues: &Cues, at: &Targets, buf: &mut Buffer) {
        for milestone in std::mem::take(&mut self.pending) {
            self.start(milestone, now, cues, at);
        }
        self.running
            .retain(|r| now < r.start.saturating_add(r.milestone.duration()));
        if self.running.is_empty() {
            self.pool.clear();
            self.last = now;
            return;
        }
        while self.last.saturating_add(STEP) <= now {
            self.pool.step(STEP);
            self.last += STEP;
        }
        let free = Free::new(buf, at);
        if cues.motion == Motion::Full {
            self.fire_waves(now, cues, at, &free);
        }
        // One banner at a time: the biggest milestone wins, the first of equals.
        let weight = |m: Milestone| match m {
            Milestone::WriterLands(_) | Milestone::CombineStart => 1,
            _ => 2,
        };
        let top = self.running.iter().map(|r| weight(r.milestone)).max();
        // The latest of the biggest wins: the end of the story is what the user is looking at.
        let owner = self
            .running
            .iter()
            .rposition(|r| Some(weight(r.milestone)) == top);
        for (i, run) in self.running.clone().into_iter().enumerate() {
            let t = now.saturating_sub(run.start).as_secs_f32()
                / run.milestone.duration().as_secs_f32();
            let ctx = Frame {
                cues,
                at,
                t: t.clamp(0.0, 1.0),
                still: cues.motion == Motion::Still,
                banner: owner == Some(i),
                tick: now.as_millis() as u64 / 120,
                secs: run.milestone.duration().as_secs_f32(),
                reviews: self.reviews,
            };
            ctx.draw(run.milestone, &free, buf);
        }
        if cues.motion == Motion::Full {
            for p in self.pool.active() {
                let (x, y) = (p.position.x.round(), p.position.y.round());
                if x < 0.0 || y < 0.0 {
                    continue;
                }
                let (x, y) = (x as u16, y as u16);
                if free.allows(buf, x, y) {
                    buf[(x, y)].set_char(p.glyph).set_fg(p.color);
                }
            }
        }
    }

    fn burst(
        &mut self,
        at: (f32, f32),
        speed: f32,
        count: usize,
        colors: &[Color],
        glyphs: &[char],
    ) {
        self.pool.spawn(Burst {
            count,
            origin: Point { x: at.0, y: at.1 },
            velocity: Point { x: 0.0, y: 0.0 },
            spread: Point {
                x: speed,
                y: speed / 2.0,
            },
            colors,
            glyphs,
            lifetime: (Duration::from_millis(500), Duration::from_millis(1100)),
        });
    }

    /// Timed bursts: each writer tab in turn, plates flowing to Combine, fireworks for the big ones.
    fn fire_waves(&mut self, now: Duration, cues: &Cues, at: &Targets, free: &Free) {
        const G: [char; 3] = ['*', '+', '.'];
        let center = |r: Rect| (f32::from(r.x) + f32::from(r.width) / 2.0, f32::from(r.y));
        let mut running = std::mem::take(&mut self.running);
        for run in &mut running {
            let t = (now.saturating_sub(run.start).as_secs_f32()
                / run.milestone.duration().as_secs_f32())
            .clamp(0.0, 1.0);
            match run.milestone {
                Milestone::WriterLands(i) => {
                    if let Some(chip) = at.chip(i) {
                        for (n, at_t) in [0.2f32, 0.4].into_iter().enumerate() {
                            if usize::from(run.waves) == n && t >= at_t {
                                self.burst(center(chip), 7.0, 10, &[cues.gold, cues.accent], &G);
                                run.waves += 1;
                            }
                        }
                    }
                }
                Milestone::AllDone => {
                    let n = at.writers.max(1);
                    while usize::from(run.waves) < n && t >= all_done_at(usize::from(run.waves), n)
                    {
                        if let Some(chip) = at.chip(usize::from(run.waves)) {
                            self.burst(center(chip), 8.0, 12, &[cues.success, cues.gold], &G);
                        }
                        run.waves += 1;
                    }
                    if usize::from(run.waves) == n && t >= 0.8 {
                        run.waves += 1;
                        let (cx, cy) = free.centre();
                        self.burst(
                            (cx, cy),
                            16.0,
                            36,
                            &[cues.success, cues.gold, cues.accent],
                            &G,
                        );
                    }
                }
                Milestone::CombineStart => {
                    // The forge: when the flow reaches the Combine tab, it throws sparks.
                    if run.waves == 0
                        && t >= FLOW_END
                        && let Some(star) = at.star()
                    {
                        run.waves = 1;
                        self.burst(
                            center(star),
                            14.0,
                            30,
                            &[cues.gold, cues.accent, cues.warning],
                            &['*', '+', '#', '.'],
                        );
                    }
                }
                Milestone::UltimateDone | Milestone::V2Lands | Milestone::PlanReady => {
                    // Fireworks around the title card, one after another.
                    let (cx, cy) = free.centre();
                    let shots = [
                        (0.05, -18.0, -2.0),
                        (0.22, 18.0, -3.0),
                        (0.4, -9.0, 3.0),
                        (0.58, 10.0, 2.0),
                        (0.75, 0.0, -4.0),
                    ];
                    while let Some(&(when, dx, dy)) = shots.get(usize::from(run.waves)) {
                        if t < when {
                            break;
                        }
                        run.waves += 1;
                        self.burst(
                            (cx + dx, cy + dy),
                            12.0,
                            26,
                            &[cues.success, cues.gold, cues.accent, cues.warning],
                            &G,
                        );
                    }
                }
                Milestone::BlowStart => {}
            }
        }
        self.running = running;
    }

    fn start(&mut self, milestone: Milestone, now: Duration, cues: &Cues, at: &Targets) {
        if self.running.is_empty() {
            self.pool.clear();
            self.last = now;
        }
        self.running.push(Running {
            milestone,
            start: now,
            waves: 0,
        });
        if cues.motion != Motion::Full {
            return;
        }
        let (chip, colors, count, glyphs, speed): (_, Vec<Color>, usize, &[char], f32) =
            match milestone {
                Milestone::WriterLands(i) => (
                    at.chip(i),
                    vec![cues.success, cues.gold],
                    16,
                    &['*', '+', '.'],
                    4.0,
                ),
                Milestone::UltimateDone => (
                    at.star(),
                    vec![cues.success, cues.gold, cues.accent],
                    24,
                    &['*', '+', '.'],
                    9.0,
                ),
                Milestone::BlowStart => (
                    at.blow(),
                    vec![cues.warning, cues.gold, cues.accent],
                    28,
                    &['*', '#', 'x', '+'],
                    14.0,
                ),
                Milestone::V2Lands => (
                    at.blow(),
                    vec![cues.success, cues.gold],
                    14,
                    &['*', '+', '.'],
                    8.0,
                ),
                // Timed waves in `waves` carry these.
                Milestone::AllDone | Milestone::CombineStart | Milestone::PlanReady => return,
            };
        let Some(chip) = chip else { return };
        self.pool.spawn(Burst {
            count,
            origin: Point {
                x: f32::from(chip.x) + f32::from(chip.width) / 2.0,
                y: f32::from(chip.y),
            },
            velocity: Point { x: 0.0, y: 0.0 },
            // Cells are about twice as tall as wide, so the burst is flatter vertically.
            spread: Point {
                x: speed,
                y: speed / 2.0,
            },
            colors: &colors,
            glyphs,
            lifetime: (Duration::from_millis(350), Duration::from_millis(700)),
        });
    }
}

/// When the sweep reaches writer `k` of `n` in the all-done cue.
fn all_done_at(k: usize, n: usize) -> f32 {
    0.05 + 0.65 * k as f32 / n as f32
}
/// When the flow along the tab strip reaches the Combine tab.
const FLOW_END: f32 = 0.7;

/// Where a cue may write a glyph: blank cells of rows with no text, plus tab-row gaps.
struct Free {
    area: Rect,
    rows: Vec<bool>,
    tab_row: Option<u16>,
    chips: Vec<Rect>,
    first_chip: u16,
    /// Blank cells with blank neighbours (open space), computed before any cue draws.
    open: Vec<bool>,
    /// The fully blank interior row nearest the middle of the screen, for title cards.
    title_row: Option<u16>,
}
impl Free {
    fn new(buf: &Buffer, at: &Targets) -> Self {
        let area = at.area.intersection(buf.area);
        let rows = (area.y..area.bottom())
            .map(|y| {
                area.width > 2
                    && (area.x + 1..area.right() - 1)
                        .all(|x| blank(buf[(x, y)].symbol()) || is_border(buf[(x, y)].symbol()))
            })
            .collect();
        let chips: Vec<Rect> = at.chips.iter().flatten().copied().collect();
        let w = usize::from(area.width);
        let mut open = vec![false; w * usize::from(area.height)];
        for y in area.y..area.bottom() {
            for x in area.x + 1..area.right().saturating_sub(1) {
                let lo = x.saturating_sub(2).max(area.x + 1);
                let hi = (x + 2).min(area.right().saturating_sub(2));
                open[usize::from(y - area.y) * w + usize::from(x - area.x)] =
                    (lo..=hi).all(|k| blank(buf[(k, y)].symbol()));
            }
        }
        let mid = area.y + area.height / 2;
        let row_blank = |y: u16| {
            y > area.y
                && y + 1 < area.bottom()
                && area.width > 2
                && (area.x + 1..area.right() - 1).all(|x| blank(buf[(x, y)].symbol()))
        };
        // A row with blank rows above and below fits the three-row card; prefer those.
        let title_row = (area.y + 1..area.bottom().saturating_sub(1))
            .filter(|&y| row_blank(y))
            .min_by_key(|&y| (!(row_blank(y - 1) && row_blank(y + 1)), y.abs_diff(mid)));
        Self {
            open,
            title_row,
            area,
            rows,
            tab_row: at.tab_row,
            first_chip: chips.iter().map(|c| c.x).min().unwrap_or(u16::MAX),
            chips,
        }
    }
    fn allows(&self, buf: &Buffer, x: u16, y: u16) -> bool {
        let a = self.area;
        if a.width < 3 || x <= a.x || x >= a.right() - 1 || y < a.y || y >= a.bottom() {
            return false;
        }
        // A reversed blank is part of the title bar drawn this frame, not free space.
        if !blank(buf[(x, y)].symbol()) || buf[(x, y)].modifier.contains(Modifier::REVERSED) {
            return false;
        }
        self.rows[usize::from(y - a.y)]
            || self.open[usize::from(y - a.y) * usize::from(a.width) + usize::from(x - a.x)]
            || (self.tab_row == Some(y)
                && x > self.first_chip
                && !self.chips.iter().any(|c| x >= c.x && x < c.right()))
    }
}
impl Free {
    /// Middle of the open space, where fireworks go.
    fn centre(&self) -> (f32, f32) {
        let y = self.title_row.unwrap_or(self.area.y + self.area.height / 2);
        (
            f32::from(self.area.x) + f32::from(self.area.width) / 2.0,
            f32::from(y),
        )
    }
}
fn blank(symbol: &str) -> bool {
    symbol == " "
}
fn is_border(symbol: &str) -> bool {
    !symbol.is_empty()
        && symbol
            .chars()
            .all(|c| ('\u{2500}'..='\u{257f}').contains(&c))
}

#[derive(Clone, Copy)]
struct Frame<'a> {
    cues: &'a Cues,
    at: &'a Targets,
    /// Progress through the cue, 0 to 1.
    t: f32,
    still: bool,
    /// This cue owns the top-border banner this frame.
    banner: bool,
    /// Coarse clock for twinkles.
    tick: u64,
    /// How long the whole cue lasts, so typing speeds do not stretch with it.
    secs: f32,
    reviews: bool,
}

/// A review run's words for the cues that name the document.
fn said(reviews: bool, text: &'static str) -> &'static str {
    match text {
        "ULTIMATE PRD READY" if reviews => "ULTIMATE REVIEW READY",
        "Ultimate PRD ready" if reviews => "Ultimate review ready",
        "PRD ready" if reviews => "Review ready",
        _ => text,
    }
}

impl Frame<'_> {
    fn paint(&self, color: Color, extra: Modifier) -> Style {
        let style = Style::default().add_modifier(extra);
        if self.cues.color {
            style.fg(color)
        } else {
            style
        }
    }

    fn draw(&self, milestone: Milestone, free: &Free, buf: &mut Buffer) {
        let c = self.cues;
        match milestone {
            Milestone::WriterLands(i) => {
                if let Some(chip) = self.at.chip(i) {
                    self.sweep(buf, chip, c.success);
                    self.pop(buf, chip, c.success);
                }
                self.title(buf, free, milestone, c.success);
                self.pulse(buf, c.success);
                self.banner(buf, milestone, c.success);
            }
            Milestone::AllDone => {
                self.sweep_all(buf);
                self.title(buf, free, milestone, c.success);
                self.pulse(buf, c.success);
                self.banner(buf, milestone, c.success);
            }
            Milestone::CombineStart => {
                self.gather(buf);
                self.title(buf, free, milestone, c.accent);
                self.pulse(buf, c.accent);
                self.banner(buf, milestone, c.accent);
            }
            Milestone::UltimateDone => {
                if let Some(chip) = self.at.star() {
                    self.sweep(buf, chip, c.gold);
                    self.pop(buf, chip, c.success);
                }
                self.title(buf, free, milestone, c.success);
                self.pulse(buf, c.gold);
                self.banner(buf, milestone, c.success);
            }
            Milestone::PlanReady => {
                self.pulse(buf, c.gold);
                self.banner(buf, milestone, c.success);
            }
            Milestone::BlowStart => {
                if let Some(chip) = self.at.blow() {
                    self.sweep(buf, chip, c.warning);
                }
                self.banner(buf, milestone, c.warning);
            }
            Milestone::V2Lands => {
                if let Some(chip) = self.at.blow() {
                    self.sweep(buf, chip, c.gold);
                    self.pop(buf, chip, c.success);
                }
                self.title(buf, free, milestone, c.success);
                self.pulse(buf, c.gold);
                self.banner(buf, milestone, c.success);
            }
        }
    }

    /// The writer tabs light one after another, left to right; still: all of them at once.
    fn sweep_all(&self, buf: &mut Buffer) {
        let c = self.cues;
        let n = self.at.writers.max(1);
        for k in 0..self.at.writers {
            let Some(chip) = self.at.chip(k) else {
                continue;
            };
            if self.still {
                self.sweep_whole(buf, chip, c.success);
                continue;
            }
            let start = all_done_at(k, n);
            if self.t >= start {
                let local = Frame {
                    t: ((self.t - start) / 0.25).min(1.0),
                    ..*self
                };
                // Each whole chip lights in turn, then stays bold green.
                if self.t - start < 0.25 {
                    local.sweep_whole(buf, chip, c.success);
                } else {
                    let style = self.paint(c.success, Modifier::BOLD);
                    for x in chip.x..chip.right() {
                        Self::restyle(buf, x, chip.y, style);
                    }
                }
            }
        }
    }

    /// A centred title on the blank row nearest the middle; it types out from the centre,
    /// holds, and flanks itself with twinkling stars. No blank row: the top banner carries it.
    fn title(&self, buf: &mut Buffer, free: &Free, milestone: Milestone, color: Color) {
        let (Some(text), Some(y)) = (milestone.title().filter(|_| self.banner), free.title_row)
        else {
            return;
        };
        let a = free.area;
        let text = said(self.reviews, text);
        let len = text.chars().count() as u16;
        // The stars reach 9 cells either side of the words; keep all of them inside the border.
        if a.width < len + 20 {
            return;
        }
        let reveal = if self.still {
            1.0
        } else {
            (self.t * self.secs / 0.3).min(1.0)
        };
        let x0 = a.x + (a.width - len) / 2;
        let inside = |x: u16| x > a.x && x + 1 < a.right() && y > a.y && y + 1 < a.bottom();
        let shown = ((f32::from(len) * reveal).ceil() as u16).min(len);
        let lo = x0 + (len - shown) / 2;
        let style = self.paint(color, Modifier::BOLD | Modifier::REVERSED);
        for (i, ch) in text.chars().enumerate() {
            let x = x0 + i as u16;
            if x >= lo && x < lo + shown && inside(x) {
                buf[(x, y)].set_char(ch).set_style(style);
            }
        }
        if shown == len {
            // Padding either side keeps the reverse bar one cell wider than the words.
            for x in [x0 - 1, x0 + len].into_iter().filter(|&x| inside(x)) {
                buf[(x, y)].set_char(' ').set_style(style);
            }
            // A three-row card: the rows above and below join it where they are blank.
            for row in [y - 1, y + 1] {
                let span = x0 - 1..=x0 + len;
                if inside(x0 - 1)
                    && inside(x0 + len)
                    && row > a.y
                    && row + 1 < a.bottom()
                    && span.clone().all(|x| blank(buf[(x, row)].symbol()))
                {
                    for x in span {
                        buf[(x, row)].set_char(' ').set_style(style);
                    }
                }
            }
            if self.cues.motion == Motion::Full {
                let star = |k: u64| ['*', '+', '.', '+'][(self.tick + k) as usize % 4];
                for k in 0..4u16 {
                    let st = self.paint(
                        if k % 2 == 0 { self.cues.gold } else { color },
                        Modifier::BOLD,
                    );
                    let (l, r) = (x0.saturating_sub(3 + k * 2), x0 + len + 2 + k * 2);
                    if inside(l) {
                        buf[(l, y)].set_char(star(u64::from(k))).set_style(st);
                    }
                    if inside(r) {
                        buf[(r, y)].set_char(star(u64::from(k) + 2)).set_style(st);
                    }
                }
            }
        }
    }

    fn restyle(buf: &mut Buffer, x: u16, y: u16, style: Style) {
        if buf.area.contains((x, y).into()) {
            buf[(x, y)].set_style(style);
        }
    }

    /// The whole tab chip lights, reversed, for the first part of the cue and then not at all:
    /// a label is never restyled in part. Still: the whole chip, reversed.
    fn sweep(&self, buf: &mut Buffer, chip: Rect, color: Color) {
        if self.still || self.t < 0.6 {
            self.sweep_whole(buf, chip, color);
        }
    }

    /// After the flash the whole chip settles bold in the cue colour (never just its glyph).
    fn pop(&self, buf: &mut Buffer, chip: Rect, color: Color) {
        if !self.still && self.t >= 0.6 {
            let style = self.paint(color, Modifier::BOLD);
            for x in chip.x..chip.right() {
                Self::restyle(buf, x, chip.y, style);
            }
        }
    }

    /// Two quick pulses on the frame border; still: the border bold for the whole cue.
    fn pulse(&self, buf: &mut Buffer, color: Color) {
        let on = self.still || ((self.t * 4.0) as u32).is_multiple_of(2);
        if !on {
            return;
        }
        let a = self.at.area.intersection(buf.area);
        if a.width < 2 || a.height < 2 {
            return;
        }
        let style = self.paint(color, Modifier::BOLD);
        let edge = |x: u16, y: u16, buf: &mut Buffer| {
            if is_border(buf[(x, y)].symbol()) {
                buf[(x, y)].set_style(style);
            }
        };
        for x in a.x..a.right() {
            edge(x, a.y, buf);
            edge(x, a.bottom() - 1, buf);
        }
        for y in a.y..a.bottom() {
            edge(a.x, y, buf);
            edge(a.right() - 1, y, buf);
        }
    }

    /// A short phrase written over the dashes at the right end of the top border.
    fn banner(&self, buf: &mut Buffer, milestone: Milestone, color: Color) {
        let Some((long, short)) = milestone.banner().filter(|_| self.banner) else {
            return;
        };
        let a = self.at.area.intersection(buf.area);
        if a.width < 8 {
            return;
        }
        let (y, last) = (a.y, a.right() - 2);
        // The run of plain dashes ending next to the corner.
        let mut first = last + 1;
        while first > a.x + 1 && matches!(buf[(first - 1, y)].symbol(), "─" | "━" | "═") {
            first -= 1;
        }
        let room = usize::from(last + 1 - first);
        let text = [long, short]
            .into_iter()
            .map(|t| said(self.reviews, t))
            .find(|t| t.chars().count() + 3 <= room);
        let Some(text) = text else { return };
        let width = text.chars().count() as u16 + 2;
        let shown = if self.still {
            text.chars().count()
        } else {
            ((text.chars().count() as f32) * (self.t * self.secs / 0.3).min(1.0)).ceil() as usize
        };
        if shown == 0 {
            return;
        }
        let mut x = last + 1 - width;
        // A solid chip on the top border, so the cue reads from across the room.
        let style = self.paint(color, Modifier::BOLD | Modifier::REVERSED);
        buf[(x, y)].set_char(' ').set_style(style);
        x += 1;
        for (i, ch) in text.chars().enumerate() {
            if i < shown {
                buf[(x, y)].set_char(ch).set_style(style);
            }
            x += 1;
        }
        if shown == text.chars().count() {
            buf[(x, y)].set_char(' ').set_style(style);
        }
    }

    /// A comet runs along the tab strip from the first writer to the Combine tab, leaving `>`
    /// arrows in the blank gaps; the Combine tab flashes when it arrives. Still: the flash only.
    fn gather(&self, buf: &mut Buffer) {
        let Some(star) = self.at.star() else { return };
        let c = self.cues;
        if self.still || self.t >= FLOW_END {
            self.sweep_whole(buf, star, c.gold);
        }
        if self.still {
            return;
        }
        let row = star.y;
        let chips: Vec<Rect> = self
            .at
            .chips
            .iter()
            .take(self.at.writers)
            .flatten()
            .filter(|r| r.y == row)
            .copied()
            .collect();
        let Some(first) = chips.first() else { return };
        let (from, to) = (f32::from(first.x), f32::from(star.x));
        let head = from + (to - from) * (self.t / FLOW_END).min(1.0);
        let on = self.paint(c.accent, Modifier::BOLD | Modifier::REVERSED);
        let arrow = self.paint(c.accent, Modifier::BOLD);
        for x in first.x..star.x {
            let inside = chips.iter().any(|r| x >= r.x && x < r.right());
            let behind = f32::from(x) <= head;
            if inside {
                // A chip lights whole while the comet passes it, never in part.
                let lit = chips.iter().any(|r| {
                    x >= r.x
                        && x < r.right()
                        && head >= f32::from(r.x)
                        && head < f32::from(r.right()) + 5.0
                });
                if lit {
                    Self::restyle(buf, x, row, on);
                }
            } else if behind && blank(buf[(x, row)].symbol()) {
                buf[(x, row)].set_char('>').set_style(arrow);
            }
        }
    }

    fn sweep_whole(&self, buf: &mut Buffer, chip: Rect, color: Color) {
        let style = self.paint(color, Modifier::BOLD | Modifier::REVERSED);
        for x in chip.x..chip.right() {
            Self::restyle(buf, x, chip.y, style);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::widgets::{Block, Widget};

    const WRITERS: usize = 3;

    fn cues(motion: Motion) -> Cues {
        Cues {
            motion,
            color: motion != Motion::Still,
            success: Color::Green,
            accent: Color::Cyan,
            warning: Color::Red,
            gold: Color::Yellow,
        }
    }
    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// A framed screen: tab row at y=3, one text line at y=5, a blank row at y=2.
    fn screen() -> (Buffer, Targets) {
        let area = Rect::new(0, 0, 70, 9);
        let mut buf = Buffer::empty(area);
        Block::bordered().title(" Squad ").render(area, &mut buf);
        let mut chips = Vec::new();
        let mut x = 11;
        buf.set_string(1, 3, "Watching:", Style::default());
        for name in ["gemini", "opus", "grok", "Combine", "Blow it up"] {
            let w = name.len() as u16 + 4;
            buf.set_string(x, 3, format!(" v {name} "), Style::default());
            chips.push(Some(Rect::new(x, 3, w, 1)));
            x += w + 1;
        }
        buf.set_string(
            2,
            5,
            "The user needs this line of the PRD to stay",
            Style::default(),
        );
        (
            buf,
            Targets {
                area,
                tab_row: Some(3),
                chips,
                writers: WRITERS,
            },
        )
    }
    fn symbols(buf: &Buffer) -> Vec<String> {
        buf.content.iter().map(|c| c.symbol().to_owned()).collect()
    }
    fn run(m: Milestone, motion: Motion, at_ms: u64) -> (Buffer, MilestoneFx) {
        let (mut buf, at) = screen();
        let mut fx = MilestoneFx::default();
        fx.trigger(m);
        // Frame 0 stamps the cue; later frames step the clock.
        let mut now = ms(1000);
        fx.draw(now, &cues(motion), &at, &mut buf);
        while now < ms(1000 + at_ms) {
            now += ms(33);
            let (fresh, _) = screen();
            buf = fresh;
            fx.draw(now, &cues(motion), &at, &mut buf);
        }
        (buf, fx)
    }
    const ALL: [Milestone; 7] = [
        Milestone::WriterLands(1),
        Milestone::AllDone,
        Milestone::CombineStart,
        Milestone::UltimateDone,
        Milestone::BlowStart,
        Milestone::V2Lands,
        Milestone::PlanReady,
    ];

    #[test]
    fn every_cue_starts_animates_and_ends() {
        for m in ALL {
            let (clean, _) = screen();
            let mut fx = MilestoneFx::default();
            let (mut at_start, at) = screen();
            fx.trigger(m);
            assert!(fx.active(), "{m:?} queued");
            fx.draw(ms(500), &cues(Motion::Full), &at, &mut at_start);
            assert_ne!(at_start, clean, "{m:?} shows something on its first frame");
            let mut frames = std::collections::HashSet::new();
            let mut now = ms(500);
            while now < ms(500) + m.duration() {
                let (mut b, _) = screen();
                fx.draw(now, &cues(Motion::Full), &at, &mut b);
                frames.insert(format!("{b:?}"));
                now += ms(33);
            }
            assert!(
                frames.len() > 2,
                "{m:?} animates ({} distinct frames)",
                frames.len()
            );
            let (mut end, _) = screen();
            fx.draw(ms(500) + m.duration(), &cues(Motion::Full), &at, &mut end);
            assert_eq!(end, clean, "{m:?} leaves the screen as it found it");
            assert!(!fx.active(), "{m:?} is over");
            assert!(m.duration() >= ms(1500) && m.duration() <= ms(3000));
        }
    }

    #[test]
    fn cues_are_deterministic_for_the_same_clock() {
        for m in ALL {
            let (a, _) = run(m, Motion::Full, 400);
            let (b, _) = run(m, Motion::Full, 400);
            assert_eq!(a, b, "{m:?}");
        }
    }

    #[test]
    fn reduced_motion_gives_a_static_cue_with_no_particles() {
        for m in ALL {
            let (early, _) = run(m, Motion::Still, 100);
            let (late, _) = run(m, Motion::Still, 600);
            let (clean, _) = screen();
            assert_ne!(early, clean, "{m:?} still shows a cue");
            if m.duration() > ms(700) {
                // The cue holds still: the banner is complete from the first frame on.
                assert_eq!(early, late, "{m:?} does not move");
            }
            assert_eq!(symbols(&early).len(), symbols(&clean).len());
        }
    }

    #[test]
    fn mono_and_still_use_no_colour() {
        for m in ALL {
            let (buf, _) = run(m, Motion::Still, 100);
            assert!(
                buf.content.iter().all(|c| matches!(c.fg, Color::Reset)),
                "{m:?} set a colour"
            );
        }
    }

    #[test]
    fn a_review_cue_says_review() {
        for (reviews, word) in [(true, "review"), (false, "PRD")] {
            let (mut buf, at) = screen();
            let mut fx = MilestoneFx {
                reviews,
                ..Default::default()
            };
            fx.trigger(Milestone::UltimateDone);
            fx.draw(ms(1000), &cues(Motion::Still), &at, &mut buf);
            let text: String = buf.content.iter().map(|c| c.symbol()).collect();
            assert!(text.contains(&format!("Ultimate {word} ready")), "{text}");
            let title = format!("ULTIMATE {} READY", word.to_uppercase());
            assert!(text.contains(&title), "{text}");
        }
    }

    #[test]
    fn effects_never_change_the_text_the_user_needs() {
        let (clean, _) = screen();
        for motion in [Motion::Full, Motion::Lite, Motion::Still] {
            for m in ALL {
                for at in [0, 150, 300, 600, 900] {
                    let (buf, _) = run(m, motion, at);
                    for y in 0..9u16 {
                        for x in 0..70u16 {
                            let (a, b) = (buf[(x, y)].symbol(), clean[(x, y)].symbol());
                            if a == b {
                                continue;
                            }
                            // Only the top border may change a glyph, and only a dash into a letter.
                            let banner = y == 0 && b == "─";
                            // Particles go only into blank cells, never on the PRD line.
                            // Open space only: two blank cells of margin from any text.
                            let margin = (x.saturating_sub(2)..=(x + 2).min(69))
                                .all(|k| clean[(k, y)].symbol() == " ");
                            let spark = b == " "
                                && (margin || y == 0 || y == 3)
                                && a.chars().count() == 1
                                && a.chars().all(|c| c.is_ascii_graphic());
                            let particle = matches!(a, "*" | "+" | "." | "#" | "x");
                            assert!(
                                banner || spark,
                                "{m:?}/{motion:?}@{at}ms: {a:?} over {b:?} at ({x},{y})"
                            );
                            assert!(
                                !particle
                                    || motion == Motion::Full
                                    || (m == Milestone::CombineStart && motion == Motion::Lite),
                                "{m:?}/{motion:?} wrote a particle"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn banners_land_in_the_top_border_and_fall_back_when_narrow() {
        for (m, text) in [
            (Milestone::AllDone, "Squad assembled, ready to combine"),
            (Milestone::UltimateDone, "Ultimate PRD ready"),
            (Milestone::BlowStart, "Blow it up started"),
            (Milestone::V2Lands, "v2 ready"),
        ] {
            let (buf, _) = run(m, Motion::Still, 0);
            let top: String = (0..70).map(|x| buf[(x, 0)].symbol().to_owned()).collect();
            assert!(top.contains(text), "{m:?}: {top}");
            assert!(top.starts_with("┌ Squad "), "title kept: {top}");
        }
        // 24 cells wide: only the short form fits.
        let area = Rect::new(0, 0, 24, 5);
        let mut buf = Buffer::empty(area);
        Block::bordered().title(" Squad ").render(area, &mut buf);
        let at = Targets {
            area,
            ..Targets::default()
        };
        let mut fx = MilestoneFx::default();
        fx.trigger(Milestone::AllDone);
        fx.draw(ms(0), &cues(Motion::Still), &at, &mut buf);
        let top: String = (0..24).map(|x| buf[(x, 0)].symbol().to_owned()).collect();
        assert!(
            top.contains("Assembled") && !top.contains("ready to combine"),
            "{top}"
        );
    }

    #[test]
    fn a_tab_label_is_restyled_whole_or_not_at_all() {
        for m in ALL {
            for motion in [Motion::Full, Motion::Lite, Motion::Still] {
                for at_ms in (0..m.duration().as_millis() as u64).step_by(33) {
                    let (buf, _) = run(m, motion, at_ms);
                    let (_, targets) = screen();
                    for chip in targets.chips.iter().flatten() {
                        let styles: Vec<_> = (chip.x..chip.right())
                            .map(|x| (buf[(x, chip.y)].fg, buf[(x, chip.y)].modifier))
                            .collect();
                        assert!(
                            styles.windows(2).all(|w| w[0] == w[1]),
                            "{m:?} {motion:?} at {at_ms} ms restyles part of a chip: {styles:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_writer_cue_flashes_its_own_chip_only() {
        let (clean, _) = screen();
        let (buf, _) = run(Milestone::WriterLands(1), Motion::Full, 0);
        let chip = Rect::new(11 + 10 + 1, 3, 8, 1);
        let changed: Vec<u16> = (1..69).filter(|&x| buf[(x, 3)] != clean[(x, 3)]).collect();
        assert!(!changed.is_empty());
        assert!(
            changed.iter().all(|x| *x >= chip.x && *x < chip.right()),
            "{changed:?} outside {chip:?}"
        );
    }

    #[test]
    fn progress_diff_names_each_milestone_once() {
        let before = Progress {
            writers: vec![true, false, false],
            ..Progress::default()
        };
        let after = Progress {
            writers: vec![true, true, true],
            all_done: true,
            ..Progress::default()
        };
        assert_eq!(
            before.crossed(&after),
            [
                Milestone::WriterLands(1),
                Milestone::WriterLands(2),
                Milestone::AllDone
            ]
        );
        assert!(after.crossed(&after).is_empty());
        let run = Progress {
            combining: true,
            ..after.clone()
        };
        let done = Progress {
            ultimate: true,
            ..run.clone()
        };
        assert_eq!(after.crossed(&run), [Milestone::CombineStart]);
        assert_eq!(run.crossed(&done), [Milestone::UltimateDone]);
        let blow = Progress {
            blowing: true,
            ..done.clone()
        };
        let v2 = Progress {
            v2: true,
            ..blow.clone()
        };
        assert_eq!(done.crossed(&blow), [Milestone::BlowStart]);
        assert_eq!(blow.crossed(&v2), [Milestone::V2Lands]);
    }

    #[test]
    fn motion_follows_level_and_colour() {
        assert_eq!(Motion::resolve(FxLevel::Off, false), Motion::Still);
        assert_eq!(Motion::resolve(FxLevel::Full, true), Motion::Still);
        assert_eq!(Motion::resolve(FxLevel::Lite, false), Motion::Lite);
        assert_eq!(Motion::resolve(FxLevel::Full, false), Motion::Full);
    }

    /// Every frame of a cue: the changed symbols against the plain screen.
    fn frames(m: Milestone, motion: Motion) -> Vec<(u64, Buffer)> {
        let (mut buf, at) = screen();
        let mut fx = MilestoneFx::default();
        fx.trigger(m);
        let mut now = ms(1000);
        let mut out = Vec::new();
        fx.draw(now, &cues(motion), &at, &mut buf);
        out.push((0, buf));
        while now < ms(1000) + m.duration() {
            now += ms(33);
            let (mut fresh, _) = screen();
            fx.draw(now, &cues(motion), &at, &mut fresh);
            out.push(((now - ms(1000)).as_millis() as u64, fresh));
        }
        out
    }

    #[test]
    fn every_milestone_lasts_between_1_5_and_3_seconds() {
        for m in ALL {
            let d = m.duration();
            assert!(d >= ms(1500) && d <= ms(3000), "{m:?} lasts {d:?}");
        }
    }

    /// A bordered WxH screen with a tab row and one chip, as the app lays it out.
    fn sized(w: u16, h: u16) -> (Buffer, Targets) {
        let area = Rect::new(0, 0, w, h);
        let mut buf = Buffer::empty(area);
        Block::bordered().render(area, &mut buf);
        let chips = if w > 14 && h > 4 {
            buf.set_string(2, 2, " v a ", Style::default());
            vec![Some(Rect::new(2, 2, 5, 1)); 3]
        } else {
            Vec::new()
        };
        let at = Targets {
            area,
            tab_row: (h > 4).then_some(2),
            chips,
            writers: 1,
        };
        (buf, at)
    }

    /// Width and height axes for the render sweeps. The default run keeps the
    /// boundary sizes (smallest, largest, odd, 80x24 and 160x45); the exhaustive
    /// 10..=60 by 5..=30 grid runs from the `#[ignore]`d twin test.
    fn sweep_axes(full: bool) -> (Vec<u16>, Vec<u16>) {
        if full {
            ((10..=60).collect(), (5..=30).collect())
        } else {
            (vec![10, 11, 33, 60, 80, 160], vec![5, 6, 17, 24, 30, 45])
        }
    }

    fn no_cue_ever_writes_on_or_outside_the_border_at_any_size_at(ws: &[u16], hs: &[u16]) {
        let all = [
            Milestone::WriterLands(0),
            Milestone::AllDone,
            Milestone::CombineStart,
            Milestone::UltimateDone,
            Milestone::BlowStart,
            Milestone::V2Lands,
            Milestone::PlanReady,
        ];
        for &w in ws {
            for &h in hs {
                for m in all {
                    for motion in [Motion::Full, Motion::Lite, Motion::Still] {
                        let (clean, at) = sized(w, h);
                        let mut fx = MilestoneFx::default();
                        fx.trigger(m);
                        let mut now = ms(1000);
                        let total = m.duration();
                        let mut t = 0;
                        while t <= total.as_millis() as u64 + 200 {
                            let mut buf = clean.clone();
                            fx.draw(now, &cues(motion), &at, &mut buf);
                            for y in 0..h {
                                for x in 0..w {
                                    let edge = x == 0 || y == 0 || x == w - 1 || y == h - 1;
                                    let banner = y == 0 && clean[(x, y)].symbol() == "\u{2500}";
                                    if edge && !banner {
                                        assert_eq!(
                                            buf[(x, y)].symbol(),
                                            clean[(x, y)].symbol(),
                                            "{m:?} {motion:?} {w}x{h} t={t} wrote the border at ({x},{y})"
                                        );
                                    }
                                }
                            }
                            t += 100;
                            now += ms(100);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn no_cue_ever_writes_on_or_outside_the_border_at_any_size() {
        let (ws, hs) = sweep_axes(false);
        no_cue_ever_writes_on_or_outside_the_border_at_any_size_at(&ws, &hs);
    }

    #[test]
    #[ignore = "exhaustive 10..=60 by 5..=30 sweep; run with --ignored (nightly CI)"]
    fn no_cue_ever_writes_on_or_outside_the_border_at_any_size_exhaustive() {
        let (ws, hs) = sweep_axes(true);
        no_cue_ever_writes_on_or_outside_the_border_at_any_size_at(&ws, &hs);
    }

    #[test]
    fn every_effect_fires_and_only_writes_blank_cells_or_border_banners() {
        let (plain, _) = screen();
        for m in ALL {
            let mut wrote = 0;
            for (t, f) in frames(m, Motion::Full) {
                for y in 0..plain.area.height {
                    for x in 0..plain.area.width {
                        let (was, now) = (plain[(x, y)].symbol(), f[(x, y)].symbol());
                        if was == now {
                            continue;
                        }
                        wrote += 1;
                        let banner = y == 0 && was == "\u{2500}";
                        assert!(
                            banner || was == " ",
                            "{m:?} at {t} ms overwrote {was:?} with {now:?} at ({x},{y})"
                        );
                    }
                }
            }
            assert!(wrote > 0, "{m:?} fired nothing");
        }
    }

    #[test]
    fn full_motion_throws_particles_and_reduced_motion_writes_no_sparks() {
        let (plain, _) = screen();
        let sparks = |f: &Buffer| {
            (0..plain.area.height)
                .flat_map(|y| (0..plain.area.width).map(move |x| (x, y)))
                .filter(|&(x, y)| {
                    plain[(x, y)].symbol() == " "
                        && matches!(f[(x, y)].symbol(), "*" | "+" | "." | "#")
                })
                .count()
        };
        for m in [
            Milestone::WriterLands(1),
            Milestone::AllDone,
            Milestone::CombineStart,
            Milestone::UltimateDone,
            Milestone::PlanReady,
        ] {
            let full = frames(m, Motion::Full).iter().map(|(_, f)| sparks(f)).max();
            assert!(full > Some(0), "{m:?} has no sparks in Full");
            for motion in [Motion::Lite, Motion::Still] {
                let most = frames(m, motion).iter().map(|(_, f)| sparks(f)).max();
                assert_eq!(most, Some(0), "{m:?} {motion:?} must have no sparks");
            }
        }
    }

    #[test]
    fn the_title_card_sits_on_a_blank_row_and_holds_for_two_seconds() {
        let (plain, _) = screen();
        let blank_rows: Vec<u16> = (1..plain.area.height - 1)
            .filter(|&y| (1..plain.area.width - 1).all(|x| plain[(x, y)].symbol() == " "))
            .collect();
        let row_text = |f: &Buffer, y: u16| -> String {
            (0..f.area.width).map(|x| f[(x, y)].symbol()).collect()
        };
        for (m, want) in [
            (Milestone::AllDone, "SQUAD ASSEMBLED"),
            (Milestone::UltimateDone, "ULTIMATE PRD READY"),
        ] {
            for motion in [Motion::Full, Motion::Lite, Motion::Still] {
                let shown: Vec<u64> = frames(m, motion)
                    .into_iter()
                    .filter(|(_, f)| blank_rows.iter().any(|&y| row_text(f, y).contains(want)))
                    .map(|(t, _)| t)
                    .collect();
                assert!(!shown.is_empty(), "{m:?} {motion:?} has no title");
                let held = shown.last().unwrap() - shown.first().unwrap();
                if m == Milestone::UltimateDone {
                    assert!(held >= 1800, "{m:?} {motion:?} holds {held} ms");
                }
            }
        }
        // The user's text row is never the title row.
        let text_row = 5;
        assert!(!blank_rows.contains(&text_row));
    }

    #[test]
    fn combine_flow_runs_from_the_writers_to_the_combine_tab() {
        let (plain, _) = screen();
        let arrows = |f: &Buffer| (0..70u16).filter(|&x| f[(x, 3)].symbol() == ">").count();
        let all = frames(Milestone::CombineStart, Motion::Full);
        let early = arrows(&all[3].1);
        let late = arrows(&all[all.len() * 6 / 10].1);
        assert!(late > early, "the flow advances: {early} then {late}");
        for (_, f) in &all {
            for x in 0..70u16 {
                if f[(x, 3)].symbol() == ">" {
                    assert_eq!(plain[(x, 3)].symbol(), " ", "arrows only in gaps");
                }
            }
        }
        // Reduced motion: the Combine chip is lit, nothing travels.
        let still = frames(Milestone::CombineStart, Motion::Still);
        assert!(still.iter().all(|(_, f)| arrows(f) == 0));
    }

    #[test]
    fn all_done_lights_the_writer_tabs_one_after_another() {
        let all = frames(Milestone::AllDone, Motion::Full);
        let (plain, at) = screen();
        let lit = |f: &Buffer, k: usize| {
            let c = at.chip(k).unwrap();
            (c.x..c.right()).any(|x| f[(x, 3)].modifier.contains(Modifier::REVERSED))
        };
        let first_lit = |k: usize| all.iter().position(|(_, f)| lit(f, k));
        let (a, b, c) = (first_lit(0), first_lit(1), first_lit(2));
        assert!(a.is_some() && b.is_some() && c.is_some());
        assert!(a < b && b < c, "{a:?} {b:?} {c:?}");
        let _ = plain;
    }

    #[test]
    fn small_cues_carry_a_title_card_and_a_solid_banner() {
        for (m, title) in [
            (Milestone::WriterLands(0), "WRITER IN"),
            (Milestone::CombineStart, "COMBINING"),
        ] {
            let (buf, _) = run(m, Motion::Still, 100);
            let rows: Vec<String> = (0..9u16)
                .map(|y| {
                    (0..70u16)
                        .map(|x| buf[(x, y)].symbol().to_owned())
                        .collect()
                })
                .collect();
            assert!(rows.iter().any(|r| r.contains(title)), "{m:?}: {rows:?}");
            let banner = (0..70u16).any(|x| {
                buf[(x, 0)].modifier.contains(Modifier::REVERSED) && buf[(x, 0)].symbol() != " "
            });
            assert!(banner, "{m:?} banner is a solid chip");
        }
    }

    #[test]
    fn the_title_card_is_three_rows_where_the_rows_around_it_are_blank() {
        let (mut buf, at) = screen();
        for y in 3..=5u16 {
            for x in 1..69u16 {
                buf[(x, y)].set_char(' ');
            }
        }
        let mut fx = MilestoneFx::default();
        fx.trigger(Milestone::V2Lands);
        fx.draw(ms(1000), &cues(Motion::Still), &at, &mut buf);
        let reversed_rows = (1..8u16)
            .filter(|&y| {
                (1..69u16).any(|x| {
                    buf[(x, y)].modifier.contains(Modifier::REVERSED) && buf[(x, y)].symbol() == " "
                })
            })
            .count();
        assert!(reversed_rows >= 3, "{reversed_rows} rows of card");
    }
}
