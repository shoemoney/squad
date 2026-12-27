//! Model Debate: two models argue a question you type, a third judges them blind, and you can
//! save the whole thing. `Debate` is the screen's state machine; the app gives it keys and
//! engine events and draws it with [`Debate::render`]. The engine side is in [`runner`], the
//! rules and prompts in [`rules`].
pub mod rules;
pub mod runner;
pub mod saved;
pub(crate) mod seats;
mod view;

use crate::{
    app::Look,
    engine::Cmd,
    money::{Cost, Quote},
    plain,
    stream::{StreamText, Transcript, ViewState},
};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use rules::{Outcome, Positions, Side, Turn, Verdict};
use runner::{DebateCmd, DebateEv, Decision, ModelRow, Setup, TurnEv};
use squad_ui::fx::{battle::Battle, milestone::Motion};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
use tokio::sync::mpsc::UnboundedSender;

/// What a key asks the app to do.
#[derive(Debug, PartialEq, Eq)]
pub enum Out {
    None,
    /// Back to the start menu.
    Menu,
    Quit,
    /// Back to the saved-plan list.
    Saved,
    /// Shift+Y: the app flips YOLO and hands the new state back with [`Debate::set_yolo`].
    Yolo,
    /// A new debate on this question, from the start menu's quick path.
    Again(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Fetching the model list.
    Loading,
    CatalogFailed,
    /// Picking model 1, model 2, then the judge (0, 1, 2).
    Pick(usize),
    Rounds,
    Prompt,
    Pricing {
        summary: bool,
    },
    Consent {
        summary: bool,
    },
    Live,
    /// The judge has ruled: the winner reveal.
    Ruling,
    End,
    Summarizing,
    /// A saved debate in the reader.
    Saved,
}

/// One live text: what was sent and what came back.
#[derive(Debug, Default)]
pub struct Pane {
    pub transcript: Transcript,
    pub view: ViewState,
    /// "rate limited, retrying in 5 s": shown until the call moves on.
    pub retry: Option<String>,
    /// When the call that is streaming here started, and the clock at the last draw.
    pub since: Option<Duration>,
    pub now: Duration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    Keep,
    Recheck,
    Consent,
    SeatBack,
    ConsentBack,
    FinishAndJudge,
    Leave,
    Retry,
    Fallback,
    SkipJudge,
}

/// A small list of choices drawn over the live screen.
#[derive(Debug)]
pub struct Overlay {
    pub title: String,
    pub note: String,
    options: Vec<(String, Act)>,
    pub selected: usize,
    /// A failure waiting for an answer; Esc cannot close it.
    failure: bool,
}
impl Overlay {
    pub fn labels(&self) -> impl Iterator<Item = &str> {
        self.options.iter().map(|o| o.0.as_str())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TurnState {
    Waiting,
    Running,
    Done,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Debating,
    Judging,
    Over,
}

/// Everything about the debate that is running or ran.
pub struct Live {
    pub question: String,
    pub positions: Positions,
    pub rounds: usize,
    pub models: [String; 2],
    pub judge: String,
    pub names: [String; 2],
    pub panes: [Pane; 2],
    pub judge_pane: Pane,
    pub states: Vec<TurnState>,
    pub current: Option<usize>,
    pub transcript: Vec<Turn>,
    pub stage: Stage,
    /// The side shown when the screen is too narrow for two columns.
    pub focus: usize,
    pub overlay: Option<Overlay>,
    pub verdict: Option<Verdict>,
    pub cost: Cost,
    /// The latest battle-style line and when it started.
    pub cue: Option<(String, Duration)>,
    /// The round that just ended and when.
    pub round_flash: Option<(usize, Duration)>,
}

pub struct Debate {
    cmd: UnboundedSender<Cmd>,
    base: PathBuf,
    pub yolo: bool,
    /// The debate or summary now running (or about to) was started with YOLO on and the user has
    /// not opted out since. Only then may a paid step skip its price screen.
    yolo_run: bool,
    pub phase: Phase,
    /// The id of the price and run the screen is waiting on; 0 when none.
    id: u64,
    pub notice: Option<String>,
    pub recovery: Option<Overlay>,
    recovery_key_at: Duration,
    pub seat_notes: Vec<String>,
    pub routed: bool,
    pub seat_price_scroll: u16,
    pub seat_price_max_scroll: std::cell::Cell<u16>,
    catalog: Vec<ModelRow>,
    pub catalog_error: Option<String>,
    /// What a debate starts with: the built-in models, or the `.env` overrides.
    pub defaults: rules::Defaults,
    /// Started from "Start Debate": the question box shows the defaults and a way to change them.
    pub quick: bool,
    /// The pick flow was opened from the question box, so it ends there.
    from_prompt: bool,
    /// Which of the three default models (0, 1, 2) the catalog does not list.
    pub missing: Vec<usize>,
    pub saved_view: Option<saved::SavedView>,
    pub picks: [String; 3],
    pub filter: String,
    pub selected: usize,
    pub rounds: usize,
    pub prompt: String,
    cursor: usize,
    hint_seed: usize,
    setup: Option<Setup>,
    pub quote: Option<Quote>,
    pub live: Option<Live>,
    pub end_sel: usize,
    pub summary_pane: Pane,
    summary_text: Option<String>,
    /// Where this debate's files go, claimed on the first save.
    out_dir: Option<(PathBuf, String)>,
    pub saved: Vec<PathBuf>,
    pub show_prompt: bool,
    pub show_details: bool,
    /// Show the models' reasoning in the live panes (folded to "thinking…" by default).
    pub show_thinking: bool,
    /// The judge's raw ruling (a spoiler) while it is still weighing: only `t` opens it.
    pub show_raw_ruling: bool,
    /// What the end screen has already done, so it can mark it and move the recommendation on.
    pub log_saved: bool,
    pub summary_saved: bool,
    /// The summary's own cost; the debate's is in `live.cost`.
    pub summary_cost: Cost,
    /// The judge's own call, shown instead of the ruling.
    pub ruling_call: bool,
    pub ruling_scroll: u16,
    pub reveal_at: Duration,
    /// Enter was pressed during the reveal: show everything now.
    pub skip_reveal: bool,
    /// Reduced motion or mono: no timed reveal.
    pub still: bool,
    battle: Battle,
    pub clock: Duration,
}

/// The end screen's list as it stands: what is saved is marked, and the recommendation moves on
/// to the next step (Summarize, then Start Fresh).
impl Debate {
    pub fn end_recommended(&self) -> usize {
        if self.summary_saved { 0 } else { 2 }
    }

    pub fn end_labels(&self) -> [String; 4] {
        let rec = self.end_recommended();
        let mark = |i: usize, base: &str, saved: bool| {
            let mut s = base.to_owned();
            if rec == i {
                s.push_str(" (recommended)");
            }
            if saved {
                s.push_str(" ✓ saved");
            }
            s
        };
        [
            mark(0, "🔄 Start Fresh", false),
            mark(1, "💾 Save Log", self.log_saved),
            mark(2, "📝 Summarize and Save Log", self.summary_saved),
            mark(3, "🚪 Exit", false),
        ]
    }

    /// `Debate $x · Summary $y · Total $z` once a summary has cost something.
    pub fn cost_line(&self) -> String {
        let debate = self.live.as_ref().map(|l| l.cost).unwrap_or_default();
        if self.summary_cost == Cost::default() {
            return format!("{} spent on this debate", debate.label());
        }
        let unknown = debate.unknown || self.summary_cost.unknown;
        // Actual spend rounds half-up like the rest of the screen; a bound rounds up.
        let part = if unknown { shown_micros } else { spent_micros };
        let total = Cost {
            micros: part(debate.micros) + part(self.summary_cost.micros),
            unknown,
        };
        let total_label = if total.unknown {
            format!("up to {} (cost not reported)", fmt_shown(total.micros))
        } else {
            fmt_shown(total.micros)
        };
        format!(
            "Debate {} · Summary {} · Total {}",
            debate.label(),
            self.summary_cost.label(),
            total_label
        )
    }
}

/// A total summed from `shown_micros` parts, written exactly (4 decimals unless it is whole
/// cents), so a total over $1 never rounds away from what its parts add up to.
pub fn fmt_shown(micros: crate::money::Micros) -> String {
    if micros == 0 || micros.is_multiple_of(10_000) {
        crate::money::fmt_usd(micros)
    } else {
        format!("${:.4}", micros as f64 / 1_000_000.0)
    }
}

/// The amount `fmt_usd` actually shows for `micros` (it always rounds up). Totals are summed from
/// these, so the parts on screen add up to the total on screen.
pub fn shown_micros(micros: crate::money::Micros) -> crate::money::Micros {
    if micros < 1_000_000 {
        micros.div_ceil(100) * 100
    } else {
        micros.div_ceil(10_000) * 10_000
    }
}

/// The amount `fmt_spent` shows for money actually spent (half-up), so parts add up to the total.
pub fn spent_micros(micros: crate::money::Micros) -> crate::money::Micros {
    if micros < 1_000_000 {
        (micros + 50) / 100 * 100
    } else {
        (micros + 5_000) / 10_000 * 10_000
    }
}

/// Where the winner reveal begins to build, and when each beat lands.
pub const BEAT_WINNER: Duration = Duration::from_millis(900);
pub const BEAT_NAMES: Duration = Duration::from_millis(2600);

impl Debate {
    /// Open the debate screens and ask the engine for the model list.
    pub fn open(
        cmd: UnboundedSender<Cmd>,
        base: PathBuf,
        yolo: bool,
        defaults: rules::Defaults,
        quick: bool,
    ) -> Self {
        let base = std::path::absolute(&base).unwrap_or(base);
        let d = Self {
            cmd,
            base,
            yolo,
            yolo_run: false,
            phase: Phase::Loading,
            id: 0,
            notice: None,
            recovery: None,
            recovery_key_at: Duration::ZERO,
            seat_notes: vec![],
            routed: false,
            seat_price_scroll: 0,
            seat_price_max_scroll: std::cell::Cell::new(0),
            catalog: Vec::new(),
            catalog_error: None,
            rounds: defaults.rounds,
            defaults,
            quick,
            from_prompt: false,
            missing: Vec::new(),
            saved_view: None,
            picks: Default::default(),
            filter: String::new(),
            selected: 0,
            prompt: String::new(),
            cursor: 0,
            hint_seed: rand::random_range(0..rules::HINTS.len()),
            setup: None,
            quote: None,
            live: None,
            end_sel: 2,
            summary_pane: Pane::default(),
            summary_text: None,
            out_dir: None,
            saved: Vec::new(),
            show_prompt: false,
            show_details: false,
            show_thinking: false,
            show_raw_ruling: false,
            log_saved: false,
            summary_saved: false,
            summary_cost: Cost::default(),
            ruling_call: false,
            ruling_scroll: 0,
            reveal_at: Duration::ZERO,
            skip_reveal: false,
            still: false,
            battle: Battle::default(),
            clock: Duration::ZERO,
        };
        d.send(DebateCmd::Catalog);
        d
    }

    /// A saved debate, read from `dir`, for the reader. No model is called.
    pub fn open_saved(
        cmd: UnboundedSender<Cmd>,
        base: PathBuf,
        yolo: bool,
        defaults: rules::Defaults,
        dir: PathBuf,
    ) -> Result<Self, String> {
        let view = saved::SavedView::load(dir)?;
        let mut d = Self::open_idle(cmd, base, yolo, defaults);
        d.out_dir = Some((view.dir.clone(), view.stem.clone()));
        d.saved_view = Some(view);
        d.phase = Phase::Saved;
        Ok(d)
    }

    fn open_idle(
        cmd: UnboundedSender<Cmd>,
        base: PathBuf,
        yolo: bool,
        defaults: rules::Defaults,
    ) -> Self {
        // `open` asks the engine for the model list; the reader does not need it.
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let mut d = Self::open(tx, base, yolo, defaults, false);
        d.cmd = cmd;
        d
    }

    /// Fill the question box (a new debate on a saved question).
    pub fn set_question(&mut self, question: &str) {
        self.prompt = question.to_owned();
        self.cursor = self.prompt.len();
    }

    /// The app flipped YOLO.
    pub fn set_yolo(&mut self, on: bool) {
        self.yolo = on;
        if !on {
            self.yolo_run = false;
        }
    }

    /// Whether a quote may be approved without its price screen.
    pub fn auto_approves(&self) -> bool {
        self.yolo && self.yolo_run
    }

    /// Drop the price in flight or on screen; its late events no longer count.
    fn decline(&mut self) {
        self.send(DebateCmd::Decline);
        self.id = 0;
    }

    /// Stop the run: the engine settles the call in flight and releases the hold, and anything
    /// it said that is still on its way here is ignored.
    fn stop_run(&mut self) {
        self.send(DebateCmd::Stop);
        self.id = 0;
    }

    fn send(&self, cmd: DebateCmd) {
        let _ = self.cmd.send(Cmd::Debate(cmd));
    }

    pub fn motion(look: &Look) -> Motion {
        Motion::resolve(look.level, look.no_color)
    }

    /// The faded example in the prompt box at this moment.
    pub fn hint(&self) -> &'static str {
        rules::hint_at(self.hint_seed, self.clock)
    }
    pub fn prompt_cursor(&self) -> usize {
        self.cursor
    }
    pub fn default_id(&self, slot: usize) -> &str {
        &self.defaults.ids[slot.min(2)]
    }

    /// The models in the debate now, by display name: `GPT Sol vs Gemini Neon, judged by Opus`.
    pub fn who_parts(&self) -> (String, String) {
        let label = |id: &str| {
            self.catalog
                .iter()
                .find(|r| r.id == id)
                .map_or_else(|| rules::label(id), |r| r.label.clone())
        };
        (
            format!(
                "{} vs {} · 🔨 judged by {}",
                label(&self.picks[0]),
                label(&self.picks[1]),
                label(&self.picks[2])
                    .strip_prefix("Claude ")
                    .map_or_else(|| label(&self.picks[2]), str::to_owned),
            ),
            format!(
                "{} round{} · all on low reasoning",
                self.rounds,
                if self.rounds == 1 { "" } else { "s" }
            ),
        )
    }

    /// The label of one pick, for "not available" lines.
    pub fn pick_label(&self, slot: usize) -> String {
        rules::short_label(&self.picks[slot.min(2)])
    }

    fn check_missing(&mut self) {
        self.missing = (0..3)
            .filter(|s| {
                !self.catalog.iter().any(|r| r.id == self.picks[*s])
                    || (*s == 1 && self.picks[1] == self.picks[0])
            })
            .collect();
    }

    /// The plain line for a pick that needs changing.
    pub fn pick_problem(&self, slot: usize) -> String {
        let role = ["Model 1", "Model 2", "The judge"][slot.min(2)];
        if slot == 1 && self.picks[1] == self.picks[0] {
            format!(
                "{role} is the same as Model 1 ({}). Pick a different one.",
                self.pick_label(1)
            )
        } else {
            format!(
                "{role} ({}) is not on OpenRouter right now.",
                self.pick_label(slot)
            )
        }
    }
    /// Whether anything on screen moves without a key or an engine event.
    pub fn animating(&self, look: &Look, clock: Duration) -> bool {
        if Self::motion(look) == Motion::Still {
            return false;
        }
        match self.phase {
            Phase::Loading | Phase::Pricing { .. } | Phase::Summarizing => true,
            Phase::Saved => false,
            Phase::Prompt => self.prompt.is_empty(),
            Phase::Live => self.live.as_ref().is_some_and(|l| {
                l.current.is_some()
                    || l.cue
                        .as_ref()
                        .is_some_and(|c| clock < c.1 + Duration::from_secs(2))
            }),
            Phase::Ruling => clock < self.reveal_at + BEAT_NAMES + Duration::from_secs(5),
            _ => false,
        }
    }

    // ---- the model lists ----

    /// The rows of the current pick list, defaults first, filtered by what was typed.
    pub fn rows(&self, slot: usize) -> Vec<&ModelRow> {
        let words: Vec<String> = self
            .filter
            .split_whitespace()
            .map(str::to_lowercase)
            .collect();
        let mut rows: Vec<&ModelRow> = self
            .catalog
            .iter()
            .filter(|r| slot != 1 || r.id != self.picks[0])
            .filter(|r| {
                let hay = format!("{} {}", r.id, r.label).to_lowercase();
                words.iter().all(|w| hay.contains(w.as_str()))
            })
            .collect();
        let default = self.default_id(slot);
        rows.sort_by_key(|r| {
            (
                r.id != default,
                !r.id.starts_with('~'),
                r.label.to_lowercase(),
            )
        });
        rows
    }

    pub fn round_rows(&self) -> Vec<usize> {
        (1..=rules::MAX_ROUNDS)
            .filter(|n| n.to_string().starts_with(&self.filter))
            .collect()
    }

    // ---- engine events ----

    pub fn event(&mut self, ev: DebateEv, clock: Duration) {
        self.clock = clock;
        match ev {
            DebateEv::Catalog(rows) => {
                self.catalog = rows;
                if self.phase == Phase::Loading {
                    if self.quick {
                        if self.picks[0].is_empty() {
                            self.picks = self.defaults.ids.clone();
                        }
                        self.check_missing();
                        if self.defaults.mirror_fixed {
                            self.notice = Some(
                                "The .env gave both debaters the same model, so Model 2 is back to the built-in one."
                                    .into(),
                            );
                        }
                        self.phase = Phase::Prompt;
                    } else {
                        self.go_pick(0);
                    }
                }
            }
            DebateEv::CatalogFailed(e) => {
                self.catalog_error = Some(e);
                self.phase = Phase::CatalogFailed;
                self.selected = 0;
            }
            DebateEv::Seats(seats) => {
                self.routed = true;
                self.yolo_run = false;
                self.seat_notes = seats.notes();
                for line in &seats.cli {
                    let model = format!("cli:{}", line.kind.bin_name());
                    if let Some(setup) = &mut self.setup {
                        match line.who.as_str() {
                            "Debater A" => setup.a = model.clone(),
                            "Debater B" => setup.b = model.clone(),
                            "Judge" => setup.judge = model.clone(),
                            _ => {}
                        }
                    }
                    if let Some(live) = &mut self.live {
                        match line.who.as_str() {
                            "Debater A" => live.models[0] = model,
                            "Debater B" => live.models[1] = model,
                            "Judge" => live.judge = model,
                            _ => {}
                        }
                        live.names = rules::names(&live.models[0], &live.models[1]);
                    }
                }
                self.seat_price_scroll = 0;
            }
            DebateEv::SeatIssue { role, problems } => {
                self.routed = true;
                self.yolo_run = false;
                let note = problems
                    .iter()
                    .map(|p| p.detail.as_str())
                    .collect::<Vec<_>>()
                    .join("; ");
                self.recovery = Some(Overlay {
                    title: role.title().into(),
                    note,
                    options: role
                        .recovery_choices(&problems)
                        .into_iter()
                        .zip([Act::Fallback, Act::Recheck, Act::SeatBack])
                        .map(|(s, a)| (s.into(), a))
                        .collect(),
                    selected: role
                        .recovery_choices(&problems)
                        .iter()
                        .position(|s| s.contains("(recommended)"))
                        .unwrap_or(0),
                    failure: true,
                });
                if let Some(live) = &mut self.live {
                    live.overlay = None;
                }
            }
            DebateEv::SeatConsent {
                role,
                quote,
                recovery,
                can_fallback,
            } => {
                self.routed = true;
                self.yolo_run = false;
                self.recovery_key_at = clock;
                self.recovery = Some(Overlay {
                    title: if recovery {
                        role.title().into()
                    } else {
                        quote.title.clone()
                    },
                    note: format!(
                        "{} · {} · up to {} including retries. Pause briefly, then use a fresh keypress to approve. Nothing is sent until approval.",
                        quote.title,
                        quote
                            .lines
                            .iter()
                            .map(|l| l.model.as_str())
                            .collect::<Vec<_>>()
                            .join(", "),
                        crate::money::fmt_usd(quote.total())
                    ),
                    options: {
                        let mut options = vec![(
                            "Approve OpenRouter price and continue (recommended)".into(),
                            Act::Consent,
                        )];
                        if can_fallback {
                            options.push(("Use another configured model".into(), Act::Fallback));
                        }
                        if recovery {
                            options.push(("Back to the choices".into(), Act::ConsentBack));
                        }
                        options.push(("Stop".into(), Act::SeatBack));
                        options
                    },
                    selected: 0,
                    failure: true,
                });
            }
            DebateEv::Pricing => {
                self.recovery = None;
            }
            DebateEv::Quote { quote, summary } => {
                if self.phase != (Phase::Pricing { summary }) {
                    return;
                }
                if self.auto_approves() {
                    self.quote = Some(quote);
                    self.approve(summary);
                } else {
                    self.quote = Some(quote);
                    self.phase = Phase::Consent { summary };
                }
            }
            DebateEv::Failed(message) => {
                let message = plain::summarize(&message).unwrap_or(message);
                self.quote = None;
                match self.phase {
                    Phase::Pricing { summary: true }
                    | Phase::Consent { summary: true }
                    | Phase::Summarizing => {
                        self.notice = Some(message);
                        self.phase = self.after_summary();
                    }
                    _ if self.routed
                        && self
                            .live
                            .as_ref()
                            .is_some_and(|live| !live.transcript.is_empty()) =>
                    {
                        if let Some(live) = &mut self.live {
                            live.current = None;
                            live.overlay = None;
                            live.stage = Stage::Over;
                        }
                        self.phase = Phase::End;
                        self.end_sel = 1;
                        self.notice = Some(match self.save_log() {
                            Ok(path) => {
                                self.log_saved = true;
                                format!("{message}\nSaved completed turns: {}", path.display())
                            }
                            Err(e) => format!("{message}\n{e}"),
                        });
                    }
                    _ => {
                        self.notice = Some(message);
                        self.live = None;
                        self.phase = Phase::Prompt;
                    }
                }
            }
            DebateEv::Started => {}
            DebateEv::For(id, inner) => {
                if id == self.id {
                    self.event(*inner, clock);
                }
            }
            DebateEv::Turn(i, ev) => self.turn_event(i, ev),
            DebateEv::Judge(ev) => self.judge_event(ev),
            DebateEv::Summary(ev) => self.summary_event(ev),
            DebateEv::Finished => self.finished(),
        }
    }

    fn cue(&mut self, text: String) {
        let at = self.clock;
        if let Some(live) = &mut self.live {
            live.cue = Some((text, at));
        }
    }

    fn turn_event(&mut self, i: usize, ev: TurnEv) {
        let clock = self.clock;
        let routed = self.routed;
        let Some(live) = &mut self.live else { return };
        let side = rules::speaker(i);
        let name = live.names[side.index()].clone();
        let mut cue = None;
        match &ev {
            TurnEv::Running => {
                live.current = Some(i);
                if let Some(s) = live.states.get_mut(i) {
                    *s = TurnState::Running;
                }
                live.focus = side.index();
                live.panes[side.index()].since = Some(clock);
                cue = Some(if i.is_multiple_of(2) {
                    format!("🎤 {name} opens round {}…", rules::round_of(i))
                } else {
                    format!("🔥 {name} fires back!")
                });
            }
            TurnEv::Fallback(model) => {
                cue = Some(format!("→ {model} steps in for Debater {}", side.letter()));
            }
            TurnEv::Done {
                text,
                model,
                cost,
                warning,
            } => {
                let pane = &mut live.panes[side.index()];
                if let Some(w) = warning {
                    pane.transcript.note(false, w);
                }
                live.current = None;
                if let Some(s) = live.states.get_mut(i) {
                    *s = TurnState::Done;
                }
                live.cost.micros += cost.micros;
                live.cost.unknown |= cost.unknown;
                if live.models[side.index()] != *model {
                    live.models[side.index()] = model.clone();
                    live.names = rules::names(&live.models[0], &live.models[1]);
                }
                live.transcript.push(Turn {
                    backend: routed.then(|| model.clone()),
                    round: rules::round_of(i),
                    side,
                    text: text.clone(),
                });
                if i % 2 == 1 {
                    live.round_flash = Some((rules::round_of(i), clock));
                    cue = Some(format!("🔔 Round {} over!", rules::round_of(i)));
                }
            }
            TurnEv::Failed {
                reason,
                cost,
                can_fallback,
                ..
            } => {
                live.panes[side.index()].transcript.note(true, reason);
                live.current = None;
                if let Some(s) = live.states.get_mut(i) {
                    *s = TurnState::Failed;
                }
                live.cost.micros += cost.micros;
                live.cost.unknown |= cost.unknown;
                let mut options = vec![("Try again (recommended)".to_owned(), Act::Retry)];
                if *can_fallback {
                    options.push(("Swap in the fallback model".to_owned(), Act::Fallback));
                }
                options.push((
                    "End the debate and judge what exists".to_owned(),
                    Act::FinishAndJudge,
                ));
                options.push(("Stop and go back to the start menu".to_owned(), Act::Leave));
                live.overlay = Some(Overlay {
                    title: format!("{name} could not answer"),
                    note: plain::summarize(reason).unwrap_or_else(|| plain::ellipsize(reason, 160)),
                    options,
                    selected: 0,
                    failure: true,
                });
            }
            other => {
                stream_into(&mut live.panes[side.index()], other);
            }
        }
        if let Some(cue) = cue {
            self.cue(cue);
        }
    }

    fn judge_event(&mut self, ev: TurnEv) {
        let clock = self.clock;
        let Some(live) = &mut self.live else { return };
        match &ev {
            TurnEv::Running => {
                live.stage = Stage::Judging;
                self.show_raw_ruling = false;
                live.judge_pane.since = Some(clock);
                live.overlay = None;
                live.current = None;
                live.cue = Some(("🔨 The judge is deliberating…".into(), clock));
            }
            TurnEv::Done {
                text,
                model,
                cost,
                warning,
                ..
            } => {
                if let Some(w) = warning {
                    live.judge_pane.transcript.note(false, w);
                }
                live.cost.micros += cost.micros;
                live.cost.unknown |= cost.unknown;
                live.judge = model.clone();
                live.verdict = Some(rules::parse_verdict(text));
            }
            TurnEv::Failed { reason, cost, .. } => {
                live.judge_pane.transcript.note(true, reason);
                live.cost.micros += cost.micros;
                live.cost.unknown |= cost.unknown;
                live.overlay = Some(Overlay {
                    title: "The judge could not rule".into(),
                    note: plain::summarize(reason).unwrap_or_else(|| plain::ellipsize(reason, 160)),
                    options: vec![
                        ("Try again (recommended)".to_owned(), Act::Retry),
                        ("Finish without a ruling".to_owned(), Act::SkipJudge),
                    ],
                    selected: 0,
                    failure: true,
                });
            }
            other => {
                stream_into(&mut live.judge_pane, other);
            }
        }
    }

    fn finished(&mut self) {
        self.recovery = None;
        let clock = self.clock;
        let Some(live) = &mut self.live else { return };
        live.stage = Stage::Over;
        live.current = None;
        live.overlay = None;
        if live.verdict.is_some() {
            self.reveal_at = clock;
            self.skip_reveal = false;
            self.ruling_call = false;
            self.ruling_scroll = 0;
            // Fireworks go off when the winner is named.
            self.battle.reset();
            self.battle.full = true;
            self.battle.victory(clock + BEAT_WINNER, 0);
            self.phase = Phase::Ruling;
        } else {
            self.notice = Some(if live.transcript.is_empty() {
                "Nothing was argued, so there was nothing to judge.".to_owned()
            } else {
                "The debate ended without a ruling. You can still save the log.".to_owned()
            });
            self.phase = Phase::End;
        }
    }

    fn summary_event(&mut self, ev: TurnEv) {
        match &ev {
            TurnEv::Done {
                text,
                cost,
                warning,
                ..
            } => {
                self.summary_cost.micros += cost.micros;
                self.summary_cost.unknown |= cost.unknown;
                if let Some(w) = warning {
                    self.summary_pane.transcript.note(false, w);
                }
                self.summary_text = Some(text.clone());
                if self.live.is_none() && self.saved_view.is_some() {
                    self.save_saved_summary(text);
                    return;
                }
                match self.save_all(text) {
                    Ok(paths) => {
                        self.log_saved = true;
                        self.summary_saved = true;
                        self.end_sel = 0;
                        self.notice = Some(format!(
                            "Saved the summary and the log:\n{}",
                            paths
                                .iter()
                                .map(|p| p.display().to_string())
                                .collect::<Vec<_>>()
                                .join("\n")
                        ));
                    }
                    Err(e) => self.notice = Some(e),
                }
                self.phase = Phase::End;
            }
            TurnEv::Failed {
                reason, cost, seat, ..
            } => {
                self.summary_cost.micros += cost.micros;
                self.summary_cost.unknown |= cost.unknown;
                self.summary_pane.transcript.note(true, reason);
                self.notice = Some(format!(
                    "The summary could not be written: {}",
                    plain::summarize(reason).unwrap_or_else(|| plain::ellipsize(reason, 160))
                ));
                self.phase = if seat.is_some() {
                    Phase::Summarizing
                } else {
                    self.after_summary()
                };
            }
            TurnEv::Running => {
                self.phase = Phase::Summarizing;
                stream_into(&mut self.summary_pane, &ev);
            }
            other => {
                stream_into(&mut self.summary_pane, other);
            }
        }
    }

    /// The summary of a reopened debate goes beside its log; the log is left as it is.
    fn save_saved_summary(&mut self, text: &str) {
        let Some(view) = &mut self.saved_view else {
            return;
        };
        let path = view.summary_path();
        let body = if text.trim_start().starts_with('#') {
            text.to_owned()
        } else {
            format!("# Debate summary: {}\n\n{text}", view.question)
        };
        match Self::write(&path, &body) {
            Ok(()) => {
                view.set_summary(body);
                self.summary_saved = true;
                self.notice = Some(format!("Saved the summary:\n{}", path.display()));
            }
            Err(e) => self.notice = Some(e),
        }
        self.phase = Phase::Saved;
    }

    // ---- moving between steps ----

    fn go_pick(&mut self, slot: usize) {
        self.phase = Phase::Pick(slot);
        self.filter.clear();
        self.selected = if self.picks[slot].is_empty() {
            0
        } else {
            self.rows(slot)
                .iter()
                .position(|r| r.id == self.picks[slot])
                .unwrap_or(0)
        };
    }

    fn go_rounds(&mut self) {
        self.phase = Phase::Rounds;
        self.filter.clear();
        self.selected = self.rounds - 1;
    }

    /// Spend what the last quote showed, or what YOLO agrees to.
    fn approve(&mut self, summary: bool) {
        self.send(DebateCmd::Approve);
        self.quote = None;
        self.notice = None;
        if summary {
            self.summary_pane = Pane::default();
            self.phase = Phase::Summarizing;
        } else if let Some(setup) = &self.setup {
            self.live = Some(Live::new(setup, self.clock));
            self.phase = Phase::Live;
        }
    }

    fn submit_prompt(&mut self) {
        let question = self.prompt.trim().to_owned();
        if question.is_empty() {
            return;
        }
        let setup = Setup {
            prompt: question,
            a: self.picks[0].clone(),
            b: self.picks[1].clone(),
            judge: self.picks[2].clone(),
            rounds: self.rounds,
        };
        self.notice = None;
        self.setup = Some(setup.clone());
        self.out_dir = None;
        self.saved.clear();
        self.log_saved = false;
        self.summary_saved = false;
        self.summary_cost = Cost::default();
        self.routed = false;
        self.seat_notes.clear();
        self.recovery = None;
        self.id = runner::next_id();
        self.yolo_run = self.yolo;
        self.send(DebateCmd::Prepare(setup, self.id));
        self.phase = Phase::Pricing { summary: false };
    }

    // ---- keys ----

    pub fn paste(&mut self, text: &str) {
        if self.phase != Phase::Prompt {
            return;
        }
        let clean: String = text
            .replace("\r\n", "\n")
            .chars()
            .filter(|c| *c == '\n' || !c.is_control())
            .collect();
        self.prompt.insert_str(self.cursor, &clean);
        self.cursor += clean.len();
    }

    pub fn key(&mut self, key: KeyEvent, clock: Duration) -> Out {
        if key.kind == KeyEventKind::Release {
            return Out::None;
        }
        self.clock = clock;
        if let Some(overlay) = &mut self.recovery {
            let count = overlay.options.len();
            let pick = match key.code {
                KeyCode::Up => {
                    overlay.selected = overlay.selected.saturating_sub(1);
                    None
                }
                KeyCode::Down | KeyCode::Tab => {
                    overlay.selected = (overlay.selected + 1).min(count - 1);
                    None
                }
                KeyCode::Enter => Some(overlay.selected),
                KeyCode::Esc => Some(
                    if overlay
                        .options
                        .iter()
                        .any(|(_, act)| matches!(act, Act::ConsentBack))
                    {
                        1
                    } else {
                        count - 1
                    },
                ),
                KeyCode::Char(c) if c.is_ascii_digit() => c.to_digit(10).and_then(|n| {
                    (1..=count)
                        .contains(&(n as usize))
                        .then_some(n as usize - 1)
                }),
                _ => None,
            };
            if let Some(i) = pick {
                let act = overlay.options[i].1;
                if matches!(act, Act::Consent) {
                    let ready = key.kind != KeyEventKind::Repeat
                        && clock.saturating_sub(self.recovery_key_at) >= Duration::from_millis(700);
                    // Classic terminals label repeats as Press. A held key cannot
                    // create a quiet gap, so require one before accepting consent.
                    self.recovery_key_at = clock;
                    if !ready {
                        return Out::None;
                    }
                }
                self.recovery = None;
                return self.run_act(act);
            }
            return Out::None;
        }
        // Shift+Y flips YOLO wherever a capital Y is not text; the pick lists and the question
        // box take it from Ctrl+Y (and Tab on the question box, as Plan My Idea does).
        let typing = matches!(self.phase, Phase::Pick(_) | Phase::Prompt | Phase::Rounds);
        // On the price screen a capital Y is "yes, spend it", never the YOLO switch.
        if matches!(self.phase, Phase::Consent { .. }) && key.code == KeyCode::Char('Y') {
            if let Phase::Consent { summary } = self.phase {
                self.approve(summary);
            }
            return Out::None;
        }
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        if (key.code == KeyCode::Char('Y') && !typing)
            || (ctrl && key.code == KeyCode::Char('y') && typing)
            || (key.code == KeyCode::Tab && self.phase == Phase::Prompt)
        {
            return Out::Yolo;
        }
        match self.phase {
            Phase::Loading => {
                if key.code == KeyCode::Esc {
                    return Out::Menu;
                }
            }
            Phase::Saved => return self.key_saved(key),
            Phase::CatalogFailed => match key.code {
                KeyCode::Up | KeyCode::Down | KeyCode::Tab => {
                    self.selected = 1 - self.selected.min(1)
                }
                KeyCode::Char('1') => self.retry_catalog(),
                KeyCode::Char('2') | KeyCode::Esc => return Out::Menu,
                KeyCode::Enter if self.selected == 0 => self.retry_catalog(),
                KeyCode::Enter => return Out::Menu,
                _ => {}
            },
            Phase::Pick(slot) => return self.key_pick(key, slot),
            Phase::Rounds => self.key_rounds(key),
            Phase::Prompt => return self.key_prompt(key),
            Phase::Pricing { summary } => {
                if key.code == KeyCode::Esc {
                    self.decline();
                    self.back_from_price(summary);
                }
            }
            Phase::Consent { summary } => match key.code {
                KeyCode::Char('1') if !self.seat_notes.is_empty() => self.approve(summary),
                KeyCode::Char('2') if !self.seat_notes.is_empty() => {
                    self.decline();
                    self.quote = None;
                    self.back_from_price(summary);
                }
                KeyCode::Up | KeyCode::PageUp if !self.seat_notes.is_empty() => {
                    self.seat_price_scroll = self.seat_price_scroll.saturating_sub(5)
                }
                KeyCode::Down | KeyCode::PageDown if !self.seat_notes.is_empty() => {
                    self.seat_price_scroll = self
                        .seat_price_scroll
                        .saturating_add(5)
                        .min(self.seat_price_max_scroll.get())
                }
                KeyCode::Home if !self.seat_notes.is_empty() => self.seat_price_scroll = 0,
                KeyCode::Enter | KeyCode::Char('y' | 'a') => self.approve(summary),
                KeyCode::Esc | KeyCode::Char('n' | 'q') => {
                    self.decline();
                    self.quote = None;
                    self.notice = Some("Cancelled. Nothing was sent.".into());
                    self.back_from_price(summary);
                }
                _ => {}
            },
            Phase::Live => return self.key_live(key),
            Phase::Ruling => self.key_ruling(key),
            Phase::End => return self.key_end(key),
            Phase::Summarizing => match key.code {
                KeyCode::Char('p') => self.show_prompt = !self.show_prompt,
                KeyCode::Char('d') => self.show_details = !self.show_details,
                KeyCode::Up => self.summary_pane.view.up(1),
                KeyCode::Down => self.summary_pane.view.down(1),
                KeyCode::PageUp => {
                    let n = self.summary_pane.view.page();
                    self.summary_pane.view.up(n);
                }
                KeyCode::PageDown => {
                    let n = self.summary_pane.view.page();
                    self.summary_pane.view.down(n);
                }
                KeyCode::End => self.summary_pane.view.end(),
                KeyCode::Esc => {
                    self.stop_run();
                    let saved_case = self.after_summary() == Phase::Saved;
                    self.notice = Some(
                        if saved_case {
                            "Cancelled the summary. Nothing was sent or changed."
                        } else {
                            "Cancelled the summary. The log is not saved yet."
                        }
                        .into(),
                    );
                    self.phase = self.after_summary();
                }
                _ => {}
            },
        }
        Out::None
    }

    fn retry_catalog(&mut self) {
        self.catalog_error = None;
        self.phase = Phase::Loading;
        self.send(DebateCmd::Catalog);
    }

    fn back_from_price(&mut self, summary: bool) {
        self.phase = if summary {
            self.after_summary()
        } else {
            Phase::Prompt
        };
    }

    /// Where a summary that was cancelled or failed goes back to.
    fn after_summary(&self) -> Phase {
        if self.live.is_none() && self.saved_view.is_some() {
            Phase::Saved
        } else {
            Phase::End
        }
    }

    fn key_saved(&mut self, key: KeyEvent) -> Out {
        let Some(view) = &mut self.saved_view else {
            return Out::Saved;
        };
        let Some(act) = view.key(key) else {
            return Out::None;
        };
        self.notice = None;
        match act {
            saved::SavedAct::Back => Out::Saved,
            saved::SavedAct::Again => Out::Again(view.question.clone()),
            saved::SavedAct::Summarize => {
                let parsed = rules::parse_log(&view.log);
                let Some(log) = parsed else {
                    self.notice = Some(
                        "This log has no turns Squad can read, so it cannot be summarized.".into(),
                    );
                    return Out::None;
                };
                let job = runner::SummaryJob {
                    prompt: log.question,
                    rounds: log.rounds,
                    transcript: log.transcript,
                    ruling: log.ruling,
                };
                self.seat_notes.clear();
                self.recovery = None;
                self.id = runner::next_id();
                self.yolo_run = self.yolo;
                self.send(DebateCmd::PrepareSummary(job, self.id));
                self.phase = Phase::Pricing { summary: true };
                Out::None
            }
        }
    }

    fn list_nav(&mut self, key: KeyEvent, count: usize) -> bool {
        let last = count.saturating_sub(1);
        match key.code {
            KeyCode::Up => self.selected = self.selected.saturating_sub(1),
            KeyCode::Down => self.selected = (self.selected + 1).min(last),
            KeyCode::PageUp => self.selected = self.selected.saturating_sub(8),
            KeyCode::PageDown => self.selected = (self.selected + 8).min(last),
            KeyCode::Home => self.selected = 0,
            KeyCode::End => self.selected = last,
            _ => return false,
        }
        true
    }

    fn type_ahead(&mut self, key: KeyEvent) -> bool {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Char('u') if ctrl => self.filter.clear(),
            KeyCode::Char(c) if !ctrl => self.filter.push(c),
            KeyCode::Backspace => {
                self.filter.pop();
            }
            _ => return false,
        }
        self.selected = 0;
        true
    }

    fn key_pick(&mut self, key: KeyEvent, slot: usize) -> Out {
        let count = self.rows(slot).len();
        if self.list_nav(key, count) || self.type_ahead(key) {
            return Out::None;
        }
        match key.code {
            KeyCode::Enter => {
                let id = self.rows(slot).get(self.selected).map(|r| r.id.clone());
                if let Some(id) = id {
                    self.picks[slot] = id;
                    if slot < 2 {
                        self.go_pick(slot + 1);
                    } else {
                        self.go_rounds();
                    }
                }
            }
            KeyCode::Esc if slot == 0 && self.from_prompt => {
                self.from_prompt = false;
                self.check_missing();
                self.phase = Phase::Prompt;
            }
            KeyCode::Esc if slot == 0 => return Out::Menu,
            KeyCode::Esc => self.go_pick(slot - 1),
            _ => {}
        }
        Out::None
    }

    fn key_rounds(&mut self, key: KeyEvent) {
        let count = self.round_rows().len();
        if self.list_nav(key, count) {
            return;
        }
        match key.code {
            KeyCode::Char(c) if c.is_ascii_digit() => {
                self.filter.push(c);
                self.selected = 0;
            }
            KeyCode::Backspace => {
                self.filter.pop();
                self.selected = 0;
            }
            KeyCode::Enter => {
                if let Some(n) = self.round_rows().get(self.selected) {
                    self.rounds = *n;
                    self.from_prompt = false;
                    self.check_missing();
                    self.phase = Phase::Prompt;
                }
            }
            KeyCode::Esc => self.go_pick(2),
            _ => {}
        }
    }

    fn key_prompt(&mut self, key: KeyEvent) -> Out {
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Enter if shift || key.modifiers.contains(KeyModifiers::ALT) => {
                self.prompt.insert(self.cursor, '\n');
                self.cursor += 1;
            }
            KeyCode::Char('j') if ctrl => {
                self.prompt.insert(self.cursor, '\n');
                self.cursor += 1;
            }
            KeyCode::Char('o') if ctrl => self.change_models(0),
            KeyCode::Enter if !self.missing.is_empty() => self.change_models(self.missing[0]),
            KeyCode::Enter => self.submit_prompt(),
            KeyCode::Char('u') if ctrl => {
                self.prompt.clear();
                self.cursor = 0;
            }
            KeyCode::Char(c) if !ctrl => {
                self.prompt.insert(self.cursor, c);
                self.cursor += c.len_utf8();
            }
            KeyCode::Backspace => {
                if let Some(prev) = self.prompt[..self.cursor].char_indices().next_back() {
                    self.prompt.remove(prev.0);
                    self.cursor = prev.0;
                }
            }
            KeyCode::Delete => {
                if self.cursor < self.prompt.len() {
                    self.prompt.remove(self.cursor);
                }
            }
            KeyCode::Left => {
                if let Some(prev) = self.prompt[..self.cursor].char_indices().next_back() {
                    self.cursor = prev.0;
                }
            }
            KeyCode::Right => {
                if let Some(c) = self.prompt[self.cursor..].chars().next() {
                    self.cursor += c.len_utf8();
                }
            }
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = self.prompt.len(),
            KeyCode::Esc if self.quick => return Out::Menu,
            KeyCode::Esc => self.go_rounds(),
            _ => {}
        }
        Out::None
    }

    /// The question box's "change models or rounds": the pick flow, prefilled, ending back here.
    fn change_models(&mut self, slot: usize) {
        self.from_prompt = true;
        self.go_pick(slot);
    }

    fn key_live(&mut self, key: KeyEvent) -> Out {
        let Some(live) = &mut self.live else {
            return Out::None;
        };
        if let Some(overlay) = &mut live.overlay {
            let count = overlay.options.len();
            let pick = match key.code {
                KeyCode::Up | KeyCode::Char('k') => {
                    overlay.selected = overlay.selected.saturating_sub(1);
                    None
                }
                KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => {
                    overlay.selected = (overlay.selected + 1).min(count - 1);
                    None
                }
                KeyCode::Char(c) if c.is_ascii_digit() => {
                    let n = c.to_digit(10).unwrap_or(0) as usize;
                    (1..=count).contains(&n).then(|| n - 1)
                }
                KeyCode::Enter => Some(overlay.selected),
                KeyCode::Esc if !overlay.failure => Some(0),
                _ => None,
            };
            if let Some(i) = pick {
                let act = overlay.options[i].1;
                return self.run_act(act);
            }
            return Out::None;
        }
        let stage = live.stage;
        let focus = if stage == Stage::Judging {
            None
        } else {
            Some(live.focus)
        };
        match key.code {
            KeyCode::Char('p') => self.show_prompt = !self.show_prompt,
            KeyCode::Char('d') => self.show_details = !self.show_details,
            KeyCode::Char('t') if stage == Stage::Judging => {
                self.show_raw_ruling = !self.show_raw_ruling;
            }
            KeyCode::Char('t') => self.show_thinking = !self.show_thinking,
            KeyCode::Tab | KeyCode::Left | KeyCode::Right if focus.is_some() => {
                live.focus = 1 - live.focus;
            }
            KeyCode::Esc if stage != Stage::Over => {
                let judging = stage == Stage::Judging;
                let mut options = vec![("Keep going (recommended)".to_owned(), Act::Keep)];
                if !judging {
                    options.push((
                        "Finish this turn, then judge what exists".to_owned(),
                        Act::FinishAndJudge,
                    ));
                }
                options.push(("Stop and go back to the start menu".to_owned(), Act::Leave));
                live.overlay = Some(Overlay {
                    title: "Stop the debate?".into(),
                    note: "Every call already sent is paid for.".into(),
                    options,
                    selected: 0,
                    failure: false,
                });
            }
            KeyCode::Up
            | KeyCode::Down
            | KeyCode::PageUp
            | KeyCode::PageDown
            | KeyCode::Home
            | KeyCode::End => {
                let pane = match focus {
                    Some(side) => &mut live.panes[side],
                    None => &mut live.judge_pane,
                };
                let page = pane.view.page();
                match key.code {
                    KeyCode::Up => pane.view.up(1),
                    KeyCode::Down => pane.view.down(1),
                    KeyCode::PageUp => pane.view.up(page),
                    KeyCode::PageDown => pane.view.down(page),
                    KeyCode::Home => pane.view.home(),
                    _ => pane.view.end(),
                }
            }
            _ => {}
        }
        Out::None
    }

    fn run_act(&mut self, act: Act) -> Out {
        if let Some(live) = &mut self.live {
            live.overlay = None;
        }
        match act {
            Act::Keep => {}
            Act::Recheck => self.send(DebateCmd::Decide(Decision::Recheck)),
            Act::ConsentBack => self.send(DebateCmd::Decide(Decision::Back)),
            Act::Consent => self.send(DebateCmd::Decide(Decision::Consent)),
            Act::SeatBack => {
                self.send(DebateCmd::Stop);
                self.phase = if self.live.is_some() {
                    Phase::End
                } else if self.saved_view.is_some() {
                    Phase::Saved
                } else {
                    Phase::Prompt
                };
                return Out::None;
            }
            Act::FinishAndJudge | Act::SkipJudge => {
                self.send(DebateCmd::Decide(Decision::EndAndJudge));
                self.cue("⏩ Finishing up, then the judge…".into());
            }
            Act::Retry => self.send(DebateCmd::Decide(Decision::Retry)),
            Act::Fallback => self.send(DebateCmd::Decide(Decision::Fallback)),
            Act::Leave => {
                self.stop_run();
                return Out::Menu;
            }
        }
        Out::None
    }

    fn key_ruling(&mut self, key: KeyEvent) {
        let revealed = self.revealed();
        match key.code {
            KeyCode::Char('t') => {
                self.ruling_call = !self.ruling_call;
                self.ruling_scroll = 0;
            }
            KeyCode::Char('p') if self.ruling_call => self.show_prompt = !self.show_prompt,
            KeyCode::Char('d') if self.ruling_call => self.show_details = !self.show_details,
            KeyCode::Up => {
                self.ruling_scroll = self.ruling_scroll.saturating_sub(1);
                if let Some(live) = &mut self.live {
                    live.judge_pane.view.up(1);
                }
            }
            KeyCode::Down => {
                self.ruling_scroll = self.ruling_scroll.saturating_add(1);
                if let Some(live) = &mut self.live {
                    live.judge_pane.view.down(1);
                }
            }
            KeyCode::PageUp => self.ruling_scroll = self.ruling_scroll.saturating_sub(8),
            KeyCode::PageDown => self.ruling_scroll = self.ruling_scroll.saturating_add(8),
            KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Esc => {
                if !revealed && key.code != KeyCode::Esc {
                    // The first press finishes the reveal; the next moves on.
                    self.skip_reveal = true;
                } else {
                    self.phase = Phase::End;
                    self.end_sel = self.end_recommended();
                }
            }
            _ => {}
        }
    }

    fn key_end(&mut self, key: KeyEvent) -> Out {
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.end_sel = (self.end_sel + 3) % 4,
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => {
                self.end_sel = (self.end_sel + 1) % 4
            }
            KeyCode::Char(c @ '1'..='4') => return self.end_act(c as usize - '1' as usize),
            KeyCode::Enter => return self.end_act(self.end_sel),
            KeyCode::Char('S') if self.summary_saved => return self.start_summary(),
            KeyCode::Esc => return Out::Menu,
            KeyCode::Char('r') if self.live.as_ref().is_some_and(|l| l.verdict.is_some()) => {
                self.ruling_call = false;
                self.phase = Phase::Ruling;
                self.skip_reveal = true;
            }
            _ => {}
        }
        Out::None
    }

    fn end_act(&mut self, i: usize) -> Out {
        self.end_sel = i;
        self.notice = None;
        match i {
            0 => return Out::Menu,
            1 => {
                self.notice = Some(match self.save_log() {
                    Ok(path) => {
                        self.log_saved = true;
                        if !self.summary_saved {
                            self.end_sel = 2;
                        }
                        format!("Saved the log:\n{}", path.display())
                    }
                    Err(e) => e,
                });
            }
            2 if self.summary_saved => {
                let at = self
                    .saved
                    .iter()
                    .find(|p| p.to_string_lossy().ends_with("-debate-summary.md"))
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "the debate folder".into());
                self.notice = Some(format!(
                    "Summary already saved at {at}\nPress S to summarize again (a new price, and it overwrites that file)."
                ));
            }
            2 => return self.start_summary(),
            _ => return Out::Quit,
        }
        Out::None
    }

    /// The paid summary of the live debate. Only ever reached by a deliberate choice.
    fn start_summary(&mut self) -> Out {
        let Some(live) = &self.live else {
            return Out::None;
        };
        if live.transcript.is_empty() {
            self.notice = Some("Nothing was argued, so there is nothing to summarize.".into());
            return Out::None;
        }
        let job = runner::SummaryJob {
            prompt: live.question.clone(),
            // Only the rounds that were argued.
            rounds: live.transcript.last().map_or(live.rounds, |t| t.round),
            transcript: live.transcript.clone(),
            ruling: live
                .verdict
                .as_ref()
                .map(|v| v.raw.clone())
                .unwrap_or_default(),
        };
        self.seat_notes.clear();
        self.recovery = None;
        self.id = runner::next_id();
        self.yolo_run = self.yolo;
        self.send(DebateCmd::PrepareSummary(job, self.id));
        self.phase = Phase::Pricing { summary: true };
        Out::None
    }

    // ---- files ----

    /// `squad-debates/<slug>/`, claimed once per debate and never over an older one.
    fn folder(&mut self) -> Result<(PathBuf, String), String> {
        if let Some(found) = &self.out_dir {
            return Ok(found.clone());
        }
        let question = self
            .live
            .as_ref()
            .map(|l| l.question.clone())
            .ok_or("There is no debate to save.")?;
        let slug = rules::debate_slug(&question);
        let root = self.base.join("squad-debates");
        let fail = |e: std::io::Error| {
            format!(
                "Squad cannot create {}: {e}. Nothing was saved.",
                root.display()
            )
        };
        std::fs::create_dir_all(&root).map_err(fail)?;
        let mut n = 1u32;
        loop {
            let name = if n == 1 {
                slug.clone()
            } else {
                format!("{slug}-{n}")
            };
            let path = root.join(&name);
            match std::fs::create_dir(&path) {
                Ok(()) => {
                    self.out_dir = Some((path.clone(), name.clone()));
                    return Ok((path, name));
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
                Err(e) => return Err(fail(e)),
            }
        }
    }

    fn write(path: &Path, text: &str) -> Result<(), String> {
        let mut body = text.trim_end().to_owned();
        body.push('\n');
        std::fs::write(path, body).map_err(|e| {
            format!(
                "Squad cannot write {}: {e}. Nothing was saved.",
                path.display()
            )
        })
    }

    /// The raw back-and-forth and the ruling.
    pub fn save_log(&mut self) -> Result<PathBuf, String> {
        let (dir, name) = self.folder()?;
        let live = self.live.as_ref().ok_or("There is no debate to save.")?;
        let text = rules::log_markdown(
            &live.question,
            [&live.models[0], &live.models[1]],
            &live.positions,
            &live.judge,
            live.rounds,
            &live.transcript,
            live.verdict.as_ref(),
        );
        let path = dir.join(format!("{name}-debate-log.md"));
        Self::write(&path, &text)?;
        if !self.saved.contains(&path) {
            self.saved.push(path.clone());
        }
        Ok(path)
    }

    /// The summary and the log, together. Returns both paths.
    fn save_all(&mut self, summary: &str) -> Result<Vec<PathBuf>, String> {
        let log = self.save_log()?;
        let (dir, name) = self.folder()?;
        let question = self
            .live
            .as_ref()
            .map(|l| l.question.clone())
            .unwrap_or_default();
        let path = dir.join(format!("{name}-debate-summary.md"));
        let body = if summary.trim_start().starts_with('#') {
            summary.to_owned()
        } else {
            format!("# Debate summary: {question}\n\n{summary}")
        };
        Self::write(&path, &body)?;
        if !self.saved.contains(&path) {
            self.saved.push(path.clone());
        }
        Ok(vec![path, log])
    }

    // ---- drawing ----

    pub fn render(
        &mut self,
        look: &Look,
        clock: Duration,
        area: ratatui::layout::Rect,
        buf: &mut ratatui::buffer::Buffer,
    ) {
        self.clock = clock;
        view::draw(self, look, area, buf);
    }

    pub(crate) fn battle(&self) -> &Battle {
        &self.battle
    }

    /// Whether the reveal has shown everything (or never needed to wait).
    pub fn revealed(&self) -> bool {
        self.still || self.skip_reveal || self.clock >= self.reveal_at + BEAT_NAMES
    }
}

impl Live {
    fn new(setup: &Setup, now: Duration) -> Self {
        let models = [setup.a.clone(), setup.b.clone()];
        Self {
            question: setup.prompt.clone(),
            positions: rules::positions(&setup.prompt),
            rounds: setup.rounds,
            names: rules::names(&models[0], &models[1]),
            models,
            judge: setup.judge.clone(),
            panes: Default::default(),
            judge_pane: Pane::default(),
            states: vec![TurnState::Waiting; setup.rounds * 2],
            current: None,
            transcript: Vec::new(),
            stage: Stage::Debating,
            focus: 0,
            overlay: None,
            verdict: None,
            cost: Cost::default(),
            cue: Some(("🥊 The debate is on!".into(), now)),
            round_flash: None,
        }
    }

    /// The round the screen should show: the current turn's, else the last finished one's.
    pub fn round(&self) -> usize {
        let turn = self
            .current
            .or_else(|| self.states.iter().rposition(|s| *s != TurnState::Waiting));
        turn.map_or(1, rules::round_of).min(self.rounds)
    }

    /// Who is speaking now, if anyone.
    pub fn speaker(&self) -> Option<Side> {
        self.current.map(rules::speaker)
    }
}

/// Apply the events every kind of call shares to its pane.
fn stream_into(pane: &mut Pane, ev: &TurnEv) {
    match ev {
        TurnEv::Prompt {
            label,
            model,
            system,
            user,
        } => {
            pane.transcript.begin(label, model, system.as_deref(), user);
            if let Some(seg) = pane.transcript.segments.last_mut() {
                seg.header = StreamText::new(&format!(
                    "Sent to {model} at {}. The debate so far is inside this message; nothing else is added.",
                    chrono::Local::now().format("%H:%M")
                ));
            }
            pane.retry = None;
        }
        TurnEv::Text(t) => {
            pane.transcript.answer(t);
            pane.retry = None;
        }
        TurnEv::Think(t) => pane.transcript.thinking(t),
        TurnEv::Retrying(note) => pane.retry = Some(note.clone()),
        _ => {}
    }
}

/// What the End screen says about the outcome.
pub fn outcome_line(live: &Live, revealed: bool) -> String {
    let name = |s: Side| {
        if revealed {
            format!("Debater {} ({})", s.letter(), live.names[s.index()])
        } else {
            format!("Debater {}", s.letter())
        }
    };
    match live.verdict.as_ref().map(|v| v.outcome) {
        Some(Outcome::A) => format!("🏆 {} won", name(Side::A)),
        Some(Outcome::B) => format!("🏆 {} won", name(Side::B)),
        Some(Outcome::Tie) => "🤝 The judge called it a tie".to_owned(),
        Some(Outcome::Unclear) => "The judge's answer could not be read as a ruling".to_owned(),
        None => "No ruling".to_owned(),
    }
}

#[cfg(test)]
mod review_tests {
    use super::*;

    #[test]
    fn recovery_preselects_the_recommended_option_after_paid_failure() {
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let mut d = Debate::open(tx, std::env::temp_dir(), false, Default::default(), true);
        d.id = 71;
        d.event(
            DebateEv::For(
                71,
                Box::new(DebateEv::SeatIssue {
                    role: seats::Role::A,
                    problems: vec![crate::engine::SeatProblem {
                        leader_capacity_writers: None,
                        during_run: true,
                        out_of_credits: false,
                        proof: false,
                        seat: "debate_a".into(),
                        who: "Debater A".into(),
                        kind: crate::cli_seats::CliKind::Muse,
                        outcome: crate::cli_seats::health::CliOutcome::Quota,
                        detail: "The OpenRouter attempt failed: synthetic refusal".into(),
                        candidate: None,
                        openrouter_model: "test/a".into(),
                    }],
                }),
            ),
            Duration::ZERO,
        );
        let overlay = d.recovery.as_ref().unwrap();
        assert_eq!(overlay.selected, 1);
        assert!(
            overlay.options[overlay.selected]
                .0
                .contains("(recommended)")
        );
    }

    #[test]
    fn held_terminal_key_cannot_approve_a_new_recovery_price() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut d = Debate::open(tx, std::env::temp_dir(), false, Default::default(), true);
        while rx.try_recv().is_ok() {}
        d.event(
            DebateEv::SeatConsent {
                role: runner::Role::A,
                quote: Quote::default(),
                recovery: true,
                can_fallback: false,
            },
            Duration::ZERO,
        );
        let press = KeyEvent::new(KeyCode::Char('1'), KeyModifiers::NONE);
        for n in 1..=20 {
            d.key(press, Duration::from_millis(n * 100));
        }
        assert!(rx.try_recv().is_err());
        assert!(d.recovery.is_some());
        let mut repeat = press;
        repeat.kind = KeyEventKind::Repeat;
        d.key(repeat, Duration::from_secs(3));
        assert!(rx.try_recv().is_err());
        d.key(press, Duration::from_secs(4));
        assert!(matches!(
            rx.try_recv().unwrap(),
            Cmd::Debate(DebateCmd::Decide(Decision::Consent))
        ));
    }

    #[test]
    fn clean_zero_routed_quote_requires_yolo_consent_and_names_live_backends() {
        use crate::cli_seats::{
            CliKind,
            plan::{CliLine, Savings, SeatQuote},
        };
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut d = Debate::open(tx, std::env::temp_dir(), true, Default::default(), true);
        while rx.try_recv().is_ok() {}
        d.picks = ["picked/a".into(), "picked/b".into(), "picked/j".into()];
        d.set_question("Tea or coffee?");
        d.submit_prompt();
        rx.try_recv().unwrap();
        let seats = SeatQuote {
            cli: ["Debater A", "Debater B", "Judge"]
                .into_iter()
                .map(|who| CliLine {
                    who: who.into(),
                    kind: CliKind::Muse,
                    model: "default".into(),
                    version: "fixture".into(),
                    effort: "low".into(),
                })
                .collect(),
            savings: Savings::default(),
        };
        d.event(DebateEv::Seats(seats), Duration::ZERO);
        d.event(
            DebateEv::Quote {
                quote: Quote::default(),
                summary: false,
            },
            Duration::ZERO,
        );
        assert_eq!(d.phase, Phase::Consent { summary: false });
        assert!(!d.auto_approves());
        assert!(rx.try_recv().is_err());
        d.approve(false);
        let live = d.live.as_ref().unwrap();
        assert_eq!(live.models, ["cli:muse", "cli:muse"]);
        assert_eq!(live.judge, "cli:muse");
        assert!(live.names[0].contains("Muse"));
    }

    #[test]
    fn no_seat_stale_current_id_quote_does_not_decline_pending_work() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut d = Debate::open(tx, std::env::temp_dir(), false, Default::default(), true);
        while rx.try_recv().is_ok() {}
        d.id = 71;
        d.phase = Phase::Prompt;
        d.event(
            DebateEv::For(
                71,
                Box::new(DebateEv::Quote {
                    quote: Quote::default(),
                    summary: false,
                }),
            ),
            Duration::ZERO,
        );
        assert_eq!(d.phase, Phase::Prompt);
        assert!(rx.try_recv().is_err());
        assert!(!d.routed);
    }

    #[test]
    fn routed_failure_before_first_turn_returns_to_prompt_without_saving() {
        let t = tempfile::tempdir().unwrap();
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let mut d = Debate::open(tx, t.path().into(), false, Default::default(), true);
        let setup = Setup {
            prompt: "Tea or coffee?".into(),
            a: "a".into(),
            b: "b".into(),
            judge: "j".into(),
            rounds: 2,
        };
        d.setup = Some(setup.clone());
        d.live = Some(Live::new(&setup, Duration::ZERO));
        d.routed = true;
        d.phase = Phase::Live;
        d.event(
            DebateEv::Failed("Spending cap refused".into()),
            Duration::ZERO,
        );
        assert_eq!(d.phase, Phase::Prompt);
        assert!(d.live.is_none());
        assert!(!d.log_saved);
        assert!(!d.notice.as_ref().unwrap().contains("Saved completed turns"));
        assert_eq!(std::fs::read_dir(t.path()).unwrap().count(), 0);
    }

    #[test]
    fn configured_alternatives_consent_uses_the_quote_title() {
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let mut d = Debate::open(tx, std::env::temp_dir(), false, Default::default(), true);
        d.event(
            DebateEv::SeatConsent {
                role: runner::Role::A,
                recovery: false,
                can_fallback: false,
                quote: Quote {
                    title: "Run the configured debate alternatives".into(),
                    ..Default::default()
                },
            },
            Duration::ZERO,
        );
        assert_eq!(
            d.recovery.as_ref().unwrap().title,
            "Run the configured debate alternatives"
        );
    }

    #[test]
    fn price_changed_screen_has_meaningful_choices_and_escape_stops() {
        for can_fallback in [false, true] {
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            let mut d = Debate::open(tx, std::env::temp_dir(), false, Default::default(), true);
            while rx.try_recv().is_ok() {}
            d.event(
                DebateEv::SeatConsent {
                    role: runner::Role::B,
                    recovery: false,
                    can_fallback,
                    quote: Quote {
                        title: "Debate price changed".into(),
                        ..Default::default()
                    },
                },
                Duration::ZERO,
            );
            let overlay = d.recovery.as_ref().unwrap();
            assert_eq!(overlay.title, "Debate price changed");
            assert!(
                !overlay
                    .labels()
                    .any(|label| label.contains("Check again") || label.contains("Back to"))
            );
            assert_eq!(overlay.options.len(), if can_fallback { 3 } else { 2 });
            d.key(
                KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
                Duration::ZERO,
            );
            assert!(matches!(
                rx.try_recv().unwrap(),
                Cmd::Debate(DebateCmd::Stop)
            ));
        }
    }

    #[test]
    fn routed_terminal_log_keeps_earlier_backend_after_later_fallback() {
        let t = tempfile::tempdir().unwrap();
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let mut d = Debate::open(tx, t.path().into(), false, Default::default(), true);
        let setup = Setup {
            prompt: "Tabs or spaces?".into(),
            a: "picked/a".into(),
            b: "picked/b".into(),
            judge: "picked/judge".into(),
            rounds: 2,
        };
        d.live = Some(Live::new(&setup, Duration::ZERO));
        d.setup = Some(setup);
        // A preflight issue can route the job before any Seats quote exists.
        d.event(
            DebateEv::SeatIssue {
                role: runner::Role::A,
                problems: vec![],
            },
            Duration::ZERO,
        );
        for (i, model, text) in [
            (0, "cli:muse", "A first"),
            (1, "cli:claude", "B first"),
            (2, "vendor/paid", "A second"),
            (3, "cli:claude", "B second"),
        ] {
            d.turn_event(
                i,
                TurnEv::Done {
                    text: text.into(),
                    model: model.into(),
                    cost: Default::default(),
                    warning: None,
                },
            );
        }
        let path = d.save_log().unwrap();
        let log = std::fs::read_to_string(path).unwrap();
        let parsed = rules::parse_log(&log).unwrap();
        assert_eq!(parsed.transcript[0].backend.as_deref(), Some("cli:muse"));
        assert_eq!(parsed.transcript[2].backend.as_deref(), Some("vendor/paid"));
        assert_eq!(parsed.transcript[0].text, "A first");
        assert_eq!(parsed.transcript[2].text, "A second");
    }
    #[test]
    fn summary_preflight_recovery_keeps_pricing_until_quote_arrives() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut d = Debate::open(tx, std::env::temp_dir(), false, Default::default(), true);
        while rx.try_recv().is_ok() {}
        d.phase = Phase::Pricing { summary: true };
        d.event(
            DebateEv::SeatIssue {
                role: runner::Role::Summary,
                problems: vec![],
            },
            Duration::ZERO,
        );
        assert_eq!(d.phase, Phase::Pricing { summary: true });
        d.key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            Duration::ZERO,
        );
        assert!(matches!(
            rx.try_recv().unwrap(),
            Cmd::Debate(DebateCmd::Decide(Decision::Fallback))
        ));
        d.event(DebateEv::Pricing, Duration::ZERO);
        d.event(
            DebateEv::Quote {
                quote: Quote::default(),
                summary: true,
            },
            Duration::ZERO,
        );
        assert_eq!(d.phase, Phase::Consent { summary: true });
    }
    #[test]
    fn summary_recovery_stays_active_and_consent_back_restores_choices() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut d = Debate::open(tx, std::env::temp_dir(), false, Default::default(), true);
        while rx.try_recv().is_ok() {}
        d.phase = Phase::Summarizing;
        let problem = crate::engine::SeatProblem {
            leader_capacity_writers: None,
            during_run: true,
            out_of_credits: false,
            proof: false,
            seat: "leader".into(),
            who: "Squad Leader".into(),
            kind: crate::cli_seats::CliKind::Muse,
            outcome: crate::cli_seats::health::CliOutcome::Quota,
            detail: "quota".into(),
            candidate: None,
            openrouter_model: "chosen/leader".into(),
        };
        d.event(
            DebateEv::Summary(TurnEv::Failed {
                reason: "quota".into(),
                cost: Default::default(),
                can_fallback: true,
                seat: Some(Box::new(problem)),
            }),
            Duration::ZERO,
        );
        assert_eq!(d.phase, Phase::Summarizing);
        d.event(
            DebateEv::SeatIssue {
                role: runner::Role::Summary,
                problems: vec![],
            },
            Duration::ZERO,
        );
        assert_eq!(d.phase, Phase::Summarizing);
        d.run_act(Act::Recheck);
        assert_eq!(d.phase, Phase::Summarizing);
        assert!(matches!(
            rx.try_recv().unwrap(),
            Cmd::Debate(DebateCmd::Decide(Decision::Recheck))
        ));
        d.event(
            DebateEv::SeatConsent {
                recovery: true,
                can_fallback: false,
                role: runner::Role::Summary,
                quote: Quote::default(),
            },
            Duration::ZERO,
        );
        d.key(
            KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
            Duration::ZERO,
        );
        assert!(matches!(
            rx.try_recv().unwrap(),
            Cmd::Debate(DebateCmd::Decide(Decision::Back))
        ));
        assert_eq!(d.phase, Phase::Summarizing);
    }
    #[test]
    fn debate_seat_lists_case34_case38_keep_current_id_and_use_debate_channel() {
        use crate::cli_seats::{CliKind, health::CliOutcome};
        for role in [
            runner::Role::A,
            runner::Role::B,
            runner::Role::Judge,
            runner::Role::Summary,
        ] {
            for outcome in [
                CliOutcome::Missing,
                CliOutcome::LoggedOut,
                CliOutcome::Unproven,
                CliOutcome::Quota,
            ] {
                for (pick, decision) in [(1, Decision::Fallback), (2, Decision::Recheck)] {
                    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
                    let mut d =
                        Debate::open(tx, std::env::temp_dir(), true, Default::default(), true);
                    rx.try_recv().unwrap(); // catalog
                    d.id = 71;
                    d.yolo_run = true;
                    let issue = || DebateEv::SeatIssue {
                        role,
                        problems: vec![crate::engine::SeatProblem {
                            leader_capacity_writers: None,
                            during_run: true,
                            out_of_credits: false,
                            proof: false,
                            seat: "debate_judge".into(),
                            who: "Judge".into(),
                            kind: CliKind::Muse,
                            outcome: outcome.clone(),
                            detail: "Synthetic quota or admission issue".into(),
                            candidate: None,
                            openrouter_model: "chosen/judge".into(),
                        }],
                    };
                    d.event(DebateEv::For(70, Box::new(issue())), Duration::ZERO);
                    assert!(d.recovery.is_none());
                    d.event(DebateEv::For(71, Box::new(issue())), Duration::ZERO);
                    let overlay = d.recovery.as_ref().unwrap();
                    assert_eq!(overlay.selected, 0);
                    let expected = if role == runner::Role::Summary {
                        [
                            "Write the summary on OpenRouter (price shown next) (recommended)",
                            "Check again",
                            "Back",
                        ]
                    } else {
                        [
                            "Use the OpenRouter model picked for this debate (price shown next) (recommended)",
                            "Check again",
                            "Stop the debate",
                        ]
                    };
                    assert_eq!(overlay.labels().collect::<Vec<_>>(), expected);
                    assert!(!overlay.labels().any(|s| s.contains("Leave this seat out")));
                    assert!(!d.auto_approves());
                    let mut buffer =
                        ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, 80, 24));
                    d.render(&Look::plain(), Duration::ZERO, buffer.area, &mut buffer);
                    let text = buffer
                        .content
                        .chunks(80)
                        .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
                        .collect::<Vec<_>>()
                        .join("\n");
                    assert!(
                        text.contains("3 Stop the debate") || text.contains("3 Back"),
                        "{text}"
                    );
                    if outcome == CliOutcome::Quota
                        && pick == 1
                        && let Ok(root) = std::env::var("SQUAD_P7B_CAPTURE")
                    {
                        std::fs::create_dir_all(&root).unwrap();
                        std::fs::write(
                            std::path::Path::new(&root).join(format!("tui-{role:?}-quota.txt")),
                            text,
                        )
                        .unwrap();
                    }
                    d.key(
                        KeyEvent::new(
                            KeyCode::Char(char::from_digit(pick, 10).unwrap()),
                            KeyModifiers::NONE,
                        ),
                        Duration::ZERO,
                    );
                    assert!(
                        matches!(rx.try_recv().unwrap(),Cmd::Debate(DebateCmd::Decide(got)) if got==decision)
                    );
                }
            }
        }
    }

    #[test]
    fn debate_seat_price_keeps_total_and_choices_visible_while_notices_scroll() {
        let (tx, _) = tokio::sync::mpsc::unbounded_channel();
        let mut d = Debate::open(tx, std::env::temp_dir(), false, Default::default(), true);
        d.phase = Phase::Consent { summary: false };
        d.quote = Some(Quote {
            title: "Routed debate".into(),
            lines: vec![],
            contingent: vec![],
            extra: None,
        });
        d.seat_notes = vec![
            crate::cli_seats::prove::MUSE_CONSENT.into(),
            "Long version and model details. ".repeat(100),
        ];
        for scroll in [0, 5, 10, u16::MAX] {
            d.seat_price_scroll = scroll;
            let mut buffer =
                ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, 80, 24));
            d.render(&Look::plain(), Duration::ZERO, buffer.area, &mut buffer);
            let text = buffer
                .content
                .chunks(80)
                .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
                .collect::<Vec<_>>()
                .join("\n");
            for required in [
                "Worst-case total including retries: $0.00",
                "1 [Enter] Approve this price and start (recommended)",
                "2 [Esc] Cancel; nothing is sent",
            ] {
                assert!(text.contains(required), "{text}");
            }
            if scroll == 0
                && let Ok(root) = std::env::var("SQUAD_P7B_CAPTURE")
            {
                std::fs::write(std::path::Path::new(&root).join("tui-seat-price.txt"), text)
                    .unwrap();
            }
        }
    }
    #[test]
    fn a_total_over_a_dollar_keeps_the_precision_of_its_parts() {
        // $0.9999 + $0.0002 is $1.0001, never "$1.01".
        let sum = shown_micros(999_900) + shown_micros(200);
        assert_eq!(fmt_shown(sum), "$1.0001");
        assert_eq!(fmt_shown(1_010_000), "$1.01");
        assert_eq!(fmt_shown(0), "$0.00");
        assert_eq!(spent_micros(1_249), 1_200);
        assert_eq!(spent_micros(1_250), 1_300);
        assert_eq!(shown_micros(1_201), 1_300);
    }
}
