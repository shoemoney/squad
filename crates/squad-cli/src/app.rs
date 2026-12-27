//! The screens and their keys: idea, price check, results tabs, full-screen reader.
//!
//! `App` is a plain state machine: messages in, a redraw flag out, `render` into a
//! buffer. It owns no terminal and starts no work; it sends [`Cmd`]s to the engine.
use crate::{
    ask::Answer,
    askui::{self, Ask, AskAct, AskView},
    codepack,
    codeui::{self, FitAct, FitView, PlanSize, RepoAct, RepoView},
    config::Member,
    debate::{self, Debate},
    design,
    engine::{AskEv, Cmd, CodeJob, CombineEv, Ev, Kind, MemberEv, RuleEv},
    files::SavedRun,
    handoff,
    modes::Mode,
    money::{Cost, Micros, Quote, fmt_usd},
    plain, price_words, start,
    stream::{self, Progress, Transcript, ViewState, ViewStyles},
};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Paragraph, Widget, Wrap},
};
use squad_ui::{
    figlet::{self, BannerMode},
    frame::{self, frame},
    fx::{
        ColorTier, FxLevel, TerminalCaps, ThemeMode,
        battle::{
            Battle, BattleCues, Tone, chars_phrase, display_nick, hits_phrase, model_name,
            tally_rulings,
        },
        chrome::Chrome,
        milestone::{Cues, Milestone, MilestoneFx, Motion, Progress as Reached, Targets},
        status::StatusStyle,
    },
    markdown::MarkdownRenderer,
    text,
    theme::Theme,
};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
use tokio::sync::mpsc::UnboundedSender;
use unicode_width::UnicodeWidthStr;

pub const QUESTION: &str = "What do you want to plan?";

/// How the screens look: theme and motion level, resolved once from the terminal.
#[derive(Clone)]
pub struct Look {
    pub theme: Theme,
    pub level: FxLevel,
    pub no_color: bool,
    pub ansi16: bool,
}
impl Look {
    /// `file` holds the env file's lines: `SQUAD_THEME` and `SQUAD_FX` there apply when the
    /// flag and the process environment say nothing.
    pub fn detect(file: &[(String, String)]) -> Self {
        // No terminal probing: motion is full unless the session is remote (SQUAD_FX overrides).
        match TerminalCaps::detect_with_file(true, file) {
            Ok(caps) => {
                let (no_color, ansi16, level) = (
                    caps.color == ColorTier::NoColor,
                    caps.color == ColorTier::Ansi16,
                    caps.level,
                );
                Self {
                    no_color,
                    ansi16,
                    level,
                    theme: frame::theme_for(caps, None),
                }
            }
            Err(_) => Self::plain(),
        }
    }
    /// Mono and motionless: used for tests and fallbacks.
    pub fn plain() -> Self {
        Self {
            theme: Theme::with_mode(ColorTier::NoColor, ThemeMode::Mono),
            level: FxLevel::Off,
            no_color: true,
            ansi16: false,
        }
    }
    fn status(&self, hue: ratatui::style::Color) -> StatusStyle {
        StatusStyle {
            level: self.level,
            no_color: self.no_color,
            ansi16: self.ansi16,
            hue,
        }
    }
}

/// A price shown for approval: what it covers, the lines, and members that cannot be priced.
/// One approved phase of the run, for the live status line.
#[derive(Clone, Copy, Debug)]
struct PhaseRun {
    kind: Kind,
    since: Duration,
    ceiling: Micros,
    base: Micros,
}

pub type PendingQuote = (Kind, Quote, Vec<(String, String)>);

#[derive(Debug)]
pub enum Msg {
    Key(KeyEvent),
    Paste(String),
    Tick,
    Engine(Ev),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Screen {
    /// The start menu: Plan My Idea, Open a saved plan, Quit.
    Menu,
    /// The picker of run folders under `./squad-prds/`.
    Saved,
    Idea,
    /// Code Review and Plan a New Feature: pick the repository to read.
    Repo,
    /// Some model cannot hold the code pack: pick a way out.
    Fit,
    SeatIssue,
    Seats,
    /// Fetching prices; nothing is spent yet.
    Pricing(Kind),
    /// The worst-case price is on screen and nothing is sent until the user agrees.
    Consent(Kind),
    Results,
    Reader,
    /// "Build it with your coding agent" for a saved plan.
    Handoff,
    /// The focused decision after the Ultimate PRD or v2 lands: Save, Blow it up, Exit.
    Decide,
    /// The end of a run: what happened, where the plan is, and what to do with it now.
    Finale,
    /// Model Debate: every one of its steps (see `crate::debate`).
    Debate,
    /// Ask me first: the Squad Leader's questions before the combine.
    Ask,
}

#[derive(Clone, Debug)]
pub enum State {
    Waiting,
    Running {
        since: Duration,
        progress: Progress,
    },
    Repairing,
    Done {
        text: String,
        warning: Option<String>,
        cost: Cost,
        path: Option<PathBuf>,
    },
    Failed {
        reason: String,
        cost: Cost,
    },
}

/// What one model's screen shows: everything sent and received, and where the reader is in it.
#[derive(Clone, Debug, Default)]
pub struct Pane {
    pub transcript: Transcript,
    pub view: ViewState,
    /// "rate limited by the provider, retrying in 5 s": shown until the call moves on.
    pub retry: Option<String>,
}

/// A member's attack on the Ultimate PRD (step 2).
#[derive(Clone, Debug)]
pub enum Attack {
    Idle,
    Running {
        since: Duration,
        progress: Progress,
    },
    Done {
        text: String,
        warning: Option<String>,
        cost: Cost,
    },
    Failed {
        reason: String,
        cost: Cost,
    },
    /// Left out of this round before any call: not a failure.
    SatOut {
        reason: String,
    },
}

/// Where Blow it up stands (step 2).
#[derive(Clone, Debug)]
pub enum BlowState {
    Idle,
    Pricing,
    /// The members are attacking.
    Attacking {
        since: Duration,
    },
    /// The leader is ruling and writing v2.
    Ruling {
        since: Duration,
        progress: Progress,
    },
    Done {
        /// Why v1 stays the Ultimate PRD, when it does.
        kept_v1: Option<String>,
        warning: Option<String>,
        cost: Cost,
    },
    Failed {
        reason: String,
        cost: Cost,
    },
}

/// A saved text that the reader can open.
#[derive(Clone, Debug)]
pub struct Saved {
    pub text: String,
    pub path: Option<PathBuf>,
}

/// What the reader is showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doc {
    Member(usize),
    /// v1, the Ultimate PRD from the combine.
    Ultimate,
    V2,
    Findings,
}

#[derive(Clone, Debug)]
pub struct MemberView {
    pub attack: Attack,
    pub member: Member,
    /// The fallback model that is writing this PRD after the member's own model failed.
    pub via: Option<String>,
    pub state: State,
    pub pane: Pane,
}

#[derive(Clone, Debug)]
pub enum CombineState {
    Idle,
    Pricing,
    Running {
        since: Duration,
        progress: Progress,
    },
    Done {
        text: String,
        warning: Option<String>,
        cost: Cost,
        path: PathBuf,
    },
    Failed {
        reason: String,
        cost: Cost,
    },
}

/// The hand-off panel: the prompt for one saved plan and what happened to it.
struct Handoff {
    doc: Doc,
    prompt: String,
    plan: PathBuf,
    slug: String,
    scroll: usize,
    status: Option<Result<String, String>>,
}

/// The decision panel that follows a landed plan (the Ultimate PRD or v2).
struct Decide {
    doc: Doc,
    sel: usize,
}

/// The cost of a result opened from disk: nothing was saved about it.
const NOT_RECORDED: Cost = Cost {
    micros: 0,
    unknown: true,
};

/// What Blow it up did, counted from the leader's rulings and the two plans.
#[derive(Clone, Copy, Debug, Default)]
struct RuleStats {
    found: usize,
    accepted: usize,
    rejected: usize,
    merged: usize,
    other: usize,
    patched: usize,
}

/// Count the ruled findings (rows of the rulings table) and the sections v2 changed.
fn rule_stats(rulings: &str, v1: Option<&str>, v2: Option<&str>) -> RuleStats {
    // The same count the battle verdict shows: one source, every finding in one state.
    let tally = tally_rulings(rulings);
    let mut stats = RuleStats {
        found: tally.found(),
        accepted: tally.accepted,
        rejected: tally.rejected,
        merged: tally.merged,
        other: tally.other,
        patched: 0,
    };
    if let (Some(a), Some(b)) = (v1, v2) {
        let sections = |t: &str| {
            let mut out: Vec<(String, String)> = Vec::new();
            for line in t.lines() {
                if line.starts_with("## ") {
                    out.push((line.to_owned(), String::new()));
                } else if let Some((_, body)) = out.last_mut() {
                    body.push_str(line);
                    body.push('\n');
                }
            }
            out
        };
        let old = sections(a);
        stats.patched = sections(b)
            .iter()
            .filter(|(h, body)| !old.iter().any(|(oh, ob)| oh == h && ob == body))
            .count();
    }
    stats
}

/// Blow it up's tally as `run.json` keeps it, counted from the rulings and the two plans.
pub fn blow_tally(rulings: &str, v1: Option<&str>, v2: Option<&str>) -> crate::files::BlowTally {
    let st = rule_stats(rulings, v1, v2);
    crate::files::BlowTally {
        found: st.found,
        accepted: st.accepted,
        rejected: st.rejected,
        merged: st.merged,
        other: st.other,
        patched: st.patched,
    }
}

/// What a decision-panel choice does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DecideAct {
    Build,
    Blow,
    Read,
    Exit,
}

/// One entry of the "Next" list: what it says, what it does, and whether it is the
/// preselected, recommended one (always the first).
#[derive(Clone, Debug)]
struct NextOpt {
    label: String,
    act: NextAct,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NextAct {
    Answer,
    CancelCombine,
    WatchOther,
    ReadPrd,
    Combine,
    Blow,
    Handoff(Doc),
    /// Keep going as things are (a fallback model is already writing).
    Stay,
    Read(Doc),
    NewPlan,
    Quit,
    Retry(usize),
    Without(usize),
    /// A skipped writer's model is not in the catalogue: say where to change it.
    ChangeModel(usize),
    RetryCombine,
}

struct Reader {
    doc: Doc,
    scroll: usize,
    renderer: MarkdownRenderer,
    width: usize,
    height: usize,
    rows: usize,
}

pub struct App {
    inconclusive_retries: std::collections::BTreeMap<String, Kind>,
    seat_issue: Option<(Kind, crate::engine::SeatProblem)>,
    seats_view: Option<crate::cli_seats::walkthrough::View>,
    seats_cursor: crate::cli_seats::walkthrough::TerminalView,
    seats_back: Option<Screen>,
    seat_selected: usize,
    seat_detail_scroll: u16,
    seat_proving: bool,
    seat_problems: Vec<(Kind, crate::engine::SeatProblem)>,
    seat_problem_at: usize,
    seat_path: Option<String>,
    look: Look,
    cmd: UnboundedSender<Cmd>,
    pub screen: Screen,
    pub idea: String,
    cursor: usize,
    pub submitted: String,
    pub members: Vec<MemberView>,
    pub combine: CombineState,
    /// Ask me first: the question call and the questions waiting for answers.
    ask: Ask,
    pub combine_pane: Pane,
    pub blow: BlowState,
    /// The leader's ruling and rewrite, streamed.
    pub rule_pane: Pane,
    pub v2: Option<Saved>,
    pub findings: Option<Saved>,
    pub tab: usize,
    pub folder: Option<PathBuf>,
    pub quote: Option<PendingQuote>,
    /// The approved phase in flight: when it started, its ceiling, and what was spent before it.
    phase_run: Option<PhaseRun>,
    /// The full key list is open over the results screen (`?`).
    keys_open: bool,
    /// The worst-case extra for retries and fallbacks approved with the writers' price.
    fallback_allowance: Micros,
    /// The costs last written to the run folder's run.json.
    costs_saved: crate::files::RunCosts,
    /// How long each finished stage took, by stage name, for run.json.
    stage_secs: Vec<(String, u64)>,
    /// A reopened plan's total run time from its run.json; `None` for folders without times.
    earlier_secs: Option<u64>,
    /// The most one writer's fallback can still cost, from the same approved quote.
    writer_fallback_worst: Micros,
    pub notice: Option<String>,
    /// Sent prompts are folded to one line until `p` opens them; shared by every transcript.
    pub show_prompt: bool,
    /// Provider errors are one plain line; `d` shows the provider's own reply.
    pub show_details: bool,
    /// What each member's retry was quoted at, by nick, for the "Retry it" option.
    prices: Vec<(String, Micros)>,
    reader: Option<Reader>,
    handoff: Option<Handoff>,
    /// The Save / Blow it up / Exit choice shown when a plan lands.
    decide: Option<Decide>,
    /// YOLO mode: the saved setting, and the run in flight that is rolling on by itself.
    pub yolo: bool,
    finale: bool,
    finale_since: Duration,
    finale_skipped: bool,
    /// The results came from a folder on disk: no cost was saved with them.
    from_disk: bool,
    /// What a reopened plan had already cost before this session, so it never reads as a new charge.
    earlier: Micros,
    /// A call was approved since the plan opened (even one that has cost nothing so far).
    approved_since_open: bool,
    /// Money spent that no stage shows any more: earlier Blow it up rounds, a retried writer's
    /// failed call, a redone combine, and whatever a reopened run's `run.json` held that the
    /// loaded stages do not carry. Only ever grows, so `run.json` never shows less than was spent.
    carried: Micros,
    /// Ask the terminal for a full repaint (effects ended, a label changed under wide glyphs).
    repaint: bool,
    /// Whether battle effects were drawn last frame, to repaint once when they stop.
    fx_was_on: bool,
    finale_flash: Option<Duration>,
    finale_sel: usize,
    finale_minutes: u64,
    run_started: Duration,
    rule_stats: Option<RuleStats>,
    pub yolo_run: bool,
    /// A writer was skipped: ask for the combine price once the others settle.
    skip_pending: bool,
    finale_pending: Option<Doc>,
    yolo_combine_sent: bool,
    yolo_blow_sent: bool,
    /// YOLO was paused with `x` and waits for Shift+Y.
    yolo_paused: bool,
    /// The fit report YOLO last answered with a swap: the same one twice in a row means the swap does not help.
    yolo_last_fit: Option<String>,
    yolo_file: Option<PathBuf>,
    yolo_cap: f64,
    /// Shown on the final hand-off panel after a YOLO run.
    yolo_total: Option<Micros>,
    clock: Duration,
    /// Milestone effects: triggered by engine events, drawn over the finished screen.
    fx: MilestoneFx,
    /// The Blow it up battle: action log, camera and background effects.
    battle: Battle,
    /// Where the live view's text sits this frame; background fire may use its blank cells.
    fire_region: Option<Rect>,
    /// The reader that opens when the battle's closing scene ends: (when, what).
    open_after: Option<(Duration, Doc)>,
    /// The camera, not the user, put the view on the current tab.
    camera_drove: bool,
    /// The milestones already counted, so loading a saved run starts no effect.
    seen: Reached,
    menu: start::Menu,
    picker: start::Picker,
    base: PathBuf,
    /// The `--env-file` the run was started with, so debate defaults read the same file.
    env_file: Option<PathBuf>,
    debate: Option<Debate>,
    /// How this run is made: from an idea, a code review, or a new feature on a repository.
    pub mode: Mode,
    repo: Option<RepoView>,
    fit: Option<FitView>,
    /// What each writer's plan seat takes, smallest first.
    plan_rooms: Vec<(crate::cli_seats::CliKind, u64)>,
    feature_rooms: Option<Vec<(crate::cli_seats::CliKind, u64)>>,
    /// The paths the run on screen was narrowed to, so the folders box opens with them.
    code_only: Vec<String>,
    /// The same for the writers still in the run, once a price check found one too small.
    run_rooms: Option<Vec<(crate::cli_seats::CliKind, u64)>>,
    /// Leaving out the tests would get the code past every writer that refused it.
    leaving_tests_out_fits: bool,
    /// The pack's characters and lines, and its path when it is one file.
    code_size: (usize, usize),
    code_only_file: Option<String>,
    /// The seat the price check is waiting for, and since when.
    seat_busy: Option<(crate::cli_seats::CliKind, Duration)>,
    /// What `run.json` keeps about a code run's pack; set when the pack is read or a run is opened.
    code_info: Option<crate::files::CodeInfo>,
    /// Lines about the pack and caching that arrived just before a quote.
    pending_notes: Vec<String>,
    pending_seats: Option<crate::cli_seats::plan::SeatQuote>,
    quote_seats: Option<crate::cli_seats::plan::SeatQuote>,
    /// The notes shown under the price on screen.
    quote_notes: Vec<String>,
    /// Plan a New Feature: an earlier code review of this repo exists, and whether to include it.
    review_prd: Option<PathBuf>,
    use_review: bool,
    pub quit: bool,
}

impl App {
    pub fn new(look: Look, members: Vec<Member>, cmd: UnboundedSender<Cmd>) -> Self {
        Self {
            look,
            cmd,
            screen: Screen::Menu,
            menu: start::Menu::default(),
            picker: start::Picker::default(),
            base: PathBuf::from("."),
            env_file: None,
            idea: String::new(),
            cursor: 0,
            submitted: String::new(),
            members: members
                .into_iter()
                .map(|member| MemberView {
                    attack: Attack::Idle,
                    member,
                    via: None,
                    state: State::Waiting,
                    pane: Pane::default(),
                })
                .collect(),
            combine: CombineState::Idle,
            ask: Ask::default(),
            combine_pane: Pane::default(),
            blow: BlowState::Idle,
            rule_pane: Pane::default(),
            v2: None,
            findings: None,
            tab: 0,
            folder: None,
            quote: None,
            phase_run: None,
            keys_open: false,
            fallback_allowance: 0,
            costs_saved: crate::files::RunCosts::default(),
            stage_secs: Vec::new(),
            earlier_secs: None,
            writer_fallback_worst: 0,
            notice: None,
            show_prompt: false,
            show_details: false,
            prices: Vec::new(),
            reader: None,
            handoff: None,
            decide: None,
            yolo: false,
            finale: false,
            finale_since: Duration::ZERO,
            finale_skipped: false,
            from_disk: false,
            earlier: 0,
            approved_since_open: false,
            carried: 0,
            repaint: false,
            fx_was_on: false,
            finale_flash: None,
            finale_sel: 0,
            finale_minutes: 0,
            run_started: Duration::ZERO,
            rule_stats: None,
            yolo_run: false,
            skip_pending: false,
            finale_pending: None,
            yolo_combine_sent: false,
            yolo_blow_sent: false,
            yolo_paused: false,
            yolo_last_fit: None,
            yolo_file: None,
            yolo_cap: 0.0,
            yolo_total: None,
            clock: Duration::ZERO,
            fx: MilestoneFx::default(),
            battle: Battle::default(),
            fire_region: None,
            open_after: None,
            camera_drove: false,
            seen: Reached::default(),
            debate: None,
            mode: Mode::Plan,
            repo: None,
            fit: None,
            inconclusive_retries: Default::default(),
            seat_issue: None,
            seats_view: None,
            plan_rooms: Vec::new(),
            feature_rooms: None,
            code_only: Vec::new(),
            run_rooms: None,
            leaving_tests_out_fits: false,
            code_size: (0, 0),
            code_only_file: None,
            seat_busy: None,
            seats_cursor: Default::default(),
            seats_back: None,
            seat_selected: 0,
            seat_detail_scroll: 0,
            seat_proving: false,
            seat_problems: vec![],
            seat_problem_at: 0,
            seat_path: None,
            code_info: None,
            pending_notes: Vec::new(),
            pending_seats: None,
            quote_seats: None,
            quote_notes: Vec::new(),
            review_prd: None,
            use_review: false,
            quit: false,
        }
    }

    /// Index of the "★ Combine" tab.
    pub fn combine_tab(&self) -> usize {
        self.members.len()
    }

    /// Index of the "💥 Blow it up" tab.
    pub fn blow_tab(&self) -> usize {
        self.members.len() + 1
    }

    /// Blow it up is offered only once the Ultimate PRD exists.
    pub fn blow_unlocked(&self) -> bool {
        matches!(self.combine, CombineState::Done { .. })
    }

    /// Every member finished or failed, and at least two PRDs exist.
    pub fn combine_unlocked(&self) -> bool {
        let settled = self
            .members
            .iter()
            .all(|m| matches!(m.state, State::Done { .. } | State::Failed { .. }));
        let done = self
            .members
            .iter()
            .filter(|m| matches!(m.state, State::Done { .. }))
            .count();
        settled && done >= 2
    }

    fn busy(&self) -> bool {
        self.members
            .iter()
            .any(|m| matches!(m.state, State::Running { .. } | State::Repairing))
            || matches!(
                self.combine,
                CombineState::Pricing | CombineState::Running { .. }
            )
            || self.blow_busy()
            || self.ask.active()
    }

    fn blow_busy(&self) -> bool {
        matches!(
            self.blow,
            BlowState::Pricing | BlowState::Attacking { .. } | BlowState::Ruling { .. }
        )
    }

    /// "⏱ 1m 12s · spent $0.031 of up to $0.42" ("free" on plans) while a phase runs; the same
    /// line on writers, combine and Blow it up.
    fn live_status(&self) -> Option<String> {
        let run = self.phase_run?;
        let live = match run.kind {
            Kind::Members | Kind::Retry(_) => self
                .members
                .iter()
                .any(|m| matches!(m.state, State::Running { .. } | State::Repairing)),
            Kind::Combine => {
                matches!(self.combine, CombineState::Running { .. })
                    || matches!(self.ask.phase, askui::Phase::Finding { .. })
            }
            Kind::Blow => matches!(
                self.blow,
                BlowState::Attacking { .. } | BlowState::Ruling { .. }
            ),
        };
        if !live {
            return None;
        }
        let secs = self.clock.saturating_sub(run.since).as_secs();
        let spent = self.spent().saturating_sub(run.base);
        let money = if run.ceiling == 0 && spent == 0 {
            "free: $0 on OpenRouter".to_owned()
        } else {
            format!(
                "spent {} of up to {}",
                fmt_spent(spent),
                fmt_usd(run.ceiling)
            )
        };
        Some(format!("⏱ {}m {:02}s · {money}", secs / 60, secs % 60))
    }

    /// The cost line of the footer: one run's total, or a reopened plan's earlier and new money.
    fn spent_label(&self) -> Option<String> {
        let spent = self.spent();
        if self.earlier > 0 {
            return Some(format!(
                "Spent on this plan earlier {} · this session {}",
                fmt_spent(self.earlier),
                match spent.saturating_sub(self.earlier) {
                    0 => "$0.0000".to_owned(),
                    new => fmt_spent(new),
                }
            ));
        }
        (spent > 0).then(|| format!("Spent this run {}", fmt_spent(spent)))
    }

    /// A reopened plan with nothing called yet in this session.
    fn untouched_since_open(&self) -> bool {
        self.earlier > 0
            && !self.approved_since_open
            && !self.busy()
            && self.spent() <= self.earlier
    }

    /// Money spent in this session only: a reopened plan's earlier money is left out.
    fn session_spent(&self) -> Micros {
        self.spent().saturating_sub(self.earlier)
    }

    /// Money counted for this run so far.
    pub fn spent(&self) -> Micros {
        let members: Micros = self
            .members
            .iter()
            .map(|m| match &m.state {
                State::Done { cost, .. } | State::Failed { cost, .. } => cost.micros,
                _ => 0,
            })
            .sum();
        let attacks: Micros = self
            .members
            .iter()
            .map(|m| match &m.attack {
                Attack::Done { cost, .. } | Attack::Failed { cost, .. } => cost.micros,
                _ => 0,
            })
            .sum();
        self.carried
            + members
            + attacks
            + self.ask.cost.map_or(0, |c| c.micros)
            + match &self.combine {
                CombineState::Done { cost, .. } | CombineState::Failed { cost, .. } => cost.micros,
                _ => 0,
            }
            + match &self.blow {
                BlowState::Done { cost, .. } | BlowState::Failed { cost, .. } => cost.micros,
                _ => 0,
            }
    }

    pub fn animating(&self) -> bool {
        self.debate
            .as_ref()
            .is_some_and(|d| d.animating(&self.look, self.clock))
            || self.fx.active()
            || self.open_after.is_some()
            // The repo read is a status update (the seconds count up, the result appears on its
            // own), so it ticks even with effects off.
            || self.repo.as_ref().is_some_and(|r| r.is_scanning())
            || self.battle.victory_active(self.clock)
            || self.look.level != FxLevel::Off
                && (self.busy()
                    || matches!(self.screen, Screen::Finale | Screen::Decide)
                    || matches!(self.screen, Screen::Pricing(_))
                    // The feature box's example hints fade in and out while it is empty.
                    || (self.screen == Screen::Idea && self.mode == Mode::Feature && self.idea.is_empty())
                    || (matches!(self.screen, Screen::Idea | Screen::Menu)
                        && self.clock < Duration::from_millis(1400)))
    }

    /// Take the repo read's result when its thread has finished.
    fn poll_repo(&mut self) {
        if let Some(repo) = &mut self.repo
            && repo.poll()
            && self.mode == Mode::Feature
        {
            self.review_prd = repo
                .root()
                .and_then(|root| codepack::find_review_prd(&self.base, root));
        }
    }

    /// The repo worker has finished and the screen has not shown that result yet.
    pub fn repo_result_waiting(&self) -> bool {
        self.repo.as_ref().is_some_and(|r| r.result_waiting())
    }

    /// What the screens call the documents in this mode.
    fn say(&self, text: &str) -> String {
        price_words::words(self.mode, text)
    }

    pub fn update(&mut self, msg: Msg) {
        // A key while the repo screen still says it is reading must be handled
        // against that state. Polling first applies a result the user has not
        // seen, and Esc (stop reading) then leaves for the menu.
        let key_during_scan = matches!(msg, Msg::Key(_))
            && self.screen == Screen::Repo
            && self.repo.as_ref().is_some_and(|r| r.is_scanning());
        if !key_during_scan {
            self.poll_repo();
        }
        match msg {
            Msg::Tick => {}
            Msg::Paste(text) => {
                if let (Screen::Debate, Some(debate)) = (&self.screen, &mut self.debate) {
                    debate.paste(&text);
                } else if self.screen == Screen::Seats {
                    self.seats_cursor.paste(&text);
                } else if self.screen == Screen::Ask {
                    if let askui::Phase::Waiting(view) = &mut self.ask.phase {
                        view.paste(&text);
                    }
                } else if self.screen == Screen::Repo {
                    if let Some(repo) = &mut self.repo {
                        repo.paste(&text);
                    }
                } else if self.screen == Screen::Fit {
                    if let Some(fit) = &mut self.fit {
                        fit.paste(&text);
                    }
                } else if self.screen == Screen::Idea {
                    let clean: String = text
                        .replace("\r\n", "\n")
                        .chars()
                        .filter(|c| *c == '\n' || !c.is_control())
                        .collect();
                    self.idea.insert_str(self.cursor, &clean);
                    self.cursor += clean.len();
                }
            }
            Msg::Key(key) => {
                self.with_fx(|app| app.key(key));
                self.flush_finale();
                self.flush_questions();
            }
            Msg::Engine(ev) => self.with_fx(|app| {
                app.engine(ev);
                app.yolo_advance();
                app.continue_after_skip();
                app.flush_questions();
            }),
        }
        if key_during_scan {
            // The key was applied to the reading screen. A result that arrived
            // in the same turn can show now, unless Esc already stopped the read
            // (that drops the receiver, so this poll does nothing).
            self.poll_repo();
        }
    }

    /// Advance the animation clock; `now` is time since the app started.
    pub fn set_clock(&mut self, now: Duration) {
        self.clock = now;
        self.poll_repo();
        if let Some((due, doc)) = self.open_after
            && now >= due
        {
            self.open_after = None;
            if self.screen == Screen::Results && self.tab == self.blow_tab() {
                self.open_decide(doc);
            }
        }
        let fx_on = self.battle_live() || self.battle.victory_active(now);
        if self.fx_was_on && !fx_on {
            // The last frame with sparks must not stay on the glass.
            self.repaint = true;
        }
        self.fx_was_on = fx_on;
        self.yolo_advance();
        self.flush_finale();
        if self.battle_live() {
            self.battle.full = self.battle_motion() == Motion::Full;
            let active = self.battle_active();
            let cut = self.battle.poll(now, &active);
            self.apply_cut(cut);
        }
    }

    /// True once when the terminal should be wiped and drawn from scratch.
    pub fn take_repaint(&mut self) -> bool {
        std::mem::take(&mut self.repaint)
    }

    fn send(&self, cmd: Cmd) {
        let _ = self.cmd.send(cmd);
    }

    // ---- milestone effects ----

    /// What has happened so far, as flags the effects diff.
    fn reached(&self) -> Reached {
        Reached {
            writers: self
                .members
                .iter()
                .map(|m| matches!(m.state, State::Done { .. }))
                .collect(),
            all_done: self.combine_unlocked(),
            combining: matches!(self.combine, CombineState::Running { .. }),
            ultimate: self.blow_unlocked(),
            blowing: matches!(
                self.blow,
                BlowState::Attacking { .. } | BlowState::Ruling { .. }
            ),
            v2: self.v2.is_some(),
        }
    }

    /// Run an engine event or a key, then start the effect for every milestone it crossed.
    fn with_fx(&mut self, step: impl FnOnce(&mut Self)) {
        let reviews = matches!(self.mode, Mode::Review | Mode::Design);
        (self.battle.reviews, self.fx.reviews) = (reviews, reviews);
        step(self);
        let now = self.reached();
        for milestone in self.seen.crossed(&now) {
            // The writers are all in: the main view becomes the "Squad assembled" summary.
            let on_failed = matches!(
                self.members.get(self.tab).map(|m| &m.state),
                Some(State::Failed { .. })
            );
            if milestone == Milestone::AllDone && self.screen == Screen::Results && !on_failed {
                self.tab = self.combine_tab();
            }
            self.fx.trigger(milestone);
        }
        self.seen = now;
        self.track_stage_secs();
        self.save_costs();
    }

    /// Every stage's cost, with the total.
    fn run_costs(&self) -> crate::files::RunCosts {
        use crate::files::StageCost;
        let mut stages = Vec::new();
        let stage_secs = &self.stage_secs;
        let mut add = |stage: String, cost: &Cost| {
            let secs = stage_secs
                .iter()
                .find(|(n, _)| *n == stage)
                .map(|(_, s)| *s);
            stages.push(StageCost {
                stage,
                micros: cost.micros,
                unknown: cost.unknown,
                secs,
            })
        };
        for m in &self.members {
            match &m.state {
                State::Done { cost, .. } | State::Failed { cost, .. } => {
                    add(format!("writer:{}", m.member.nick), cost)
                }
                _ => {}
            }
            if let Attack::Done { cost, .. } | Attack::Failed { cost, .. } = &m.attack {
                add(format!("attack:{}", m.member.nick), cost);
            }
        }
        if let Some(cost) = &self.ask.cost {
            add("ask".into(), cost);
        }
        if let CombineState::Done { cost, .. } | CombineState::Failed { cost, .. } = &self.combine {
            add("combine".into(), cost);
        }
        if let BlowState::Done { cost, .. } | BlowState::Failed { cost, .. } = &self.blow {
            add("blow".into(), cost);
        }
        crate::files::RunCosts {
            cli: None,
            stages,
            total_micros: self.spent(),
            blow: self.rule_stats.map(|st| crate::files::BlowTally {
                found: st.found,
                accepted: st.accepted,
                rejected: st.rejected,
                merged: st.merged,
                other: st.other,
                patched: st.patched,
            }),
            code: self.code_info.clone(),
        }
    }

    /// Note how long each stage took the moment it finishes (from its approval), and forget the
    /// time of a stage that is running again.
    fn track_stage_secs(&mut self) {
        let Some(run) = self.phase_run else { return };
        let secs = self.clock.saturating_sub(run.since).as_secs();
        let mut stages: Vec<(String, bool, bool)> = Vec::new();
        for (i, m) in self.members.iter().enumerate() {
            // A retry runs one writer; the others keep the time they already have.
            let writers_phase = match run.kind {
                Kind::Members => true,
                Kind::Retry(only) => only == i,
                _ => false,
            };
            let nick = &m.member.nick;
            stages.push((
                format!("writer:{nick}"),
                matches!(m.state, State::Done { .. } | State::Failed { .. }),
                writers_phase,
            ));
            stages.push((
                format!("attack:{nick}"),
                matches!(m.attack, Attack::Done { .. } | Attack::Failed { .. }),
                run.kind == Kind::Blow,
            ));
        }
        stages.push((
            "ask".into(),
            self.ask.cost.is_some() && !self.ask.listening(),
            run.kind == Kind::Combine,
        ));
        stages.push((
            "combine".into(),
            matches!(
                self.combine,
                CombineState::Done { .. } | CombineState::Failed { .. }
            ),
            run.kind == Kind::Combine,
        ));
        stages.push((
            "blow".into(),
            matches!(self.blow, BlowState::Done { .. } | BlowState::Failed { .. }),
            run.kind == Kind::Blow,
        ));
        for (name, finished, now_running) in stages {
            let known = self.stage_secs.iter().any(|(n, _)| *n == name);
            if finished && now_running && !known {
                self.stage_secs.push((name, secs));
            } else if !finished && known {
                self.stage_secs.retain(|(n, _)| *n != name);
            }
        }
    }

    /// Write run.json into the run folder whenever a cost changed, so a reopened run shows it.
    fn save_costs(&mut self) {
        // A code run is saved from the start, even when it is free: run.json holds the mode and pack hash.
        if self.from_disk || (self.spent() == 0 && self.code_info.is_none()) {
            return;
        }
        let Some(folder) = self.folder.clone() else {
            return;
        };
        let costs = self.run_costs();
        if costs != self.costs_saved {
            crate::files::write_costs(&folder, &costs);
            self.costs_saved = costs;
        }
    }

    /// Where the tab chips and the frame are on this rendered screen.
    fn fx_targets(&self, area: Rect, buf: &Buffer) -> Targets {
        let writers = self.members.len();
        let mut at = Targets {
            area,
            writers,
            ..Targets::default()
        };
        // Find the tab chips by their labels, in reading order below the top border; this holds
        // for any strip layout (one row, wrapped, or the overflow fallback).
        let mut cursor = (area.y + 1, 0usize);
        for i in 0..self.tab_count() {
            let label = self.tab_label(i).0;
            let name = label.split_once(' ').map_or(label.as_str(), |(_, n)| n);
            let len = UnicodeWidthStr::width(name);
            let want: Vec<String> = name.chars().map(String::from).collect();
            let mut hit = None;
            'rows: for y in cursor.0..area.bottom().min(area.y + 14) {
                // Cells in reading order, with the blank second cell of a wide character left out.
                let mut cells: Vec<(u16, &str)> = Vec::new();
                let mut skip = 0u16;
                for x in area.x..area.right() {
                    let sym = buf[(x, y)].symbol();
                    if skip > 0 {
                        skip -= 1;
                        continue;
                    }
                    skip = (UnicodeWidthStr::width(sym) as u16).saturating_sub(1);
                    cells.push((x, sym));
                }
                let start = if y == cursor.0 { cursor.1 } else { 0 };
                for s in start..cells.len() {
                    let fits = want
                        .iter()
                        .enumerate()
                        .all(|(k, g)| cells.get(s + k).is_some_and(|(_, sym)| *sym == g.as_str()));
                    if fits && (s == 0 || cells[s - 1].1 == " ") {
                        let x = cells[s].0.saturating_sub(3).max(area.x);
                        hit = Some(Rect::new(x, y, cells[s].0 + len as u16 + 1 - x, 1));
                        cursor = (y, s + want.len());
                        break 'rows;
                    }
                }
            }
            at.chips.push(hit);
        }
        at.tab_row = at
            .chip(writers)
            .or_else(|| at.chips.iter().flatten().next().copied())
            .map(|c| c.y);
        at
    }

    /// Draw the live effects over the finished screen: tab chips, border and free rows only.
    fn draw_milestone_fx(&mut self, area: Rect, buf: &mut Buffer) {
        if !self.fx.active() {
            return;
        }
        let theme = &self.look.theme;
        let colour = |style: Style| style.fg.unwrap_or(ratatui::style::Color::Reset);
        let cues = Cues {
            motion: Motion::resolve(self.look.level, self.look.no_color),
            color: !self.look.no_color,
            success: colour(theme.success()),
            accent: colour(theme.accent()),
            warning: colour(theme.warning()),
            gold: theme.palette.chrome(),
        };
        let at = self.fx_targets(area, buf);
        self.fx.draw(self.clock, &cues, &at, buf);
    }

    // ---- the battle ----

    /// Attacks or the ruling are running.
    fn battle_live(&self) -> bool {
        matches!(
            self.blow,
            BlowState::Attacking { .. } | BlowState::Ruling { .. }
        )
    }

    fn battle_motion(&self) -> Motion {
        Motion::resolve(self.look.level, self.look.no_color)
    }

    /// The tabs the camera may rotate among right now.
    fn battle_active(&self) -> Vec<usize> {
        match self.blow {
            BlowState::Attacking { .. } => self
                .members
                .iter()
                .enumerate()
                .filter(|(_, m)| matches!(m.attack, Attack::Running { .. }))
                .map(|(i, _)| i)
                .collect(),
            _ => Vec::new(),
        }
    }

    /// Move the view where the camera cut, unless the user is reading something else.
    fn apply_cut(&mut self, cut: Option<usize>) {
        if let Some(tab) = cut
            && self.screen == Screen::Results
            && tab < self.tab_count()
        {
            self.tab = tab;
            self.camera_drove = true;
        }
    }

    /// The strip is shown while the battle runs and for a moment after v2 lands.
    fn battle_visible(&self) -> bool {
        self.battle_live()
            || self
                .battle
                .ended
                .is_some_and(|t| self.clock >= t && self.clock - t < Duration::from_millis(3000))
                && !self.battle.lines().is_empty()
    }

    /// The tally and the K.O. line as plain text, for readers who get no animation.
    fn battle_recap(&self) -> Vec<String> {
        self.battle
            .lines()
            .iter()
            .filter(|l| l.tone == Tone::Win && !l.text.starts_with("v2 ready"))
            .map(|l| l.plain())
            .collect()
    }

    fn battle_next(&self) -> String {
        let name = self
            .battle
            .leader
            .clone()
            .unwrap_or_else(|| "the Squad Leader".to_owned());
        match self.blow {
            BlowState::Attacking { .. } => {
                format!("Next: {name} rules on every hit (usually 3-6 min)")
            }
            BlowState::Ruling { .. } => {
                "Next: v2 is saved, then you choose what to do (3-6 min)".to_owned()
            }
            BlowState::Done { .. } => "Next: your finished plan →".to_owned(),
            _ => "Next: pick a step below".to_owned(),
        }
    }

    /// One line per attacker with its real state: waiting, streaming, hits, or down.
    fn draw_roster(&self, area: Rect, buf: &mut Buffer) {
        let theme = &self.look.theme;
        let mut row = 0;
        for (i, view) in self.members.iter().enumerate() {
            if row >= area.height {
                break;
            }
            let nick = display_nick(&view.member.nick);
            let (mark, text, style) = match &view.attack {
                Attack::Idle => ("·", "waiting".to_owned(), theme.quiet_chrome()),
                Attack::Running { progress, .. } => (
                    "…",
                    match (progress.chars, progress.thinking_chars) {
                        (0, 0) => "aiming".to_owned(),
                        (0, t) => format!("thinking, {}", chars_phrase(t)),
                        (c, _) => format!("striking, {}", chars_phrase(c)),
                    },
                    theme.accent(),
                ),
                Attack::Done { .. } => (
                    "✓",
                    match self.battle.hits_by.get(i).copied().flatten() {
                        Some(h) => format!("landed {}", hits_phrase(h)),
                        None => "landed".to_owned(),
                    },
                    theme.success(),
                ),
                Attack::Failed { reason, .. } => (
                    "×",
                    format!("down: {}", plain::ellipsize(reason, 40)),
                    theme.error(),
                ),
                Attack::SatOut { reason } => ("-", format!("sat out: {reason}"), theme.warning()),
            };
            let line = format!("{mark} {nick:<10} {text}");
            let width = usize::from(area.width);
            // A sat-out reason wraps: it must be readable. The other rows stay one line.
            let rows = if matches!(view.attack, Attack::SatOut { .. }) {
                wrap_words(&line, width.max(10))
            } else {
                vec![plain::ellipsize(&line, width)]
            };
            for text in rows.into_iter().take(usize::from(area.height - row)) {
                Paragraph::new(Line::styled(text, style))
                    .render(Rect::new(area.x, area.y + row, area.width, 1), buf);
                row += 1;
            }
        }
    }

    /// Give the bottom of the live area to the battle strip while it is showing.
    fn split_battle(&self, live: Rect) -> (Rect, Option<Rect>) {
        if !self.battle_visible() || live.height < 3 {
            return (live, None);
        }
        if live.height < 9 {
            return (Rect::new(live.x, live.y, live.width, 0), Some(live));
        }
        // While attacks run the Battle panel owns most of the screen; otherwise the old share.
        let h = if matches!(self.blow, BlowState::Attacking { .. }) {
            (live.height * 3 / 5).clamp(5, live.height - 4)
        } else {
            (live.height * 5 / 11).clamp(5, 9)
        };
        let top = live.height - h;
        (
            Rect::new(live.x, live.y, live.width, top),
            Some(Rect::new(live.x, live.y + top, live.width, h)),
        )
    }

    /// Draw the battle strip: the log, the camera hint and what comes next.
    fn draw_battle(&self, strip: Rect, buf: &mut Buffer) {
        let theme = &self.look.theme;
        let mono = self.look.no_color;
        let block = theme.panel_focused(if mono { "Battle" } else { "🥊 Battle" });
        let inner = block.inner(strip);
        block.render(strip, buf);
        if inner.width < 8 || inner.height == 0 {
            return;
        }
        // The hit counter sits on the top border and pops after a strike.
        let attackers = self
            .members
            .iter()
            .filter(|m| !matches!(m.attack, Attack::Idle | Attack::SatOut { .. }))
            .count();
        let finished = self
            .members
            .iter()
            .filter(|m| matches!(m.attack, Attack::Done { .. } | Attack::Failed { .. }))
            .count();
        let counter = format!(
            " {finished} of {attackers} attackers done · {} finding{} ",
            self.battle.hits,
            if self.battle.hits == 1 { "" } else { "s" }
        );
        let w = text::display_width(&counter) as u16;
        if strip.width > w + 16 {
            let style =
                if self.battle.counter_pops(self.clock) && self.battle_motion() == Motion::Full {
                    theme
                        .warning()
                        .add_modifier(Modifier::BOLD | Modifier::REVERSED)
                } else {
                    theme.chrome()
                };
            Paragraph::new(Line::styled(counter, style))
                .render(Rect::new(strip.right() - w - 2, strip.y, w, 1), buf);
        }
        let extras = 1 + u16::from(inner.height >= 4);
        let log_rows = inner.height.saturating_sub(extras);
        let width = usize::from(inner.width);
        // One live progress line per working attacker sits under the log, updated in place.
        let live = self.battle.live_lines();
        let live_rows = live.len().min(usize::from(log_rows).saturating_sub(1));
        let live_start = live.len() - live_rows;
        for (k, text) in live[live_start..].iter().enumerate() {
            let y = inner.y + log_rows - live_rows as u16 + k as u16;
            Paragraph::new(Line::styled(plain::ellipsize(text, width), theme.accent()))
                .render(Rect::new(inner.x, y, inner.width, 1), buf);
        }
        let log_rows = log_rows - live_rows as u16;
        for (y, line) in (inner.y..).zip(self.battle.tail(usize::from(log_rows))) {
            let style = match line.tone {
                // Body weight, not dim: the feed must read as clearly as the transcript.
                Tone::Quiet => theme.body(),
                Tone::Hit => theme.warning().add_modifier(Modifier::BOLD),
                Tone::Miss => theme.error(),
                Tone::Win => theme.success().add_modifier(Modifier::BOLD),
                Tone::Bench => theme.accent(),
            };
            let text = if mono { line.plain() } else { line.full() };
            Paragraph::new(Line::styled(plain::ellipsize(&text, width), style))
                .render(Rect::new(inner.x, y, inner.width, 1), buf);
        }
        let mut y = inner.bottom() - extras;
        if inner.height >= 4 {
            Paragraph::new(Line::styled(
                plain::ellipsize(&self.battle.camera_hint(mono), width),
                theme.chrome(),
            ))
            .render(Rect::new(inner.x, y, inner.width, 1), buf);
            y += 1;
        }
        Paragraph::new(Line::styled(
            plain::ellipsize(&self.battle_next(), width),
            theme.accent().add_modifier(Modifier::BOLD),
        ))
        .render(Rect::new(inner.x, y, inner.width, 1), buf);
    }

    /// Flashes on chips and the screen edge, and fire in blank cells behind the live view.
    fn draw_battle_fx(&mut self, area: Rect, buf: &mut Buffer) {
        let victory = self.battle.victory_active(self.clock);
        if !(self.battle_live() || victory) || !self.battle.drawable() {
            return;
        }
        let theme = &self.look.theme;
        let colour = |style: Style| style.fg.unwrap_or(ratatui::style::Color::Reset);
        let cues = BattleCues {
            motion: self.battle_motion(),
            color: !self.look.no_color,
            success: colour(theme.success()),
            accent: colour(theme.accent()),
            warning: colour(theme.warning()),
            error: colour(theme.error()),
            gold: theme.palette.chrome(),
        };
        if cues.motion != Motion::Full {
            return;
        }
        self.battle.full = true;
        let at = self.fx_targets(area, buf);
        self.battle.draw_flashes(self.clock, &cues, &at, buf);
        if self.battle_live()
            && let Some(region) = self.fire_region
        {
            self.battle.draw_background(self.clock, &cues, region, buf);
        }
        self.battle.draw_victory(self.clock, &cues, area, buf);
    }

    // ---- engine events ----

    fn engine(&mut self, mut ev: Ev) {
        price_words::event(self.mode, &mut ev);
        match ev {
            Ev::SeatsConfig(view) => {
                self.seats_cursor.reset();
                if let Some(v) = &view {
                    self.seats_cursor.text = v.input_value.clone();
                }
                if view.is_some() {
                    if self.screen != Screen::Seats {
                        self.seats_back = Some(self.screen.clone());
                    }
                    self.screen = Screen::Seats;
                } else {
                    self.screen = self.seats_back.take().unwrap_or(Screen::Menu);
                }
                self.seats_view = view;
            }
            Ev::Debate(ev) => {
                if let Some(debate) = &mut self.debate {
                    debate.event(ev, self.clock);
                }
            }
            Ev::PlanRooms(rooms) => self.plan_rooms = rooms,
            Ev::FeatureRooms(rooms) => self.feature_rooms = Some(rooms),
            Ev::RunRooms(rooms) => self.run_rooms = Some(rooms),
            Ev::LeaveTestsOut(fits) => self.leaving_tests_out_fits = fits,
            Ev::SeatBusy(kind) => self.seat_busy = kind.map(|kind| (kind, self.clock)),
            Ev::Pricing(kind) => {
                self.seat_busy = None;
                self.pending_notes.clear();
                self.pending_seats = None;
                match kind {
                    Kind::Combine => self.combine = CombineState::Pricing,
                    Kind::Blow => self.blow = BlowState::Pricing,
                    Kind::Retry(_) => {
                        self.notice = Some("Looking up the price of the retry…".into())
                    }
                    Kind::Members => {
                        self.seat_problems.clear();
                        self.show_pricing(kind);
                    }
                }
            }
            Ev::Pack(info) => {
                self.leaving_tests_out_fits = false;
                self.run_rooms = None;
                self.code_size = info.size;
                self.code_only_file = info.only_file.clone();
                self.code_info = Some(crate::files::CodeInfo {
                    mode: info.mode.key().to_owned(),
                    repo: info.repo.display().to_string(),
                    name: info.name.clone(),
                    pack_sha256: info.hash.clone(),
                    files: info.files,
                    skipped: info.skipped,
                    tokens: info.tokens,
                });
            }
            Ev::Seats(seats) => self.pending_seats = Some(seats),
            Ev::PricingCancelled(kind) => {
                self.seat_busy = None;
                self.clear_yolo_run();
                self.seat_proving = false;
                self.pending_notes.clear();
                self.pending_seats = None;
                self.quote = None;
                match kind {
                    Kind::Combine => {
                        self.end_asking();
                        self.combine = CombineState::Idle;
                    }
                    Kind::Blow => self.blow = BlowState::Idle,
                    _ => {}
                }
                self.screen = if kind == Kind::Members {
                    self.input_screen()
                } else {
                    Screen::Results
                };
            }
            Ev::SeatIssue { kind, problems } => {
                self.seat_busy = None;
                self.seat_proving = false;
                self.yolo_run = false;
                self.yolo_paused = true;
                // Keep the active form stable when another writer fails.
                let active = (self.screen == Screen::SeatIssue)
                    .then(|| self.seat_issue.as_ref().map(|(_, p)| p.seat.clone()))
                    .flatten();
                let mut replaced_active = false;
                for problem in problems {
                    replaced_active |= active.as_ref() == Some(&problem.seat);
                    if let Some(existing) = self
                        .seat_problems
                        .iter_mut()
                        .find(|(_, p)| p.seat == problem.seat)
                    {
                        *existing = (kind, problem);
                    } else {
                        self.seat_problems.push((kind, problem));
                    }
                }
                if active.is_none() {
                    // A screen that opens starts on the seat that decides: the smallest.
                    let rooms = self.run_rooms.as_ref().unwrap_or(self.mode_rooms()).clone();
                    self.seat_problems
                        .sort_by_key(|(_, p)| crate::engine::smallest_first(p, &rooms));
                }
                self.seat_problem_at = active
                    .as_ref()
                    .and_then(|seat| self.seat_problems.iter().position(|(_, p)| &p.seat == seat))
                    .unwrap_or(0);
                self.seat_issue = self.seat_problems.get(self.seat_problem_at).cloned();
                if active.is_none() || replaced_active {
                    self.seat_selected = 0;
                    self.seat_detail_scroll = 0;
                    self.seat_path = None;
                }
                self.screen = Screen::SeatIssue;
            }
            Ev::QuoteNote(lines) => self.pending_notes.extend(lines),
            Ev::Fit(report) => {
                self.seat_busy = None;
                self.fit_asked(report);
            }
            // Only the MCP server asks for an estimate.
            Ev::Estimate { .. } => {}
            Ev::Quote {
                kind,
                quote,
                skipped,
                requires_price_approval,
            } => {
                self.seat_busy = None;
                self.seat_proving = false;
                self.inconclusive_retries.retain(|_, phase| *phase != kind);
                self.seat_problems.retain(|(phase, _)| *phase != kind);
                self.quote_notes = std::mem::take(&mut self.pending_notes);
                self.quote_seats = self.pending_seats.take();
                if kind == Kind::Members {
                    self.prices = quote
                        .lines
                        .iter()
                        .map(|l| (l.label.clone(), l.micros))
                        .collect();
                }
                if self.auto_approves(kind) && !requires_price_approval {
                    // YOLO: no price screen. The engine still holds every call against the daily cap.
                    self.quote = Some((kind, quote, skipped));
                    self.approve(kind);
                    return;
                }
                self.quote = Some((kind, quote, skipped));
                self.screen = Screen::Consent(kind);
            }
            Ev::Failed { kind, message } => {
                self.seat_busy = None;
                let was_yolo = std::mem::take(&mut self.yolo_run);
                let message = if was_yolo {
                    format!("YOLO stopped. {message}")
                } else {
                    message
                };
                if was_yolo && !matches!(kind, Kind::Members) {
                    self.notice = Some(message.clone());
                }
                match kind {
                    Kind::Members => {
                        self.notice = Some(message);
                        self.screen = self.input_screen();
                        self.reset_members();
                    }
                    Kind::Combine => {
                        self.end_asking();
                        self.combine = CombineState::Failed {
                            reason: message,
                            cost: Cost::default(),
                        };
                        self.screen = Screen::Results;
                        self.tab = self.combine_tab();
                    }
                    Kind::Blow => {
                        self.blow = BlowState::Failed {
                            reason: message,
                            cost: Cost::default(),
                        };
                        self.screen = Screen::Results;
                        self.tab = self.blow_tab();
                    }
                    Kind::Retry(_) => {
                        self.notice = Some(message);
                        self.screen = Screen::Results;
                    }
                }
            }
            Ev::Started { folder } => {
                self.folder = Some(folder);
                self.save_costs();
                self.screen = Screen::Results;
                self.tab = 0;
                self.notice = None;
            }
            Ev::Saved { index, path } => {
                if let Some(MemberView {
                    state: State::Done { path: p, .. },
                    ..
                }) = self.members.get_mut(index)
                {
                    *p = Some(path);
                }
            }
            Ev::Member(index, ev) => {
                let now = self.clock;
                if matches!(ev, MemberEv::Running)
                    && let Some(State::Done { cost, .. } | State::Failed { cost, .. }) =
                        self.members.get(index).map(|m| &m.state)
                {
                    let micros = cost.micros;
                    self.bank(micros);
                }
                let Some(view) = self.members.get_mut(index) else {
                    return;
                };
                // The label names the model that answered: a new attempt and a
                // failed one have none.
                if matches!(ev, MemberEv::Running | MemberEv::Failed { .. }) {
                    view.via = None;
                }
                view.state = match ev {
                    MemberEv::Running => State::Running {
                        since: now,
                        progress: Progress::default(),
                    },
                    MemberEv::Prompt {
                        label,
                        model,
                        system,
                        user,
                    } => {
                        view.pane
                            .transcript
                            .begin(&label, &model, system.as_deref(), &user);
                        return;
                    }
                    MemberEv::Fallback(model) => {
                        view.via = Some(model);
                        return;
                    }
                    MemberEv::Retrying(note) => {
                        view.pane.transcript.note(false, &note);
                        view.pane.retry = Some(note);
                        return;
                    }
                    MemberEv::Text(text) => {
                        view.pane.retry = None;
                        view.pane.transcript.answer(&text);
                        bump_member(&view.state, now, |p| p.chars += text.chars().count())
                    }
                    MemberEv::Think(text) => {
                        view.pane.transcript.thinking(&text);
                        bump_member(&view.state, now, |p| p.thinking_chars += text.len())
                    }
                    MemberEv::Repairing => State::Repairing,
                    MemberEv::Done {
                        text,
                        warning,
                        cost,
                    } => {
                        view.pane.retry = None;
                        if let Some(w) = &warning {
                            view.pane.transcript.note(false, w);
                        }
                        State::Done {
                            text,
                            warning,
                            cost,
                            path: None,
                        }
                    }
                    MemberEv::Failed { reason, cost } => {
                        view.pane.retry = None;
                        if !view.pane.transcript.is_empty() {
                            view.pane.transcript.note(true, &reason);
                        }
                        State::Failed { reason, cost }
                    }
                    // Only attackers sit out.
                    MemberEv::SatOut(_) => return,
                };
                self.yolo_advance();
            }
            Ev::Attack(index, ev) => self.attack_event(index, ev),
            Ev::Rule(ev) => self.rule_event(ev),
            Ev::Ask(ev) => self.ask_event(ev),
            Ev::Combine(ev) => {
                let now = self.clock;
                // The user dropped the combine at the questions: it can be picked again.
                if matches!(&ev, CombineEv::Failed { reason, .. } if reason.starts_with(askui::CANCELLED))
                {
                    self.ask.cost_due = false;
                    if !self.ask.active() {
                        if matches!(self.combine, CombineState::Pricing) {
                            self.combine = CombineState::Idle;
                        }
                        return;
                    }
                    self.end_asking();
                    self.combine = CombineState::Idle;
                    return;
                }
                if !matches!(ev, CombineEv::Prompt { .. }) {
                    self.end_asking();
                }
                if matches!(ev, CombineEv::Running)
                    && std::mem::take(&mut self.ask.restart_clock)
                    && let Some(run) = self.phase_run.as_mut()
                {
                    run.since = now;
                }
                let was_waiting = self.screen == Screen::Results && self.tab == self.combine_tab();
                if matches!(ev, CombineEv::Running)
                    && let CombineState::Done { cost, .. } | CombineState::Failed { cost, .. } =
                        &self.combine
                {
                    let micros = cost.micros;
                    self.bank(micros);
                }
                let pane = &mut self.combine_pane;
                self.combine = match ev {
                    CombineEv::Running => CombineState::Running {
                        since: now,
                        progress: Progress::default(),
                    },
                    CombineEv::Prompt {
                        label,
                        model,
                        system,
                        user,
                    } => {
                        pane.transcript
                            .begin(&label, &model, system.as_deref(), &user);
                        return;
                    }
                    CombineEv::Retrying(note) => {
                        pane.transcript.note(false, &note);
                        pane.retry = Some(note);
                        return;
                    }
                    CombineEv::Text(text) => {
                        pane.retry = None;
                        pane.transcript.answer(&text);
                        bump_combine(&self.combine, now, |p| p.chars += text.chars().count())
                    }
                    CombineEv::Think(text) => {
                        pane.transcript.thinking(&text);
                        bump_combine(&self.combine, now, |p| p.thinking_chars += text.len())
                    }
                    CombineEv::Done {
                        text,
                        warning,
                        cost,
                        path,
                    } => {
                        pane.retry = None;
                        if let Some(w) = &warning {
                            pane.transcript.note(false, w);
                        }
                        CombineState::Done {
                            text,
                            warning,
                            cost,
                            path,
                        }
                    }
                    CombineEv::Failed { reason, cost } => {
                        pane.retry = None;
                        if !pane.transcript.is_empty() {
                            pane.transcript.note(true, &reason);
                        }
                        CombineState::Failed { reason, cost }
                    }
                };
                if self.yolo_run {
                    match &self.combine {
                        CombineState::Done { .. } => {
                            self.yolo_blow_sent = true;
                            self.send(Cmd::PrepareBlow);
                            return;
                        }
                        CombineState::Failed { reason, .. } => {
                            let why = format!("YOLO stopped. The combine failed: {reason}");
                            self.yolo_stop(&why);
                            return;
                        }
                        _ => {}
                    }
                }
                // The Ultimate PRD opens in the reader the moment it lands, if you are waiting on it.
                if was_waiting && matches!(self.combine, CombineState::Done { .. }) {
                    self.open_decide(Doc::Ultimate);
                }
            }
        }
    }

    /// One member's attack event: the screen state first, then the battle story it tells.
    fn attack_event(&mut self, index: usize, ev: MemberEv) {
        enum Beat {
            None,
            Aim,
            Stream(bool),
            Strike(String),
            Fallback(String),
            Down(String),
        }
        let Some(nick) = self.members.get(index).map(|m| m.member.nick.clone()) else {
            return;
        };
        let retry = self.members[index].pane.retry.clone();
        let beat = match &ev {
            MemberEv::Running => Beat::Aim,
            MemberEv::Text(_) => Beat::Stream(false),
            MemberEv::Think(_) => Beat::Stream(true),
            MemberEv::Done { text, .. } => Beat::Strike(text.clone()),
            MemberEv::Fallback(model) => Beat::Fallback(model.clone()),
            MemberEv::Failed { reason, .. } => Beat::Down(reason.clone()),
            _ => Beat::None,
        };
        self.attack_state(index, ev);
        if !self.battle_live() {
            return;
        }
        let now = self.clock;
        self.battle.full = self.battle_motion() == Motion::Full;
        let cut = match beat {
            Beat::None => None,
            Beat::Aim => self.battle.aim(now, index, &nick),
            Beat::Stream(thinking) => {
                let total = match &self.members[index].attack {
                    Attack::Running { progress, .. } => progress.chars + progress.thinking_chars,
                    _ => 0,
                };
                self.battle.stream(now, index, &nick, total, thinking)
            }
            Beat::Strike(text) => {
                let (hits, dropped) = match &self.combine {
                    CombineState::Done { text: prd, .. } => {
                        let checked = crate::prompts::check_findings('A', &text, prd);
                        (checked.kept_count, checked.dropped)
                    }
                    _ => (crate::prompts::defect_ids('A', &text).len(), Vec::new()),
                };
                let cut = self.battle.strike(now, index, &nick, hits);
                self.battle.deflects += dropped.len();
                for (_, _, why) in dropped.iter().take(2) {
                    self.battle.deflected(now, why);
                }
                if dropped.len() > 2 {
                    self.battle
                        .deflected(now, &format!("{} more: quote not found", dropped.len() - 2));
                }
                cut
            }
            Beat::Fallback(model) => {
                let why = retry.unwrap_or_else(|| "its own model failed".to_owned());
                self.battle.fallback(now, index, &nick, &why, &model)
            }
            Beat::Down(reason) => self.battle.down(now, index, &nick, &reason),
        };
        self.apply_cut(cut);
        let finished = self
            .members
            .iter()
            .filter(|m| matches!(m.attack, Attack::Done { .. } | Attack::Failed { .. }))
            .count();
        let flying = self
            .members
            .iter()
            .any(|m| matches!(m.attack, Attack::Running { .. }));
        if finished > 0 && !flying {
            self.battle.all_in(now, finished);
        }
    }

    fn attack_state(&mut self, index: usize, ev: MemberEv) {
        let now = self.clock;
        let Some(view) = self.members.get_mut(index) else {
            return;
        };
        let bump = |attack: &Attack, change: &dyn Fn(&mut Progress)| {
            let (since, mut progress) = match attack {
                Attack::Running { since, progress } => (*since, *progress),
                _ => (now, Progress::default()),
            };
            change(&mut progress);
            Attack::Running { since, progress }
        };
        view.attack = match ev {
            MemberEv::Running => Attack::Running {
                since: now,
                progress: Progress::default(),
            },
            MemberEv::Prompt {
                label,
                model,
                system,
                user,
            } => {
                view.pane
                    .transcript
                    .begin(&label, &model, system.as_deref(), &user);
                // A new attempt starts its live line over.
                if let Attack::Running { since, .. } = view.attack {
                    view.attack = Attack::Running {
                        since,
                        progress: Progress::default(),
                    };
                }
                return;
            }
            MemberEv::Retrying(note) => {
                view.pane.transcript.note(false, &note);
                view.pane.retry = Some(note);
                return;
            }
            MemberEv::Fallback(_) => {
                if let Attack::Running { since, .. } = view.attack {
                    view.attack = Attack::Running {
                        since,
                        progress: Progress::default(),
                    };
                }
                return;
            }
            MemberEv::Repairing => return,
            MemberEv::Text(text) => {
                view.pane.retry = None;
                view.pane.transcript.answer(&text);
                bump(&view.attack, &|p| p.chars += text.chars().count())
            }
            MemberEv::Think(text) => {
                view.pane.transcript.thinking(&text);
                bump(&view.attack, &|p| p.thinking_chars += text.len())
            }
            MemberEv::Done {
                text,
                warning,
                cost,
            } => {
                view.pane.retry = None;
                if let Some(w) = &warning {
                    view.pane.transcript.note(false, w);
                }
                Attack::Done {
                    text,
                    warning,
                    cost,
                }
            }
            MemberEv::Failed { reason, cost } => {
                view.pane.retry = None;
                if !view.pane.transcript.is_empty() {
                    view.pane.transcript.note(true, &reason);
                }
                Attack::Failed { reason, cost }
            }
            MemberEv::SatOut(reason) => Attack::SatOut { reason },
        };
    }

    /// The leader's events: the screen state first, then the scene it tells.
    fn rule_event(&mut self, ev: RuleEv) {
        enum Beat {
            None,
            Running,
            Leader(String),
            Text(bool),
            Done(String, bool, Option<String>, usize),
            Failed(String),
        }
        let beat = match &ev {
            RuleEv::Running => Beat::Running,
            RuleEv::Prompt { model, .. } => Beat::Leader(model_name(model)),
            RuleEv::Text(_) => Beat::Text(false),
            RuleEv::Think(_) => Beat::Text(true),
            RuleEv::Done {
                rulings,
                v2,
                kept_v1,
                findings,
                ..
            } => Beat::Done(
                rulings.clone(),
                v2.is_some(),
                kept_v1.clone(),
                findings
                    .text
                    .lines()
                    .filter(|l| l.contains(" replaced:"))
                    .count(),
            ),
            RuleEv::Failed { reason, .. } => Beat::Failed(reason.clone()),
            RuleEv::Retrying(_) => Beat::None,
        };
        self.rule_state(ev);
        let now = self.clock;
        let live = self.battle_live();
        if !live && !matches!(beat, Beat::Done(..) | Beat::Failed(_)) {
            return;
        }
        self.battle.full = self.battle_motion() == Motion::Full;
        match beat {
            Beat::None => {}
            Beat::Running => {
                let finished = self
                    .members
                    .iter()
                    .filter(|m| matches!(m.attack, Attack::Done { .. } | Attack::Failed { .. }))
                    .count();
                self.battle.all_in(now, finished);
                let tab = self.blow_tab();
                let cut = self.battle.bench(now, tab);
                self.apply_cut(cut);
            }
            Beat::Leader(name) => self.battle.set_leader(name),
            Beat::Text(thinking) => {
                if let BlowState::Ruling { progress, .. } = &self.blow {
                    let total = progress.chars + progress.thinking_chars;
                    self.battle.ruling_beat(now, total, thinking);
                }
            }
            Beat::Done(rulings, v2, kept_v1, sections) => {
                let tally = tally_rulings(&rulings);
                self.battle.tally(now, tally);
                if v2 {
                    self.battle.patching(now, sections);
                    self.battle.ko(now, tally.accepted);
                    self.battle.v2_ready(now);
                    let tab = self.blow_tab();
                    self.battle.victory(now, tab);
                } else if let Some(why) = kept_v1 {
                    self.battle.kept_v1(now, &why);
                } else {
                    self.battle.kept_v1(now, "no v2 was written");
                }
            }
            Beat::Failed(reason) => self.battle.ruling_failed(now, &reason),
        }
    }

    fn rule_state(&mut self, ev: RuleEv) {
        let now = self.clock;
        let was_waiting = self.screen == Screen::Results && self.tab == self.blow_tab();
        if matches!(ev, RuleEv::Running)
            && let BlowState::Done { cost, .. } | BlowState::Failed { cost, .. } = &self.blow
        {
            let micros = cost.micros;
            self.bank(micros);
        }
        let pane = &mut self.rule_pane;
        self.blow = match ev {
            RuleEv::Running => BlowState::Ruling {
                since: now,
                progress: Progress::default(),
            },
            RuleEv::Prompt {
                label,
                model,
                system,
                user,
            } => {
                pane.transcript
                    .begin(&label, &model, system.as_deref(), &user);
                return;
            }
            RuleEv::Retrying(note) => {
                pane.transcript.note(false, &note);
                pane.retry = Some(note);
                return;
            }
            RuleEv::Text(text) | RuleEv::Think(text) if matches!(self.blow, BlowState::Idle) => {
                let _ = text;
                return;
            }
            RuleEv::Text(text) => {
                pane.retry = None;
                pane.transcript.answer(&text);
                let (since, mut progress) = match &self.blow {
                    BlowState::Ruling { since, progress } => (*since, *progress),
                    _ => (now, Progress::default()),
                };
                progress.chars += text.chars().count();
                BlowState::Ruling { since, progress }
            }
            RuleEv::Think(text) => {
                pane.transcript.thinking(&text);
                let (since, mut progress) = match &self.blow {
                    BlowState::Ruling { since, progress } => (*since, *progress),
                    _ => (now, Progress::default()),
                };
                progress.thinking_chars += text.len();
                BlowState::Ruling { since, progress }
            }
            RuleEv::Done {
                rulings,
                v2,
                kept_v1,
                warning,
                cost,
                findings,
            } => {
                pane.retry = None;
                if let Some(w) = &warning {
                    pane.transcript.note(false, w);
                }
                if let Some(why) = &kept_v1 {
                    pane.transcript.note(
                        false,
                        &price_words::words(
                            self.mode,
                            &format!("v1 stays the Ultimate PRD. {why}"),
                        ),
                    );
                }
                self.v2 = v2.map(|(text, path)| Saved {
                    text,
                    path: Some(path),
                });
                self.findings = Some(Saved {
                    text: findings.text,
                    path: findings.path,
                });
                let v1 = match &self.combine {
                    CombineState::Done { text, .. } => Some(text.as_str()),
                    _ => None,
                };
                self.rule_stats = Some(rule_stats(
                    &rulings,
                    v1,
                    self.v2.as_ref().map(|v| v.text.as_str()),
                ));
                BlowState::Done {
                    kept_v1,
                    warning,
                    cost,
                }
            }
            RuleEv::Failed {
                reason,
                cost,
                findings,
            } => {
                pane.retry = None;
                if !pane.transcript.is_empty() {
                    pane.transcript.note(true, &reason);
                }
                if let Some(f) = findings {
                    self.findings = Some(Saved {
                        text: f.text,
                        path: f.path,
                    });
                }
                BlowState::Failed { reason, cost }
            }
        };
        if self.yolo_run {
            match &self.blow {
                BlowState::Done { .. } => {
                    // The whole chain is done: land on the hand-off with v2 (or the Ultimate if v1 stayed).
                    self.yolo_finish();
                    return;
                }
                BlowState::Failed { reason, .. } => {
                    let why = format!("YOLO stopped. Blow it up failed: {reason}");
                    self.yolo_stop(&why);
                    return;
                }
                _ => {}
            }
        }
        // v2 (or the reason it was not kept) opens when you are waiting on this tab.
        // A tab the camera chose is not "waiting" unless v2 landed: then the show hands off.
        let waiting = was_waiting && (!self.camera_drove || self.v2.is_some());
        if waiting && matches!(self.blow, BlowState::Done { .. }) {
            if self.v2.is_some() {
                if self.battle_motion() == Motion::Full && self.battle.fought() {
                    // Let the closing scene play (tally, K.O., fireworks) before the decision opens.
                    self.open_after = Some((self.clock + Duration::from_millis(2800), Doc::V2));
                } else {
                    self.open_decide(Doc::V2);
                }
            } else {
                self.open_reader(Doc::Findings);
            }
        }
    }

    /// Money a stage is about to forget (it is being run again): keep it on the books, and take
    /// it out of the live "spent this run" line, which counts only the work now running.
    fn bank(&mut self, micros: Micros) {
        let line = self
            .spent()
            .saturating_sub(self.phase_run.map_or(0, |r| r.base));
        self.carried += micros;
        if let Some(run) = self.phase_run.as_mut() {
            run.base += micros.min(line);
        }
    }

    /// Show a result folder loaded from disk (`squad --open`): no model is called.
    pub fn load(&mut self, run: &SavedRun) {
        self.reset_members();
        // The mode first: it decides the words.
        self.code_info = run.costs.as_ref().and_then(|c| c.code.clone());
        self.mode = self
            .code_info
            .as_ref()
            .map_or(Mode::Plan, |c| Mode::from_key(&c.mode));
        self.submitted = run.idea.clone();
        self.folder = Some(run.dir.path.clone());
        // Costs a run.json recorded; folders without one say "not recorded".
        let saved = |stage: &str| {
            run.costs
                .as_ref()
                .and_then(|c| c.stage(stage))
                .map_or(NOT_RECORDED, |s| Cost {
                    micros: s.micros,
                    unknown: s.unknown,
                })
        };
        for (view, plan) in self.members.iter_mut().zip(&run.plans) {
            view.state = match plan {
                Some(file) => State::Done {
                    text: file.text.clone(),
                    warning: None,
                    cost: saved(&format!("writer:{}", view.member.nick)),
                    path: Some(file.path.clone()),
                },
                None => State::Failed {
                    reason: price_words::words(
                        self.mode,
                        "No saved PRD for this member in the folder.",
                    ),
                    cost: run
                        .costs
                        .as_ref()
                        .and_then(|c| c.stage(&format!("writer:{}", view.member.nick)))
                        .map_or(Cost::default(), |s| Cost {
                            micros: s.micros,
                            unknown: s.unknown,
                        }),
                },
            };
        }
        if let Some(file) = &run.ultimate {
            self.combine = CombineState::Done {
                text: file.text.clone(),
                warning: None,
                cost: saved("combine"),
                path: file.path.clone(),
            };
        }
        self.ask.cost = run
            .costs
            .as_ref()
            .and_then(|c| c.stage("ask"))
            .map(|s| Cost {
                micros: s.micros,
                unknown: s.unknown,
            });
        self.v2 = run.v2.as_ref().map(|f| Saved {
            text: f.text.clone(),
            path: Some(f.path.clone()),
        });
        self.findings = run.findings.as_ref().map(|f| Saved {
            text: f.text.clone(),
            path: Some(f.path.clone()),
        });
        if let Some(findings) = &self.findings {
            for member in &mut self.members {
                if let Some(reason) = crate::files::sat_out(
                    &findings.text,
                    findings.path.as_deref(),
                    &member.member.nick,
                ) {
                    member.attack = Attack::SatOut { reason };
                }
            }
            self.blow = BlowState::Done {
                kept_v1: self
                    .v2
                    .is_none()
                    .then(|| "An earlier round on this folder kept v1.".to_owned()),
                warning: None,
                cost: saved("blow"),
            };
        }
        self.from_disk = true;
        // Keep every stored duration so the next save does not blank them.
        self.stage_secs = run
            .costs
            .as_ref()
            .map(|c| {
                c.stages
                    .iter()
                    .filter_map(|s| s.secs.map(|secs| (s.stage.clone(), secs)))
                    .collect()
            })
            .unwrap_or_default();
        self.earlier_secs = run
            .costs
            .as_ref()
            .and_then(crate::files::RunCosts::total_secs);
        self.rule_stats = run.costs.as_ref().and_then(|c| c.blow).map(|t| RuleStats {
            found: t.found,
            accepted: t.accepted,
            rejected: t.rejected,
            merged: t.merged,
            other: t.other,
            patched: t.patched,
        });
        // Whatever run.json totalled beyond the stages restored above (the attackers, an earlier
        // round) stays on the books, so the reopened total is never lower than what was spent.
        self.carried = 0;
        self.carried = run
            .costs
            .as_ref()
            .map_or(0, |c| c.total_micros.saturating_sub(self.spent()));
        self.earlier = self.spent();
        self.approved_since_open = false;
        self.notice = Some(if self.mode.is_code() {
            format!(
                "Opened from disk: {} of {}. No model was called.",
                self.mode.label(),
                self.code_info
                    .as_ref()
                    .map_or("a repository", |c| c.name.as_str())
            )
        } else if run.idea_guessed {
            "Opened from disk, no model called. The idea comes from the folder name; use --idea to give your exact words.".into()
        } else {
            "Opened from disk: no model was called.".into()
        });
        self.screen = Screen::Results;
        self.tab = if self.blow_unlocked() {
            self.blow_tab()
        } else {
            0
        };
        self.seen = self.reached();
    }

    fn reset_members(&mut self) {
        self.clear_yolo_run();
        self.skip_pending = false;
        self.blow = BlowState::Idle;
        self.rule_pane = Pane::default();
        self.v2 = None;
        self.findings = None;
        for member in &mut self.members {
            member.attack = Attack::Idle;
            member.state = State::Waiting;
            member.via = None;
            member.pane = Pane::default();
        }
        self.combine = CombineState::Idle;
        self.ask = Ask::default();
        self.combine_pane = Pane::default();
        self.folder = None;
        self.code_info = None;
        self.seat_problems.clear();
        self.pending_notes.clear();
        self.pending_seats = None;
        self.run_rooms = None;
        self.quote_notes.clear();
        self.quote_seats = None;
        self.from_disk = false;
        self.stage_secs.clear();
        self.earlier_secs = None;
        self.rule_stats = None;
        self.carried = 0;
        self.earlier = 0;
        self.approved_since_open = false;
    }

    // ---- keys ----

    fn key(&mut self, key: KeyEvent) {
        if key.kind == KeyEventKind::Release {
            return;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL)
            && matches!(key.code, KeyCode::Char('c' | 'd'))
        {
            self.quit = true;
            return;
        }
        if self.finale_pending.is_some()
            && key.code == KeyCode::Char('F')
            && matches!(
                self.screen,
                Screen::Reader | Screen::Decide | Screen::Handoff
            )
        {
            self.reader = None;
            self.screen = Screen::Results;
            self.flush_finale();
            return;
        }
        if self.ask.pending_open
            && key.code == KeyCode::Char('A')
            && matches!(
                self.screen,
                Screen::Reader | Screen::Decide | Screen::Handoff
            )
        {
            self.reader = None;
            self.decide = None;
            self.screen = Screen::Results;
            return;
        }
        match self.screen.clone() {
            Screen::Menu if key.code == KeyCode::Char('Y') => self.toggle_yolo(),
            Screen::Menu => {
                let act = self.menu.key(key);
                self.start_act(act);
            }
            Screen::Saved => {
                let act = self.picker.key(key);
                self.start_act(act);
            }
            Screen::Idea => self.key_idea(key),
            Screen::Repo => self.key_repo(key),
            Screen::Fit => self.key_fit(key),
            Screen::Seats => {
                if let Some(view) = &self.seats_view
                    && let Some(action) = self.seats_cursor.key(view, key)
                {
                    self.send(if action == crate::cli_seats::walkthrough::Action::Save {
                        Cmd::SeatsReload
                    } else {
                        Cmd::SeatsConfigure(action)
                    });
                }
            }
            Screen::SeatIssue => self.key_seat(key),
            Screen::Pricing(kind) => {
                // Enter and 1 keep waiting (the recommended step); Esc and 2 cancel.
                if matches!(key.code, KeyCode::Esc | KeyCode::Char('2')) {
                    self.clear_yolo_run();
                    self.send(if self.seat_proving {
                        Cmd::Cancel
                    } else {
                        Cmd::Decline
                    });
                    self.seat_proving = false;
                    if kind == Kind::Combine {
                        self.combine = CombineState::Idle;
                        self.screen = Screen::Results;
                    } else {
                        self.screen = self.input_screen();
                    }
                }
            }
            Screen::Consent(kind) => match key.code {
                KeyCode::Enter | KeyCode::Char('y' | 'a') => self.approve(kind),
                KeyCode::Char('s') if self.price_asks(kind) => {
                    self.quote = None;
                    self.combine = CombineState::Pricing;
                    self.show_pricing(Kind::Combine);
                    self.prepare_combine(false);
                }
                KeyCode::Esc | KeyCode::Char('n' | 'q') => {
                    self.send(Cmd::Decline);
                    self.quote = None;
                    match kind {
                        Kind::Members => self.screen = self.input_screen(),
                        Kind::Combine => {
                            self.clear_yolo_run();
                            self.combine = CombineState::Idle;
                            self.screen = Screen::Results;
                        }
                        Kind::Blow => {
                            self.clear_yolo_run();
                            self.blow = BlowState::Idle;
                            self.notice = Some("Cancelled. Nothing was sent.".into());
                            self.screen = Screen::Results;
                            self.tab = self.blow_tab();
                        }
                        Kind::Retry(_) => {
                            self.notice = Some("Cancelled. Nothing was sent.".into());
                            self.screen = Screen::Results;
                        }
                    }
                }
                _ => {}
            },
            Screen::Results if key.code == KeyCode::Char('Y') && self.yolo_paused => {
                self.resume_yolo()
            }
            Screen::Results if self.keys_open => self.keys_open = false,
            Screen::Results if key.code == KeyCode::Char('Y') => self.toggle_yolo(),
            // Esc never pauses YOLO (it only goes back); pausing has its own key.
            Screen::Results if key.code == KeyCode::Char('x') && self.yolo_run => {
                self.yolo_run = false;
                self.yolo_paused = true;
                self.notice = None;
            }
            Screen::Results => self.key_results(key),
            Screen::Reader => self.key_reader(key),
            Screen::Handoff => self.key_handoff(key),
            Screen::Decide => self.key_decide(key),
            Screen::Finale => self.key_finale(key),
            Screen::Ask => self.key_ask(key),
            Screen::Debate => {
                if let Some(debate) = &mut self.debate {
                    match debate.key(key, self.clock) {
                        debate::Out::None => {}
                        debate::Out::Menu => {
                            self.debate = None;
                            self.screen = Screen::Menu;
                        }
                        debate::Out::Quit => self.quit = true,
                        debate::Out::Saved => {
                            self.debate = None;
                            self.picker = start::Picker::open(&self.base);
                            self.screen = Screen::Saved;
                        }
                        debate::Out::Yolo => {
                            self.toggle_yolo();
                            if let Some(debate) = &mut self.debate {
                                debate.set_yolo(self.yolo);
                            }
                        }
                        debate::Out::Again(question) => {
                            self.open_debate(true, Some(&question));
                        }
                    }
                }
            }
        }
        if self.screen != Screen::Results {
            self.keys_open = false;
        }
    }

    fn key_idea(&mut self, key: KeyEvent) {
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Enter if shift || key.modifiers.contains(KeyModifiers::ALT) => {
                self.idea.insert(self.cursor, '\n');
                self.cursor += 1;
            }
            KeyCode::Char('j') if ctrl => {
                self.idea.insert(self.cursor, '\n');
                self.cursor += 1;
            }
            KeyCode::Enter => {
                let idea = self.idea.trim().to_owned();
                if idea.is_empty() {
                    return;
                }
                if self.mode == Mode::Design {
                    self.submit_design(&idea);
                    return;
                }
                self.notice = None;
                self.clear_yolo_run();
                self.yolo_run = self.yolo;
                self.run_started = self.clock;
                self.rule_stats = None;
                self.yolo_total = None;
                self.submitted = idea.clone();
                let opts = self.repo.as_ref().map(RepoView::options);
                match (
                    self.mode,
                    self.repo
                        .as_ref()
                        .and_then(|r| r.root().map(Path::to_path_buf)),
                ) {
                    (Mode::Feature, Some(repo)) => {
                        let context = self
                            .review_prd
                            .as_ref()
                            .filter(|_| self.use_review)
                            .and_then(|p| std::fs::read_to_string(p).ok());
                        let opts = opts.unwrap_or_default();
                        self.code_only = opts.only.clone();
                        self.send(Cmd::SubmitCode(CodeJob {
                            mode: Mode::Feature,
                            repo,
                            opts,
                            feature: idea,
                            context,
                        }));
                    }
                    _ => {
                        self.code_info = None;
                        self.send(Cmd::Submit(idea));
                    }
                }
                self.show_pricing(Kind::Members);
            }
            KeyCode::Char('u') if ctrl => {
                self.idea.clear();
                self.cursor = 0;
            }
            KeyCode::Char(c) if !ctrl => {
                self.idea.insert(self.cursor, c);
                self.cursor += c.len_utf8();
            }
            KeyCode::Backspace => {
                if let Some(prev) = self.idea[..self.cursor].char_indices().next_back() {
                    self.idea.remove(prev.0);
                    self.cursor = prev.0;
                }
            }
            KeyCode::Delete => {
                if self.cursor < self.idea.len() {
                    self.idea.remove(self.cursor);
                }
            }
            KeyCode::Left => {
                if let Some(prev) = self.idea[..self.cursor].char_indices().next_back() {
                    self.cursor = prev.0;
                }
            }
            KeyCode::Right => {
                if let Some(c) = self.idea[self.cursor..].chars().next() {
                    self.cursor += c.len_utf8();
                }
            }
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = self.idea.len(),
            KeyCode::Esc if self.mode == Mode::Feature && self.repo.is_some() => {
                self.screen = Screen::Repo;
            }
            KeyCode::Esc => self.screen = Screen::Menu,
            KeyCode::Char('r') if ctrl && self.review_prd.is_some() => {
                self.use_review = !self.use_review;
            }
            KeyCode::Tab => self.toggle_yolo(),
            KeyCode::Char('y') if ctrl => self.toggle_yolo(),
            _ => {}
        }
    }

    /// Where Cancel and a failed price go back to: the screen the run was started from.
    fn input_screen(&self) -> Screen {
        match (self.mode, self.repo.is_some()) {
            (Mode::Review, true) => Screen::Repo,
            _ => Screen::Idea,
        }
    }

    /// Design Review: the box takes the page address, and optionally the repository on line 2.
    fn open_design(&mut self) {
        self.mode = Mode::Design;
        self.idea.clear();
        self.cursor = 0;
        self.notice = None;
        self.use_review = false;
        self.review_prd = None;
        self.repo = None;
        self.screen = Screen::Idea;
    }

    /// Check the Design Review box and ask the engine to take the screenshots and price the run.
    fn submit_design(&mut self, text: &str) {
        let (url, repo) = match design::parse_input(text) {
            Ok(found) => found,
            Err(message) => {
                self.notice = Some(message);
                return;
            }
        };
        self.notice = None;
        self.clear_yolo_run();
        self.yolo_run = self.yolo;
        self.run_started = self.clock;
        self.rule_stats = None;
        self.yolo_total = None;
        self.submitted = format!("Design review of {url}");
        self.code_only.clear();
        self.send(Cmd::SubmitCode(CodeJob {
            mode: Mode::Design,
            repo: repo.unwrap_or_default(),
            opts: codepack::PackOptions::default(),
            feature: url,
            context: None,
        }));
        self.show_pricing(Kind::Members);
    }

    /// Open the repository screen for a code mode, on the git root of where Squad runs.
    fn open_repo(&mut self, mode: Mode) {
        self.mode = mode;
        self.idea.clear();
        self.cursor = 0;
        self.notice = None;
        self.use_review = false;
        self.review_prd = None;
        let rooms = self.mode_rooms().clone();
        self.repo = Some(RepoView::open(mode, &self.base).with_rooms(rooms));
        self.screen = Screen::Repo;
    }

    fn key_repo(&mut self, key: KeyEvent) {
        let Some(repo) = &mut self.repo else {
            self.screen = Screen::Menu;
            return;
        };
        let act = repo.key(key);
        let root = repo.root().map(Path::to_path_buf);
        let name = repo.pack().map(|p| p.name.clone()).unwrap_or_default();
        match act {
            RepoAct::None => {}
            RepoAct::Back => {
                self.screen = Screen::Menu;
                self.repo = None;
            }
            RepoAct::Read => {
                let opts = repo.options();
                let Some(root) = root else {
                    return;
                };
                self.notice = None;
                if self.mode == Mode::Review {
                    self.clear_yolo_run();
                    self.yolo_run = self.yolo;
                    self.run_started = self.clock;
                    self.rule_stats = None;
                    self.yolo_total = None;
                    self.submitted = format!("Code review of the repository `{name}`");
                    self.code_only = opts.only.clone();
                    self.send(Cmd::SubmitCode(CodeJob {
                        mode: Mode::Review,
                        repo: root,
                        opts,
                        feature: String::new(),
                        context: None,
                    }));
                    self.show_pricing(Kind::Members);
                } else {
                    self.review_prd = codepack::find_review_prd(&self.base, &root);
                    self.use_review = false;
                    self.screen = Screen::Idea;
                }
            }
        }
    }

    /// The fit check found models that cannot hold the pack.
    fn fit_asked(&mut self, report: crate::engine::FitReport) {
        let root = self
            .repo
            .as_ref()
            .and_then(|r| r.root().map(Path::to_path_buf))
            .or_else(|| self.code_info.as_ref().map(|c| PathBuf::from(&c.repo)));
        if self.yolo_run {
            // YOLO takes the recommended way out; with no swap to make it stops and says so.
            let sig = format!(
                "{:?}|{:?}",
                report
                    .too_small
                    .iter()
                    .map(|r| (&r.who, &r.model))
                    .collect::<Vec<_>>(),
                report.swap_to
            );
            if !report.swap_to.is_empty() && self.yolo_last_fit.as_deref() != Some(&sig) {
                self.yolo_last_fit = Some(sig);
                self.send(Cmd::FitSwap);
                return;
            }
            self.yolo_run = false;
            self.yolo_last_fit = None;
            self.notice = Some(if report.swap_to.is_empty() {
                "YOLO stopped: the code does not fit some models and no listed model is big enough to swap in. Nothing was sent."
                    .into()
            } else {
                "YOLO stopped: swapping models did not make the code fit (the same models came up too small twice). Nothing was sent."
                    .into()
            });
        }
        let typed = self.code_only.join(", ");
        self.fit = Some(FitView::new(report, root.as_deref()).with_typed(typed));
        self.screen = Screen::Fit;
    }

    fn key_fit(&mut self, key: KeyEvent) {
        let Some(fit) = &mut self.fit else {
            self.screen = Screen::Menu;
            return;
        };
        let kind = fit.report.kind;
        match fit.key(key) {
            FitAct::None => {}
            FitAct::Swap => {
                self.fit = None;
                self.send(Cmd::FitSwap);
                self.show_pricing(kind);
            }
            FitAct::NoTests => {
                self.fit = None;
                self.send(Cmd::FitNoTests);
                self.show_pricing(kind);
            }
            FitAct::Paths(paths) => {
                self.fit = None;
                self.code_only = paths.clone();
                self.send(Cmd::FitPaths(paths));
                self.show_pricing(kind);
            }
            FitAct::Cancel => {
                self.fit = None;
                self.send(Cmd::Decline);
                match kind {
                    Kind::Combine => {
                        self.combine = CombineState::Idle;
                        self.screen = Screen::Results;
                    }
                    Kind::Blow => {
                        self.blow = BlowState::Idle;
                        self.notice = Some("Cancelled. Nothing was sent.".into());
                        self.screen = Screen::Results;
                        self.tab = self.blow_tab();
                    }
                    _ => self.screen = self.input_screen(),
                }
            }
        }
    }

    /// YOLO mode: the saved setting, where to remember it, and the daily cap shown beside it.
    pub fn set_yolo(&mut self, on: bool, file: Option<PathBuf>, cap_usd: f64) {
        self.yolo = on;
        self.yolo_file = file;
        self.yolo_cap = cap_usd;
    }

    fn toggle_yolo(&mut self) {
        self.yolo = !self.yolo;
        if !self.yolo {
            // Opting out ends the run's permission to spend on its own.
            self.clear_yolo_run();
        }
        self.notice = None;
        self.repaint = true;
        if let Some(file) = &self.yolo_file
            && let Err(e) = crate::config::save_yolo(file, self.yolo)
        {
            self.notice = Some(format!("YOLO changed, but could not be remembered: {e}"));
        }
    }

    /// The one place that decides whether a paid step is approved without a price screen:
    /// the user started this run in YOLO, has not opted out since, and has not paused it.
    fn auto_approves(&self, kind: Kind) -> bool {
        self.yolo && self.yolo_run && matches!(kind, Kind::Members | Kind::Combine | Kind::Blow)
    }

    /// Forget every trace of a YOLO run. Every reset, new run and load goes through here.
    fn clear_yolo_run(&mut self) {
        self.yolo_run = false;
        self.yolo_paused = false;
        self.yolo_combine_sent = false;
        self.yolo_blow_sent = false;
        self.finale_pending = None;
    }

    /// YOLO is done: the Finale opens now, unless a reader or decision is open, in which case a
    /// banner offers it (F, or when the reader closes) so a key meant for the reader is never lost.
    fn yolo_finish(&mut self) {
        self.yolo_run = false;
        self.yolo_total = Some(self.spent());
        let doc = if self.v2.is_some() {
            Doc::V2
        } else {
            Doc::Ultimate
        };
        if matches!(
            self.screen,
            Screen::Reader | Screen::Decide | Screen::Handoff
        ) {
            self.finale_pending = Some(doc);
        } else {
            self.open_finale(doc);
        }
    }

    /// After a skip: once every other writer has settled and two or more finished, go on to the
    /// combine price (the user still approves it).
    fn continue_after_skip(&mut self) {
        if self.skip_pending
            && !self.busy()
            && self.combine_unlocked()
            && matches!(self.combine, CombineState::Idle)
            && self.screen == Screen::Results
        {
            self.skip_pending = false;
            self.combine_by_hand();
        }
    }

    /// Open the Finale a finished YOLO run is holding, once no reader or decision is open.
    fn flush_finale(&mut self) {
        if let Some(doc) = self.finale_pending
            && !matches!(
                self.screen,
                Screen::Reader | Screen::Decide | Screen::Handoff | Screen::Debate
            )
        {
            self.finale_pending = None;
            self.open_finale(doc);
        }
    }

    /// Stop rolling on by itself. `why` is shown plainly; nothing already saved is touched.
    fn yolo_stop(&mut self, why: &str) {
        self.yolo_combine_sent = false;
        self.yolo_blow_sent = false;
        if self.yolo_run {
            self.yolo_run = false;
            self.notice = Some(why.to_owned());
        }
    }

    fn yolo_cap_text(&self) -> String {
        if self.yolo_cap.fract() == 0.0 {
            format!("${:.0}", self.yolo_cap)
        } else {
            format!("${:.2}", self.yolo_cap)
        }
    }

    fn yolo_line(&self, key: &str) -> String {
        let dice = if self.look.no_color { "" } else { "🎲 " };
        if self.yolo {
            format!(
                "{dice}YOLO mode: ON · skips every price screen · daily cap {} still applies · {key} to toggle",
                self.yolo_cap_text()
            )
        } else {
            format!("{dice}YOLO mode: OFF · {key} to toggle")
        }
    }

    fn draw_yolo_line(&self, body: Rect, buf: &mut Buffer, key: &str) {
        if body.height < 12 {
            return;
        }
        let style = if self.yolo {
            self.look.theme.warning()
        } else {
            self.look.theme.quiet_chrome()
        };
        self.paint_yolo_line(body, body.bottom(), buf, key, style);
    }

    /// The YOLO line in the two rows above `bottom`.
    fn paint_yolo_line(&self, body: Rect, bottom: u16, buf: &mut Buffer, key: &str, style: Style) {
        let rect = Rect::new(body.x, bottom - 2, body.width, 2);
        Paragraph::new(Line::styled(self.yolo_line(key), style).centered())
            .wrap(Wrap { trim: true })
            .render(rect, buf);
    }

    /// Roll on after the writers settle: combine when two or more finished, otherwise stop.
    /// Shift+Y after a pause: roll on from wherever the run stands, at once.
    fn resume_yolo(&mut self) {
        if !self.yolo {
            self.clear_yolo_run();
            return;
        }
        self.yolo_paused = false;
        self.yolo_run = true;
        self.notice = None;
        self.yolo_advance();
    }

    fn yolo_advance(&mut self) {
        if !self.yolo_run || self.busy() {
            return;
        }
        // The Ultimate exists: Blow it up is next, whatever screen is open.
        if matches!(self.combine, CombineState::Done { .. }) {
            match &self.blow {
                BlowState::Idle if !self.yolo_blow_sent => {
                    self.yolo_blow_sent = true;
                    self.send(Cmd::PrepareBlow);
                }
                BlowState::Done { .. } => self.yolo_finish(),
                BlowState::Failed { reason, .. } => {
                    let why = format!("YOLO stopped. Blow it up failed: {reason}");
                    self.yolo_stop(&why);
                }
                _ => {}
            }
            return;
        }
        if self.yolo_combine_sent {
            if let CombineState::Failed { reason, .. } = &self.combine {
                let why = format!("YOLO stopped. The combine failed: {reason}");
                self.yolo_stop(&why);
            }
            return;
        }
        let settled = self
            .members
            .iter()
            .all(|m| matches!(m.state, State::Done { .. } | State::Failed { .. }));
        if !settled || !matches!(self.combine, CombineState::Idle) {
            return;
        }
        if self.combine_unlocked() {
            self.yolo_combine_sent = true;
            self.prepare_combine(false);
        } else {
            self.yolo_stop(
                "YOLO stopped: fewer than 2 writers finished, so there is nothing to combine. Retry a writer below, or start a new plan.",
            );
        }
    }

    /// Ask for the combine price; `asking` covers the question call too.
    fn prepare_combine(&mut self, asking: bool) {
        self.ask.requested = asking;
        self.send(if asking {
            Cmd::PrepareCombineAsking
        } else {
            Cmd::PrepareCombine
        });
    }

    /// The user picked Combine: Plan My Idea asks first, unless YOLO is on.
    fn combine_by_hand(&mut self) {
        self.prepare_combine(self.mode == Mode::Plan && !self.yolo);
    }

    /// The price on screen is for asking first.
    fn price_asks(&self, kind: Kind) -> bool {
        kind == Kind::Combine
            && self.ask.requested
            && self
                .quote
                .as_ref()
                .is_some_and(|q| askui::has_question_line(&q.1))
    }

    /// Asking is over, whatever ended it.
    fn end_asking(&mut self) {
        self.ask.phase = askui::Phase::Off;
        self.ask.pending_open = false;
        if self.screen == Screen::Ask {
            self.screen = Screen::Results;
            self.tab = self.combine_tab();
        }
    }

    fn ask_event(&mut self, ev: AskEv) {
        // After a cancel only the money still counts.
        if self.ask.cost_due
            && let AskEv::Skipped { cost, .. } | AskEv::Questions { cost, .. } = &ev
        {
            self.ask.cost_due = false;
            self.charge_ask(*cost);
            return;
        }
        // Late and repeated events change nothing: questions on screen are never replaced.
        if !self.ask.listening() {
            return;
        }
        let since = match self.ask.phase {
            askui::Phase::Finding { since, .. } => since,
            _ => self.clock,
        };
        match ev {
            AskEv::Running => self.ask.phase = askui::Phase::Finding { since, note: None },
            AskEv::Retrying(note) => {
                self.ask.phase = askui::Phase::Finding {
                    since,
                    note: Some(note),
                }
            }
            AskEv::Questions { questions, cost } => {
                self.charge_ask(cost);
                if questions.is_empty() {
                    self.ask.phase = askui::Phase::Sent;
                    self.send(Cmd::Decide(Vec::new()));
                    return;
                }
                let writers = self
                    .members
                    .iter()
                    .filter(|m| matches!(m.state, State::Done { .. }))
                    .count();
                self.ask.phase = askui::Phase::Waiting(Box::new(AskView::new(questions, writers)));
                self.ask.pending_open = true;
                self.notice = None;
            }
            AskEv::Skipped { reason, cost } => {
                self.charge_ask(cost);
                self.ask.phase = askui::Phase::Off;
                self.notice = Some(reason);
            }
        }
    }

    fn charge_ask(&mut self, cost: Cost) {
        if let Some(old) = self.ask.cost {
            self.bank(old.micros);
        }
        self.ask.cost = Some(cost);
    }

    /// Open the waiting questions once the user is on the results.
    fn flush_questions(&mut self) {
        if self.ask.pending_open && self.screen == Screen::Results && !self.keys_open {
            self.ask.pending_open = false;
            self.screen = Screen::Ask;
        }
    }

    fn key_ask(&mut self, key: KeyEvent) {
        let act = match &mut self.ask.phase {
            askui::Phase::Waiting(view) => view.key(key),
            _ => AskAct::StepOut,
        };
        match act {
            AskAct::None => {}
            AskAct::StepOut => {
                self.screen = Screen::Results;
                self.tab = self.combine_tab();
            }
            AskAct::Send(answers) => self.send_answers(answers),
        }
    }

    fn send_answers(&mut self, answers: Vec<Answer>) {
        self.send(Cmd::Decide(answers));
        self.ask.phase = askui::Phase::Sent;
        self.notice = None;
        self.screen = Screen::Results;
        self.tab = self.combine_tab();
    }

    fn finish_combine_first(&mut self) {
        self.notice = Some("Finish or cancel the combine first.".into());
    }

    fn cancel_combine(&mut self) {
        // Stopped mid-call, the engine reports the question call's cost after this.
        self.ask.cost_due = matches!(self.ask.phase, askui::Phase::Finding { .. });
        self.send(Cmd::Decline);
        self.end_asking();
        self.ask.restart_clock = false;
        self.combine = CombineState::Idle;
        self.tab = self.combine_tab();
        self.notice = Some(format!(
            "{}. Only the question call was charged.",
            askui::CANCELLED
        ));
    }

    /// Approve a quote the user agreed to, or that YOLO agrees to for them.
    fn approve(&mut self, kind: Kind) {
        self.send(Cmd::Approve);
        self.approved_since_open = true;
        // New files are about to be written: a reopened folder is a live run again.
        self.from_disk = false;
        if let Some((_, quote, _)) = &self.quote {
            let extra = quote.extra.as_ref().map_or(0, |l| l.micros);
            // One writer's share: the extra line minus the two more tries of every writer's own
            // model, spread over the writers in the quote.
            let own: Micros = quote.lines.iter().map(|l| l.micros).sum();
            let writers = quote.lines.len().max(1) as u64;
            // The contingent format-repair call can follow a fallback too, so it is in the bound.
            let repair: Micros = quote.contingent.iter().map(|l| l.micros).sum();
            self.writer_fallback_worst = extra.saturating_sub(own * 2) / writers + repair / writers;
            let live_before = self.live_status().is_some();
            let previous = self.phase_run;
            match (kind, previous) {
                // A retry while writers still run adds to their line instead of replacing it.
                (Kind::Retry(_), Some(run)) if live_before => {
                    self.phase_run = Some(PhaseRun {
                        ceiling: run.ceiling + quote.total(),
                        base: run.base,
                        ..run
                    });
                    self.fallback_allowance += extra;
                }
                _ => {
                    self.phase_run = Some(PhaseRun {
                        kind,
                        since: self.clock,
                        ceiling: quote.total(),
                        base: self.spent(),
                    });
                    if matches!(kind, Kind::Members | Kind::Blow | Kind::Retry(_)) {
                        self.fallback_allowance = extra;
                    }
                }
            }
        }
        // YOLO approves from wherever you are; a reader or decision you have open stays open.
        if kind != Kind::Members && matches!(self.screen, Screen::Consent(_) | Screen::Pricing(_)) {
            self.screen = Screen::Results;
        }
        // The view follows the work: once the combine is approved, show its tab, not the writer
        // you happened to be reading (in YOLO that looked like nothing was happening).
        if kind == Kind::Combine {
            self.tab = self.combine_tab();
            if self.ask.requested {
                self.ask.restart_clock = true;
                self.ask.phase = if self
                    .quote
                    .as_ref()
                    .is_some_and(|q| askui::has_question_line(&q.1))
                {
                    askui::Phase::Finding {
                        since: self.clock,
                        note: None,
                    }
                } else {
                    askui::Phase::Expected
                };
            }
        }
        if kind == Kind::Blow {
            self.start_blow_view();
        }
        self.notice = None;
        self.quote = None;
    }

    /// The Model Debate in progress, when its screens are open.
    pub fn debate(&self) -> Option<&Debate> {
        self.debate.as_ref()
    }

    pub fn set_feature_rooms(&mut self, rooms: Vec<(crate::cli_seats::CliKind, u64)>) {
        self.feature_rooms = Some(rooms);
    }

    /// The writers' rooms for the mode on screen, before a run has said what they really are.
    fn mode_rooms(&self) -> &Vec<(crate::cli_seats::CliKind, u64)> {
        let feature = self
            .feature_rooms
            .as_ref()
            .filter(|_| self.mode == Mode::Feature);
        feature.unwrap_or(&self.plan_rooms)
    }

    pub fn set_plan_rooms(&mut self, rooms: Vec<(crate::cli_seats::CliKind, u64)>) {
        self.plan_rooms = rooms;
    }

    /// Where the working folder is, so the saved-plan picker can find `./squad-prds/`.
    pub fn set_base(&mut self, base: PathBuf) {
        self.base = base;
    }

    /// The `--env-file` named on the command line, if any.
    pub fn set_env_file(&mut self, file: Option<PathBuf>) {
        self.env_file = file;
    }

    /// Opens the debate screens: the quick path (defaults, then the question box) or the pickers.
    fn open_debate(&mut self, quick: bool, question: Option<&str>) {
        let defaults = debate::rules::Defaults::from_env(&self.base, self.env_file.as_deref());
        let mut debate = Debate::open(
            self.cmd.clone(),
            self.base.clone(),
            self.yolo,
            defaults,
            quick,
        );
        debate.still = Debate::motion(&self.look) == Motion::Still;
        if let Some(q) = question {
            debate.set_question(q);
        }
        self.debate = Some(debate);
        self.screen = Screen::Debate;
    }

    fn start_act(&mut self, act: start::Act) {
        match act {
            start::Act::None => {}
            start::Act::Seats => self.send(Cmd::SeatsConfigure(
                crate::cli_seats::walkthrough::Action::Open,
            )),
            start::Act::Plan => {
                self.mode = Mode::Plan;
                self.repo = None;
                self.screen = Screen::Idea;
            }
            start::Act::Feature => self.open_repo(Mode::Feature),
            start::Act::Review => self.open_repo(Mode::Review),
            start::Act::Design => self.open_design(),
            start::Act::QuickDebate => self.open_debate(true, None),
            start::Act::Debate => self.open_debate(false, None),
            start::Act::OpenDebate(dir) => {
                let defaults =
                    debate::rules::Defaults::from_env(&self.base, self.env_file.as_deref());
                match Debate::open_saved(
                    self.cmd.clone(),
                    self.base.clone(),
                    self.yolo,
                    defaults,
                    dir,
                ) {
                    Ok(mut debate) => {
                        debate.still = Debate::motion(&self.look) == Motion::Still;
                        self.debate = Some(debate);
                        self.screen = Screen::Debate;
                    }
                    Err(message) => self.picker.fail(message),
                }
            }
            start::Act::Saved => {
                self.picker = start::Picker::open(&self.base);
                self.screen = Screen::Saved;
            }
            start::Act::Quit => self.quit = true,
            start::Act::Back => self.screen = Screen::Menu,
            start::Act::Open(folder) => {
                let nicks: Vec<String> =
                    self.members.iter().map(|m| m.member.nick.clone()).collect();
                match crate::files::load_run(&folder, &nicks, None) {
                    Ok(run) => {
                        self.send(Cmd::Restore(Box::new(crate::engine::Restore {
                            idea: run.idea.clone(),
                            dir: run.dir.clone(),
                            plans: run
                                .plans
                                .iter()
                                .map(|p| p.as_ref().map(|f| f.text.clone()))
                                .collect(),
                            ultimate: run.ultimate.as_ref().map(|f| f.text.clone()),
                        })));
                        self.load(&run);
                    }
                    Err(message) => self.picker.fail(message),
                }
            }
        }
    }

    fn tab_count(&self) -> usize {
        self.members.len() + 2
    }

    /// A fresh round: the attacks and the ruling start from empty.
    fn start_blow_view(&mut self) {
        self.rule_pane = Pane::default();
        self.v2 = None;
        self.open_after = None;
        self.camera_drove = false;
        // The attackers were paid for; a fresh round must not erase that from the ledger.
        let paid: Micros = self
            .members
            .iter()
            .map(|m| match &m.attack {
                Attack::Done { cost, .. } | Attack::Failed { cost, .. } => cost.micros,
                _ => 0,
            })
            .sum::<Micros>()
            + match &self.blow {
                BlowState::Done { cost, .. } | BlowState::Failed { cost, .. } => cost.micros,
                _ => 0,
            };
        self.bank(paid);
        for member in &mut self.members {
            member.attack = Attack::Idle;
        }
        self.blow = BlowState::Attacking { since: self.clock };
        self.tab = self.blow_tab();
        self.battle.begin(self.clock);
        let tab = self.blow_tab();
        self.battle.blast(self.clock, tab);
    }

    fn key_results(&mut self, key: KeyEvent) {
        let count = self.tab_count();
        if self.keys_open {
            // The key that closes the list does nothing else.
            self.keys_open = false;
            return;
        } else if key.code == KeyCode::Char('?') {
            self.keys_open = true;
            return;
        }
        if self.battle_live() {
            match key.code {
                // The viewer takes the camera for good until `c` gives it back.
                KeyCode::Tab
                | KeyCode::BackTab
                | KeyCode::Left
                | KeyCode::Right
                | KeyCode::Up
                | KeyCode::Down
                | KeyCode::Enter => {
                    self.battle.take_over();
                    self.camera_drove = false;
                }
                KeyCode::Char('c') => {
                    self.battle.resume();
                    return;
                }
                _ => {}
            }
        }
        match key.code {
            KeyCode::Tab if !key.modifiers.contains(KeyModifiers::SHIFT) => {
                self.tab = (self.tab + 1) % count;
            }
            KeyCode::Right => self.tab = (self.tab + 1) % count,
            KeyCode::BackTab | KeyCode::Tab => self.tab = (self.tab + count - 1) % count,
            KeyCode::Left => self.tab = (self.tab + count - 1) % count,
            // One rule everywhere: Enter takes the recommended step of the Next list.
            // Opening the focused PRD has its own key, `o`.
            KeyCode::Enter => {
                if let Some(first) = self.next_options().first().map(|o| o.act) {
                    self.run_next(first);
                }
            }
            KeyCode::Char('o') => self.open_focused(),
            KeyCode::Char(d @ '1'..='9') => {
                let n = usize::from(d as u8 - b'1');
                if let Some(act) = self.next_options().get(n).map(|o| o.act) {
                    self.run_next(act);
                }
            }
            KeyCode::Char('d') => self.show_details = !self.show_details,
            KeyCode::Up => self.pane_mut().view.up(1),
            KeyCode::Down => self.pane_mut().view.down(1),
            KeyCode::PageUp => {
                let page = self.pane_mut().view.page();
                self.pane_mut().view.up(page);
            }
            KeyCode::PageDown => {
                let page = self.pane_mut().view.page();
                self.pane_mut().view.down(page);
            }
            KeyCode::Home => self.pane_mut().view.home(),
            KeyCode::End => self.pane_mut().view.end(),
            KeyCode::Char('r') if self.ask.active() => self.finish_combine_first(),
            KeyCode::Char('r') => {
                // On a failed writer's tab it retries that writer; elsewhere, the first failed one.
                let retryable = |m: &MemberView| {
                    matches!(m.state, State::Failed { .. }) && !state_is_skipped(&m.state)
                };
                let here = self.members.get(self.tab).is_some_and(retryable);
                let target = if here {
                    Some(self.tab)
                } else {
                    self.members.iter().position(retryable)
                };
                if let Some(i) = target {
                    self.send(Cmd::PrepareRetry(i));
                }
            }
            KeyCode::Char('p') => self.show_prompt = !self.show_prompt,
            KeyCode::Char('f') if self.tab == self.blow_tab() && self.findings.is_some() => {
                self.open_reader(Doc::Findings)
            }
            KeyCode::Char('u') if self.tab == self.blow_tab() && self.blow_unlocked() => {
                self.open_reader(Doc::Ultimate)
            }
            KeyCode::Char('a') => {
                let doc = if self.tab == self.combine_tab() {
                    Doc::Ultimate
                } else if self.tab == self.blow_tab() && self.v2.is_some() {
                    Doc::V2
                } else if self.tab == self.blow_tab() {
                    Doc::Ultimate
                } else {
                    return;
                };
                self.open_handoff(doc);
            }
            KeyCode::Char('q') => self.quit = true,
            KeyCode::Char('n') if self.ask.active() => self.finish_combine_first(),
            KeyCode::Char('n') if !self.busy() => {
                self.reset_members();
                self.idea.clear();
                self.cursor = 0;
                self.screen = Screen::Idea;
            }
            _ => {}
        }
    }

    /// The live pane of the focused tab.
    fn pane_mut(&mut self) -> &mut Pane {
        if self.tab == self.blow_tab() {
            &mut self.rule_pane
        } else if self.tab == self.combine_tab() {
            &mut self.combine_pane
        } else {
            &mut self.members[self.tab].pane
        }
    }

    /// The document the focused tab can open with `o`, if it has one yet.
    fn focused_doc(&self) -> Option<Doc> {
        if self.tab == self.blow_tab() {
            if self.v2.is_some() {
                Some(Doc::V2)
            } else if self.blow_unlocked() {
                Some(Doc::Ultimate)
            } else {
                None
            }
        } else if self.tab == self.combine_tab() {
            matches!(self.combine, CombineState::Done { .. }).then_some(Doc::Ultimate)
        } else {
            matches!(
                self.members.get(self.tab).map(|m| &m.state),
                Some(State::Done { .. })
            )
            .then_some(Doc::Member(self.tab))
        }
    }

    /// True while the combine tab shows the "Squad assembled" summary.
    fn on_assembled_summary(&self) -> bool {
        self.tab == self.combine_tab()
            && !self.ask.active()
            && self.combine_unlocked()
            && matches!(self.combine, CombineState::Idle | CombineState::Pricing)
    }

    /// `o`: open what is on the focused tab in the reader.
    fn open_focused(&mut self) {
        match self.focused_doc() {
            Some(doc) => self.open_reader(doc),
            // The Squad assembled summary explains its own keys; no warning on top of it.
            None if self.on_assembled_summary() => {}
            None => self.notice = Some("Nothing to open on this tab yet.".into()),
        }
    }

    fn first_done(&self) -> Option<usize> {
        let focused = matches!(
            self.members.get(self.tab).map(|m| &m.state),
            Some(State::Done { .. })
        );
        if focused {
            return Some(self.tab);
        }
        self.members
            .iter()
            .position(|m| matches!(m.state, State::Done { .. }))
    }

    /// While a step merely runs there is nothing to decide, so the Next list gives way to one
    /// plain line. The variants run from longest to shortest, for the width at hand.
    fn compact_variants(&self) -> Option<Vec<String>> {
        let tails = |lead: &str, keys: &[&str]| -> Vec<String> {
            let all = keys.join(" · ");
            let short: Vec<&str> = keys.iter().take(1).chain(keys.last()).copied().collect();
            let mut v = vec![format!("{lead}{all}"), all];
            if keys.len() > 2 {
                v.push(short.join(" · "));
            }
            v
        };
        if self.ask.view().is_some() || matches!(self.ask.phase, askui::Phase::Finding { .. }) {
            return None;
        }
        if self.ask.active() {
            return Some(tails("While you wait: ", &["Tab read a draft", "q quit"]));
        }
        let end = matches!(self.blow, BlowState::Done { .. } | BlowState::Failed { .. })
            || matches!(self.combine, CombineState::Failed { .. });
        let failed_here = matches!(
            self.members.get(self.tab).map(|m| &m.state),
            Some(State::Failed { .. })
        ) && matches!(self.combine, CombineState::Idle)
            && !self.blow_busy();
        let fallback_here = matches!(
            self.members.get(self.tab),
            Some(MemberView {
                state: State::Running { .. } | State::Repairing,
                via: Some(_),
                ..
            })
        );
        if failed_here
            || fallback_here
            || matches!(self.blow, BlowState::Done { .. } | BlowState::Failed { .. })
        {
            return None;
        }
        // A failed writer or a fallback choice is a decision even in YOLO: its list wins.
        if self.yolo_run && !end {
            return Some(tails(
                "",
                &["YOLO: rolling on its own", "x pause", "q quit"],
            ));
        }
        let wait = "While you wait: ";
        if matches!(self.combine, CombineState::Pricing) || matches!(self.blow, BlowState::Pricing)
        {
            return Some(vec![
                "Getting the price… q quit".to_owned(),
                "Getting the price…".to_owned(),
            ]);
        }
        if self.blow_busy() {
            return Some(if self.battle_live() {
                tails(
                    wait,
                    &["Tab follow another attacker", "c auto-camera", "q quit"],
                )
            } else {
                tails(wait, &["Tab read a draft", "q quit"])
            });
        }
        if matches!(self.combine, CombineState::Running { .. }) {
            return Some(tails(wait, &["Tab read a draft", "q quit"]));
        }
        let writing = matches!(self.combine, CombineState::Idle)
            && !self.combine_unlocked()
            && self.members.iter().any(|m| {
                matches!(
                    m.state,
                    State::Running { .. } | State::Repairing | State::Waiting
                )
            });
        if writing {
            return Some(if self.focused_doc().is_some() {
                tails(wait, &["Tab another model", "o read a draft", "q quit"])
            } else {
                tails(wait, &["Tab another model", "q quit"])
            });
        }
        None
    }

    /// The "Next" list for what is on screen. The first entry is the recommended one.
    fn next_options(&self) -> Vec<NextOpt> {
        // While nothing needs deciding the screen shows one plain line instead (`compact_line`).
        if self.compact_variants().is_some() {
            return Vec::new();
        }
        let opt = |label: &str, act| NextOpt {
            label: label.to_owned(),
            act,
        };
        let blow_glyph = if self.look.no_color { "*" } else { "💥" };
        let combine_glyph = if self.look.no_color { "*" } else { "★" };
        let build_glyph = if self.look.no_color { "*" } else { "📋" };
        let read_glyph = if self.look.no_color { "*" } else { "📖" };
        let exit_glyph = if self.look.no_color { "*" } else { "🚪" };
        let any_done = self.first_done().is_some();
        if self.ask.view().is_some() {
            let mut v = vec![
                opt("Answer the questions", NextAct::Answer),
                opt("Cancel the combine", NextAct::CancelCombine),
            ];
            if any_done {
                v.push(opt(&self.say("Read a PRD"), NextAct::ReadPrd));
            }
            v.push(opt("Quit", NextAct::Quit));
            return v;
        }
        if matches!(self.ask.phase, askui::Phase::Finding { .. }) {
            let mut v = vec![
                opt("Keep waiting for the questions", NextAct::Stay),
                opt("Cancel the combine", NextAct::CancelCombine),
            ];
            if any_done {
                v.push(opt("Read a draft while you wait", NextAct::ReadPrd));
            }
            v.push(opt("Quit", NextAct::Quit));
            return v;
        }
        let failed_here = match self.members.get(self.tab) {
            Some(MemberView {
                state: State::Failed { .. },
                ..
            }) if matches!(self.combine, CombineState::Idle) && !self.blow_busy() => Some(self.tab),
            _ => None,
        };
        if let Some(i) = failed_here {
            let nick = &self.members[i].member.nick;
            let price = self
                .prices
                .iter()
                .find(|(l, _)| l == nick)
                .map(|(_, m)| format!("up to {}", fmt_usd(*m)))
                .unwrap_or_else(|| "price shown first".to_owned());
            let alive = self
                .members
                .iter()
                .filter(|m| {
                    matches!(
                        m.state,
                        State::Done { .. } | State::Running { .. } | State::Repairing
                    )
                })
                .count();
            if state_is_skipped(&self.members[i].state) {
                return vec![
                    opt(
                        &format!("Continue without {nick} (recommended)"),
                        NextAct::Without(i),
                    ),
                    opt(
                        &format!("Change {nick}'s model in settings"),
                        NextAct::ChangeModel(i),
                    ),
                    opt("Quit", NextAct::Quit),
                ];
            }
            let retry = opt(&format!("Retry {nick} ({price})"), NextAct::Retry(i));
            let without = opt(&format!("Continue without {nick}"), NextAct::Without(i));
            let quit = opt("Quit", NextAct::Quit);
            return if alive >= 2 {
                vec![without, retry, quit]
            } else {
                vec![retry, opt("Start a new plan", NextAct::NewPlan), quit]
            };
        }
        if let BlowState::Done { .. } = self.blow {
            let build = |doc| {
                let which = if doc == Doc::V2 { "(v2)" } else { "(Ultimate)" };
                opt(
                    &format!("{build_glyph} Build it with your coding agent {which}"),
                    NextAct::Handoff(doc),
                )
            };
            return if self.v2.is_some() {
                let mut v = vec![
                    build(Doc::V2),
                    opt(&format!("{read_glyph} Read v2"), NextAct::Read(Doc::V2)),
                ];
                if self.findings.is_some() {
                    v.push(opt(
                        &format!("{read_glyph} Read findings"),
                        NextAct::Read(Doc::Findings),
                    ));
                }
                v.push(opt(
                    &format!("{exit_glyph} Quit (the plans are saved)"),
                    NextAct::Quit,
                ));
                v
            } else {
                let mut v = vec![build(Doc::Ultimate)];
                if self.findings.is_some() {
                    v.push(opt(
                        &format!("{read_glyph} Read findings"),
                        NextAct::Read(Doc::Findings),
                    ));
                }
                v.push(opt("New plan", NextAct::NewPlan));
                v
            };
        }
        if let Some(MemberView {
            state: State::Running { .. } | State::Repairing,
            via: Some(model),
            member,
            ..
        }) = self.members.get(self.tab)
        {
            return vec![
                opt(
                    &format!("Keep waiting for the fallback, {model} (recommended)"),
                    NextAct::Stay,
                ),
                opt(
                    "Skip this writer and continue with the others",
                    NextAct::Without(self.tab),
                ),
                opt(
                    &format!("Look at another writer while {} finishes", member.nick),
                    NextAct::WatchOther,
                ),
                opt("Quit", NextAct::Quit),
            ];
        }
        let running = self.blow_busy()
            || matches!(
                self.combine,
                CombineState::Pricing | CombineState::Running { .. }
            );
        if running {
            // Unreachable while `compact_variants` answers first; kept as a safe fallback.
            return vec![opt("Quit", NextAct::Quit)];
        }
        if matches!(self.combine, CombineState::Done { .. }) {
            return vec![
                opt(
                    &format!("{blow_glyph} Blow it up (price shown first)"),
                    NextAct::Blow,
                ),
                opt(
                    &format!("{build_glyph} Build it with your coding agent (Ultimate)"),
                    NextAct::Handoff(Doc::Ultimate),
                ),
                opt(
                    &format!("{read_glyph} Read the Ultimate"),
                    NextAct::Read(Doc::Ultimate),
                ),
                opt(
                    &format!("{exit_glyph} Quit (the plan is saved)"),
                    NextAct::Quit,
                ),
            ];
        }
        if let CombineState::Failed { reason, .. } = &self.combine {
            let mut v = vec![opt(
                if crate::engine::is_prompt_too_big(reason) {
                    "Pick a model whose window holds it (recommended, price shown first)"
                } else {
                    "Try the combine again (price shown first)"
                },
                NextAct::RetryCombine,
            )];
            if any_done {
                v.push(opt(&self.say("Read a PRD"), NextAct::ReadPrd));
            }
            v.push(opt("Quit", NextAct::Quit));
            return v;
        }
        if self.combine_unlocked() {
            let mut v = vec![opt(
                &self.say(&format!(
                    "{combine_glyph} Combine into the Ultimate PRD (price shown first)"
                )),
                NextAct::Combine,
            )];
            for (i, m) in self.members.iter().enumerate() {
                if matches!(m.state, State::Failed { .. }) {
                    v.push(opt(
                        &format!("Retry {} first (price shown first)", m.member.nick),
                        NextAct::Retry(i),
                    ));
                }
            }
            v.push(opt(&self.say("Read a PRD"), NextAct::ReadPrd));
            v.push(opt("Quit", NextAct::Quit));
            return v;
        }
        let mut v = vec![opt("Look at another writer", NextAct::WatchOther)];
        if any_done {
            v.push(opt(&self.say("Open a finished PRD"), NextAct::ReadPrd));
        }
        v.push(opt("Quit", NextAct::Quit));
        v
    }

    /// Plain-words notes under the Next list: why a fallback helps and what it can cost.
    fn next_notes(&self, width: usize) -> Vec<String> {
        let Some(MemberView {
            state: State::Running { .. } | State::Repairing,
            via: Some(_),
            ..
        }) = self.members.get(self.tab)
        else {
            return Vec::new();
        };
        let mut notes = Vec::new();
        if self.fallback_allowance > 0 {
            notes.push(format!(
                "This writer: up to {} more · whole squad: up to {} extra, both inside the price you approved.",
                fmt_usd(self.writer_fallback_worst.min(self.fallback_allowance)),
                fmt_usd(self.fallback_allowance)
            ));
        }
        notes.push(
            "The fallback is a different model, so a provider error or a rejected answer from the first model does not repeat."
                .to_owned(),
        );
        notes
            .iter()
            .flat_map(|n| wrap_words(n, width.max(10)))
            .collect()
    }

    fn run_next(&mut self, act: NextAct) {
        match act {
            NextAct::WatchOther => {
                let n = self.members.len();
                let next = (1..=n)
                    .map(|k| (self.tab + k) % n)
                    .find(|&i| {
                        i != self.tab
                            && matches!(
                                self.members[i].state,
                                State::Running { .. } | State::Repairing | State::Waiting
                            )
                    })
                    .or_else(|| (n > 1).then(|| (self.tab + 1) % n));
                if let Some(i) = next {
                    self.tab = i;
                }
            }
            NextAct::ReadPrd => match self.first_done() {
                Some(i) => self.open_reader(Doc::Member(i)),
                None => self.notice = Some(self.say("No PRD has finished yet.")),
            },
            NextAct::Combine | NextAct::RetryCombine => self.combine_by_hand(),
            NextAct::Answer => self.screen = Screen::Ask,
            NextAct::CancelCombine => self.cancel_combine(),
            NextAct::Blow => self.send(Cmd::PrepareBlow),
            NextAct::Handoff(doc) => self.open_finale(doc),
            NextAct::Stay => {}
            NextAct::Read(doc) => self.open_reader(doc),
            NextAct::NewPlan => {
                if self.ask.active() {
                    self.finish_combine_first();
                } else if !self.busy() {
                    self.reset_members();
                    self.idea.clear();
                    self.cursor = 0;
                    if self.mode == Mode::Design {
                        self.open_design();
                    } else if self.mode.is_code() {
                        self.open_repo(self.mode);
                    } else {
                        self.screen = Screen::Idea;
                    }
                }
            }
            NextAct::Quit => self.quit = true,
            NextAct::Retry(i) => self.send(Cmd::PrepareRetry(i)),
            NextAct::ChangeModel(i) => {
                let nick = self.members[i].member.nick.clone();
                self.notice = Some(format!(
                    "Change {nick}'s model with `squad setup`: press q here, fix it, then run again. Nothing was charged."
                ));
            }
            NextAct::Without(i) => {
                if matches!(
                    self.members[i].state,
                    State::Running { .. } | State::Repairing
                ) {
                    let nick = self.members[i].member.nick.clone();
                    self.send(Cmd::SkipMember(i));
                    self.skip_pending = true;
                    self.notice = Some(format!(
                        "Skipping {nick}. Its hold is released and only what it already spent counts."
                    ));
                } else if self.combine_unlocked() {
                    self.combine_by_hand();
                } else {
                    let nick = self.members[i].member.nick.clone();
                    self.notice = Some(format!(
                        "Not waiting on {nick}. Combine unlocks when the others finish."
                    ));
                    self.run_next(NextAct::WatchOther);
                }
            }
        }
    }

    fn open_reader(&mut self, doc: Doc) {
        self.reader = Some(Reader {
            doc,
            scroll: 0,
            renderer: MarkdownRenderer::new(),
            width: 0,
            height: 0,
            rows: 0,
        });
        self.screen = Screen::Reader;
    }

    fn reader_text(&self, doc: Doc) -> String {
        match doc {
            Doc::Ultimate => match &self.combine {
                CombineState::Done { text, .. } => text.clone(),
                _ => String::new(),
            },
            Doc::V2 => self.v2.as_ref().map(|s| s.text.clone()).unwrap_or_default(),
            Doc::Findings => self
                .findings
                .as_ref()
                .map(|s| s.text.clone())
                .unwrap_or_default(),
            Doc::Member(tab) => match self.members.get(tab).map(|m| &m.state) {
                Some(State::Done { text, .. }) => text.clone(),
                _ => String::new(),
            },
        }
    }

    /// The documents Tab walks through in the reader once a blow-it-up round has run.
    fn blow_docs(&self) -> Vec<Doc> {
        let mut docs = Vec::new();
        if self.v2.is_some() {
            docs.push(Doc::V2);
        }
        if self.findings.is_some() {
            docs.push(Doc::Findings);
        }
        if self.blow_unlocked() {
            docs.push(Doc::Ultimate);
        }
        docs
    }

    fn key_reader(&mut self, key: KeyEvent) {
        if key.code == KeyCode::Tab
            && let Some(current) = self.reader.as_ref().map(|r| r.doc)
        {
            let docs = self.blow_docs();
            if let Some(at) = docs.iter().position(|d| *d == current)
                && docs.len() > 1
            {
                self.open_reader(docs[(at + 1) % docs.len()]);
            }
            return;
        }
        let Some(reader) = &mut self.reader else {
            self.screen = Screen::Results;
            return;
        };
        let page = reader.height.saturating_sub(2).max(1);
        let max = reader.rows.saturating_sub(reader.height.max(1));
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => {
                self.reader = None;
                self.screen = self.back_screen();
            }
            KeyCode::Char('a') if matches!(reader.doc, Doc::Ultimate | Doc::V2) => {
                let doc = reader.doc;
                self.reader = None;
                self.open_handoff(doc);
            }
            KeyCode::Down | KeyCode::Char('j') => reader.scroll = (reader.scroll + 1).min(max),
            KeyCode::Up | KeyCode::Char('k') => reader.scroll = reader.scroll.saturating_sub(1),
            KeyCode::PageDown | KeyCode::Char(' ') => {
                reader.scroll = (reader.scroll + page).min(max)
            }
            KeyCode::PageUp | KeyCode::Char('b') => {
                reader.scroll = reader.scroll.saturating_sub(page)
            }
            KeyCode::Home | KeyCode::Char('g') => reader.scroll = 0,
            KeyCode::End | KeyCode::Char('G') => reader.scroll = max,
            _ => {}
        }
    }

    // ---- drawing ----

    pub fn render(&mut self, area: Rect, buf: &mut Buffer) {
        buf.set_style(area, self.look.theme.body());
        self.fire_region = None;
        match self.screen.clone() {
            Screen::Menu | Screen::Saved => self.draw_start(area, buf),
            Screen::Idea => self.draw_idea(area, buf),
            Screen::Repo => self.draw_repo(area, buf),
            Screen::Fit => self.draw_fit(area, buf),
            Screen::Seats => {
                if let Some(view) = &self.seats_view {
                    self.seats_cursor.render(view, &self.look.theme, area, buf);
                }
            }
            Screen::SeatIssue => self.draw_seat(area, buf),
            Screen::Pricing(kind) => self.draw_pricing(area, buf, kind),
            Screen::Consent(_) => self.draw_consent(area, buf),
            Screen::Results => self.draw_results(area, buf),
            Screen::Reader => self.draw_reader(area, buf),
            Screen::Handoff => self.draw_handoff(area, buf),
            Screen::Decide => self.draw_decide(area, buf),
            Screen::Ask => match &mut self.ask.phase {
                askui::Phase::Waiting(view) => view.draw(&self.look.theme, area, buf),
                _ => self.draw_results(area, buf),
            },
            Screen::Finale => self.draw_finale(area, buf),
            Screen::Debate => {
                if let Some(debate) = &mut self.debate {
                    debate.render(&self.look, self.clock, area, buf);
                }
            }
        }
        if self.finale_pending.is_some() && area.height > 0 {
            let text = if self.look.no_color {
                "Your plan is ready · F to open"
            } else {
                "🏆 Your plan is ready · F to open"
            };
            let row = Rect::new(area.x, area.y, area.width, 1);
            buf.set_style(row, self.look.theme.warning());
            Paragraph::new(Line::styled(text, self.look.theme.warning()).centered())
                .render(row, buf);
        }
        if self.ask.pending_open
            && area.height > 0
            && matches!(
                self.screen,
                Screen::Reader | Screen::Decide | Screen::Handoff
            )
        {
            let row = Rect::new(area.x, area.y, area.width, 1);
            buf.set_style(row, self.look.theme.warning());
            Paragraph::new(
                Line::styled(
                    "Your questions are ready · Shift+A to answer",
                    self.look.theme.warning(),
                )
                .centered(),
            )
            .render(row, buf);
        }
        self.draw_milestone_fx(area, buf);
        self.draw_battle_fx(area, buf);
        squad_ui::markdown::sanitize_buffer(buf);
    }

    fn chrome(&self) -> Chrome {
        let palette = &self.look.theme.palette;
        Chrome {
            level: self.look.level,
            no_color: self.look.no_color,
            ansi16: self.look.ansi16,
            gold: palette.chrome(),
            rainbow: palette.signatures().to_vec(),
            seed: 7,
        }
    }

    /// The logo and tagline at the top of the start screens; returns the row after the tagline.
    fn draw_logo(&mut self, body: Rect, buf: &mut Buffer) -> u16 {
        self.draw_logo_with(body, buf, 9)
    }

    /// [`Self::draw_logo`] with the rows the screen needs below the big logo before it may show.
    fn draw_logo_with(&mut self, body: Rect, buf: &mut Buffer, below: u16) -> u16 {
        let theme = self.look.theme.clone();
        // Logo: the FIGlet word, centred, with the entrance sweep while it plays.
        let mode = if self.look.level == FxLevel::Off {
            BannerMode::Compact
        } else {
            BannerMode::On
        };
        let logo = figlet::render("SQUAD", usize::from(body.width), mode);
        let logo_rows = if logo.style == figlet::BannerStyle::Default
            || logo.style == figlet::BannerStyle::Compact
        {
            logo.lines.len() as u16
        } else {
            1
        };
        let logo_height = if body.height >= logo_rows + below {
            logo_rows
        } else {
            1
        };
        let logo_area = Rect::new(body.x, body.y + 1, body.width, logo_height);
        if logo_height == logo_rows {
            for (i, line) in logo.lines.iter().enumerate() {
                buf.set_stringn(
                    logo_area.x,
                    logo_area.y + i as u16,
                    line,
                    usize::from(logo_area.width),
                    theme.chrome(),
                );
            }
        } else {
            let label = Line::styled("SQUAD", theme.chrome()).centered();
            Paragraph::new(label).render(logo_area, buf);
        }
        self.chrome().logo(buf, logo_area, self.clock, &[]);
        let y = logo_area.bottom() + 1;
        let tagline = Line::styled(
            self.say("Every model on your squad writes a PRD. The Squad Leader combines them."),
            theme.quiet_chrome(),
        )
        .centered();
        Paragraph::new(tagline).render(Rect::new(body.x, y, body.width, 1), buf);
        y
    }

    fn draw_start(&mut self, area: Rect, buf: &mut Buffer) {
        let theme = self.look.theme.clone();
        let saved = self.screen == Screen::Saved;
        let hints = match (saved, self.picker.is_empty()) {
            (false, _) => start::MENU_HINTS,
            (true, false) => start::PICKER_HINTS,
            (true, true) => start::EMPTY_HINTS,
        };
        let mut body = frame(&theme, area, buf, "Squad", hints);
        if body.height < 4 {
            Paragraph::new("Squad").render(body, buf);
            return;
        }
        if let Some(notice) = theme.notice.as_ref().filter(|_| !saved) {
            let line = Line::styled(notice.clone(), theme.warning());
            let rows = squad_ui::markdown::wrap_lines(&[line], usize::from(body.width));
            let height = (rows.len() as u16).min(body.height - 3);
            Paragraph::new(rows).render(Rect { height, ..body }, buf);
            body.y += height;
            body.height -= height;
        }
        // The list needs the room; the logo stays on the menu and the empty state.
        let list = saved && !self.picker.is_empty();
        let y = if !list && body.height >= 14 {
            // The menu has eight options, so the big logo needs 14 rows under it.
            // One blank row less on a 24-row terminal keeps the YOLO line below the eight options.
            self.draw_logo_with(body, buf, 14) + if body.height > 21 { 2 } else { 1 }
        } else {
            body.y + 1
        };
        if saved {
            start::draw_picker(&theme, &self.picker, body, buf, y);
        } else {
            let end = start::draw_menu(&theme, &self.menu, body, buf, y);
            // The two-row YOLO line never covers a menu option.
            if end + 1 < body.bottom().saturating_sub(1) {
                self.draw_yolo_line(body, buf, "Shift+Y");
            }
        }
    }

    fn draw_repo(&mut self, area: Rect, buf: &mut Buffer) {
        let theme = self.look.theme.clone();
        let Some(repo) = &self.repo else {
            return;
        };
        let title = match self.mode {
            Mode::Review => "Squad · Code Review",
            _ => "Squad · Plan a New Feature",
        };
        let body = frame(&theme, area, buf, title, repo.hints());
        if body.height < 4 {
            Paragraph::new("Pick the repository").render(body, buf);
            return;
        }
        repo.draw(&theme, body, buf);
    }

    fn seat_options(&self) -> Vec<String> {
        self.seat_choices().into_iter().map(|o| o.text()).collect()
    }
    fn seat_choices(&self) -> Vec<crate::engine::RecoveryOption> {
        self.seat_issue
            .as_ref()
            .map(|(kind, p)| {
                let mut options = p.stage_choices(
                    *kind,
                    *kind == Kind::Members
                        && self.folder.is_none()
                        && p.seat.starts_with("member:"),
                );
                if p.outcome == crate::cli_seats::health::CliOutcome::DoctorUnknown
                    && self.inconclusive_retries.contains_key(&p.seat)
                {
                    crate::cli_seats::recovery::repeated_choices(&mut options);
                }
                if self.offers_trim(*kind, p) {
                    let limit = if self.lone_file_too_big(p.kind).is_some() {
                        "Choose other files (type-ahead)"
                    } else {
                        "Limit to some folders or files (type-ahead)"
                    };
                    trim_first(&mut options, limit, self.leaving_tests_out_fits);
                }
                options
            })
            .unwrap_or_default()
    }
    /// A writer refused the code before the run started, so reading less of it can help.
    fn offers_trim(&self, kind: Kind, p: &crate::engine::SeatProblem) -> bool {
        p.outcome == crate::cli_seats::health::CliOutcome::TooBig
            && p.seat != "leader"
            && kind == Kind::Members
            && self.folder.is_none()
            && matches!(self.mode, Mode::Review | Mode::Feature)
    }
    /// The one file in the pack, when it is over the refusing seat's room by itself.
    fn lone_file_too_big(&self, refused: crate::cli_seats::CliKind) -> Option<&str> {
        // Only that seat: another may have left the run since its room was read.
        let rooms = self.run_rooms.as_ref().unwrap_or(self.mode_rooms());
        let over = rooms.iter().any(|(kind, room)| {
            *kind == refused && crate::cli_seats::plan::code_tokens(*kind, self.code_size) > *room
        });
        self.code_only_file.as_deref().filter(|_| over)
    }
    /// What the folder screen plans for: the smallest room among the writers still in the
    /// run that refused this code or would refuse it. A seat the code fits is never named.
    fn plan_size(&self, refused: crate::cli_seats::CliKind) -> PlanSize {
        use crate::cli_seats::{health::CliOutcome, plan::code_tokens};
        let rooms = self.run_rooms.as_ref().unwrap_or(self.mode_rooms());
        let too_small: Vec<_> = rooms
            .iter()
            .filter(|(kind, room)| {
                *kind == refused
                    || code_tokens(*kind, self.code_size) > *room
                    || self
                        .seat_problems
                        .iter()
                        .any(|(_, p)| p.kind == *kind && p.outcome == CliOutcome::TooBig)
            })
            .copied()
            .collect();
        let seat = too_small.iter().min_by_key(|(_, room)| *room).copied();
        PlanSize {
            code_tokens: code_tokens(seat.map_or(refused, |s| s.0), self.code_size),
            seat,
            smallest: too_small.len() > 1,
            rooms: rooms.clone(),
        }
    }
    /// A new pricing screen starts with no wait of an earlier one on it.
    fn show_pricing(&mut self, kind: Kind) {
        self.seat_busy = None;
        self.screen = Screen::Pricing(kind);
    }
    fn key_seat(&mut self, key: KeyEvent) {
        if let Some(path) = &mut self.seat_path {
            match key.code {
                KeyCode::Esc => self.seat_path = None,
                KeyCode::Backspace => {
                    path.pop();
                }
                KeyCode::Tab => {
                    let suggestions = seat_path_completions(path);
                    if suggestions.len() == 1 {
                        *path = suggestions[0].clone();
                    } else if !suggestions.is_empty() {
                        *path = crate::codepack::common_prefix(&suggestions);
                    }
                }
                KeyCode::Char(c) => path.push(c),
                KeyCode::Enter => {
                    let path = PathBuf::from(path.as_str());
                    if let Some((kind, p)) = &self.seat_issue {
                        let kind = *kind;
                        let cli = p.kind;
                        self.send(Cmd::Seat(crate::engine::SeatCommand::Pin {
                            kind,
                            cli,
                            path,
                        }));
                        self.seat_path = None;
                        self.show_pricing(kind);
                    }
                }
                _ => {}
            }
            return;
        }
        let options = self.seat_options();
        if options.is_empty() {
            self.screen = Screen::Results;
            return;
        }
        match key.code {
            KeyCode::Tab | KeyCode::BackTab if self.seat_problems.len() > 1 => {
                let len = self.seat_problems.len();
                self.seat_problem_at = (self.seat_problem_at
                    + if key.code == KeyCode::BackTab {
                        len - 1
                    } else {
                        1
                    })
                    % len;
                self.seat_issue = Some(self.seat_problems[self.seat_problem_at].clone());
                self.seat_selected = 0;
                self.seat_detail_scroll = 0;
            }
            KeyCode::PageDown => {
                self.seat_detail_scroll = self.seat_detail_scroll.saturating_add(8)
            }
            KeyCode::PageUp => self.seat_detail_scroll = self.seat_detail_scroll.saturating_sub(8),
            KeyCode::Char(c) if ('1'..='9').contains(&c) => {
                let index = (c as u8 - b'1') as usize;
                if index < options.len() {
                    self.seat_selected = index;
                    self.key_seat(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
                }
            }
            KeyCode::Up => self.seat_selected = self.seat_selected.saturating_sub(1),
            KeyCode::Down => self.seat_selected = (self.seat_selected + 1).min(options.len() - 1),
            KeyCode::Esc => {
                self.seat_issue = None;
                self.screen = if self.folder.is_some() {
                    Screen::Results
                } else {
                    self.input_screen()
                };
            }
            KeyCode::Enter => {
                let Some((kind, p)) = self.seat_issue.clone() else {
                    return;
                };
                use crate::engine::{RecoveryAction, RecoveryResolution};
                let action = self.seat_choices()[self.seat_selected].action;
                if action == RecoveryAction::Recheck
                    && p.outcome == crate::cli_seats::health::CliOutcome::DoctorUnknown
                {
                    self.inconclusive_retries.insert(p.seat.clone(), kind);
                }
                match p.resolve(kind, action) {
                    RecoveryResolution::Command(cmd) => {
                        self.seat_problems
                            .retain(|(_, problem)| problem.seat != p.seat);
                        self.seat_proving =
                            matches!(&cmd, Cmd::Seat(crate::engine::SeatCommand::Prove { .. }));
                        self.seat_issue = None;
                        self.send(cmd);
                        if action != RecoveryAction::Cancel {
                            self.show_pricing(kind);
                        } else if self.folder.is_some() {
                            self.screen = Screen::Results;
                        } else {
                            self.screen = self.input_screen();
                        }
                    }
                    RecoveryResolution::Back => {
                        self.seat_issue = None;
                        self.screen = if self.folder.is_some() {
                            Screen::Results
                        } else {
                            self.input_screen()
                        };
                    }
                    RecoveryResolution::EnterPath => {
                        self.seat_path = Some(
                            p.candidate
                                .as_ref()
                                .map(|p| p.display().to_string())
                                .unwrap_or_default(),
                        );
                    }
                    RecoveryResolution::Notice(text) => self.notice = Some(text),
                    RecoveryResolution::LimitPaths => {
                        let root = self
                            .repo
                            .as_ref()
                            .and_then(|r| r.root().map(Path::to_path_buf))
                            .or_else(|| self.code_info.as_ref().map(|c| PathBuf::from(&c.repo)));
                        let report = crate::engine::FitReport {
                            kind,
                            too_small: vec![],
                            needed: 0,
                            pack_tokens: 0,
                            swap_to: vec![],
                            can_trim: true,
                            has_tests: false,
                            tests_cut: 0,
                        };
                        let mut view = FitView::new(report, root.as_deref())
                            .for_plans(self.plan_size(p.kind))
                            .with_typed(self.code_only.join(", "));
                        view.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
                        self.fit = Some(view);
                        self.seat_issue = None;
                        self.screen = Screen::Fit;
                    }
                }
            }
            _ => {}
        }
    }
    fn draw_seat(&mut self, area: Rect, buf: &mut Buffer) {
        let theme = self.look.theme.clone();
        let size_only = !self.seat_problems.is_empty()
            && self.seat_problems.iter().all(|(_, p)| p.code_too_big());
        let body = frame(
            &theme,
            area,
            buf,
            if size_only {
                "Squad · The code is too big for your plans"
            } else {
                "Squad · CLI seat needs attention"
            },
            &[
                ("↑/↓ or 1–9", "Choose"),
                ("Enter", "Select"),
                ("Tab", "Next seat"),
                ("Esc", "Back"),
            ],
        );
        let mut lines = Vec::new();
        if let Some(path) = &self.seat_path {
            lines.push(Line::raw(
                "Confirm the exact program path. Squad checks its version in a private home.",
            ));
            lines.push(Line::raw(format!("> {path}")));
            lines.push(Line::raw("Tab: complete · Enter: confirm · Esc: back"));
            for candidate in seat_path_completions(path).into_iter().take(6) {
                lines.push(Line::raw(candidate));
            }
            Paragraph::new(lines)
                .wrap(Wrap { trim: false })
                .render(body, buf);
            return;
        }
        if self.seat_problems.len() > 1 {
            lines.push(Line::raw(format!(
                "Seat {} of {} · Tab / Shift+Tab: next / previous seat",
                self.seat_problem_at + 1,
                self.seat_problems.len()
            )));
        }
        if let Some((kind, p)) = &self.seat_issue {
            if p.proof && p.outcome != crate::cli_seats::health::CliOutcome::Cancelled {
                lines.push(Line::raw("The proof did not pass; no proof was saved."));
            }
            lines.push(Line::raw(
                if p.outcome == crate::cli_seats::health::CliOutcome::Cancelled {
                    "Proof cancelled; nothing saved".into()
                } else {
                    p.headline()
                },
            ));
            if !(p.proof && p.outcome == crate::cli_seats::health::CliOutcome::Cancelled) {
                let detail = if p.outcome == crate::cli_seats::health::CliOutcome::DoctorUnknown
                    && self.inconclusive_retries.contains_key(&p.seat)
                {
                    p.detail
                        .replace("Try again (recommended)", "Try again")
                        .replace("keep OpenRouter", "keep OpenRouter (recommended)")
                } else {
                    p.detail.clone()
                };
                lines.push(Line::raw(detail));
            }
            if self.offers_trim(*kind, p)
                && let Some(file) = self.lone_file_too_big(p.kind)
            {
                let paid = if p.openrouter_model.is_empty() {
                    ""
                } else {
                    ", or use the paid model"
                };
                lines.push(Line::raw(format!(
                    "{file} is one file, too big for your plans by itself. Choose other files{paid}."
                )));
            }
            if p.outcome == crate::cli_seats::health::CliOutcome::Unproven
                && p.kind == crate::cli_seats::CliKind::Muse
            {
                lines.push(Line::raw("Local proof cannot unlock this Muse installation. Follow the cause-specific guidance above or choose OpenRouter; Back keeps the current settings."));
            }
            if matches!(
                p.outcome,
                crate::cli_seats::health::CliOutcome::LoggedOut
                    | crate::cli_seats::health::CliOutcome::AuthUnknown
            ) {
                lines.push(Line::raw(p.kind.login_guidance()));
            }

            lines.push(Line::raw(
                "Nothing is sent until you choose; OpenRouter is priced before approval.",
            ));
        }
        if let Some(n) = &self.notice {
            lines.push(Line::raw(n.clone()));
        }
        let options: Vec<_> = self
            .seat_options()
            .iter()
            .enumerate()
            .map(|(i, option)| {
                Line::raw(format!(
                    "{} {}. {}",
                    if i == self.seat_selected { "▶" } else { " " },
                    i + 1,
                    option
                ))
            })
            .collect();
        let menu = Paragraph::new(options).wrap(Wrap { trim: false });
        let menu_height = (menu.line_count(body.width) as u16).min(body.height);
        let detail_height = body.height.saturating_sub(menu_height);
        let detail = Rect {
            height: detail_height.saturating_sub(1),
            ..body
        };
        let disclosure = Paragraph::new(lines).wrap(Wrap { trim: false });
        let max_scroll = disclosure
            .line_count(body.width)
            .saturating_sub(detail.height as usize)
            .min(u16::MAX as usize) as u16;
        self.seat_detail_scroll = self.seat_detail_scroll.min(max_scroll);
        let clipped = max_scroll > 0;
        disclosure
            .scroll((self.seat_detail_scroll, 0))
            .render(detail, buf);
        if clipped && detail_height > 0 {
            Paragraph::new("PgUp/PgDn: read all details · Options stay below").render(
                Rect {
                    y: body.y + detail.height,
                    height: 1,
                    ..body
                },
                buf,
            );
        }
        menu.render(
            Rect {
                y: body.y + detail_height,
                height: menu_height,
                ..body
            },
            buf,
        );
    }

    fn draw_fit(&mut self, area: Rect, buf: &mut Buffer) {
        let theme = self.look.theme.clone();
        let Some(fit) = &self.fit else {
            return;
        };
        let body = frame(&theme, area, buf, "Squad · Does the code fit?", fit.hints());
        if body.height < 4 {
            Paragraph::new("The code is too big for some models").render(body, buf);
            return;
        }
        fit.draw(&theme, body, buf);
    }

    fn draw_idea(&mut self, area: Rect, buf: &mut Buffer) {
        let theme = self.look.theme.clone();
        let feature = self.mode == Mode::Feature;
        let repo_name = self
            .repo
            .as_ref()
            .and_then(|r| r.pack())
            .map(|p| p.name.clone())
            .unwrap_or_else(|| "this repository".to_owned());
        let designing = self.mode == Mode::Design;
        let question = if designing {
            "Which page should the squad review? Line 2 can name your repository.".to_owned()
        } else if feature {
            format!("What should {repo_name} do that it cannot do now?")
        } else {
            QUESTION.to_owned()
        };
        let hints: &[(&str, &str)] = if feature && self.review_prd.is_some() {
            &[
                ("Enter", "Get the price"),
                ("Shift+Enter", "New line"),
                ("Ctrl+R", "Earlier review as context"),
                ("Esc", "Back"),
            ]
        } else {
            &[
                ("Enter", "Get the price"),
                ("Shift+Enter", "New line"),
                ("Esc", "Back"),
            ]
        };
        let body = frame(&theme, area, buf, "Squad", hints);
        if body.height < 4 {
            Paragraph::new(question.clone()).render(body, buf);
            return;
        }
        let mut y = self.draw_logo(body, buf);
        y += 2;
        Paragraph::new(Line::styled(question.clone(), theme.chrome()).centered())
            .render(Rect::new(body.x, y, body.width, 1), buf);
        y += 2;
        // The input box.
        let width = body.width.saturating_sub(4).clamp(10, 100);
        let x = body.x + body.width.saturating_sub(width) / 2;
        let available = body.bottom().saturating_sub(y + 3);
        let inner_width = usize::from(width.saturating_sub(4));
        let rows = text::wrap(&self.idea, inner_width.max(1));
        let shown = (rows.len() as u16).clamp(1, available.clamp(1, 8));
        let input = Rect::new(x, y, width, shown + 2);
        let block = theme.panel_focused(if designing {
            "Page address"
        } else if feature {
            "Your feature"
        } else {
            "Your idea"
        });
        let inner = block.inner(input);
        block.render(input, buf);
        // Keep the caret's row in view.
        let (cursor_row, cursor_col) = text::cursor_position(&rows, self.cursor);
        let first = (cursor_row + 1).saturating_sub(usize::from(inner.height));
        let shown_text: Vec<Line> = rows
            .iter()
            .skip(first)
            .take(usize::from(inner.height))
            .map(|row| {
                Line::raw(
                    row.cells
                        .iter()
                        .map(|c| c.display.as_str())
                        .collect::<String>(),
                )
            })
            .collect();
        if self.idea.is_empty() && feature {
            // Faded examples that rotate, so the box shows what a good request looks like.
            let (hint, fade) = codeui::rotating_hint(self.clock, self.look.level != FxLevel::Off);
            if fade > 0.15 {
                let style = if fade < 0.6 {
                    theme.quiet_chrome().add_modifier(Modifier::DIM)
                } else {
                    theme.quiet_chrome()
                };
                Paragraph::new(Line::styled(format!("e.g. {hint}…"), style)).render(inner, buf);
            }
        } else if self.idea.is_empty() && designing {
            Paragraph::new(Line::styled(
                "e.g. https://example.com or localhost:3000 (Shift+Enter, then a repo folder)",
                theme.quiet_chrome(),
            ))
            .render(inner, buf);
        } else if self.idea.is_empty() {
            Paragraph::new(Line::styled(
                "Describe it in a sentence or a page…",
                theme.quiet_chrome(),
            ))
            .render(inner, buf);
        } else {
            Paragraph::new(shown_text).render(inner, buf);
        }
        // The caret: a reversed cell.
        let cx = inner.x + cursor_col.min(usize::from(inner.width.saturating_sub(1))) as u16;
        let cy = inner.y
            + cursor_row
                .saturating_sub(first)
                .min(usize::from(inner.height.saturating_sub(1))) as u16;
        if cx < inner.right()
            && cy < inner.bottom()
            && buf.area.contains(ratatui::layout::Position::new(cx, cy))
        {
            let cell = &mut buf[(cx, cy)];
            cell.modifier.insert(Modifier::REVERSED);
        }
        self.chrome().breath(buf, input, self.clock, &[]);
        if feature
            && let Some(prd) = &self.review_prd
            && input.bottom() + 2 < body.bottom().saturating_sub(1)
        {
            let name = prd
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let line = format!(
                "[{}] Ctrl+R  Include your earlier code review ({name}) as context",
                if self.use_review { "x" } else { " " }
            );
            Paragraph::new(Line::styled(
                plain::ellipsize(&line, usize::from(width)),
                theme.quiet_chrome(),
            ))
            .render(Rect::new(x, input.bottom(), width, 1), buf);
        }
        let hint_y = body.bottom() - 1;
        // Under YOLO the warning line outranks the hint when only one of them fits.
        let hint_fits = hint_y > input.bottom() + 1 && !(self.yolo && body.height < 13);
        let yolo_body = if hint_fits && body.height >= 13 {
            Rect::new(body.x, body.y, body.width, body.height - 1)
        } else {
            body
        };
        let list_y = hint_y.saturating_sub(1);
        // The Enter/Esc list never covers the YOLO line: it draws only with room for both.
        let list_fits = hint_fits && list_y >= input.bottom() + 3;
        if list_fits {
            if body.height >= 12 {
                let style = if self.yolo {
                    self.look.theme.warning()
                } else {
                    self.look.theme.quiet_chrome()
                };
                self.paint_yolo_line(body, list_y, buf, "Tab", style);
            }
        } else {
            self.draw_yolo_line(yolo_body, buf, "Tab");
        }
        if list_fits {
            start::draw_keyed_options(
                &theme,
                body,
                buf,
                list_y,
                &[
                    (
                        "Enter",
                        if self.yolo {
                            "Start the writers now: spends money, no price screen (recommended)"
                        } else {
                            "Get the price first, nothing is spent yet (recommended)"
                        },
                    ),
                    ("Esc", "← Back to the menu"),
                ],
            );
        } else if hint_fits {
            Paragraph::new(
                Line::styled(
                    plain::ellipsize(
                        if self.yolo {
                            "YOLO is ON: Enter starts the writers and spends money, with no price screen"
                        } else {
                            "Next: Enter gets the price (nothing is spent yet)"
                        },
                        usize::from(body.width),
                    ),
                    theme.chrome(),
                )
                .centered(),
            )
            .render(Rect::new(body.x, hint_y, body.width, 1), buf);
        }
        if let Some(notice) = &self.notice {
            let ny = input.bottom() + 1;
            if ny < body.bottom() {
                Paragraph::new(Line::styled(notice.clone(), theme.warning()))
                    .wrap(Wrap { trim: false })
                    .render(Rect::new(x, ny, width, body.bottom() - ny), buf);
            }
        }
    }

    fn draw_pricing(&mut self, area: Rect, buf: &mut Buffer, kind: Kind) {
        let theme = self.look.theme.clone();
        let body = frame(
            &theme,
            area,
            buf,
            if self.seat_proving {
                "Squad · Proving muse… (spends plan quota, about 4 plan model turns)"
            } else {
                "Squad · Checking prices"
            },
            &[
                ("Enter", "Keep waiting"),
                ("1-2", "Pick"),
                ("Esc", "Cancel"),
            ],
        );
        let spinner = self
            .look
            .status(theme.palette.chrome())
            .thinking(self.clock);
        let what = if self.seat_proving {
            "Proving muse… (spends plan quota, about 4 plan model turns). Esc: cancel proof."
        } else {
            match kind {
                Kind::Members if self.mode == Mode::Design => {
                    "Taking screenshots of the page, then looking up what each model costs…"
                }
                Kind::Members => "Looking up what each model costs…",
                Kind::Combine => "Pricing the combine…",
                Kind::Retry(_) => "Pricing the retry…",
                Kind::Blow => "Pricing Blow it up…",
            }
        };
        let waiting = self.seat_busy.map(|(kind, since)| {
            format!(
                "Waiting for the {} seat: another Squad run is using it. {}",
                kind.seat_name(),
                fmt_elapsed(self.clock.saturating_sub(since))
            )
        });
        let what = waiting.as_deref().unwrap_or(what);
        let then = if self.seat_proving {
            "Next: a pass saves the proof and checks the seat again. Esc: cancel without saving."
        } else {
            match kind {
                Kind::Members if self.yolo_run => {
                    "YOLO is ON: the writers start by themselves once the price is in. Esc cancels."
                }
                Kind::Members => {
                    "Next: you see the exact price and approve it before any writer starts."
                }
                Kind::Combine => {
                    "Next: you see the price and approve it before the combine starts."
                }
                Kind::Retry(_) => "Next: you see the price and approve it before the retry starts.",
                Kind::Blow => "Next: you see the price and approve it before the attack starts.",
            }
        };
        let mut lines = vec![
            Line::from(vec![
                Span::styled(what, theme.chrome()),
                Span::raw("  "),
                Span::styled(spinner.text, spinner.style),
            ]),
            Line::styled(
                if self.seat_proving {
                    "Proof calls spend your plan quota. Esc cancels; only a pass saves proof."
                } else {
                    "Nothing has been sent and nothing is spent yet."
                },
                theme.quiet_chrome(),
            ),
            Line::styled(then, theme.quiet_chrome()),
        ];
        if body.height >= 8 {
            lines.push(Line::raw(""));
            lines.push(Line::styled(
                "Next · Enter takes 1 · or press 1-2",
                theme.chrome(),
            ));
            lines.push(Line::styled(
                if waiting.is_some() {
                    "▸ 1  Wait for the price (recommended) · it goes on when the seat is free"
                } else {
                    "▸ 1  Wait for the price (recommended) · usually a few seconds"
                },
                theme.selected(),
            ));
            lines.push(Line::styled("  2  Cancel (Esc)", theme.body()));
        }
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .render(body, buf);
    }

    fn draw_consent(&mut self, area: Rect, buf: &mut Buffer) {
        let theme = self.look.theme.clone();
        let Some((kind, quote, skipped)) = self.quote.clone() else {
            return;
        };
        let asks = self.price_asks(kind);
        let title = match kind {
            Kind::Members => "Squad · Before anything is spent",
            Kind::Combine => "Squad · Before the combine is spent",
            Kind::Retry(_) => "Squad · Before the retry is spent",
            Kind::Blow => "Squad · Before Blow it up is spent",
        };
        let body = frame(
            &theme,
            area,
            buf,
            title,
            if asks {
                &[
                    ("Enter", "Approve and ask me"),
                    ("s", "Skip questions"),
                    ("Esc", "Cancel"),
                ]
            } else {
                &[("Enter", "Approve and start"), ("Esc", "Cancel")]
            },
        );
        let total = quote.total();
        let mode = self.mode;
        let seats = self.quote_seats.as_ref();
        let free_line = price_words::free_line(seats, total);
        let free_on_plans = free_line.is_some();
        let notes = price_words::notes(
            seats,
            &self.quote_notes,
            free_on_plans,
            mode,
            codeui::plan_tokens(&self.plan_rooms, self.code_size),
        );
        let mut lines: Vec<Line> = vec![
            Line::styled(price_words::words(mode, &quote.title), theme.chrome()),
            match free_line {
                Some(free) => Line::styled(free, theme.success()),
                None => Line::styled(
                    worst_case_text(&self.quote_notes, body.height < 26),
                    theme.quiet_chrome(),
                ),
            },
            Line::raw(""),
        ];
        let name_width = quote
            .lines
            .iter()
            .map(|l| l.label.len())
            .max()
            .unwrap_or(0)
            .max(8);
        for line in &quote.lines {
            lines.push(Line::from(vec![
                Span::styled(format!("{:<name_width$}  ", line.label), theme.accent()),
                Span::raw(format!("{:>9}  ", money_or_free(line.micros))),
                Span::styled(line.model.clone(), theme.quiet_chrome()),
            ]));
        }
        if !quote.contingent.is_empty() && !free_on_plans {
            let repair: Micros = quote.contingent.iter().map(|l| l.micros).sum();
            lines.push(Line::from(vec![
                Span::styled(format!("{:<name_width$}  ", "repairs"), theme.accent()),
                Span::raw(format!("{:>9}  ", money_or_free(repair))),
                Span::styled(
                    price_words::words(
                        mode,
                        if body.height < 26 {
                            "only if a PRD needs repair"
                        } else {
                            "only if a PRD is missing sections; one cheap-model repair each"
                        },
                    ),
                    theme.quiet_chrome(),
                ),
            ]));
        }
        if let Some(extra) = quote.extra.as_ref().filter(|_| !free_on_plans) {
            lines.push(Line::from(vec![
                Span::styled(extra.label.clone(), theme.accent()),
                Span::raw(format!(
                    ": {} extra, included in this price",
                    money_or_free(extra.micros)
                )),
            ]));
            if body.height >= 26 {
                lines.push(Line::styled(
                    "Each extra try is held against your daily cap as it happens; Squad stops if the cap would be passed.",
                    theme.quiet_chrome(),
                ));
            }
        }
        for (nick, reason) in &skipped {
            lines.push(Line::from(vec![
                Span::styled(format!("{nick:<name_width$}  "), theme.warning()),
                Span::raw(format!("skipped: {reason}")),
            ]));
        }
        for note in notes {
            lines.push(Line::styled(note, theme.quiet_chrome()));
        }
        // The total and the choices are fixed at the bottom; the detail above them gives way.
        let width = usize::from(body.width.max(1));
        // The money line already says $0 when nothing here can cost anything.
        let mut footer: Vec<Line> = Vec::new();
        if !free_on_plans {
            footer.push(Line::from(vec![
                Span::styled("Worst-case total, retries included  ", theme.chrome()),
                Span::styled(money_or_free(total), theme.chrome()),
            ]));
        }
        let any_agy_seat = self
            .quote_notes
            .iter()
            .any(|n| n == crate::cli_seats::ANTIGRAVITY_STAGE_POLICY);
        let writer_only_paid_stages = self.quote_notes.iter().any(|n| {
            n == crate::cli_seats::GEMINI_ATTACK_POLICY
                || n == crate::cli_seats::ANTIGRAVITY_STAGE_POLICY
        });
        if writer_only_paid_stages {
            for row in wrap_words(
                if any_agy_seat {
                    "Combine, ruling and Gemini CLI attacks use priced OpenRouter, included in this price."
                } else {
                    "Gemini stages use OpenRouter; included in this price."
                },
                width,
            ) {
                footer.push(Line::styled(row, theme.chrome()));
            }
        }
        let after = price_words::after(kind, asks, mode, seats);
        for row in wrap_words(&after, width) {
            footer.push(Line::styled(row, theme.quiet_chrome()));
        }
        // The preselected choice is the same inverse-video bar every other menu uses.
        footer.push(Line::styled(
            format!(
                "▸ [Enter] {}",
                match (kind, total == 0) {
                    (Kind::Blow, _) if writer_only_paid_stages =>
                        "Approve priced attacks and ruling (recommended)",
                    (Kind::Retry(_), true) => "Call it again (free) (recommended)",
                    (Kind::Retry(_), false) => "Approve this price and call it again (recommended)",
                    (_, true) => "Start (free) (recommended)",
                    (_, false) if asks => "Approve this price and ask me first (recommended)",
                    (_, false) => "Approve this price and start (recommended)",
                }
            ),
            theme.selected(),
        ));
        if asks {
            footer.push(Line::from(vec![
                Span::styled("  [s]     ", theme.chrome()),
                Span::raw("Skip the questions, just combine"),
            ]));
        }
        footer.push(Line::from(vec![
            Span::styled("  [Esc]   ", theme.chrome()),
            Span::raw(if writer_only_paid_stages {
                "Back; nothing sent. Edit seats.env to change seats."
            } else {
                "Cancel; nothing is sent"
            }),
        ]));
        let footer_h = (footer.len() as u16).min(body.height);
        let gap = u16::from(body.height > footer_h + 6);
        let detail_h = body.height.saturating_sub(footer_h + gap);
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .render(Rect::new(body.x, body.y, body.width, detail_h), buf);
        Paragraph::new(footer).render(
            Rect::new(body.x, body.bottom() - footer_h, body.width, footer_h),
            buf,
        );
    }

    fn tab_label(&self, index: usize) -> (String, Style) {
        let theme = &self.look.theme;
        if index == self.blow_tab() {
            let (glyph, style) = match &self.blow {
                BlowState::Done { .. } => ("✓", theme.success()),
                BlowState::Failed { .. } => ("×", theme.error()),
                BlowState::Pricing | BlowState::Attacking { .. } | BlowState::Ruling { .. } => {
                    ("…", theme.accent())
                }
                BlowState::Idle if self.blow_unlocked() => ("💥", theme.chrome()),
                BlowState::Idle => ("🔒", theme.quiet_chrome()),
            };
            let glyph = match (glyph, self.look.no_color) {
                ("💥", true) => "*",
                ("🔒", true) => "-",
                (g, _) => g,
            };
            return (format!("{glyph} Blow it up"), style);
        }
        if index == self.combine_tab() {
            if self.ask.view().is_some() {
                return (self.say("? Combine → Ultimate PRD"), theme.warning());
            }
            let (glyph, style) = match &self.combine {
                CombineState::Done { .. } if self.battle_live() => ("✓", theme.quiet_chrome()),
                CombineState::Done { .. } => ("✓", theme.success()),
                CombineState::Failed { .. } => ("×", theme.error()),
                CombineState::Running { .. } | CombineState::Pricing => ("…", theme.accent()),
                CombineState::Idle if self.combine_unlocked() => ("★", theme.chrome()),
                CombineState::Idle => ("🔒", theme.quiet_chrome()),
            };
            let glyph = if glyph == "🔒" && self.look.no_color {
                "-"
            } else {
                glyph
            };
            return (self.say(&format!("{glyph} Combine → Ultimate PRD")), style);
        }
        let view = &self.members[index];
        if self.battle_live() {
            // The writers' ✓ marks are history: show where each attacker stands instead.
            let (glyph, style) = match &view.attack {
                Attack::Idle => ("·", theme.quiet_chrome()),
                Attack::Running { .. } => {
                    (if self.look.no_color { "~" } else { "*" }, theme.accent())
                }
                Attack::Done { .. } => ("✓", theme.quiet_chrome()),
                Attack::Failed { .. } => ("×", theme.error()),
                Attack::SatOut { .. } => ("-", theme.warning()),
            };
            let name = match &view.via {
                Some(via) => format!(
                    "{} → {} (fallback)",
                    view.member.nick,
                    plain::friendly_model(via).to_lowercase()
                ),
                None => view.member.nick.clone(),
            };
            return (format!("{glyph} {name}"), style);
        }
        let (glyph, style) = match &view.state {
            State::Waiting => ("·", theme.quiet_chrome()),
            State::Running { .. } | State::Repairing => ("…", theme.accent()),
            State::Done { .. } => ("✓", theme.success()),
            State::Failed { .. } if state_is_skipped(&view.state) => {
                let glyph = if self.look.no_color { "-" } else { "⤼" };
                return (
                    format!("{glyph} {} skipped", view.member.nick),
                    theme.warning(),
                );
            }
            State::Failed { .. } => ("×", theme.error()),
        };
        let name = match &view.via {
            Some(via) => format!(
                "{} → {} (fallback)",
                view.member.nick,
                plain::friendly_model(via).to_lowercase()
            ),
            None => view.member.nick.clone(),
        };
        (format!("{glyph} {name}"), style)
    }

    /// Footer keys for what applies right now; the short set when the full one would
    /// take more than two lines.
    fn footer_pairs(&self, width: usize) -> Vec<(&'static str, &'static str)> {
        let theme = &self.look.theme;
        let (full, short) = self.key_sets();
        if width >= 100 {
            for set in [full, short.clone()] {
                if frame::hint_lines(theme, &set, width).len() <= 2 {
                    return set;
                }
            }
        }
        // Narrow: the few keys that matter, then a pointer to the rest.
        let keep: Vec<_> = short
            .into_iter()
            .filter(|(k, _)| {
                matches!(*k, "Tab" | "Enter" | "q" | "o" | "r" | "x" | "Shift+Y")
                    || k.starts_with('1')
            })
            .collect();
        // Pause and Resume YOLO are never the ones dropped.
        let pinned = |k: &str| matches!(k, "x" | "Shift+Y");
        let room = 5usize.saturating_sub(keep.iter().filter(|(k, _)| pinned(k)).count());
        let mut seen = 0;
        let mut keys: Vec<_> = keep
            .into_iter()
            .filter(|(k, _)| {
                if pinned(k) {
                    return true;
                }
                seen += 1;
                seen <= room
            })
            .collect();
        keys.retain(|(k, _)| *k != "q");
        keys.push(("?", "More keys"));
        keys.push(("q", "Quit"));
        keys
    }

    /// Every key of the results screen: the long labels and the short ones.
    #[allow(clippy::type_complexity)]
    fn key_sets(
        &self,
    ) -> (
        Vec<(&'static str, &'static str)>,
        Vec<(&'static str, &'static str)>,
    ) {
        let failed = self
            .members
            .iter()
            .any(|m| matches!(m.state, State::Failed { .. }) && !state_is_skipped(&m.state));
        let options = self.next_options();
        // The footer never advertises what the Next list lacks, and never repeats it: the coding
        // agent is a Next option wherever `a` works, and `n` shows where the list offers a new plan.
        let new_idea = options.iter().any(|o| matches!(o.act, NextAct::NewPlan));
        let details = self.pane_has_details();
        let paused = !self.pane_follow();
        let range = match self.next_options().len() {
            0 | 1 => "1",
            2 => "1-2",
            3 => "1-3",
            4 => "1-4",
            5 => "1-5",
            6 => "1-6",
            7 => "1-7",
            8 => "1-8",
            _ => "1-9",
        };
        let mut full = vec![("Tab/←/→", "Choose model")];
        let mut short = vec![("Tab", "Model")];
        if !options.is_empty() {
            full.push(("Enter", "Next step"));
            full.push((range, "Pick a step"));
            short.push(("Enter", "Next"));
            short.push((range, "Pick"));
        }
        full.push(("↑/↓ PgUp/PgDn Home", "Scroll"));
        short.push(("↑/↓", "Scroll"));
        if self.focused_doc().is_some() {
            full.push(("o", "Open"));
            short.push(("o", "Open"));
        }
        if paused {
            full.push(("End", "Follow live"));
            short.push(("End", "Live"));
        }
        full.push(("p", "Show/hide prompt"));
        short.push(("p", "Prompt"));
        if details {
            full.push(("d", "Show/hide provider details"));
            short.push(("d", "Details"));
        }
        if failed {
            full.push(("r", "Retry failed"));
            short.push(("r", "Retry"));
        }
        if self.yolo_run {
            full.push(("x", "Pause YOLO"));
            short.push(("x", "Pause"));
        } else if self.yolo_paused {
            full.push(("Shift+Y", "Resume YOLO"));
            short.push(("Shift+Y", "Resume"));
        }
        if !self.busy() && new_idea {
            full.push(("n", "New idea"));
            short.push(("n", "New"));
        }
        full.push(("q", "Quit"));
        short.push(("q", "Quit"));
        (full, short)
    }

    fn pane_ref(&self) -> &Pane {
        if self.tab == self.blow_tab() {
            &self.rule_pane
        } else if self.tab == self.combine_tab() {
            &self.combine_pane
        } else {
            &self.members[self.tab].pane
        }
    }

    fn pane_follow(&self) -> bool {
        self.pane_ref().view.follow
    }

    /// The focused transcript holds a provider error that `d` can unfold.
    fn pane_has_details(&self) -> bool {
        self.pane_ref().transcript.segments.iter().any(|seg| {
            seg.note
                .as_ref()
                .is_some_and(|(_, n)| plain::summarize(n.as_str()).is_some())
        })
    }

    /// The heading over the strip: the real phase, and how long it usually takes.
    fn phase_heading(&self) -> String {
        let total = self.members.len();
        let done = self
            .members
            .iter()
            .filter(|m| matches!(m.state, State::Done { .. }))
            .count();
        let failed = self
            .members
            .iter()
            .filter(|m| matches!(m.state, State::Failed { .. }) && !state_is_skipped(&m.state))
            .count();
        let skipped = self
            .members
            .iter()
            .filter(|m| state_is_skipped(&m.state))
            .count();
        let mut failed_note = String::new();
        if failed > 0 {
            failed_note.push_str(&format!(", {failed} failed"));
        }
        if skipped > 0 {
            failed_note.push_str(&format!(", {skipped} skipped"));
        }
        if let BlowState::Done { .. } = self.blow {
            return if self.v2.is_some() {
                "v2 ready".to_owned()
            } else {
                "Blow it up finished, v1 stays the plan".to_owned()
            };
        }
        if self.blow_busy() {
            return "Blowing it up… usually 5-10 min".to_owned();
        }
        match self.ask.phase {
            askui::Phase::Finding { .. } => {
                return "Finding where the writers disagreed…".to_owned();
            }
            askui::Phase::Waiting(_) => return "Waiting for your answers".to_owned(),
            _ => {}
        }
        match self.combine {
            CombineState::Pricing | CombineState::Running { .. } => {
                "Combining… usually 3-10 min".to_owned()
            }
            CombineState::Done { .. } => "Ultimate ready".to_owned(),
            CombineState::Failed { .. } => "The combine failed".to_owned(),
            CombineState::Idle if self.combine_unlocked() => {
                self.say(&format!("Drafts ready · {done} PRDs written{failed_note}"))
            }
            CombineState::Idle => {
                let settled = self
                    .members
                    .iter()
                    .all(|m| matches!(m.state, State::Done { .. } | State::Failed { .. }));
                if settled {
                    self.say(&format!(
                        "Writing stopped · only {done} of {total} PRDs ready{failed_note}"
                    ))
                } else {
                    let usually = if self.mode == Mode::Review {
                        "3-7"
                    } else {
                        "1-4"
                    };
                    format!("Writing… {done} of {total} ready{failed_note} · usually {usually} min")
                }
            }
        }
    }

    /// The one strip: the phase heading, then every model and step; Tab walks along it.
    fn draw_nav(&self, area: Rect, buf: &mut Buffer) {
        let theme = &self.look.theme;
        if area.height == 0 {
            return;
        }
        let width = usize::from(area.width);
        let labels: Vec<(String, Style)> =
            (0..self.tab_count()).map(|i| self.tab_label(i)).collect();
        let widths: Vec<usize> = labels
            .iter()
            .map(|(l, _)| text::display_width(l) + 3)
            .collect();
        let rows = flow(&widths, width);
        let heading = plain::ellipsize(&self.phase_heading(), width);
        let mut spans = vec![Span::styled(heading.clone(), theme.chrome())];
        let hint = "   Tab or ←/→ to switch";
        if text::display_width(&heading) + text::display_width(hint) <= width {
            spans.push(Span::styled(hint, theme.quiet_chrome()));
        }
        Paragraph::new(Line::from(spans)).render(Rect::new(area.x, area.y, area.width, 1), buf);
        if area.height < 2 {
            return;
        }
        let chips = Rect::new(area.x, area.y + 1, area.width, area.height - 1);
        if rows.len() > usize::from(chips.height) {
            self.draw_tabs(chips, buf);
            return;
        }
        for (y, row) in rows.iter().enumerate() {
            let mut spans = Vec::new();
            for &n in row {
                let (label, style) = &labels[n];
                let chip = format!(" {label} ");
                spans.push(if n == self.tab {
                    Span::styled(chip, theme.selected())
                } else {
                    Span::styled(chip, *style)
                });
                spans.push(Span::raw(" "));
            }
            Paragraph::new(Line::from(spans))
                .render(Rect::new(chips.x, chips.y + y as u16, chips.width, 1), buf);
        }
    }

    /// Chips needed for the strip, capped at two rows.
    fn nav_height(&self, width: u16, body_h: u16) -> u16 {
        if body_h < 12 {
            return 1;
        }
        let widths: Vec<usize> = (0..self.tab_count())
            .map(|i| text::display_width(&self.tab_label(i).0) + 3)
            .collect();
        let rows = flow(&widths, usize::from(width)).len().min(2) as u16;
        1 + rows
    }

    fn draw_next(&self, area: Rect, buf: &mut Buffer, options: &[NextOpt]) {
        let theme = &self.look.theme;
        let width = usize::from(area.width);
        let mut y = area.y;
        if area.height > options.len() as u16 {
            let title = if options.len() > 1 {
                format!("Next · Enter takes 1 · or press 1-{}", options.len())
            } else {
                "Next".to_owned()
            };
            Paragraph::new(Line::styled(
                plain::ellipsize(&title, width),
                theme.chrome(),
            ))
            .render(Rect::new(area.x, y, area.width, 1), buf);
            y += 1;
        }
        for (i, option) in options.iter().enumerate() {
            if y >= area.bottom() {
                break;
            }
            let recommended = i == 0;
            let mark = if recommended { "▸" } else { " " };
            // One tag per option, ever: a label that already says it is left alone.
            let tail = if recommended && !option.label.contains("(recommended)") {
                " (recommended)"
            } else {
                ""
            };
            let lead = format!("{mark} {}  ", i + 1);
            let room = width.saturating_sub(text::display_width(&lead) + tail.len());
            let line = format!("{lead}{}{tail}", plain::ellipsize(&option.label, room));
            let style = if recommended {
                theme.selected()
            } else {
                theme.body()
            };
            Paragraph::new(Line::styled(line, style))
                .render(Rect::new(area.x, y, area.width, 1), buf);
            y += 1;
        }
    }

    fn draw_results(&mut self, area: Rect, buf: &mut Buffer) {
        let theme = self.look.theme.clone();
        let inner_w = if area.width >= 30 && area.height >= 10 {
            usize::from(area.width.saturating_sub(2))
        } else {
            usize::from(area.width)
        };
        let footer = self.footer_pairs(inner_w);
        let yolo = if self.yolo_paused {
            if self.look.no_color {
                "YOLO paused (Shift+Y resumes) · "
            } else {
                "🎲 YOLO paused (Shift+Y resumes) · "
            }
        } else if self.yolo_run {
            if self.look.no_color {
                "YOLO · "
            } else {
                "🎲 YOLO · "
            }
        } else {
            ""
        };
        let title = if self.untouched_since_open() {
            // The idea gives way so the plain-words status always fits the top border.
            let tail = " · nothing called yet this session";
            let room =
                usize::from(area.width).saturating_sub(12 + yolo.chars().count() + tail.len());
            if room >= 8 {
                format!(
                    "Squad · {yolo}{}{tail}",
                    short(&self.submitted, room.min(48))
                )
            } else {
                format!("Squad · {yolo}nothing called yet")
            }
        } else {
            format!("Squad · {yolo}{}", short(&self.submitted, 48))
        };
        let body = frame(&theme, area, buf, &title, &footer);
        if body.height < 3 {
            return;
        }
        let nav_h = self.nav_height(body.width, body.height);
        let options = self.next_options();
        // The footer: the saved path wraps when it does not fit beside the cost.
        let live_text = self.live_status();
        let spent_text = if let Some(text) = &live_text {
            format!("   {text}")
        } else if let Some(label) = self.spent_label() {
            format!("   {label}")
        } else {
            String::new()
        };
        let folder_text = self.folder.as_ref().map(|f| display_path(f));
        let foot_w = usize::from(body.width);
        let path_rows: Option<Vec<Line<'static>>> = folder_text
            .as_ref()
            .filter(|p| {
                "Saved in ".len() + text::display_width(p) + text::display_width(&spent_text)
                    > foot_w
            })
            .map(|p| path_lines("Saved in ", p, foot_w));
        let foot_h = path_rows.as_ref().map_or(1, |rows| {
            (rows.len() + usize::from(!spent_text.is_empty())).min(4) as u16
        });
        let fixed = nav_h + 3 + foot_h;
        let spare = body.height.saturating_sub(fixed);
        let n = options.len() as u16;
        let notes = self.next_notes(usize::from(body.width));
        let notes_h = notes.len() as u16;
        // The money note is the first note, so a short screen drops the why-note, never the money.
        let compact = self.compact_variants();
        let room = spare.saturating_sub(6 + n);
        let next_h = if compact.is_some() {
            u16::from(spare >= 1)
        } else if spare < 6 + n {
            0
        } else if notes_h == 0 {
            n + u16::from(room >= 1)
        } else if room > notes_h {
            n + 1 + notes_h
        } else {
            n + room
        };
        // Three rows, more when a sat-out reason wraps.
        let head_h = self.focus_header(usize::from(body.width)).len().max(3) as u16;
        let [nav, head, live, next, foot] = Layout::vertical([
            Constraint::Length(nav_h),
            Constraint::Length(head_h),
            Constraint::Min(0),
            Constraint::Length(next_h),
            Constraint::Length(foot_h),
        ])
        .areas(body);
        self.draw_nav(nav, buf);
        self.fire_region = None;
        // The combine-start and v2 cues get a blank band of their own to stand in.
        let live = if live.height >= 16 && self.fx.card_wanted(self.clock) {
            Rect::new(live.x, live.y + 5, live.width, live.height - 5)
        } else {
            live
        };
        let (live, strip) = self.split_battle(live);
        self.draw_live(head, live, buf);
        if strip.is_some() && matches!(self.blow, BlowState::Attacking { .. }) {
            // The transcript steps back while attackers strike: the Battle panel is the focus.
            if !self.look.no_color {
                // Muted colour, not terminal DIM: still readable beside the chrome.
                self.look.theme.dim_outside(buf, live, Rect::default());
            }
        }
        if let Some(strip) = strip {
            self.draw_battle(strip, buf);
        }
        if let (Some(variants), true) = (&compact, next_h > 0) {
            let w = usize::from(next.width);
            let line = variants
                .iter()
                .find(|v| text::display_width(v) <= w)
                .cloned()
                .unwrap_or_else(|| plain::ellipsize(variants.last().map_or("", |v| v), w));
            Paragraph::new(Line::styled(line, theme.chrome()))
                .render(Rect::new(next.x, next.y, next.width, 1), buf);
        } else if next_h > 0 {
            self.draw_next(next, buf, &options);
            let spare_rows = next.height.saturating_sub(options.len() as u16);
            let used = options.len() as u16 + u16::from(spare_rows > notes_h);
            for (i, note) in notes.iter().enumerate() {
                let y = next.y + used + i as u16;
                if y < next.bottom() {
                    Paragraph::new(Line::styled(note.clone(), theme.quiet_chrome()))
                        .render(Rect::new(next.x, y, next.width, 1), buf);
                }
            }
        }
        if let Some(rows) = path_rows {
            // The cost line comes first: a long path may lose its tail rows, never the money.
            let mut lines: Vec<Line<'static>> = Vec::new();
            if !spent_text.is_empty() {
                lines.push(Line::styled(
                    spent_text.trim_start().to_owned(),
                    theme.quiet_chrome(),
                ));
            }
            lines.extend(rows.into_iter().map(|l| {
                let t: String = l.spans.iter().map(|s| s.content.as_ref()).collect();
                match t.strip_prefix("Saved in ") {
                    Some(rest) => Line::from(vec![
                        Span::styled("Saved in ", theme.quiet_chrome()),
                        Span::styled(rest.to_owned(), theme.accent()),
                    ]),
                    None => Line::styled(t, theme.accent()),
                }
            }));
            Paragraph::new(lines).render(foot, buf);
        } else {
            let mut line = Vec::new();
            if let Some(folder) = &folder_text {
                line.push(Span::styled("Saved in ", theme.quiet_chrome()));
                line.push(Span::styled(folder.clone(), theme.accent()));
            }
            if let Some(text) = live_text {
                line.push(Span::styled("   ", theme.quiet_chrome()));
                line.push(Span::styled(text, theme.accent()));
            } else if let Some(label) = self.spent_label() {
                line.push(Span::styled("   ", theme.quiet_chrome()));
                line.push(Span::styled(label, theme.quiet_chrome()));
            }
            Paragraph::new(Line::from(line)).render(foot, buf);
        }
        if self.keys_open {
            self.draw_keys(area, buf);
        }
    }

    /// The full key list over the results screen; any key closes it.
    fn draw_keys(&self, area: Rect, buf: &mut Buffer) {
        let theme = &self.look.theme;
        let (full, _) = self.key_sets();
        let h = (full.len() as u16 + 4).min(area.height);
        let w = 52.min(area.width);
        let rect = Rect::new(
            area.x + (area.width - w) / 2,
            area.y + (area.height - h) / 2,
            w,
            h,
        );
        ratatui::widgets::Clear.render(rect, buf);
        let block = theme.panel_focused("Keys");
        let inner = block.inner(rect);
        block.render(rect, buf);
        let mut lines: Vec<Line<'static>> = full
            .iter()
            .map(|(k, d)| {
                Line::from(vec![
                    Span::styled(format!("{k:<20}"), theme.chrome()),
                    Span::raw((*d).to_owned()),
                ])
            })
            .collect();
        lines.push(Line::styled(
            "Any key closes this list",
            theme.quiet_chrome(),
        ));
        Paragraph::new(lines).render(inner, buf);
    }

    /// Every model, finished or not, in one line: this is what Tab walks along.
    fn draw_tabs(&self, area: Rect, buf: &mut Buffer) {
        let theme = &self.look.theme;
        let prefix = "Watching: ";
        let labels: Vec<(String, Style)> =
            (0..self.tab_count()).map(|i| self.tab_label(i)).collect();
        let widths: Vec<usize> = labels
            .iter()
            .map(|(l, _)| text::display_width(l) + 3)
            .collect();
        let avail = usize::from(area.width).saturating_sub(prefix.len());
        let total: usize = widths.iter().sum();
        let mut start = 0;
        let mut end = labels.len();
        if total > avail {
            // Grow a window outward from the selected tab.
            let (mut lo, mut hi) = (self.tab, self.tab + 1);
            let mut used = widths[self.tab];
            loop {
                let mut grew = false;
                if hi < labels.len() && used + widths[hi] + 4 <= avail {
                    used += widths[hi];
                    hi += 1;
                    grew = true;
                }
                if lo > 0 && used + widths[lo - 1] + 4 <= avail {
                    lo -= 1;
                    used += widths[lo];
                    grew = true;
                }
                if !grew {
                    break;
                }
            }
            start = lo;
            end = hi;
        }
        let mut spans: Vec<Span> = vec![Span::styled(prefix, theme.quiet_chrome())];
        if start > 0 {
            spans.push(Span::styled("‹ ", theme.quiet_chrome()));
        }
        for (i, (label, style)) in labels.iter().enumerate().take(end).skip(start) {
            let chip = format!(" {label} ");
            spans.push(if i == self.tab {
                Span::styled(chip, theme.selected())
            } else {
                Span::styled(chip, *style)
            });
            spans.push(Span::raw(" "));
        }
        if end < labels.len() {
            spans.push(Span::styled("›", theme.quiet_chrome()));
        }
        Paragraph::new(Line::from(spans)).render(area, buf);
    }

    /// The focused model: a short header (state and what Enter does), then everything it
    /// was sent and everything it has said, live.
    fn draw_live(&mut self, head: Rect, live: Rect, buf: &mut Buffer) {
        let theme = self.look.theme.clone();
        let tab = self.tab;
        let combine = tab == self.combine_tab();
        let blow = tab == self.blow_tab();
        // While asking, an earlier combine's transcript stays out of the way.
        let has_stream = if combine && self.ask.active() {
            false
        } else if blow {
            !self.rule_pane.transcript.is_empty()
        } else if combine {
            !self.combine_pane.transcript.is_empty()
        } else {
            !self.members[tab].pane.transcript.is_empty()
        };
        if !has_stream && self.battle_visible() {
            // The main pane is never empty during the fight: a live scoreboard.
            Paragraph::new(self.focus_header(usize::from(head.width))).render(head, buf);
            self.draw_roster(live, buf);
            return;
        }
        if !has_stream {
            let whole = Rect::new(head.x, head.y, head.width, head.height + live.height);
            let mut lines = self.detail_lines(usize::from(whole.width));
            if let Some(notice) = &self.notice {
                lines.push(Line::raw(""));
                lines.push(Line::styled(notice.clone(), self.notice_style(notice)));
            }
            Paragraph::new(lines)
                .wrap(Wrap { trim: false })
                .render(whole, buf);
            return;
        }
        Paragraph::new(self.focus_header(usize::from(head.width))).render(head, buf);
        if live.height < 3 {
            return;
        }
        let writing = if blow {
            matches!(self.blow, BlowState::Ruling { .. })
        } else if combine {
            matches!(self.combine, CombineState::Running { .. })
        } else {
            matches!(
                self.members[tab].state,
                State::Running { .. } | State::Repairing
            ) || matches!(self.members[tab].attack, Attack::Running { .. })
        };
        let block = theme.panel_focused(if writing { "Live" } else { "Transcript" });
        let inner = block.inner(live);
        block.render(live, buf);
        if inner.height < 2 || inner.width < 4 {
            return;
        }
        let styles = ViewStyles {
            label: theme.chrome(),
            text: theme.body(),
            thinking: theme.quiet_chrome(),
            error: theme.error(),
            warning: theme.warning(),
            prompt: theme.quiet_chrome(),
            show_prompt: self.show_prompt,
            show_details: self.show_details,
            show_thinking: true,
            thinking_secs: None,
        };
        let text_h = usize::from(inner.height - 1);
        let width = usize::from(inner.width);
        let pane = if blow {
            &mut self.rule_pane
        } else if combine {
            &mut self.combine_pane
        } else {
            &mut self.members[tab].pane
        };
        let lines = stream::view(
            &mut pane.transcript,
            &mut pane.view,
            width,
            text_h,
            writing,
            &styles,
        );
        let text_area = Rect::new(inner.x, inner.y, inner.width, inner.height - 1);
        Paragraph::new(lines).render(text_area, buf);
        self.fire_region = Some(text_area);
        let pane = if blow {
            &mut self.rule_pane
        } else if combine {
            &mut self.combine_pane
        } else {
            &mut self.members[tab].pane
        };
        let v = &pane.view;
        let status = if v.follow {
            Line::styled(
                format!(
                    "following the newest text · {} rows · ↑ to scroll back",
                    v.total
                ),
                theme.success(),
            )
        } else {
            Line::styled(
                format!(
                    "paused at row {} of {} · End jumps to the newest text",
                    v.top + 1,
                    v.total
                ),
                theme.warning(),
            )
        };
        Paragraph::new(status).render(Rect::new(inner.x, inner.bottom() - 1, inner.width, 1), buf);
    }

    /// Three lines above the live view: who and how it is going, what Enter will do, and
    /// the latest notice or warning.
    fn focus_header(&self, width: usize) -> Vec<Line<'static>> {
        let theme = &self.look.theme;
        let elapsed = |since: Duration| fmt_elapsed(self.clock.saturating_sub(since));
        let mut lines = Vec::new();
        let mut last: Option<Line<'static>> = None;
        if self.tab == self.blow_tab() {
            let (status, hint) = self.blow_status(&mut last);
            lines.push(status);
            lines.push(Line::styled(self.say(&hint), theme.chrome()));
        } else if self.tab == self.combine_tab() {
            let (status, hint) = match &self.combine {
                CombineState::Idle | CombineState::Pricing => (
                    Line::raw("The Squad Leader has not started."),
                    "Nothing to open yet.",
                ),
                CombineState::Running { since, progress } => {
                    let spinner = self
                        .look
                        .status(theme.palette.chrome())
                        .thinking(self.clock);
                    (
                        Line::from(vec![
                            Span::styled(spinner.text, spinner.style),
                            Span::raw(format!(
                                " The Squad Leader is writing · {} · {}",
                                elapsed(*since),
                                short_progress(progress)
                            )),
                        ]),
                        "Still writing. Press o to open the Ultimate PRD when it lands.",
                    )
                }
                CombineState::Done {
                    warning,
                    cost,
                    path,
                    ..
                } => {
                    if let Some(w) = warning {
                        last = Some(Line::styled(format!("Warning: {w}"), theme.warning()));
                    }
                    (
                        Line::from(vec![
                            Span::styled(self.say("✓ Ultimate PRD written"), theme.success()),
                            Span::raw(format!(
                                " · cost {} · saved {}",
                                cost_text(cost),
                                plain::ellipsize_middle(
                                    &display_path(path),
                                    width.saturating_sub(40).max(12)
                                )
                            )),
                        ]),
                        if self.compact_variants().is_some() {
                            "o opens the Ultimate PRD (Esc comes back here)"
                        } else {
                            "o opens the Ultimate PRD (Esc comes back here) · Enter: the recommended step below"
                        },
                    )
                }
                CombineState::Failed { cost, reason } => (
                    Line::from(vec![
                        Span::styled("× The combine failed", theme.error()),
                        Span::raw(if cost.micros > 0 {
                            format!(" · counted cost {}", cost_text(cost))
                        } else {
                            String::new()
                        }),
                    ]),
                    if crate::engine::is_prompt_too_big(reason) {
                        "Too big for that model's window: Enter shows the models that fit, with prices."
                    } else {
                        if crate::engine::attempts_made(reason) >= 3 {
                            "Enter prices a new attempt (it was already tried 3 times)."
                        } else {
                            "Enter prices a new attempt."
                        }
                    },
                ),
            };
            lines.push(status);
            lines.push(Line::styled(self.say(hint), theme.chrome()));
        } else {
            let view = &self.members[self.tab];
            // Narrow: name, state, elapsed and cost come first; the model name goes before them.
            let narrow = width < 100;
            let who = |text: Line<'static>| {
                let mut spans = vec![Span::styled(view.member.nick.clone(), theme.chrome())];
                spans.push(Span::styled(
                    match (&view.via, narrow) {
                        (Some(via), false) => {
                            format!("  {via} (fallback for {})  ", view.member.model)
                        }
                        (Some(_), true) => " (fallback)  ".to_owned(),
                        (None, false) => format!("  {}  ", view.member.model),
                        (None, true) => "  ".to_owned(),
                    },
                    theme.quiet_chrome(),
                ));
                spans.extend(text.spans);
                Line::from(spans)
            };
            let spinner = self
                .look
                .status(theme.palette.member(&view.member.nick, self.tab))
                .thinking(self.clock);
            let (status, hint) = match &view.state {
                State::Waiting => (Line::raw("waiting to start…"), "Nothing to open yet."),
                State::Running { since, progress } => (
                    Line::from(vec![
                        Span::styled(spinner.text, spinner.style),
                        Span::raw(format!(
                            " writing its {} · {} · {}",
                            self.say("PRD"),
                            elapsed(*since),
                            if narrow {
                                compact_progress(progress)
                            } else {
                                short_progress(progress)
                            }
                        )),
                    ]),
                    "Still writing · Tab: another model · o opens this PRD when it lands",
                ),
                State::Repairing => (
                    Line::from(vec![
                        Span::styled(spinner.text, spinner.style),
                        Span::raw(" repairing the format…"),
                    ]),
                    "Still working. Press o to open the PRD when the repair lands.",
                ),
                State::Done {
                    text,
                    warning,
                    cost,
                    path,
                } => {
                    if let Some(w) = warning {
                        last = Some(Line::styled(format!("Warning: {w}"), theme.warning()));
                    }
                    let saved = path
                        .as_ref()
                        .map(|p| {
                            format!(
                                " · saved {}",
                                plain::ellipsize_middle(
                                    &display_path(p),
                                    width.saturating_sub(60).max(12)
                                )
                            )
                        })
                        .unwrap_or_default();
                    (
                        Line::from(vec![
                            Span::styled(self.say("✓ PRD ready"), theme.success()),
                            Span::raw(format!(
                                " · {} words · cost {}{saved}",
                                crate::prompts::word_count(text),
                                cost_text(cost)
                            )),
                        ]),
                        if self.compact_variants().is_some() {
                            "o opens this PRD (Esc comes back here)"
                        } else {
                            "o opens this PRD (Esc comes back here) · Enter: the recommended step below"
                        },
                    )
                }
                State::Failed { cost, reason } => (
                    Line::from(vec![
                        Span::styled("× failed for good", theme.error()),
                        Span::raw(if cost.micros > 0 {
                            format!(" · counted cost {}", cost_text(cost))
                        } else {
                            String::new()
                        }),
                        Span::raw(match plain::summarize(reason) {
                            Some(line) => format!(
                                " · {}",
                                plain::ellipsize(&line, width.saturating_sub(40).max(10))
                            ),
                            None => String::new(),
                        }),
                    ]),
                    "Pick an option below (r also retries; d shows the provider's own reply).",
                ),
            };
            let attack_spinner = self
                .look
                .status(theme.palette.member(&view.member.nick, self.tab))
                .thinking(self.clock);
            let (status, hint) = match &view.attack {
                Attack::Idle => (status, hint.to_owned()),
                Attack::Running { since, progress } => (
                    Line::from(vec![
                        Span::styled(attack_spinner.text, attack_spinner.style),
                        Span::raw(format!(
                            " attacking the Ultimate {} · {} · {}",
                            self.say("PRD"),
                            elapsed(*since),
                            short_progress(progress)
                        )),
                    ]),
                    "Still attacking: Tab to look at another model.".to_owned(),
                ),
                Attack::Done { text, cost, .. } => (
                    Line::from(vec![
                        Span::styled("✓ attack done", theme.success()),
                        Span::raw(format!(
                            " · {} defects · cost {}",
                            crate::prompts::defect_ids('A', text).len(),
                            cost_text(cost)
                        )),
                    ]),
                    "Its defects are in the findings file (Blow it up tab). o still opens its PRD."
                        .to_owned(),
                ),
                Attack::Failed { cost, .. } => (
                    Line::from(vec![
                        Span::styled("× attack failed", theme.error()),
                        Span::raw(if cost.micros > 0 {
                            format!(" · counted cost {}", cost_text(cost))
                        } else {
                            String::new()
                        }),
                    ]),
                    "The round went on without it.".to_owned(),
                ),
                Attack::SatOut { reason } => (
                    Line::from(Span::styled("- sat out this attack", theme.warning())),
                    reason.clone(),
                ),
            };
            let hint = self.say(&hint);
            lines.push(who(status));
            if matches!(view.attack, Attack::SatOut { .. }) {
                // The reason is the whole news here: wrapped, never clipped.
                lines.extend(
                    wrap_words(&hint, width.max(10))
                        .into_iter()
                        .map(|row| Line::styled(row, theme.chrome())),
                );
            } else {
                lines.push(Line::styled(hint, theme.chrome()));
            }
        }
        let pane = if self.tab == self.blow_tab() {
            &self.rule_pane
        } else if self.tab == self.combine_tab() {
            &self.combine_pane
        } else {
            &self.members[self.tab].pane
        };
        if let Some(retry) = &pane.retry {
            let nick = if self.tab < self.members.len() {
                format!("{}: ", self.members[self.tab].member.nick)
            } else {
                String::new()
            };
            let text = if self.show_details {
                retry.clone()
            } else {
                plain::summarize(retry).unwrap_or_else(|| retry.clone())
            };
            let text = format!("{nick}{text}");
            let text = if self.show_details {
                text
            } else {
                plain::ellipsize(&text, width)
            };
            last = Some(Line::styled(text, theme.warning()));
        }
        if let Some(notice) = &self.notice {
            last = Some(Line::styled(
                plain::ellipsize(notice, width.max(10)),
                self.notice_style(notice),
            ));
        }
        if self.yolo_paused {
            let dice = if self.look.no_color { "" } else { "🎲 " };
            last = Some(Line::styled(
                format!("{dice}YOLO paused · Shift+Y to resume"),
                theme.warning().add_modifier(Modifier::BOLD),
            ));
        }
        lines.push(last.unwrap_or_default());
        lines.into_iter().map(|l| clip_line(l, width)).collect()
    }

    /// Notices about what just happened are information; only a refusal reads as a warning.
    fn notice_style(&self, notice: &str) -> Style {
        if notice.starts_with("Opened from disk")
            || notice.starts_with("Carrying on")
            || notice.starts_with("Not waiting on")
            || notice.starts_with("Skipping ")
            || notice.starts_with(askui::CANCELLED)
        {
            self.look.theme.accent()
        } else {
            self.look.theme.warning()
        }
    }

    /// The "Squad assembled" summary: every writer's result, the combine price hint and the
    /// next step. Short on purpose, so the milestone effects have blank space to play in.
    fn assembled_lines(&self, width: usize) -> Vec<Line<'static>> {
        let theme = &self.look.theme;
        let mono = self.look.no_color;
        let mut lines = vec![
            Line::styled(
                if mono {
                    "Squad assembled"
                } else {
                    "★ Squad assembled"
                },
                theme.success().add_modifier(Modifier::BOLD),
            ),
            Line::raw(""),
        ];
        for view in &self.members {
            let nick = display_nick(&view.member.nick);
            lines.push(match &view.state {
                State::Done { text, cost, .. } => Line::from(vec![
                    Span::styled("✓ ", theme.success()),
                    Span::styled(format!("{nick:<10}"), theme.chrome()),
                    Span::raw(format!(
                        " {} words · cost {}",
                        crate::prompts::word_count(text),
                        cost_text(cost)
                    )),
                ]),
                State::Failed { cost, .. } => Line::from(vec![
                    Span::styled("✗ ", theme.error()),
                    Span::styled(format!("{nick:<10}"), theme.chrome()),
                    Span::raw(format!(" failed · counted cost {}", cost_text(cost))),
                ]),
                _ => continue,
            });
        }
        lines.push(Line::raw(""));
        let pricing = matches!(self.combine, CombineState::Pricing);
        lines.push(Line::raw(if pricing {
            "Getting the combine price…"
        } else if self.yolo_run {
            "YOLO: combining now, no price screen."
        } else {
            "Combine price: shown first, nothing is sent until you approve it."
        }));
        let next = if pricing || self.yolo_run {
            "Tab moves to a draft · o opens the selected draft"
        } else {
            "Enter gets the combine price (recommended) · Tab moves to a draft · o opens the selected draft"
        };
        let mut out: Vec<Line<'static>> = lines.into_iter().map(|l| clip_line(l, width)).collect();
        for (i, row) in wrap_words(next, width.saturating_sub(6).max(10))
            .into_iter()
            .enumerate()
        {
            out.push(if i == 0 {
                Line::from(vec![Span::styled("Next: ", theme.chrome()), Span::raw(row)])
            } else {
                Line::raw(format!("      {row}"))
            });
        }
        out
    }

    fn detail_lines(&self, width: usize) -> Vec<Line<'static>> {
        let theme = &self.look.theme;
        let mut lines = Vec::new();
        let elapsed = |since: Duration| fmt_elapsed(self.clock.saturating_sub(since));
        if self.tab == self.blow_tab() {
            return self.blow_detail(width);
        }
        if self.tab == self.combine_tab() {
            if self.on_assembled_summary() {
                return self.assembled_lines(width);
            }
            lines.push(Line::styled(
                self.say("★ Combine → Ultimate PRD"),
                theme.chrome(),
            ));
            lines.push(Line::raw(""));
            match &self.ask.phase {
                askui::Phase::Finding { since, note } => {
                    let spinner = self
                        .look
                        .status(theme.palette.chrome())
                        .thinking(self.clock);
                    lines.push(Line::from(vec![
                        Span::styled(spinner.text, spinner.style),
                        Span::raw(format!(
                            " The Squad Leader is finding where the writers disagreed · {}",
                            elapsed(*since)
                        )),
                    ]));
                    lines.push(Line::styled(
                        "About 30 seconds. Then you answer up to 5 questions.",
                        theme.quiet_chrome(),
                    ));
                    if let Some(note) = note {
                        lines.push(Line::styled(
                            plain::summarize(note).unwrap_or_else(|| note.clone()),
                            theme.warning(),
                        ));
                    }
                    return lines;
                }
                askui::Phase::Waiting(view) => {
                    lines.push(Line::styled("Your answers are needed.", theme.warning()));
                    let (done, all) = (view.answered(), view.questions.len());
                    lines.push(Line::raw(if done == all {
                        "All answered, not sent yet. Nothing is combined until you send them."
                            .to_owned()
                    } else {
                        format!("{done} of {all} answered. Nothing is combined until you answer.")
                    }));
                    return lines;
                }
                askui::Phase::Sent => {
                    lines.push(Line::raw(
                        "Your answers are sent. The Squad Leader starts writing now.",
                    ));
                    return lines;
                }
                _ => {}
            }
            match &self.combine {
                CombineState::Idle => {
                    let waiting = self
                        .members
                        .iter()
                        .filter(|m| !matches!(m.state, State::Done { .. } | State::Failed { .. }))
                        .count();
                    let done = self
                        .members
                        .iter()
                        .filter(|m| matches!(m.state, State::Done { .. }))
                        .count();
                    lines.push(Line::styled("Locked.", theme.warning()));
                    lines.push(Line::raw(if waiting > 0 {
                            self.say(&format!("It unlocks when every member has finished or failed and at least 2 PRDs exist. Still waiting on {waiting}; {done} PRD(s) so far."))
                        } else {
                            self.say(&format!("Only {done} PRD(s) finished; it needs at least 2."))
                        }));
                }
                CombineState::Pricing => lines.push(Line::raw("Pricing the combine…")),
                CombineState::Running { since, progress } => {
                    let spinner = self
                        .look
                        .status(theme.palette.chrome())
                        .thinking(self.clock);
                    lines.push(Line::from(vec![
                        Span::styled(spinner.text, spinner.style),
                        Span::raw(format!(
                            " The Squad Leader is writing · {}",
                            elapsed(*since)
                        )),
                    ]));
                    lines.push(Line::styled(progress_text(progress), theme.quiet_chrome()));
                }
                CombineState::Done {
                    warning,
                    cost,
                    path,
                    ..
                } => {
                    lines.push(Line::styled(
                        self.say("✓ Ultimate PRD written"),
                        theme.success(),
                    ));
                    lines.push(Line::raw(format!("Cost: {}", cost_text(cost))));
                    lines.extend(path_lines("Saved: ", &display_path(path), width));
                    if let Some(w) = warning {
                        lines.push(Line::styled(format!("Warning: {w}"), theme.warning()));
                    }
                    lines.push(Line::raw(""));
                    lines.push(Line::from(vec![
                        Span::styled("> [o] ", theme.chrome()),
                        Span::raw(if self.compact_variants().is_some() {
                            "Open it"
                        } else {
                            "Open it · Enter takes the recommended step in the Next list"
                        }),
                    ]));
                }
                CombineState::Failed { reason, cost } => {
                    lines.push(Line::styled("× The combine failed", theme.error()));
                    lines.extend(reason.lines().map(|l| Line::raw(l.to_owned())));
                    if cost.micros > 0 {
                        lines.push(Line::raw(format!("Counted cost: {}", cost_text(cost))));
                    }
                    lines.push(Line::raw(""));
                    lines.push(Line::raw(if crate::engine::is_prompt_too_big(reason) {
                        "Nothing was retried: the prompt cannot fit. Press Enter to pick a model whose window holds it (recommended, with its price), or stop."
                    } else if crate::engine::attempts_made(reason) >= 3 {
                        "It was already tried 3 times. Press Enter to price a new attempt."
                    } else {
                        "Press Enter to price a new attempt."
                    }));
                }
            }
            return lines;
        }
        let view = &self.members[self.tab];
        lines.push(Line::from(vec![
            Span::styled(view.member.nick.clone(), theme.chrome()),
            Span::styled(format!("  {}", view.member.model), theme.quiet_chrome()),
        ]));
        lines.push(Line::raw(""));
        match &view.state {
            State::Waiting => lines.push(Line::raw("Waiting to start…")),
            State::Running { since, progress } => {
                let spinner = self
                    .look
                    .status(theme.palette.member(&view.member.nick, self.tab))
                    .thinking(self.clock);
                lines.push(Line::from(vec![
                    Span::styled(spinner.text, spinner.style),
                    Span::raw(self.say(&format!(" writing its PRD · {}", elapsed(*since)))),
                ]));
                lines.push(Line::styled(progress_text(progress), theme.quiet_chrome()));
            }
            State::Repairing => lines.push(Line::raw(
                "Repairing the format: missing sections are being reorganised…",
            )),
            State::Done {
                text,
                warning,
                cost,
                path,
            } => {
                lines.push(Line::styled(self.say("✓ PRD ready"), theme.success()));
                lines.push(Line::raw(format!(
                    "{} words · cost {}",
                    crate::prompts::word_count(text),
                    cost_text(cost)
                )));
                if let Some(path) = path {
                    lines.extend(path_lines("Saved: ", &display_path(path), width));
                }
                if let Some(w) = warning {
                    lines.push(Line::styled(format!("Warning: {w}"), theme.warning()));
                }
                lines.push(Line::raw(""));
                lines.push(Line::from(vec![
                    Span::styled("> [o] ", theme.chrome()),
                    Span::raw(if self.compact_variants().is_some() {
                        "Open it"
                    } else {
                        "Open it · Enter takes the recommended step in the Next list"
                    }),
                ]));
            }
            State::Failed { reason, cost } => {
                let before_any_call = reason.contains("no call was made");
                lines.push(Line::styled(
                    if before_any_call {
                        "⤼ Skipped before any call"
                    } else {
                        "× This member failed"
                    },
                    theme.error(),
                ));
                lines.extend(reason.lines().map(|l| Line::raw(l.to_owned())));
                if cost.micros > 0 {
                    lines.push(Line::raw(format!("Counted cost: {}", cost_text(cost))));
                }
                lines.push(Line::raw(if before_any_call {
                    "The others are not affected. Nothing was sent and nothing was charged for this one."
                } else {
                    "The others are not affected. Every attempt and fallback was tried first."
                }));
                if state_is_skipped(&view.state) {
                    lines.push(Line::styled(
                        "This model is not in the catalogue, so retrying cannot work. Continue without it, change its model with `squad setup`, or quit.",
                        theme.chrome(),
                    ));
                } else {
                    lines.push(Line::styled(
                        "r: retry this model. Its worst-case price is shown first and nothing is sent until you approve.",
                        theme.chrome(),
                    ));
                }
            }
        }
        // Also what a reopened folder shows, where no transcript is loaded.
        if let Attack::SatOut { reason } = &view.attack {
            // The spacing gives way so the whole reason fits a short terminal.
            lines.retain(|line| line.width() > 0);
            lines.push(Line::styled("- sat out this attack", theme.warning()));
            lines.extend(wrap_words(reason, width.max(10)).into_iter().map(Line::raw));
        }
        lines
    }

    /// Two lines for the header of the Blow it up tab.
    fn blow_status(&self, last: &mut Option<Line<'static>>) -> (Line<'static>, String) {
        let theme = &self.look.theme;
        let elapsed = |since: Duration| fmt_elapsed(self.clock.saturating_sub(since));
        let spinner = self
            .look
            .status(theme.palette.chrome())
            .thinking(self.clock);
        match &self.blow {
            BlowState::Idle if !self.blow_unlocked() => (
                Line::raw(self.say("Locked until the Ultimate PRD exists.")),
                "Pick the Combine tab first.".to_owned(),
            ),
            BlowState::Idle => (
                Line::raw(
                    self.say("Ready: every member attacks the Ultimate PRD, then the leader rules and writes v2."),
                ),
                "Enter prices it and blows it up (nothing is sent until you approve).".to_owned(),
            ),
            BlowState::Pricing => (
                Line::raw("Pricing the round…"),
                "Nothing is sent yet.".to_owned(),
            ),
            BlowState::Attacking { since } => {
                let done = self
                    .members
                    .iter()
                    .filter(|m| matches!(m.attack, Attack::Done { .. } | Attack::Failed { .. }))
                    .count();
                (
                    Line::from(vec![
                        Span::styled(spinner.text, spinner.style),
                        Span::raw(format!(
                            " the members are attacking · {} · {done} of {} finished",
                            elapsed(*since),
                            self.members
                                .iter()
                                .filter(|m| !matches!(m.attack, Attack::SatOut { .. }))
                                .count()
                        )),
                    ]),
                    "Tab to any member to watch its attack live.".to_owned(),
                )
            }
            BlowState::Ruling { since, progress } => (
                Line::from(vec![
                    Span::styled(spinner.text, spinner.style),
                    Span::raw(format!(
                        " the Squad Leader is ruling and writing v2 · {} · {}",
                        elapsed(*since),
                        short_progress(progress)
                    )),
                ]),
                "Still writing.".to_owned(),
            ),
            BlowState::Done {
                kept_v1,
                warning,
                cost,
            } => {
                if let Some(w) = warning {
                    *last = Some(Line::styled(format!("Warning: {w}"), theme.warning()));
                }
                let head = match kept_v1 {
                    None => Line::from(vec![
                        Span::styled("✓ Ultimate v2 written", theme.success()),
                        Span::raw(format!(" · cost {}", cost_text(cost))),
                    ]),
                    Some(why) => Line::from(vec![
                        Span::styled(self.say("v1 stays the Ultimate PRD"), theme.warning()),
                        Span::raw(format!(" · {why}")),
                    ]),
                };
                (head, "Pick the next step from the list below.".to_owned())
            }
            BlowState::Failed { cost, .. } => (
                Line::from(vec![
                    Span::styled("× Blow it up failed", theme.error()),
                    Span::raw(if cost.micros > 0 {
                        format!(" · counted cost {}", cost_text(cost))
                    } else {
                        String::new()
                    }),
                ]),
                "Enter prices a new round. f: the findings so far.".to_owned(),
            ),
        }
    }

    /// The Blow it up tab before the leader's text is streaming.
    fn blow_detail(&self, width: usize) -> Vec<Line<'static>> {
        let theme = &self.look.theme;
        let mut lines = vec![Line::styled("💥 Blow it up", theme.chrome()), Line::raw("")];
        let mut last = None;
        let (status, hint) = self.blow_status(&mut last);
        lines.push(status);
        lines.push(Line::styled(hint, theme.chrome()));
        if let BlowState::Failed { reason, .. } = &self.blow {
            lines.extend(reason.lines().map(|l| Line::raw(l.to_owned())));
        }
        match &self.blow {
            BlowState::Idle if self.blow_unlocked() => {
                lines.push(Line::raw(""));
                lines.push(Line::raw(self.say("Every member reads the Ultimate PRD at the same time and lists its most serious defects. The Squad Leader then gets all of them (reviewer letters in random order, no model names), rules ACCEPT or REJECT on each, and writes Ultimate v2. v1 is never overwritten.")));
                lines.push(Line::raw(""));
                lines.push(Line::styled(
                    "Pick it from the Next list below; the price is shown first.",
                    theme.quiet_chrome(),
                ));
            }
            BlowState::Done { .. } => {
                if let Some(v2) = &self.v2
                    && let Some(path) = &v2.path
                {
                    lines.extend(path_lines("v2 saved: ", &display_path(path), width));
                }
                if let Some(f) = &self.findings
                    && let Some(path) = &f.path
                {
                    lines.extend(path_lines("Findings saved: ", &display_path(path), width));
                }
            }
            _ => {}
        }
        lines
    }

    // ---- finale ----

    /// Where Esc goes from the reader and the hand-off panel.
    fn back_screen(&self) -> Screen {
        if self.finale {
            Screen::Finale
        } else if self.decide.is_some() {
            Screen::Decide
        } else {
            Screen::Results
        }
    }

    fn open_finale(&mut self, doc: Doc) {
        self.open_handoff(doc);
        if self.handoff.is_none() {
            return;
        }
        let ran = self.clock.saturating_sub(self.run_started).as_secs();
        self.finale_minutes = (ran + 30) / 60;
        self.finale = true;
        self.finale_sel = 0;
        self.finale_since = self.clock;
        self.finale_skipped = false;
        self.finale_flash = None;
        self.yolo_total = Some(self.spent());
        self.screen = Screen::Finale;
        // Fireworks in the blank cells while the plan is revealed.
        self.fx.trigger(Milestone::PlanReady);
    }

    fn finale_doc(&self) -> Doc {
        self.handoff.as_ref().map_or(Doc::Ultimate, |h| h.doc)
    }

    fn finale_act(&mut self, i: usize) {
        let doc = self.finale_doc();
        match i {
            0..=2 => {
                let now = self.clock;
                let ok = if self.look.no_color { "" } else { "✅ " };
                if let Some(h) = &mut self.handoff {
                    h.status = Some(match i {
                        0 => handoff::copy_now(&h.prompt).map(|m| {
                            if m.starts_with("Copied") {
                                format!("{ok}Copied! Now paste it into your coding agent (step 3).")
                            } else {
                                m
                            }
                        }),
                        1 => {
                            let suffix = if h.doc == Doc::V2 { "-v2" } else { "" };
                            handoff::save(&h.plan, &h.slug, suffix, &h.prompt)
                                .map(|p| format!("Saved {}", p.display()))
                                .map_err(|e| format!("Could not save the prompt: {e}"))
                        }
                        _ => {
                            let dir = h.plan.parent().map(PathBuf::from).unwrap_or_default();
                            handoff::open_folder(&dir)
                        }
                    });
                }
                if i == 0 {
                    self.finale_flash = Some(now);
                }
            }
            3 => self.open_reader(doc),
            4 => {
                if !self.busy() {
                    self.finale = false;
                    self.decide = None;
                    self.handoff = None;
                    self.reset_members();
                    self.idea.clear();
                    self.cursor = 0;
                    self.screen = Screen::Idea;
                }
            }
            _ => self.quit = true,
        }
    }

    fn reduced_motion(&self) -> bool {
        self.look.level == FxLevel::Off || self.look.no_color
    }

    /// Milliseconds into the staged reveal; the whole screen once it is over, skipped or reduced.
    fn finale_ms(&self) -> u128 {
        if self.reduced_motion() || self.finale_skipped {
            return u128::MAX / 2;
        }
        self.clock.saturating_sub(self.finale_since).as_millis()
    }

    fn key_finale(&mut self, key: KeyEvent) {
        // Any key skips the reveal straight to the full screen, and then still acts.
        self.finale_skipped = true;
        match key.code {
            KeyCode::Esc => {
                self.finale = false;
                self.screen = if self.decide.is_some() {
                    Screen::Decide
                } else {
                    Screen::Results
                };
            }
            KeyCode::Up | KeyCode::Char('k') => self.finale_sel = (self.finale_sel + 5) % 6,
            KeyCode::Down | KeyCode::Tab | KeyCode::Char('j') => {
                self.finale_sel = (self.finale_sel + 1) % 6
            }
            KeyCode::Enter => self.finale_act(self.finale_sel),
            KeyCode::Char(d @ '1'..='6') => self.finale_act(usize::from(d as u8 - b'1')),
            KeyCode::Char(c) => match c.to_ascii_lowercase() {
                'c' => self.finale_act(0),
                's' => self.finale_act(1),
                'o' => self.finale_act(2),
                'r' => self.finale_act(3),
                'n' => self.finale_act(4),
                'e' | 'q' => self.finale_act(5),
                'p' => {
                    // The full prompt, to read before pasting.
                    self.screen = Screen::Handoff;
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn draw_finale(&mut self, area: Rect, buf: &mut Buffer) {
        let theme = self.look.theme.clone();
        let doc = self.finale_doc();
        let plain_look = self.look.no_color;
        let glyph = |g: &str| {
            if plain_look {
                String::new()
            } else {
                format!("{g} ")
            }
        };
        let footer: &[(&str, &str)] = &[
            ("c", "Copy prompt"),
            ("↑/↓", "Choose"),
            ("Enter", "Go"),
            ("Esc", "Back"),
        ];
        let body = frame(&theme, area, buf, "Squad · Your plan is ready", footer);
        if body.height < 5 {
            return;
        }
        let ms = self.finale_ms();
        let reduced = self.reduced_motion();
        let width = usize::from(body.width);
        let roomy = body.height >= 34;
        let compact = body.height >= 16;
        // The reveal: lead line, headline, numbers, steps, options. Numbers are never animated:
        // a frame caught mid-count would show money and tallies that are not the run's.
        let count = |v: usize| v;
        let steps_shown = if ms < 1900 {
            0
        } else {
            (((ms - 1900) / 150) + 1).min(4) as usize
        };
        let show_options = ms >= 2500;
        let typed = |text: &str, from: u128, to: u128| -> String {
            let n = text.chars().count();
            let k = if ms >= to {
                n
            } else if ms <= from {
                0
            } else {
                n * (ms - from) as usize / (to - from) as usize
            };
            text.chars().take(k).collect()
        };
        let writers = self
            .members
            .iter()
            .filter(|m| matches!(m.state, State::Done { .. }))
            .count();
        let plan = display_path(&self.decide_path(doc));
        let findings = self
            .findings
            .as_ref()
            .and_then(|f| f.path.as_ref())
            .map(|p| display_path(&handoff::absolute(p)));
        let status = self.handoff.as_ref().and_then(|h| h.status.clone());
        let lead_text = if doc == Doc::V2 {
            format!(
                "{}The battle is over. The Squad Leader has ruled. {}Your plan is forged.",
                glyph("🥊"),
                glyph("🏆")
            )
        } else {
            self.say(&format!(
                "{}The Squad Leader has spoken: your Ultimate PRD is ready.",
                glyph("★")
            ))
        };
        let mut lines: Vec<Line<'static>> = Vec::new();
        let blank = |lines: &mut Vec<Line<'static>>, on: bool| {
            if on {
                lines.push(Line::raw(""));
            }
        };
        lines.push(Line::styled(
            plain::ellipsize(&typed(&lead_text, 0, 600), width),
            theme.quiet_chrome(),
        ));
        lines.push(Line::styled(
            typed(&format!("{}Your plan is ready", glyph("🎉")), 600, 900),
            theme.success(),
        ));
        blank(&mut lines, roomy);
        if ms >= 900 {
            let minutes = count(self.finale_minutes as usize);
            let ran = if self.finale_minutes == 0 {
                "under a minute".to_owned()
            } else {
                format!("about {minutes} min")
            };
            let cost = fmt_spent(self.spent());
            let mut facts = vec![
                format!(
                    "{} writers {}.",
                    count(writers),
                    if matches!(self.mode, Mode::Review | Mode::Design) {
                        "wrote reviews"
                    } else {
                        "drafted plans"
                    }
                ),
                self.say("The Squad Leader combined them into one Ultimate PRD."),
            ];
            match (self.rule_stats, doc) {
                (Some(st), Doc::V2) => {
                    let patched = if st.patched > 0 {
                        format!(", and patched {} sections", count(st.patched))
                    } else {
                        ", and wrote the result as v2".to_owned()
                    };
                    let mut split = format!("{} rejected", count(st.rejected));
                    if st.merged > 0 {
                        split.push_str(&format!(", {} merged as duplicates", count(st.merged)));
                    }
                    if st.other > 0 {
                        split.push_str(&format!(", {} other", count(st.other)));
                    }
                    facts.push(format!(
                        "Blow it up found {} issues, accepted {}{patched}.",
                        count(st.found),
                        count(st.accepted)
                    ));
                    // Every finding is accounted for: accepted + the other states = found.
                    if st.accepted != st.found {
                        facts.push(format!("Of those, {split}."));
                    }
                }
                (_, Doc::V2) => facts.push("Blow it up reviewed the plan and wrote v2.".to_owned()),
                _ => {}
            }
            if doc == Doc::V2 && reduced {
                facts.extend(self.battle_recap());
            }
            facts.push(if self.from_disk && self.spent() == 0 {
                "The cost of this run was not recorded.".to_owned()
            } else {
                if self.from_disk && !self.approved_since_open {
                    // Reopened and nothing run since: say what run.json recorded, or admit it
                    // happened in an earlier session. Never a made-up duration.
                    match self.earlier_secs {
                        Some(secs) => format!(
                            "The earlier session took {} ({cost} spent then).",
                            match (secs + 30) / 60 {
                                0 => "under a minute".to_owned(),
                                m => format!("about {} min", count(m as usize)),
                            }
                        ),
                        None => {
                            format!("The run happened in an earlier session ({cost} spent then).")
                        }
                    }
                } else if self.earlier > 0 {
                    let fresh = fmt_spent(self.session_spent());
                    format!(
                        "This session took {ran} and cost {fresh}, plus {} earlier.",
                        fmt_spent(self.earlier)
                    )
                } else {
                    format!("The run took {ran} and cost {cost}.")
                }
            });
            if compact {
                for f in &facts {
                    lines.push(Line::raw(plain::ellipsize(f, width)));
                }
            } else if let Some(last) = facts.last() {
                lines.push(Line::raw(plain::ellipsize(last, width)));
            }
            blank(&mut lines, roomy);
            let lead = if doc == Doc::V2 {
                "Final plan (v2): "
            } else {
                "Final plan: "
            };
            let mut path_rows = |lead: &str, path: &str| {
                let room = width.saturating_sub(lead.len()).max(8);
                for (i, row) in wrap_path(path, room, room).into_iter().enumerate() {
                    let head = if i == 0 {
                        lead.to_owned()
                    } else {
                        " ".repeat(lead.len())
                    };
                    lines.push(Line::from(vec![
                        Span::styled(head, theme.quiet_chrome()),
                        Span::styled(row, theme.accent()),
                    ]));
                }
            };
            path_rows(lead, &plan);
            if let Some(f) = findings.filter(|_| compact) {
                path_rows("Findings:   ", &f);
            }
        }
        if steps_shown > 0 {
            blank(&mut lines, roomy);
            lines.push(Line::styled("What to do now", theme.chrome()));
            // Code runs work inside the repository; a design of a bare page or an idea starts empty.
            let place = match (&self.code_info, self.mode.is_code()) {
                (Some(code), true) if !code.repo.starts_with("http") => {
                    format!(
                        "the repository {}",
                        plain::ellipsize_middle(&display_path(Path::new(&code.repo)), 40)
                    )
                }
                _ => "a new empty folder".to_owned(),
            };
            let steps: Vec<String> = if roomy {
                vec![
                    "1. Press c to copy the build prompt (recommended).".to_owned(),
                    format!("2. Open your coding agent (Claude Code, Codex, Cursor...) in {place}."),
                    "3. Paste the prompt and press Enter; it reads the final plan above and starts building.".to_owned(),
                    "4. Come back here any time: Open a saved plan or debate, then this run.".to_owned(),
                ]
            } else if compact {
                let mut v = vec![format!(
                    "1. Press c to copy.  2. Open your coding agent in {place}."
                )];
                if steps_shown >= 3 {
                    v.push(
                        "3. Paste and press Enter.  4. Come back via Open a saved plan or debate."
                            .to_owned(),
                    );
                }
                v
            } else {
                Vec::new()
            };
            let limit = if roomy { steps_shown } else { usize::MAX };
            for step in steps.iter().take(limit) {
                for (i, row) in wrap_words(step, width.saturating_sub(5))
                    .into_iter()
                    .enumerate()
                {
                    lines.push(Line::raw(format!(
                        "{}{row}",
                        if i == 0 { "  " } else { "     " }
                    )));
                }
            }
        }
        if show_options {
            blank(&mut lines, roomy);
            let options = [
                ("c", format!("{}Copy build prompt", glyph("📋"))),
                ("s", format!("{}Save prompt to file", glyph("💾"))),
                ("o", format!("{}Open folder", glyph("📂"))),
                ("r", format!("{}Read the final plan", glyph("📖"))),
                ("n", format!("{}Start fresh", glyph("🔄"))),
                ("e", format!("{}Exit", glyph("🚪"))),
            ];
            let phase = (self.clock.as_millis() / 450) % 2 == 1;
            let flashing = self
                .finale_flash
                .is_some_and(|t| self.clock.saturating_sub(t) < Duration::from_millis(400));
            for (i, (k, name)) in options.iter().enumerate() {
                let tail = if i == 0 { " (recommended)" } else { "" };
                let mark = if i == self.finale_sel { "▸" } else { " " };
                let text = plain::ellipsize(&format!("{mark} {k}  {name}{tail}"), width);
                let selected = i == self.finale_sel;
                let mut style = if selected {
                    theme.selected()
                } else if i == 0 && !reduced {
                    theme.chrome()
                } else {
                    theme.body()
                };
                if i == 0 && !reduced {
                    // The star of the screen breathes gently.
                    if phase {
                        style = style.remove_modifier(Modifier::BOLD);
                    }
                    if flashing {
                        style = theme.success().add_modifier(Modifier::REVERSED);
                    }
                }
                lines.push(Line::from(Span::styled(text, style)));
            }
            match status {
                Some(Ok(m)) => {
                    lines.push(Line::styled(plain::ellipsize(&m, width), theme.success()))
                }
                Some(Err(m)) => {
                    lines.push(Line::styled(plain::ellipsize(&m, width), theme.error()))
                }
                None => {}
            }
        }
        Paragraph::new(lines).render(body, buf);
    }

    // ---- decision panel ----

    fn open_decide(&mut self, doc: Doc) {
        // Blow it up is the recommended step after the Ultimate; the hand-off after v2.
        let sel = 0;
        self.reader = None;
        self.decide = Some(Decide { doc, sel });
        self.screen = Screen::Decide;
    }

    /// The choices of the decision panel, in order, with the index of the recommended one.
    /// The plan is already saved by then, so none of them is called "Save".
    fn decide_items(doc: Doc) -> (Vec<DecideAct>, usize) {
        if doc == Doc::V2 {
            (vec![DecideAct::Build, DecideAct::Read, DecideAct::Exit], 0)
        } else {
            (
                vec![
                    DecideAct::Blow,
                    DecideAct::Build,
                    DecideAct::Read,
                    DecideAct::Exit,
                ],
                0,
            )
        }
    }

    fn decide_path(&self, doc: Doc) -> PathBuf {
        let path = match doc {
            Doc::V2 => self.v2.as_ref().and_then(|s| s.path.clone()),
            _ => match &self.combine {
                CombineState::Done { path, .. } => Some(path.clone()),
                _ => None,
            },
        };
        handoff::absolute(&path.unwrap_or_default())
    }

    fn run_decide(&mut self, doc: Doc, act: DecideAct) {
        match act {
            DecideAct::Build => self.open_finale(doc),
            DecideAct::Blow => {
                self.decide = None;
                self.screen = Screen::Results;
                self.run_next(NextAct::Blow);
            }
            DecideAct::Read => self.open_reader(doc),
            DecideAct::Exit => self.quit = true,
        }
    }

    fn key_decide(&mut self, key: KeyEvent) {
        let Some((doc, sel)) = self.decide.as_ref().map(|d| (d.doc, d.sel)) else {
            self.screen = Screen::Results;
            return;
        };
        let (items, _) = Self::decide_items(doc);
        let n = items.len();
        let go = |app: &mut Self, i: usize| {
            if let Some(&act) = items.get(i) {
                app.run_decide(doc, act);
            }
        };
        match key.code {
            KeyCode::Esc => {
                self.decide = None;
                self.screen = Screen::Results;
            }
            KeyCode::Up | KeyCode::Left | KeyCode::Char('k') => {
                if let Some(d) = &mut self.decide {
                    d.sel = (sel + n - 1) % n;
                }
            }
            KeyCode::Down | KeyCode::Right | KeyCode::Tab | KeyCode::Char('j') => {
                if let Some(d) = &mut self.decide {
                    d.sel = (sel + 1) % n;
                }
            }
            KeyCode::Enter => go(self, sel),
            KeyCode::Char(d @ '1'..='4') => go(self, usize::from(d as u8 - b'1')),
            KeyCode::Char(c) => match c.to_ascii_lowercase() {
                'b' if doc == Doc::Ultimate => self.run_decide(doc, DecideAct::Blow),
                's' => self.run_decide(doc, DecideAct::Build),
                'a' => self.open_handoff(doc),
                'e' | 'q' => self.run_decide(doc, DecideAct::Exit),
                'r' => self.run_decide(doc, DecideAct::Read),
                _ => {}
            },
            _ => {}
        }
    }

    fn draw_decide(&mut self, area: Rect, buf: &mut Buffer) {
        let theme = self.look.theme.clone();
        let Some((doc, sel)) = self.decide.as_ref().map(|d| (d.doc, d.sel)) else {
            return;
        };
        let (items, rec) = Self::decide_items(doc);
        let plain_look = self.look.no_color;
        let v2 = doc == Doc::V2;
        let what = if v2 { "v2" } else { "The Ultimate PRD" };
        let what = &self.say(what);
        let path = display_path(&self.decide_path(doc));
        let range = if items.len() == 4 { "1-4" } else { "1-3" };
        let footer: &[(&str, &str)] = &[
            ("↑/↓", "Choose"),
            ("Enter", "Go"),
            (range, "Pick"),
            ("r", if v2 { "Read v2" } else { "Read" }),
            ("Esc", "Back"),
        ];
        let body = frame(&theme, area, buf, "Squad · What next?", footer);
        if body.height < 5 {
            return;
        }
        let width = usize::from(body.width);
        let roomy = body.height >= 15;
        let mut y = body.y;
        let put = |line: Line<'static>, y: &mut u16, buf: &mut Buffer| {
            if *y < body.bottom() {
                Paragraph::new(line).render(Rect::new(body.x, *y, body.width, 1), buf);
            }
            *y += 1;
        };
        let done = if v2 {
            format!(
                "{}The Squad Leader has ruled: v2 is ready and already saved.",
                if plain_look { "" } else { "★ " }
            )
        } else {
            self.say(&format!(
                "{}The Squad Leader has spoken: your Ultimate PRD is ready and already saved.",
                if plain_look { "" } else { "★ " }
            ))
        };
        let _ = what;
        put(
            Line::styled(plain::ellipsize(&done, width), theme.success()),
            &mut y,
            buf,
        );
        let lead = "Saved at ";
        put(
            Line::from(vec![
                Span::styled(lead, theme.quiet_chrome()),
                Span::styled(
                    plain::ellipsize_middle(&path, width.saturating_sub(lead.len()).max(8)),
                    theme.accent(),
                ),
            ]),
            &mut y,
            buf,
        );
        if v2 && self.reduced_motion() {
            for line in self.battle_recap() {
                put(
                    Line::styled(plain::ellipsize(&line, width), theme.chrome()),
                    &mut y,
                    buf,
                );
            }
        }
        if roomy {
            y += 1;
        }
        put(
            Line::styled("What do you want to do next?", theme.chrome()),
            &mut y,
            buf,
        );
        let glyph = |g: &str| {
            if plain_look {
                String::new()
            } else {
                format!("{g} ")
            }
        };
        for (i, act) in items.iter().enumerate() {
            let (name, hint) = match act {
                DecideAct::Build => (
                    format!("{}Build it with your coding agent", glyph("📋")),
                    "Opens the hand-off: a ready-to-paste prompt for Claude Code, Codex or Cursor.",
                ),
                DecideAct::Blow => (
                    format!("{}Blow it up", glyph("💥")),
                    "Attack the plan to find its defects, then write v2. Price shown first.",
                ),
                DecideAct::Read => (
                    format!(
                        "{}{}",
                        glyph("📖"),
                        if v2 { "Read v2 / findings" } else { "Read" }
                    ),
                    if v2 {
                        "Open v2; Tab walks the findings and the original."
                    } else {
                        "Open the Ultimate PRD in the reader."
                    },
                ),
                DecideAct::Exit => (
                    format!("{}Exit", glyph("🚪")),
                    "Quit now. Your plan is already saved, nothing is lost.",
                ),
            };
            let tail = if i == rec { " (recommended)" } else { "" };
            let mark = if i == sel { "▸" } else { " " };
            let head = format!("{mark} {}  {name}{tail}", i + 1);
            let style = if i == sel {
                theme.selected()
            } else {
                theme.body()
            };
            let text = plain::ellipsize(&head, width);
            put(Line::from(Span::styled(text, style)), &mut y, buf);
            if body.height >= 12 {
                put(
                    Line::styled(
                        plain::ellipsize(&self.say(&format!("      {hint}")), width),
                        theme.quiet_chrome(),
                    ),
                    &mut y,
                    buf,
                );
            }
        }
    }

    // ---- hand-off panel ----

    /// Open the panel for the plan behind `doc` (v1 or v2); does nothing when it is not saved yet.
    fn open_handoff(&mut self, doc: Doc) {
        let plan = match doc {
            Doc::Ultimate => match &self.combine {
                CombineState::Done { path, .. } => Some(path.clone()),
                _ => None,
            },
            Doc::V2 => self.v2.as_ref().and_then(|s| s.path.clone()),
            _ => None,
        };
        let Some(plan) = plan else {
            return;
        };
        // The prompt names the same file the finale shows as the final plan.
        let plan = handoff::absolute(&plan);
        let slug = self
            .folder
            .as_deref()
            .and_then(|f| f.file_name())
            .or_else(|| plan.parent().and_then(|p| p.file_name()))
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "my-project".into());
        let prompt = match (&self.code_info, self.mode.is_code()) {
            (Some(code), true) => handoff::code_prompt(self.mode, Path::new(&code.repo), &plan),
            _ => handoff::prompt(&plan, &slug),
        };
        self.handoff = Some(Handoff {
            doc,
            prompt,
            plan,
            slug,
            scroll: 0,
            status: None,
        });
        self.screen = Screen::Handoff;
    }

    fn key_handoff(&mut self, key: KeyEvent) {
        let Some(h) = &mut self.handoff else {
            self.screen = Screen::Results;
            return;
        };
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => {
                self.handoff = None;
                self.screen = self.back_screen();
            }
            KeyCode::Char('c') | KeyCode::Enter => h.status = Some(handoff::copy_now(&h.prompt)),
            KeyCode::Char('s') => {
                let suffix = if h.doc == Doc::V2 { "-v2" } else { "" };
                h.status = Some(
                    handoff::save(&h.plan, &h.slug, suffix, &h.prompt)
                        .map(|p| format!("Saved {}", p.display()))
                        .map_err(|e| format!("Could not save the prompt: {e}")),
                );
            }
            KeyCode::Char('o') => {
                let dir = h.plan.parent().map(PathBuf::from).unwrap_or_default();
                h.status = Some(handoff::open_folder(&dir));
            }
            KeyCode::Down | KeyCode::Char('j') => h.scroll += 1,
            KeyCode::Up | KeyCode::Char('k') => h.scroll = h.scroll.saturating_sub(1),
            KeyCode::PageDown => h.scroll += 5,
            KeyCode::PageUp => h.scroll = h.scroll.saturating_sub(5),
            KeyCode::Home => h.scroll = 0,
            _ => {}
        }
    }

    fn draw_handoff(&mut self, area: Rect, buf: &mut Buffer) {
        let theme = self.look.theme.clone();
        let total = self.yolo_total.map(|_| self.spent());
        let earlier = self.earlier;
        let Some(h) = &mut self.handoff else {
            return;
        };
        let version = if h.doc == Doc::V2 {
            "v2"
        } else {
            "the Ultimate PRD"
        };
        let version = &price_words::words(self.mode, version);
        let body = frame(
            &theme,
            area,
            buf,
            &format!("Squad · {}", handoff::TITLE),
            &[
                ("Enter", "Do it (copy)"),
                ("c", "Copy"),
                ("s", "Save"),
                ("o", "Open folder"),
                ("↑/↓", "Scroll"),
                ("Esc", "Back"),
            ],
        );
        if body.height < 6 {
            return;
        }
        let options: Vec<Line<'static>> = vec![
            Line::from(vec![
                Span::styled(" c ", theme.selected()),
                Span::raw(" Copy the prompt to the clipboard "),
                Span::styled("(recommended)", theme.success()),
                Span::styled(" · Enter does this", theme.quiet_chrome()),
            ]),
            Line::from(vec![
                Span::styled(" s ", theme.chrome()),
                Span::raw(format!(
                    " Save it as {}-agent-prompt next to the plan",
                    h.slug
                )),
            ]),
            Line::from(vec![
                Span::styled(" o ", theme.chrome()),
                Span::raw(" Open the folder"),
            ]),
            Line::from(vec![
                Span::styled("Esc ", theme.chrome()),
                Span::raw(" Back"),
            ]),
        ];
        let status = match &h.status {
            Some(Ok(m)) => Line::styled(m.clone(), theme.success()),
            Some(Err(m)) => Line::styled(m.clone(), theme.error()),
            None => Line::styled(
                format!(
                    "Paste this into Claude Code, Codex or any coding agent to build {version}."
                ),
                theme.quiet_chrome(),
            ),
        };
        // Options and status sit below the prompt so they are always on screen.
        let status_rows = {
            let text: String = status
                .spans
                .iter()
                .map(|s| s.content.as_ref())
                .collect::<String>();
            wrap_words(&text, usize::from(body.width).saturating_sub(2).max(1))
                .len()
                .max(1) as u16
        };
        let opt_h = (options.len() as u16 + status_rows + 2).min(body.height / 2 + 2);
        let [intro, prompt_area, opt_area] = Layout::vertical([
            Constraint::Length(2),
            Constraint::Min(3),
            Constraint::Length(opt_h),
        ])
        .areas(body);
        let saved_line = format!("Your plan is saved: {}", display_path(&h.plan));
        let mut intro_lines = vec![Line::styled(
            plain::ellipsize_middle(&saved_line, usize::from(intro.width).max(12)),
            theme.chrome(),
        )];
        if let Some(total) = total {
            intro_lines.push(Line::styled(
                if total == 0 && self.from_disk {
                    "Cost not recorded for a run opened from disk.".to_owned()
                } else {
                    if earlier > 0 {
                        format!(
                            "Spent this session {} · earlier {}",
                            fmt_spent(total.saturating_sub(earlier)),
                            fmt_spent(earlier)
                        )
                    } else {
                        format!("Total spent this run {}", fmt_spent(total))
                    }
                },
                theme.success(),
            ));
        }
        Paragraph::new(intro_lines).render(intro, buf);
        let block = theme.panel("Prompt, ready to paste");
        let inner = block.inner(prompt_area);
        block.render(prompt_area, buf);
        let rows: Vec<Line<'static>> = h.prompt.lines().map(|l| Line::raw(l.to_owned())).collect();
        let wrapped = squad_ui::markdown::wrap_lines(&rows, usize::from(inner.width).max(1));
        let max = wrapped.len().saturating_sub(usize::from(inner.height));
        h.scroll = h.scroll.min(max);
        let end = (h.scroll + usize::from(inner.height)).min(wrapped.len());
        Paragraph::new(wrapped[h.scroll..end].to_vec()).render(inner, buf);
        if max > 0 {
            let hint = format!(" {}-{} of {} ", h.scroll + 1, end, wrapped.len());
            let w = text::display_width(&hint) as u16;
            if prompt_area.width > w + 2 {
                Paragraph::new(Line::styled(hint, theme.quiet_chrome())).render(
                    Rect::new(prompt_area.right() - w - 2, prompt_area.bottom() - 1, w, 1),
                    buf,
                );
            }
        }
        let block = theme.panel_focused("Choose");
        let inner = block.inner(opt_area);
        block.render(opt_area, buf);
        let mut lines = options;
        lines.push(status);
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .render(inner, buf);
    }

    fn draw_reader(&mut self, area: Rect, buf: &mut Buffer) {
        let theme = self.look.theme.clone();
        let Some(doc) = self.reader.as_ref().map(|r| r.doc) else {
            return;
        };
        let name = match doc {
            Doc::Ultimate if self.v2.is_some() || self.findings.is_some() => {
                "Ultimate PRD (v1, the original)".to_owned()
            }
            Doc::Ultimate => "Ultimate PRD".to_owned(),
            Doc::V2 => "Ultimate PRD v2 (after Blow it up)".to_owned(),
            Doc::Findings => "Blow it up: defects and rulings".to_owned(),
            Doc::Member(tab) => format!("{} PRD", self.members[tab].member.nick),
        };
        let name = self.say(&name);
        let source = self.reader_text(doc);
        let back = self.back_screen();
        let tab_hint =
            self.blow_docs().len() > 1 && matches!(doc, Doc::V2 | Doc::Findings | Doc::Ultimate);
        let body = frame(
            &theme,
            area,
            buf,
            &format!("Squad · {name}"),
            &if tab_hint {
                vec![
                    ("↑/↓ j/k", "Scroll"),
                    ("PgUp/PgDn", "Page"),
                    ("Home/End", "Top/bottom"),
                    ("Tab", "v2 / findings / v1"),
                    ("Esc", "Back"),
                ]
            } else {
                vec![
                    ("↑/↓ j/k", "Scroll"),
                    ("PgUp/PgDn", "Page"),
                    ("Home/End", "Top/bottom"),
                    ("Esc", "Back"),
                ]
            }
            .into_iter()
            .flat_map(|hint| {
                let agent = hint.0 == "Esc" && matches!(doc, Doc::Ultimate | Doc::V2);
                agent
                    .then_some(("a", "Agent prompt"))
                    .into_iter()
                    .chain([hint])
            })
            .collect::<Vec<_>>(),
        );
        let Some(reader) = &mut self.reader else {
            return;
        };
        let width = usize::from(body.width.saturating_sub(1)).max(10);
        if reader.width != width {
            reader
                .renderer
                .update(&format!("reader-{doc:?}"), &source, true, width);
            reader.width = width;
        }
        // Two bottom rows: the position, then the labelled options.
        reader.height = usize::from(body.height.saturating_sub(2));
        reader.rows = reader.renderer.reader_row_count();
        let max = reader.rows.saturating_sub(reader.height.max(1));
        reader.scroll = reader.scroll.min(max);
        let end = (reader.scroll + reader.height).min(reader.rows);
        let text = reader
            .renderer
            .visible_rows_themed(reader.scroll..end, &theme.palette);
        let text_area = Rect::new(body.x, body.y, body.width, body.height.saturating_sub(2));
        Paragraph::new(text).render(text_area, buf);
        let percent = (reader.scroll * 100).checked_div(max).unwrap_or(100);
        let status = format!(
            "lines {}-{} of {} · {percent}%",
            reader.scroll + 1,
            end.max(reader.scroll + 1),
            reader.rows
        );
        Paragraph::new(Line::styled(status, theme.quiet_chrome())).render(
            Rect::new(body.x, body.bottom().saturating_sub(2), body.width, 1),
            buf,
        );
        // The same pattern as the other screens: one marked, recommended way out.
        let back = match back {
            Screen::Finale => "Back to your plan",
            Screen::Decide => "Back to your choices",
            _ => "Back to results",
        };
        let mut row = vec![Span::styled(
            format!("▸ Esc  {back} (recommended)"),
            theme.selected(),
        )];
        if tab_hint {
            row.push(Span::styled("  ·  Tab next document", theme.body()));
        }
        if matches!(doc, Doc::Ultimate | Doc::V2) {
            row.push(Span::styled("  ·  a agent prompt", theme.body()));
        }
        Paragraph::new(Line::from(row)).render(
            Rect::new(body.x, body.bottom().saturating_sub(1), body.width, 1),
            buf,
        );
    }
}

/// A running member after more text arrived (a repair stays a repair).
fn bump_member(state: &State, now: Duration, change: impl FnOnce(&mut Progress)) -> State {
    match state {
        State::Repairing => State::Repairing,
        State::Running { since, progress } => {
            let mut progress = *progress;
            change(&mut progress);
            State::Running {
                since: *since,
                progress,
            }
        }
        _ => {
            let mut progress = Progress::default();
            change(&mut progress);
            State::Running {
                since: now,
                progress,
            }
        }
    }
}
fn bump_combine(
    state: &CombineState,
    now: Duration,
    change: impl FnOnce(&mut Progress),
) -> CombineState {
    let (since, mut progress) = match state {
        CombineState::Running { since, progress } => (*since, *progress),
        _ => (now, Progress::default()),
    };
    change(&mut progress);
    CombineState::Running { since, progress }
}

/// Lay chips of these widths out in rows no wider than `width`: indexes per row.
fn flow(widths: &[usize], width: usize) -> Vec<Vec<usize>> {
    let mut rows: Vec<Vec<usize>> = vec![Vec::new()];
    let mut used = 0;
    for (i, w) in widths.iter().enumerate() {
        if used > 0 && used + w > width {
            rows.push(Vec::new());
            used = 0;
        }
        if let Some(row) = rows.last_mut() {
            row.push(i);
        }
        used += w;
    }
    rows
}

/// Cut a line to `width` cells with a closing ellipsis, never mid-word silently.
fn clip_line(line: Line<'static>, width: usize) -> Line<'static> {
    if line.width() <= width || width == 0 {
        return line;
    }
    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut used = 0;
    for span in line.spans {
        let w = text::display_width(&span.content);
        if used + w < width {
            used += w;
            spans.push(span);
            continue;
        }
        let kept = plain::ellipsize(&span.content, width.saturating_sub(used));
        spans.push(Span::styled(kept, span.style));
        break;
    }
    Line::from(spans)
}

/// A cost for the screen: a run opened from disk never recorded one, so say so.
/// Money actually spent, as the saved run file shows it: micros rounded half-up to four
/// decimals under a dollar (two above), so the screen and `run.json` agree. Prices that
/// are upper bounds still use `fmt_usd`, which rounds up.
pub fn fmt_spent(micros: Micros) -> String {
    if micros == 0 {
        "$0.00".to_owned()
    } else if micros < 1_000_000 {
        let tenths = ((micros + 50) / 100).max(1);
        format!("${}.{:04}", tenths / 10_000, tenths % 10_000)
    } else {
        let cents = (micros + 5_000) / 10_000;
        format!("${}.{:02}", cents / 100, cents % 100)
    }
}
fn cost_text(cost: &Cost) -> String {
    if cost.unknown && cost.micros == 0 {
        "not recorded".to_owned()
    } else {
        if cost.unknown {
            format!(
                "up to {} (cost not reported)",
                crate::money::fmt_usd(cost.micros)
            )
        } else {
            fmt_spent(cost.micros)
        }
    }
}
fn money_or_free(micros: Micros) -> String {
    if micros == 0 {
        "free".to_owned()
    } else {
        format!("up to {}", fmt_usd(micros))
    }
}
fn short(text: &str, max: usize) -> String {
    let one: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if one.chars().count() <= max {
        one
    } else {
        format!("{}…", one.chars().take(max - 1).collect::<String>())
    }
}
fn display_path(path: &std::path::Path) -> String {
    let cwd = std::env::current_dir().ok();
    cwd.and_then(|c| {
        path.strip_prefix(c)
            .ok()
            .map(|p| format!("./{}", p.display()))
    })
    .unwrap_or_else(|| path.display().to_string())
}
/// A label and a path, wrapped after a `/` so no filename is cut; continuation rows are
/// indented under the path start.
/// Terminal columns a string takes (wide characters count twice).
fn text_width(s: &str) -> usize {
    Line::raw(s.to_owned()).width()
}

fn path_lines(label: &str, path: &str, width: usize) -> Vec<Line<'static>> {
    let indent = text_width(label);
    let width = width.max(indent + 8);
    let mut parts: Vec<String> = Vec::new();
    let mut cur = String::new();
    for seg in path.split_inclusive('/') {
        cur.push_str(seg);
        if cur.ends_with('/') {
            parts.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        parts.push(cur);
    }
    let mut rows: Vec<String> = vec![String::new()];
    for part in parts {
        let row = rows.last_mut().expect("one row");
        let used = indent + text_width(row);
        if !row.is_empty() && used + text_width(&part) > width {
            rows.push(part);
        } else {
            row.push_str(&part);
        }
    }
    rows.into_iter()
        .enumerate()
        .map(|(i, row)| {
            let lead = if i == 0 {
                label.to_owned()
            } else {
                " ".repeat(indent)
            };
            Line::raw(format!("{lead}{row}"))
        })
        .collect()
}
fn fmt_elapsed(d: Duration) -> String {
    let s = d.as_secs();
    format!("{}:{:02}", s / 60, s % 60)
}
fn short_progress(p: &Progress) -> String {
    match (p.chars, p.thinking_chars) {
        (0, 0) => "waiting for the first words".to_owned(),
        (0, t) => format!("thinking, {t} characters so far"),
        (c, 0) => format!("{c} characters"),
        (c, t) => format!("{c} characters, {t} of thinking"),
    }
}
/// The progress in as few cells as it takes, for narrow headers.
fn compact_progress(p: &Progress) -> String {
    match (p.chars, p.thinking_chars) {
        (0, 0) => "waiting".to_owned(),
        (0, t) => format!("thinking {t}"),
        (c, _) => format!("{c} chars"),
    }
}
fn progress_text(p: &Progress) -> String {
    if p.chars > 0 {
        format!(
            "{} characters written (about {} words)",
            p.chars,
            p.chars / 6
        )
    } else if p.thinking_chars > 0 {
        format!(
            "thinking: {} characters of reasoning so far",
            p.thinking_chars
        )
    } else {
        "waiting for the first output; reasoning models can think for minutes first".to_owned()
    }
}

/// Break a sentence at spaces so no line is wider than `width` cells.
/// A writer skipped before any call because its model id is not in the catalogue: retrying it
/// can never work, so it is shown as skipped, not failed.
fn state_is_skipped(state: &State) -> bool {
    matches!(state, State::Failed { reason, .. }
        if reason.contains("no call was made") && reason.contains("not in OpenRouter's model list"))
}

/// Wrap a path at '/' so every segment stays readable; `first` and `rest` are the row widths.
fn wrap_path(path: &str, first: usize, rest: usize) -> Vec<String> {
    let mut rows: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut limit = first.max(1);
    let segs: Vec<&str> = path.split_inclusive('/').collect();
    for seg in segs {
        let mut seg = seg.to_owned();
        loop {
            if text::display_width(&cur) + text::display_width(&seg) <= limit {
                cur.push_str(&seg);
                break;
            }
            if !cur.is_empty() {
                rows.push(std::mem::take(&mut cur));
                limit = rest.max(1);
                continue;
            }
            // One segment longer than a row: split it by columns.
            let mut head = String::new();
            let mut tail = String::new();
            for c in seg.chars() {
                if tail.is_empty()
                    && text::display_width(&head) + text::display_width(&c.to_string()) <= limit
                {
                    head.push(c);
                } else {
                    tail.push(c);
                }
            }
            rows.push(head);
            limit = rest.max(1);
            seg = tail;
            if seg.is_empty() {
                break;
            }
        }
    }
    if !cur.is_empty() {
        rows.push(cur);
    }
    rows
}

fn wrap_words(text: &str, width: usize) -> Vec<String> {
    let mut rows: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match rows.last_mut() {
            Some(row) if text::display_width(row) + 1 + text::display_width(word) <= width => {
                row.push(' ');
                row.push_str(word);
            }
            _ => rows.push(word.to_owned()),
        }
    }
    rows
}

/// The sentence under the price screen's title: what the worst case below it counts.
fn worst_case_text(notes: &[String], short: bool) -> &'static str {
    let pack = |prefix: &str| notes.iter().any(|n| n.starts_with(prefix));
    if short {
        "Worst case at the listed prices; you are usually charged far less."
    } else if pack("Code pack:") {
        "Worst case: the whole code pack and the prompt for every call, plus every allowed output token, at the listed prices (no caching assumed). You are usually charged far less."
    } else if pack("Evidence pack:") {
        "Worst case: the whole evidence pack and the prompt for every call, plus every allowed output token, at the listed prices (no caching assumed). You are usually charged far less."
    } else {
        "Worst case: the prompt plus every allowed output token at the listed prices. You are usually charged far less."
    }
}

#[cfg(test)]
mod review_tests {
    use super::*;

    #[test]
    fn path_lines_count_wide_characters_as_two_columns() {
        let rows = path_lines("Saved in ", "/日本語日本語/日本語日本語/日本語日本語/x", 24);
        assert!(rows.len() > 1, "wide path wraps: {}", rows.len());
        for row in &rows {
            assert!(row.width() <= 24, "row too wide: {}", row.width());
        }
    }

    #[test]
    fn chips_with_wide_character_names_are_found_with_their_full_width() {
        use crate::{
            config::Member,
            files::{OutputDir, SavedFile, SavedRun},
        };
        let nicks = ["日本語", "bee🐝", "plain"];
        let members: Vec<Member> = nicks
            .iter()
            .map(|n| Member {
                nick: (*n).into(),
                model: format!("~v/{n}"),
            })
            .collect();
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let mut app = App::new(Look::plain(), members, tx);
        let file = |n: &str| SavedFile {
            text: "# P\n\nbody".into(),
            path: format!("/tmp/x/a-{n}.prd.md").into(),
        };
        app.load(&SavedRun {
            dir: OutputDir {
                path: "/tmp/x".into(),
                name: "x".into(),
            },
            idea: "idea".into(),
            plans: nicks.iter().map(|n| Some(file(n))).collect(),
            ultimate: None,
            v2: None,
            findings: None,
            idea_guessed: false,
            costs: None,
        });
        let area = Rect::new(0, 0, 120, 40);
        let mut buf = Buffer::empty(area);
        app.render(area, &mut buf);
        let at = app.fx_targets(area, &buf);
        for (i, chip) in at.chips.iter().enumerate().take(3) {
            let chip = chip.unwrap_or_else(|| panic!("chip {i} not found"));
            let name = app.tab_label(i).0;
            let name = name
                .split_once(' ')
                .map_or(name.as_str(), |(_, n)| n)
                .to_owned();
            let w = UnicodeWidthStr::width(name.as_str()) as u16;
            // The chip reaches one cell past the last cell of the name.
            let last = (chip.x..chip.right())
                .rev()
                .find(|x| buf[(*x, chip.y)].symbol() != " ")
                .unwrap();
            assert!(chip.right() > last, "{name}: {chip:?}");
            assert!(chip.width > w, "{name}: {chip:?} width {w}");
        }
    }

    #[test]
    fn an_attackers_live_line_starts_over_on_a_new_attempt() {
        use crate::config::Member;
        let members = vec![Member {
            nick: "a".into(),
            model: "~v/a".into(),
        }];
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let mut app = App::new(Look::plain(), members, tx);
        let chars = |app: &App| match &app.members[0].attack {
            Attack::Running { progress, .. } => progress.chars,
            _ => usize::MAX,
        };
        app.attack_state(0, MemberEv::Running);
        app.attack_state(0, MemberEv::Text("hello".into()));
        assert_eq!(chars(&app), 5);
        app.attack_state(0, MemberEv::Fallback("~v/b".into()));
        assert_eq!(chars(&app), 0);
        app.attack_state(0, MemberEv::Text("hi".into()));
        app.attack_state(
            0,
            MemberEv::Prompt {
                label: "x".into(),
                model: "m".into(),
                system: None,
                user: "u".into(),
            },
        );
        assert_eq!(chars(&app), 0);
    }
}

#[cfg(test)]
mod words_tests {
    use super::*;

    fn app(mode: Mode) -> App {
        let members = ["opus", "gpt"]
            .map(|n| Member {
                nick: n.into(),
                model: format!("v/{n}"),
            })
            .to_vec();
        let (tx, _) = tokio::sync::mpsc::unbounded_channel();
        let mut app = App::new(Look::plain(), members, tx);
        app.mode = mode;
        app.screen = Screen::Results;
        app
    }

    fn screen(app: &mut App, w: u16, h: u16) -> String {
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(w, h)).unwrap();
        terminal
            .draw(|f| app.render(f.area(), f.buffer_mut()))
            .unwrap();
        terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect()
    }

    /// Every screen after the price, from the first writer to the finished result.
    fn walk(mode: Mode) -> String {
        let mut app = app(mode);
        let cost = Cost::default();
        let done = || MemberEv::Done {
            text: "# A\n\nbody".into(),
            warning: Some("The model hit its output limit, so this PRD may be cut off.".into()),
            cost: Cost::default(),
        };
        let mut seen = String::new();
        let mut look = |app: &mut App| {
            for tab in 0..=app.blow_tab() {
                app.tab = tab;
                for details in [false, true] {
                    app.show_details = details;
                    seen.push_str(&screen(app, 100, 40));
                }
            }
            app.show_details = false;
        };
        look(&mut app);
        app.engine(Ev::Member(0, MemberEv::Running));
        look(&mut app);
        app.engine(Ev::Member(0, done()));
        look(&mut app);
        app.engine(Ev::Member(1, done()));
        look(&mut app);
        app.engine(Ev::Failed {
            kind: Kind::Combine,
            message: "Combine needs at least two finished PRDs.".into(),
        });
        look(&mut app);
        app.engine(Ev::Combine(CombineEv::Done {
            text: "# U\n\nbody".into(),
            warning: None,
            cost,
            path: "/tmp/x/x-ultimate.prd.md".into(),
        }));
        look(&mut app);
        for doc in [Doc::Member(0), Doc::Ultimate] {
            app.open_reader(doc);
            seen.push_str(&screen(&mut app, 100, 40));
            app.screen = Screen::Results;
            app.reader = None;
        }
        app.open_finale(Doc::Ultimate);
        app.clock += Duration::from_secs(10);
        seen.push_str(&screen(&mut app, 100, 40));
        app.open_handoff(Doc::Ultimate);
        seen.push_str(&screen(&mut app, 100, 40));
        // The narration of the fight and the cues drawn over the screen.
        app.handoff = None;
        app.with_fx(|_| {});
        app.battle.begin(Duration::ZERO);
        app.battle
            .deflected(Duration::ZERO, "quote not found in the PRD: x");
        app.battle.kept_v1(Duration::ZERO, "no v2 was written");
        seen.extend(app.battle.lines().iter().map(|l| l.text.as_str()));
        app.fx = MilestoneFx::default();
        app.with_fx(|_| {});
        app.fx.trigger(Milestone::UltimateDone);
        for at in [0, 1500] {
            app.clock = Duration::from_millis(at);
            seen.push_str(&screen(&mut app, 100, 40));
        }
        seen
    }

    #[test]
    fn review_screens_after_the_price_never_say_prd() {
        for mode in [Mode::Review, Mode::Design] {
            let text = walk(mode).replace(".prd.md", "").replace("squad-prds", "");
            let at = text.find("PRD").map(|i| {
                let from = text[..i].char_indices().rev().nth(90).map_or(0, |c| c.0);
                text[from..].chars().take(160).collect::<String>()
            });
            assert_eq!(at, None, "{mode:?}");
            assert!(!text.contains("drafted plans"), "{mode:?}");
            for want in [
                "reviews written",
                "Ultimate review written",
                "review ready",
                "writers wrote reviews",
            ] {
                assert!(text.contains(want), "{mode:?}: {want}");
            }
        }
        // Reviewers read the whole code at high effort: three runs took 3 to 7 minutes.
        assert!(walk(Mode::Review).contains("usually 3-7 min"));
        for mode in [Mode::Plan, Mode::Feature] {
            let text = walk(mode);
            assert!(text.contains("usually 1-4 min"), "{mode:?}");
            assert!(text.contains("PRDs written"), "{mode:?}");
            assert!(text.contains("Ultimate PRD written"), "{mode:?}");
        }
    }

    #[test]
    fn the_review_hand_off_and_saved_list_say_review() {
        use std::path::Path;
        let plan = Path::new("/r/squad-prds/x/x-ultimate.prd.md");
        for (mode, repo) in [
            (Mode::Review, "/r"),
            (Mode::Design, "/r"),
            (Mode::Design, "https://example.com"),
        ] {
            let text = handoff::code_prompt(mode, Path::new(repo), plan).replace(".prd.md", "");
            let text = text.replace("squad-prds", "");
            assert!(text.contains("The final review is"), "{text}");
            assert!(!text.contains("PRD"), "{text}");
        }
        assert!(handoff::code_prompt(Mode::Feature, Path::new("/r"), plan).contains("final PRD"));
    }
}

#[cfg(test)]
mod cost_text_tests {
    use super::*;

    #[test]
    fn a_bound_rounds_up_and_actual_spend_rounds_half_up() {
        let bound = Cost {
            micros: 1_201,
            unknown: true,
        };
        assert_eq!(cost_text(&bound), "up to $0.0013 (cost not reported)");
        let spent = Cost {
            micros: 1_201,
            unknown: false,
        };
        assert_eq!(cost_text(&spent), "$0.0012");
    }
}

#[cfg(test)]
mod seat_tests {
    use super::*;
    #[test]
    fn a_sat_out_attacker_is_shown_after_approval_and_on_reopen() {
        use crate::files::{OutputDir, SavedFile, SavedRun};
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let members = ["agy", "peer"]
            .map(|nick| crate::config::Member {
                nick: nick.into(),
                model: "vendor/own".into(),
            })
            .to_vec();
        let mut app = App::new(Look::plain(), members, tx);
        app.start_blow_view();
        app.screen = Screen::Results;
        app.engine(Ev::Attack(0, MemberEv::SatOut("too large".into())));
        app.engine(Ev::Attack(1, MemberEv::Running));
        assert!(matches!(app.members[0].attack, Attack::SatOut { .. }));
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 40)).unwrap();
        terminal
            .draw(|f| app.render(f.area(), f.buffer_mut()))
            .unwrap();
        let text: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(text.contains("sat out: too large"), "{text}");
        assert!(text.contains("0 of 1 "), "{text}");

        // A long reason wraps instead of being cut, in the scoreboard and on the member's tab.
        app.engine(Ev::Attack(
            0,
            MemberEv::SatOut(format!("{} LASTWORD", "too large for its seat ".repeat(6))),
        ));
        for stream in [false, true] {
            if stream {
                app.members[0]
                    .pane
                    .transcript
                    .answer("a draft the writer sent\n");
            }
            app.tab = 0;
            let mut narrow =
                ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
            narrow
                .draw(|f| app.render(f.area(), f.buffer_mut()))
                .unwrap();
            let text: String = narrow
                .backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect();
            assert!(text.contains("LASTWORD"), "{stream}: {text}");
        }

        app.load(&SavedRun {
            dir: OutputDir {
                path: "/tmp/sat-out".into(),
                name: "sat-out".into(),
            },
            idea: "idea".into(),
            plans: vec![None, None],
            ultimate: None,
            v2: None,
            findings: Some(SavedFile {
                text: format!(
                    "\n## Dropped: quote not found in the PRD\n\n### agy: sat out\n\n{} LASTWORD\n",
                    "too large for its seat ".repeat(6)
                ),
                path: "/tmp/sat-out/findings.md".into(),
            }),
            idea_guessed: false,
            costs: None,
        });
        assert!(
            matches!(&app.members[0].attack, Attack::SatOut { reason } if reason.ends_with("LASTWORD"))
        );
        assert!(matches!(app.members[1].attack, Attack::Idle));
        app.tab = 0;
        app.members[0].pane.transcript = Default::default();
        let mut reopened =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        reopened
            .draw(|f| app.render(f.area(), f.buffer_mut()))
            .unwrap();
        let text: String = reopened
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(text.contains("sat out this attack"), "{text}");
        assert!(text.contains("LASTWORD"), "{text}");
    }
    fn problem(who: &str) -> crate::engine::SeatProblem {
        crate::engine::SeatProblem {
            leader_capacity_writers: None,
            during_run: false,
            out_of_credits: false,
            proof: false,
            seat: format!("member:{who}"),
            who: who.into(),
            kind: crate::cli_seats::CliKind::Muse,
            outcome: crate::cli_seats::health::CliOutcome::Quota,
            detail: "plan quota unavailable".into(),
            candidate: None,
            openrouter_model: "vendor/own".into(),
        }
    }
    #[test]
    fn the_fallback_label_shows_only_while_the_fallback_answers() {
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let members = vec![crate::config::Member {
            nick: "grok".into(),
            model: "vendor/own".into(),
        }];
        let mut app = App::new(Look::plain(), members, tx);
        let fallback = || MemberEv::Fallback("own".into());
        let failed = || MemberEv::Failed {
            reason: "HTTP 402".into(),
            cost: Cost::default(),
        };
        let done = || MemberEv::Done {
            text: "PRD".into(),
            warning: None,
            cost: Cost::default(),
        };
        for ev in [MemberEv::Running, fallback(), done()] {
            app.engine(Ev::Member(0, ev));
        }
        assert_eq!(app.members[0].via.as_deref(), Some("own"));
        for ev in [MemberEv::Running, fallback(), failed()] {
            app.engine(Ev::Member(0, ev));
        }
        assert_eq!(app.members[0].via, None);
        // The CLI retry answers: no stale label, also after an earlier answer.
        for ev in [MemberEv::Running, fallback()] {
            app.engine(Ev::Member(0, ev));
        }
        for ev in [MemberEv::Running, done()] {
            app.engine(Ev::Member(0, ev));
        }
        assert_eq!(app.members[0].via, None);
    }
    #[test]
    fn every_seat_option_is_visible_at_80x24() {
        use crate::cli_seats::health::CliOutcome;
        for (name, outcome, proof) in [
            ("unproven", CliOutcome::Unproven, false),
            ("unconfirmed", CliOutcome::Unconfirmed, false),
            ("missing", CliOutcome::Missing, false),
            ("quota", CliOutcome::Quota, false),
            ("cap", CliOutcome::CallCap, false),
            ("api-billing", CliOutcome::ApiBilling, false),
            ("unsafe", CliOutcome::UnsafeRoot, false),
            ("logged-out", CliOutcome::LoggedOut, false),
            ("bad-flags", CliOutcome::BadFlags, false),
            ("not-admitted", CliOutcome::NotAdmitted, false),
            ("too-big", CliOutcome::TooBig, false),
            (
                "proof-failed",
                CliOutcome::Safety {
                    tool_tripwire: false,
                },
                true,
            ),
            ("proof-no-pin", CliOutcome::Unconfirmed, true),
            ("proof-logged-out", CliOutcome::LoggedOut, true),
            ("proof-cancelled", CliOutcome::Cancelled, true),
        ] {
            for before_writers in [false, true] {
                let (tx, _) = tokio::sync::mpsc::unbounded_channel();
                let mut app = App::new(Look::plain(), vec![], tx);
                let mut p = problem("writer");
                p.outcome = outcome.clone();
                p.proof = proof;
                if outcome == CliOutcome::Unconfirmed {
                    p.candidate = Some(PathBuf::from(
                        "/private/var/long folder name/another long folder name/confirmed muse binary",
                    ));
                }
                p.detail = "Detailed refusal with a long explanation. ".repeat(30);
                app.engine(Ev::SeatIssue {
                    kind: if before_writers {
                        Kind::Members
                    } else {
                        Kind::Retry(0)
                    },
                    problems: vec![p],
                });
                app.notice = Some("Notice with more information. ".repeat(30));
                let options = app.seat_options();
                let backend = ratatui::backend::TestBackend::new(80, 24);
                let mut terminal = ratatui::Terminal::new(backend).unwrap();
                terminal
                    .draw(|f| app.render(f.area(), f.buffer_mut()))
                    .unwrap();
                let buffer = terminal.backend().buffer();
                let text = (0..24)
                    .map(|y| (0..80).map(|x| buffer[(x, y)].symbol()).collect::<String>())
                    .collect::<Vec<_>>()
                    .join("\n");
                let compact = text.replace('│', "").split_whitespace().collect::<String>();
                for (i, option) in options.iter().enumerate() {
                    assert!(
                        compact.contains(&format!(
                            "{}.{}",
                            i + 1,
                            option.split_whitespace().collect::<String>()
                        )),
                        "{name}: option {option} missing\n{text}"
                    );
                }
                assert!(options[0].contains("recommended"));
                assert!(options.iter().any(|o| o.starts_with("Back")));
                if let Ok(dir) = std::env::var("SQUAD_TEST_SEAT_EVIDENCE") {
                    let dir = std::path::PathBuf::from(dir);
                    std::fs::create_dir_all(&dir).unwrap();
                    std::fs::write(
                        dir.join(format!(
                            "{name}-{}.txt",
                            if before_writers { "before" } else { "after" }
                        )),
                        &text,
                    )
                    .unwrap();
                }
                for _ in 0..50 {
                    app.key_seat(KeyEvent::new(KeyCode::PageDown, KeyModifiers::NONE));
                }
                terminal
                    .draw(|f| app.render(f.area(), f.buffer_mut()))
                    .unwrap();
                let bottom = terminal.backend().buffer();
                let bottom_text = (0..24)
                    .map(|y| (1..79).map(|x| bottom[(x, y)].symbol()).collect::<String>())
                    .collect::<Vec<_>>()
                    .join("\n");
                assert!(bottom_text.contains("Notice with more information."));
                for _ in 0..50 {
                    app.key_seat(KeyEvent::new(KeyCode::PageUp, KeyModifiers::NONE));
                }
                assert_eq!(app.seat_detail_scroll, 0);
            }
        }
    }
    #[test]
    fn proof_failure_recommends_the_prerequisite_and_dispatches_it() {
        use crate::cli_seats::health::CliOutcome;
        for outcome in [
            CliOutcome::Unconfirmed,
            CliOutcome::Missing,
            CliOutcome::LoggedOut,
            CliOutcome::AuthUnknown,
        ] {
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            let mut app = App::new(Look::plain(), vec![], tx);
            let mut p = problem("writer");
            p.proof = true;
            p.outcome = outcome.clone();
            app.engine(Ev::SeatIssue {
                kind: Kind::Members,
                problems: vec![p],
            });
            app.key_seat(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
            if matches!(outcome, CliOutcome::Missing | CliOutcome::Unconfirmed) {
                assert!(app.seat_path.is_some());
            } else {
                assert!(
                    app.notice
                        .as_ref()
                        .unwrap()
                        .contains(crate::cli_seats::CliKind::Muse.login_command())
                );
            }
            assert!(
                rx.try_recv().is_err(),
                "prerequisite must not start proof or login"
            );
        }
    }
    #[test]
    fn every_kind_outcome_recovery_option_executes_a_typed_terminal_handler() {
        use crate::engine::{RecoveryAction as A, RecoveryResolution as R};
        for cli in crate::cli_seats::CliKind::ALL {
            for outcome in crate::cli_seats::health::all_test_outcomes() {
                for (stage, writers) in [
                    (Kind::Members, None),
                    (Kind::Retry(0), None),
                    (Kind::Combine, None),
                    (Kind::Blow, None),
                    (Kind::Members, Some(2)),
                    (Kind::Members, Some(3)),
                ] {
                    for proof in [false, true] {
                        let mut p = problem("writer");
                        p.kind = cli;
                        p.leader_capacity_writers = writers;
                        p.outcome = outcome.clone();
                        p.proof = proof;
                        p.seat = if matches!(stage, Kind::Combine | Kind::Blow) {
                            "leader"
                        } else {
                            "member:writer"
                        }
                        .into();
                        p.candidate = Some("/private/test-cli".into());
                        let choices = p.stage_choices(stage, stage == Kind::Members);
                        if cli == crate::cli_seats::CliKind::Muse
                            && stage == Kind::Blow
                            && matches!(
                                outcome,
                                crate::cli_seats::health::CliOutcome::LoggedOut
                                    | crate::cli_seats::health::CliOutcome::AuthUnknown
                            )
                            && !proof
                        {
                            assert!(
                                choices
                                    .iter()
                                    .any(|o| o.label.contains("after you sign in"))
                            );
                        }
                        assert!(!choices.is_empty());
                        for choice in choices {
                            crate::engine::assert_recovery_label_action(&choice);
                            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
                            let mut app = App::new(Look::plain(), vec![], tx);
                            app.engine(Ev::SeatIssue {
                                kind: stage,
                                problems: vec![p.clone()],
                            });
                            let index = app
                                .seat_choices()
                                .iter()
                                .position(|o| o.action == choice.action)
                                .unwrap();
                            app.seat_selected = index;
                            app.key_seat(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
                            match p.resolve(stage, choice.action) {
                                R::Command(expected) => {
                                    let actual = rx.try_recv().expect("typed command must execute");
                                    assert_eq!(
                                        format!("{actual:?}"),
                                        format!("{expected:?}"),
                                        "{cli:?} {outcome:?} {:?}",
                                        choice.action
                                    );
                                    assert!(rx.try_recv().is_err());
                                }
                                R::EnterPath => assert!(app.seat_path.is_some()),
                                R::Notice(expected) => {
                                    assert_eq!(app.notice.as_deref(), Some(expected.as_str()))
                                }
                                R::Back => assert!(app.seat_issue.is_none()),
                                R::LimitPaths => assert!(app.fit.is_some()),
                            }
                            if choice.action != A::RemoveMarker {
                                assert!(
                                    !app.notice
                                        .as_deref()
                                        .unwrap_or("")
                                        .contains("remove the named file")
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn agy_recovery_choices_execute_recheck_or_show_login_guidance() {
        use crate::cli_seats::{CliKind, health::CliOutcome};
        for outcome in [
            CliOutcome::ApiBilling,
            CliOutcome::Quota,
            CliOutcome::UnsupportedAccount,
        ] {
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            let mut app = App::new(Look::plain(), vec![], tx);
            let mut p = problem("agy");
            p.kind = CliKind::Antigravity;
            p.outcome = outcome.clone();
            app.engine(Ev::SeatIssue {
                kind: Kind::Members,
                problems: vec![p],
            });
            let options = app.seat_options();
            assert!(options[0].contains("recommended"));
            assert!(options.last().unwrap().starts_with("Back"));
            assert!(app.seat_choices().iter().all(|o| !matches!(app.seat_issue.as_ref().unwrap().1.resolve(Kind::Members, o.action), crate::engine::RecoveryResolution::Notice(ref t) if t.contains("remove the named file"))));
            app.seat_selected = if outcome == CliOutcome::ApiBilling {
                0
            } else {
                1
            };
            app.key_seat(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
            if outcome == CliOutcome::UnsupportedAccount {
                assert!(app.notice.as_ref().is_some_and(|n| n.contains("agy login")));
                assert!(rx.try_recv().is_err());
            } else {
                assert!(matches!(
                    rx.try_recv().unwrap(),
                    Cmd::Seat(crate::engine::SeatCommand::Recheck {
                        kind: Kind::Members
                    })
                ));
            }
        }
    }
    #[test]
    fn new_seat_failure_preserves_active_problem_selection_and_path_entry() {
        for typing in [false, true] {
            let (tx, _) = tokio::sync::mpsc::unbounded_channel();
            let mut app = App::new(Look::plain(), vec![], tx);
            app.engine(Ev::SeatIssue {
                kind: Kind::Members,
                problems: vec![problem("first"), problem("active")],
            });
            app.key_seat(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
            app.key_seat(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
            let selection = app.seat_selected;
            if typing {
                app.seat_path = Some("/private/var/my chosen path/mus".into());
            }
            let path = app.seat_path.clone();
            app.engine(Ev::SeatIssue {
                kind: Kind::Retry(2),
                problems: vec![problem("new")],
            });
            assert_eq!(app.seat_issue.as_ref().unwrap().1.who, "active");
            assert_eq!(app.seat_selected, selection);
            assert_eq!(app.seat_path, path);
            assert_eq!(app.seat_problem_at, 1);
            assert_eq!(app.seat_problems.len(), 3);
            if typing {
                app.key_seat(KeyEvent::new(KeyCode::Char('e'), KeyModifiers::NONE));
                assert_eq!(
                    app.seat_path.as_deref(),
                    Some("/private/var/my chosen path/muse")
                );
            } else {
                app.key_seat(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
                assert_eq!(app.seat_issue.as_ref().unwrap().1.who, "new");
            }
        }
    }
    #[test]
    fn phase3_leader_options_fit_80x24_with_long_refusals() {
        use crate::cli_seats::health::CliOutcome;
        for kind in [Kind::Combine, Kind::Blow] {
            for during_run in [false, true] {
                for outcome in [
                    CliOutcome::Missing,
                    CliOutcome::LoggedOut,
                    CliOutcome::Unconfirmed,
                    CliOutcome::Unproven,
                    CliOutcome::Quota,
                    CliOutcome::CallCap,
                    CliOutcome::CallsOff,
                    CliOutcome::TooBig,
                    CliOutcome::ApiBilling,
                    CliOutcome::Safety {
                        tool_tripwire: false,
                    },
                ] {
                    let (tx, _) = tokio::sync::mpsc::unbounded_channel();
                    let mut app = App::new(Look::plain(), vec![], tx);
                    let mut p = problem("leader");
                    p.seat = "leader".into();
                    p.who = "Squad Leader".into();
                    p.during_run = during_run;
                    p.outcome = outcome.clone();
                    p.detail = "A detailed refusal that requires scrolling. ".repeat(40);
                    app.engine(Ev::SeatIssue {
                        kind,
                        problems: vec![p],
                    });
                    let options = app.seat_options();
                    assert!(options[0].contains("recommended"));
                    assert!(!options.iter().any(|s| s.starts_with("Leave")));
                    assert!(options.iter().any(|s| s == "Back"));
                    let mut terminal =
                        ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
                    terminal
                        .draw(|f| app.render(f.area(), f.buffer_mut()))
                        .unwrap();
                    let buffer = terminal.backend().buffer();
                    let text = (0..24)
                        .map(|y| (0..80).map(|x| buffer[(x, y)].symbol()).collect::<String>())
                        .collect::<Vec<_>>()
                        .join("\n");
                    let compact = text.replace('│', "").split_whitespace().collect::<String>();
                    for (i, option) in options.iter().enumerate() {
                        assert!(
                            compact.contains(&format!(
                                "{}.{}",
                                i + 1,
                                option.split_whitespace().collect::<String>()
                            )),
                            "{kind:?}/{outcome:?}: {option} missing\n{text}"
                        );
                    }
                    if let Ok(dir) = std::env::var("SQUAD_TEST_SEAT_EVIDENCE") {
                        let dir = std::path::PathBuf::from(dir);
                        std::fs::create_dir_all(&dir).unwrap();
                        std::fs::write(
                            dir.join(format!("leader-{kind:?}-{outcome:?}-{during_run}.txt")),
                            text,
                        )
                        .unwrap();
                    }
                }
            }
        }
    }
    #[test]
    fn phase3_upfront_capacity_cancel_and_minimum_roster_have_working_exits() {
        for writers in [2, 5] {
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            let mut app = App::new(Look::plain(), vec![], tx);
            let mut p = problem("leader");
            p.seat = "leader".into();
            p.outcome = crate::cli_seats::health::CliOutcome::TooBig;
            p.leader_capacity_writers = Some(writers);
            p.detail = format!(
                "Before writers: the expected combine for {writers} writers exceeds the cap. OpenRouter upper bound: $1."
            );
            app.engine(Ev::SeatIssue {
                kind: Kind::Members,
                problems: vec![p.clone()],
            });
            let options = app.seat_options();
            assert_eq!(options.len(), 3);
            assert!(options[0].contains("recommended"));
            if writers == 2 {
                assert!(options[1].starts_with("Back"));
            } else {
                assert!(options[1].contains("fewer writers"));
            }
            if writers == 2 {
                app.key_seat(KeyEvent::new(KeyCode::Char('2'), KeyModifiers::NONE));
                assert!(app.seat_issue.is_none());
                assert!(matches!(app.screen, Screen::Idea));
                assert!(rx.try_recv().is_err());
                app.engine(Ev::SeatIssue {
                    kind: Kind::Members,
                    problems: vec![p],
                });
            }
            app.key_seat(KeyEvent::new(KeyCode::Char('3'), KeyModifiers::NONE));
            assert!(matches!(rx.try_recv().unwrap(), Cmd::Cancel));
            assert!(!matches!(
                app.screen,
                Screen::SeatIssue | Screen::Pricing(_)
            ));
        }
    }
    #[test]
    fn phase3_leader_recovery_has_priced_stage_actions_and_pauses_yolo() {
        use crate::cli_seats::health::CliOutcome;
        for kind in [Kind::Combine, Kind::Blow] {
            for outcome in [CliOutcome::Quota, CliOutcome::CallsOff, CliOutcome::CallCap] {
                let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
                let mut app = App::new(Look::plain(), vec![], tx);
                let mut p = problem("leader");
                p.seat = "leader".into();
                p.during_run = true;
                p.outcome = outcome.clone();
                p.detail = "arbitrary text; the typed outcome selects the header".into();
                app.yolo_run = true;
                app.engine(Ev::SeatIssue {
                    kind,
                    problems: vec![p],
                });
                assert!(!app.yolo_run && app.yolo_paused);
                let options = app.seat_options();
                assert!(
                    options[0].contains("OpenRouter") && options[0].contains("price shown next")
                );
                assert!(!options.iter().any(|s| s.contains("Leave")));
                if outcome != CliOutcome::Quota {
                    assert_eq!(options.len(), 2);
                }
                if kind == Kind::Blow {
                    assert!(options[0].contains("attacks run again"));
                }
                app.key_seat(KeyEvent::new(KeyCode::Char('1'), KeyModifiers::NONE));
                assert!(
                    matches!(rx.try_recv().unwrap(), Cmd::Seat(crate::engine::SeatCommand::UseOpenRouter { kind: phase, seat }) if phase == kind && seat == "leader")
                );
            }
        }
        let mut preflight = problem("leader");
        preflight.seat = "leader".into();
        preflight.outcome = CliOutcome::TooBig;
        let options = preflight.stage_options(Kind::Blow, false);
        assert!(options[0].contains("includes all attacks") && !options[0].contains("run again"));
        assert_eq!(CliOutcome::CallsOff.label(), "CLI calls turned off");
        assert_eq!(CliOutcome::CallCap.label(), "daily CLI call cap reached");
    }
    #[test]
    fn plan_recovery_rows_name_paths_and_keep_back_separate() {
        use crate::cli_seats::health::CliOutcome;
        let mut p = problem("writer");
        for outcome in [CliOutcome::ApiBilling, CliOutcome::UnsafeRoot] {
            p.outcome = outcome.clone();
            let options = p.options(false);
            assert_eq!(options.len(), 3);
            assert!(!options.iter().any(|o| o.starts_with("Check again")));
            assert_eq!(options[2], "Back");
        }
        p.outcome = CliOutcome::Quota;
        let options = p.options(false);
        assert_eq!(&options[options.len() - 2..], ["Leave it failed", "Back"]);
        p.outcome = CliOutcome::CallCap;
        assert_eq!(p.options(false).len(), 2);
        p.outcome = CliOutcome::Unconfirmed;
        p.candidate = Some(PathBuf::from("/private/var/a path/muse"));
        assert!(p.options(false)[0].contains(
            "Use /private/var/a path/muse (its version is checked next) and remember it"
        ));
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut app = App::new(Look::plain(), vec![], tx);
        app.engine(Ev::SeatIssue {
            kind: Kind::Members,
            problems: vec![p],
        });
        app.key_seat(KeyEvent::new(KeyCode::Char('1'), KeyModifiers::NONE));
        assert!(
            matches!(rx.try_recv().unwrap(),Cmd::Seat(crate::engine::SeatCommand::Pin {path,..}) if path.as_path()==Path::new("/private/var/a path/muse"))
        );
    }
    #[test]
    fn pricing_cancel_targets_only_a_running_proof_and_preserves_default_decline() {
        for proving in [false, true] {
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            let mut app = App::new(Look::plain(), vec![], tx);
            app.screen = Screen::Pricing(Kind::Members);
            app.seat_proving = proving;
            app.key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
            let command = rx.try_recv().unwrap();
            assert!(if proving {
                matches!(command, Cmd::Cancel)
            } else {
                matches!(command, Cmd::Decline)
            });
        }
    }
    #[test]
    fn every_seat_problem_is_reachable_and_digits_execute_its_numbered_option() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut app = App::new(Look::plain(), vec![], tx);
        app.engine(Ev::SeatIssue {
            kind: Kind::Members,
            problems: vec![problem("one"), problem("two"), problem("three")],
        });
        assert_eq!(app.seat_problems.len(), 3);
        for expected in ["two", "three", "one"] {
            app.key_seat(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
            assert_eq!(app.seat_issue.as_ref().unwrap().1.who, expected);
        }
        app.key_seat(KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT));
        app.key_seat(KeyEvent::new(KeyCode::Char('1'), KeyModifiers::NONE));
        assert!(
            matches!(rx.try_recv().unwrap(),Cmd::Seat(crate::engine::SeatCommand::UseOpenRouter {seat,..}) if seat=="member:three")
        );
        assert!(matches!(app.screen, Screen::Pricing(Kind::Members)));
    }
    #[test]
    fn muse_proof_failures_offer_same_writer_openrouter_install_and_back() {
        for cancelled in [false, true] {
            for number in ['1', '2', '3'] {
                let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
                let mut app = App::new(Look::plain(), vec![], tx);
                let mut p = problem("writer");
                p.proof = true;
                if cancelled {
                    p.outcome = crate::cli_seats::health::CliOutcome::Cancelled;
                }
                app.engine(Ev::SeatIssue {
                    kind: Kind::Retry(2),
                    problems: vec![p],
                });
                app.key_seat(KeyEvent::new(KeyCode::Char(number), KeyModifiers::NONE));
                match number {
                    '1' => assert!(
                        matches!(rx.try_recv().unwrap(),Cmd::Seat(crate::engine::SeatCommand::UseOpenRouter {seat,..}) if seat=="member:writer")
                    ),
                    '2' => {
                        assert!(rx.try_recv().is_err());
                        assert!(app.notice.as_ref().unwrap().contains(
                            if cfg!(target_os = "linux") {
                                "Install the pinned Muse 1.5.1 (1.4.28 also accepted)"
                            } else {
                                "machine's bash/OS is not covered yet"
                            }
                        ));
                    }
                    _ => {
                        assert!(rx.try_recv().is_err());
                        assert_eq!(app.screen, app.input_screen());
                    }
                }
            }
        }
    }
    #[test]
    fn yolo_gemini_attack_requires_price_approval() {
        for kind in [Kind::Members, Kind::Blow, Kind::Combine] {
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            let mut app = App::new(Look::plain(), vec![], tx);
            app.yolo = true;
            app.yolo_run = true;
            app.engine(Ev::Quote {
                requires_price_approval: true,
                kind,
                quote: Default::default(),
                skipped: vec![],
            });
            assert_eq!(app.screen, Screen::Consent(kind));
            assert!(rx.try_recv().is_err());
        }
    }

    #[test]
    fn escape_during_planning_health_returns_back_without_paid_recovery() {
        for kind in [Kind::Members, Kind::Combine, Kind::Blow] {
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            let mut app = App::new(Look::plain(), vec![], tx);
            app.screen = Screen::Pricing(kind);
            app.key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
            assert!(matches!(rx.try_recv().unwrap(), Cmd::Decline));
            app.engine(Ev::PricingCancelled(kind));
            assert_eq!(
                app.screen,
                if kind == Kind::Members {
                    app.input_screen()
                } else {
                    Screen::Results
                }
            );
            assert!(app.seat_problems.is_empty());
        }
    }

    #[test]
    fn writer_only_attack_price_policy_and_choices_stay_visible_at_80x24() {
        for (policy, expected) in [
            (
                crate::cli_seats::GEMINI_ATTACK_POLICY,
                "Gemini stages use OpenRouter; included in this price.",
            ),
            (
                crate::cli_seats::ANTIGRAVITY_STAGE_POLICY,
                "Combine, ruling and Gemini CLI attacks use priced OpenRouter, included in this price.",
            ),
        ] {
            let (tx, _) = tokio::sync::mpsc::unbounded_channel();
            let mut app = App::new(Look::plain(), vec![], tx);
            app.engine(Ev::QuoteNote(vec![policy.into()]));
            app.engine(Ev::Quote {
                requires_price_approval: false,
                kind: Kind::Blow,
                quote: crate::money::Quote {
                    title: "Attack".into(),
                    ..Default::default()
                },
                skipped: vec![],
            });
            let mut terminal =
                ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
            terminal
                .draw(|f| app.render(f.area(), f.buffer_mut()))
                .unwrap();
            let text = terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect::<String>();
            if policy == crate::cli_seats::GEMINI_ATTACK_POLICY {
                assert!(
                    text.contains("Gemini stages use OpenRouter; included in this price."),
                    "{text}"
                );
            } else {
                assert!(
                    text.replace('│', " ")
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ")
                        .contains(expected),
                    "{text}"
                );
            }
            assert!(text.contains("[Enter] Approve priced attacks and ruling (recommended)"));
            assert!(text.contains("[Esc]   Back; nothing sent."));
        }
    }
    fn price_screen(app: &mut App, notes: &[&str], micros: u64) -> String {
        price_screen_at(app, notes, micros, (100, 40))
    }

    fn price_screen_at(app: &mut App, notes: &[&str], micros: u64, size: (u16, u16)) -> String {
        app.engine(Ev::QuoteNote(
            notes.iter().map(|n| (*n).to_owned()).collect(),
        ));
        app.engine(Ev::Quote {
            requires_price_approval: false,
            kind: Kind::Members,
            quote: crate::money::Quote {
                title: "Three PRDs written at the same time".into(),
                lines: (micros > 0)
                    .then(|| crate::money::QuoteLine {
                        label: "gpt".into(),
                        model: "m".into(),
                        micros,
                    })
                    .into_iter()
                    .collect(),
                ..Default::default()
            },
            skipped: vec![],
        });
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.0, size.1)).unwrap();
        terminal
            .draw(|f| app.render(f.area(), f.buffer_mut()))
            .unwrap();
        terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>()
            .replace('│', " ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn new_app() -> App {
        let (tx, _) = tokio::sync::mpsc::unbounded_channel();
        App::new(Look::plain(), vec![], tx)
    }

    const TYPICAL: &str = "Typical cost: about $0.00 (most runs land near this; the worst case above is the most it can cost).";

    #[test]
    fn calls_left_stays_on_a_short_price_screen() {
        const CALLS: &str = "CLI calls: about 3 for this step · 0 of 200 used today · 200 left (SQUAD_CLI_DAILY_MAX_CALLS)";
        let pack = "Code pack: 3 files, 1040 lines, about 25.7k tokens at most (the repo screen shows the likely size, which is smaller; the price uses this upper bound); read by 3 calls in this step, sent first so it can be cached.";
        let repair = "Possible plan call: a PRD missing sections is repaired on the Squad Leader's plan (claude, low effort) · $0 OpenRouter; if that fails, the priced repair on OpenRouter";
        for micros in [0, 500_000] {
            let mut app = new_app();
            app.mode = Mode::Review;
            app.code_size = (60_000, 1040);
            app.engine(Ev::Seats(crate::price_words::tests::seats("high")));
            let missed = "Not read: src/web/opts.rs (possible secret: credentials in a URL).";
            let notes = [pack, TYPICAL, CALLS, repair, missed];
            let text = price_screen_at(&mut app, &notes, micros, (80, 24));
            assert_eq!(text.matches("200 left").count(), 1, "{micros}\n{text}");
            assert_eq!(text.matches(missed).count(), 1, "{micros}\n{text}");
        }
    }

    #[test]
    fn a_free_review_price_screen_says_each_thing_once() {
        let mut app = new_app();
        app.mode = Mode::Review;
        app.plan_rooms = vec![(crate::cli_seats::CliKind::Claude, 1_000_000)];
        app.code_size = (60_000, 1040);
        app.engine(Ev::Seats(crate::price_words::tests::seats("high")));
        let text = price_screen(
            &mut app,
            &[
                "Code pack: 3 files, 1040 lines, about 25.7k tokens at most (x); read by 3 calls in this step, sent first so it can be cached.",
                TYPICAL,
            ],
            0,
        );
        let shown = crate::codeui::plan_tokens(&app.plan_rooms, app.code_size).unwrap();
        let code = format!(
            "Code read: 3 files, 1040 lines, about {} tokens.",
            codepack::fmt_tokens(shown)
        );
        for want in [
            "Three reviews written at the same time",
            "Free: $0 on OpenRouter. 3 seats on your plans; uses plan quota.",
            "On OpenRouter these seats would be about $1.07.",
            "Opus: Claude plan, claude-opus-5-6, high effort",
            "A whole review takes about 20 to 25 minutes.",
            "[Enter] Start (free) (recommended)",
            code.as_str(),
        ] {
            assert!(text.contains(want), "{want}\n{text}");
        }
        for gone in [
            "PRD",
            "Worst",
            "worst",
            "Typical cost",
            "spends plan quota",
            "saving",
            "2.1.346",
            "cached",
        ] {
            assert!(!text.contains(gone), "{gone}\n{text}");
        }
    }

    #[test]
    fn a_paid_price_screen_names_only_a_pack_it_has_and_points_below() {
        let text = price_screen(&mut new_app(), &[TYPICAL], 500_000);
        assert!(!text.contains("code pack"), "{text}");
        assert!(text.contains("the worst-case total below"), "{text}");
        assert!(!text.contains("the worst case above"), "{text}");
        assert!(
            text.contains("Worst-case total, retries included"),
            "{text}"
        );
        let text = price_screen(&mut new_app(), &["Code pack: 1 files"], 500_000);
        assert!(text.contains("the whole code pack"), "{text}");
    }

    #[test]
    fn quote_note_batches_keep_seat_and_cap_disclosures_and_are_consumed_once() {
        let (tx, _) = tokio::sync::mpsc::unbounded_channel();
        let mut app = App::new(Look::plain(), vec![], tx);
        app.engine(Ev::QuoteNote(vec!["pack/typical".into()]));
        app.engine(Ev::QuoteNote(vec!["CLI cap: 2 left".into()]));
        app.engine(Ev::Quote {
            requires_price_approval: false,
            kind: Kind::Members,
            quote: Default::default(),
            skipped: vec![],
        });
        assert_eq!(app.quote_notes, vec!["pack/typical", "CLI cap: 2 left"]);
        app.engine(Ev::QuoteNote(vec!["next quote".into()]));
        app.engine(Ev::Quote {
            requires_price_approval: false,
            kind: Kind::Members,
            quote: Default::default(),
            skipped: vec![],
        });
        assert_eq!(app.quote_notes, vec!["next quote"]);
    }
    #[test]
    fn seat_issue_pauses_yolo_and_openrouter_always_reprices() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut app = App::new(Look::plain(), vec![], tx);
        app.yolo_run = true;
        let p = crate::engine::SeatProblem {
            leader_capacity_writers: None,
            during_run: false,
            out_of_credits: false,
            proof: false,
            seat: "member:fake".into(),
            who: "fake".into(),
            kind: crate::cli_seats::CliKind::Codex,
            outcome: crate::cli_seats::health::CliOutcome::Quota,
            detail: "quota".into(),
            candidate: None,
            openrouter_model: "v/m".into(),
        };
        app.engine(Ev::SeatIssue {
            kind: Kind::Retry(0),
            problems: vec![p],
        });
        assert!(!app.yolo_run);
        assert!(app.yolo_paused);
        assert_eq!(app.seat_selected, 0);
        assert!(app.seat_options()[0].contains("recommended"));
        assert!(
            !app.seat_options()
                .iter()
                .any(|s| s.contains("Leave this seat out"))
        );
        app.seat_selected = 0;
        app.key_seat(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(matches!(
            rx.try_recv().unwrap(),
            Cmd::Seat(crate::engine::SeatCommand::UseOpenRouter {
                kind: Kind::Retry(0),
                ..
            })
        ));
        assert!(matches!(app.screen, Screen::Pricing(Kind::Retry(0))));
        assert!(rx.try_recv().is_err(), "no approval sent by YOLO");
    }
}

#[cfg(test)]
mod phase2_seat_choices {
    use super::*;
    #[test]
    fn claude_inconclusive_retry_recommends_router_for_same_seat_only() {
        use crate::{
            cli_seats::{CliKind, health::CliOutcome},
            engine::SeatProblem,
        };
        if !cfg!(target_os = "linux") {
            return;
        }
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut app = App::new(Look::plain(), vec![], tx);
        let problem = SeatProblem {
            leader_capacity_writers: None,
            during_run: false,
            out_of_credits: false,
            proof: false,
            seat: "member:claude".into(),
            who: "Claude".into(),
            kind: CliKind::Claude,
            outcome: CliOutcome::DoctorUnknown,
            detail: "inconclusive".into(),
            candidate: None,
            openrouter_model: "vendor/model".into(),
        };
        app.seat_issue = Some((Kind::Members, problem.clone()));
        assert_eq!(app.seat_options()[0], "Try again (recommended)");
        app.key_seat(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(matches!(
            rx.try_recv().unwrap(),
            Cmd::Seat(crate::engine::SeatCommand::Recheck { .. })
        ));
        app.seat_issue = Some((Kind::Members, problem.clone()));
        assert!(
            app.seat_options()[0].contains("OpenRouter")
                && app.seat_options()[0].contains("recommended")
        );
        assert!(app.seat_options().iter().any(|o| o == "Try again"));
        app.key_seat(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(matches!(
            rx.try_recv().unwrap(),
            Cmd::Seat(crate::engine::SeatCommand::UseOpenRouter { .. })
        ));
        app.seat_issue = Some((
            Kind::Members,
            SeatProblem {
                seat: "member:other".into(),
                ..problem
            },
        ));
        assert_eq!(app.seat_options()[0], "Try again (recommended)");
    }
    #[test]
    fn successful_quote_resets_inconclusive_retry_memory() {
        let (tx, _) = tokio::sync::mpsc::unbounded_channel();
        let mut app = App::new(Look::plain(), vec![], tx);
        app.inconclusive_retries
            .insert("member:claude".into(), Kind::Members);
        app.inconclusive_retries
            .insert("leader".into(), Kind::Combine);
        // Selecting Recheck removes the issue before the successful quote arrives.
        assert!(app.seat_problems.is_empty());
        app.engine(Ev::Quote {
            requires_price_approval: false,
            kind: Kind::Members,
            quote: crate::money::Quote::default(),
            skipped: vec![],
        });
        assert!(!app.inconclusive_retries.contains_key("member:claude"));
        assert!(app.inconclusive_retries.contains_key("leader"));
    }
    #[test]
    fn binary_path_tab_completion_keeps_confirmation_and_escape_explicit() {
        let t = tempfile::tempdir().unwrap();
        let path = t.path().join("muse-fixture");
        std::fs::write(&path, "synthetic").unwrap();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut app = App::new(Look::plain(), vec![], tx);
        app.seat_issue = Some((
            Kind::Members,
            crate::engine::SeatProblem {
                leader_capacity_writers: None,
                during_run: false,
                out_of_credits: false,
                proof: false,
                seat: "member:muse".into(),
                who: "muse".into(),
                kind: crate::cli_seats::CliKind::Muse,
                outcome: crate::cli_seats::health::CliOutcome::Missing,
                detail: "missing".into(),
                candidate: None,
                openrouter_model: "vendor/own".into(),
            },
        ));
        app.seat_path = Some(format!("{}/muse-f", t.path().display()));
        app.key_seat(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
        assert_eq!(app.seat_path.as_deref(), path.to_str());
        assert!(rx.try_recv().is_err());
        app.key_seat(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(
            matches!(rx.try_recv().unwrap(),Cmd::Seat(crate::engine::SeatCommand::Pin {path:p,..}) if p==path)
        );
        app.seat_path = Some("draft".into());
        app.key_seat(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        assert!(app.seat_path.is_none());
        assert!(rx.try_recv().is_err());
    }
    #[test]
    fn the_folder_screen_from_a_too_big_seat_shows_the_real_size_and_limit() {
        use crate::cli_seats::CliKind;
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let mut app = App::new(Look::plain(), vec![], tx);
        app.mode = Mode::Review;
        // About 2.27M tokens on the Claude seat.
        app.code_size = (7_945_000, 0);
        app.set_plan_rooms(vec![
            (CliKind::Antigravity, 3_000_000),
            (CliKind::Claude, 116_000),
        ]);
        app.seat_issue = Some((
            Kind::Members,
            crate::engine::SeatProblem {
                leader_capacity_writers: None,
                during_run: false,
                out_of_credits: false,
                proof: false,
                seat: "member:opus".into(),
                who: "opus".into(),
                kind: CliKind::Claude,
                outcome: crate::cli_seats::health::CliOutcome::TooBig,
                detail: "too big".into(),
                candidate: None,
                openrouter_model: "vendor/own".into(),
            },
        ));
        app.key_seat(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert_eq!(app.screen, Screen::Fit);
        app.key_fit(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        let area = Rect::new(0, 0, 100, 30);
        let mut buf = Buffer::empty(area);
        app.fit
            .as_ref()
            .unwrap()
            .draw(&app.look.theme, area, &mut buf);
        let text: String = buf.content().iter().map(|c| c.symbol()).collect();
        for expected in [
            "This code is about 2.27M tokens.",
            "The Claude seat takes up to about 116.0k per run.",
        ] {
            assert!(text.contains(expected), "{text}");
        }
        assert!(!text.contains("about 0 tokens"), "{text}");
    }

    #[test]
    fn the_folder_screen_plans_for_the_smallest_seat_too_small_for_the_code() {
        use crate::cli_seats::{CliKind, health::CliOutcome};
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let mut app = App::new(Look::plain(), vec![], tx);
        app.code_size = (600_000, 0);
        app.set_plan_rooms(vec![
            (CliKind::Antigravity, 29_000),
            (CliKind::Claude, 101_000),
        ]);
        // Gemini would refuse it too, though only Claude's refusal is on screen.
        let plan = app.plan_size(CliKind::Claude);
        assert_eq!(plan.seat, Some((CliKind::Antigravity, 29_000)));
        assert!(plan.smallest);
        assert_eq!(
            plan.code_tokens,
            crate::cli_seats::plan::code_tokens(CliKind::Antigravity, (600_000, 0))
        );
        // A seat the code fits is never named.
        app.code_size = (60_000, 0);
        let plan = app.plan_size(CliKind::Claude);
        assert_eq!(plan.seat, Some((CliKind::Claude, 101_000)));
        assert!(!plan.smallest);
        // A seat that refused counts, whatever the estimate says.
        app.seat_problems = vec![(
            Kind::Members,
            crate::engine::SeatProblem {
                leader_capacity_writers: None,
                during_run: false,
                out_of_credits: false,
                proof: false,
                seat: "member:neon".into(),
                who: "neon".into(),
                kind: CliKind::Antigravity,
                outcome: CliOutcome::TooBig,
                detail: "too big".into(),
                candidate: None,
                openrouter_model: String::new(),
            },
        )];
        assert_eq!(
            app.plan_size(CliKind::Claude).seat,
            Some((CliKind::Antigravity, 29_000))
        );
        // Unless that writer has left the run.
        app.engine(Ev::RunRooms(vec![(CliKind::Claude, 101_000)]));
        app.code_size = (600_000, 0);
        let plan = app.plan_size(CliKind::Claude);
        assert_eq!(plan.seat, Some((CliKind::Claude, 101_000)));
        assert_eq!(plan.rooms, [(CliKind::Claude, 101_000)]);
    }

    #[test]
    fn one_file_that_is_too_big_offers_other_files() {
        use crate::cli_seats::CliKind;
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let mut app = App::new(Look::plain(), vec![], tx);
        app.mode = Mode::Review;
        app.set_plan_rooms(vec![(CliKind::Antigravity, 29_000)]);
        app.engine(Ev::Pack(crate::engine::PackInfo {
            mode: Mode::Review,
            name: "demo".into(),
            repo: "demo".into(),
            files: 1,
            skipped: 0,
            lines: 3_000,
            tokens: 70_000,
            est_tokens: 50_000,
            size: (159_000, 3_000),
            only_file: Some("web/state.rs".into()),
            bytes: 140_000,
            hash: "abc".into(),
        }));
        app.engine(Ev::SeatIssue {
            kind: Kind::Members,
            problems: vec![crate::engine::SeatProblem {
                leader_capacity_writers: None,
                during_run: false,
                out_of_credits: false,
                proof: false,
                seat: "member:gemini".into(),
                who: "gemini".into(),
                kind: CliKind::Antigravity,
                outcome: crate::cli_seats::health::CliOutcome::TooBig,
                detail: "too big".into(),
                candidate: None,
                openrouter_model: "vendor/own".into(),
            }],
        });
        let screen = |app: &mut App| {
            let area = Rect::new(0, 0, 130, 30);
            let mut buf = Buffer::empty(area);
            app.render(area, &mut buf);
            buf.content().iter().map(|c| c.symbol()).collect::<String>()
        };
        assert_eq!(
            app.seat_options()[0],
            "Choose other files (type-ahead) (recommended)"
        );
        let text = screen(&mut app);
        let said = "web/state.rs is one file, too big for your plans by itself. Choose other files";
        assert!(
            text.contains(&format!("{said}, or use the paid model.")),
            "{text}"
        );
        // A smaller seat that no longer writes says nothing about the one that refused.
        app.set_plan_rooms(vec![
            (CliKind::Antigravity, 29_000),
            (CliKind::Claude, 101_000),
        ]);
        let mut other = app.seat_issue.clone().unwrap().1;
        other.kind = CliKind::Claude;
        app.seat_issue = Some((Kind::Members, other.clone()));
        assert!(!screen(&mut app).contains("is one file"));
        other.kind = CliKind::Antigravity;
        app.seat_issue = Some((Kind::Members, other));
        app.set_plan_rooms(vec![(CliKind::Antigravity, 29_000)]);
        // The Squad Leader has no such choice, so no such line.
        let mut leader = app.seat_issue.clone().unwrap().1;
        leader.seat = "leader".into();
        app.seat_issue = Some((Kind::Combine, leader));
        assert!(!screen(&mut app).contains("is one file"));
        let mut writer = app.seat_issue.clone().unwrap().1;
        writer.seat = "member:gemini".into();
        app.seat_issue = Some((Kind::Members, writer));
        // No paid model can take it, so none is mentioned.
        app.seat_issue.as_mut().unwrap().1.openrouter_model.clear();
        let text = screen(&mut app);
        assert!(text.contains(&format!("{said}.")), "{text}");
    }

    #[tokio::test]
    async fn text_pasted_into_either_folder_picker_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("big.rs"), "let value = 1;\n".repeat(200)).unwrap();
        let mut view = crate::codeui::RepoView::open(Mode::Review, dir.path())
            .with_rooms(vec![(crate::cli_seats::CliKind::Antigravity, 500)]);
        while view.is_scanning() {
            view.poll();
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
        let mut app = App::new(
            Look::plain(),
            vec![],
            tokio::sync::mpsc::unbounded_channel().0,
        );
        app.repo = Some(view);
        app.screen = Screen::Repo;
        let shown = |app: &mut App| {
            let area = Rect::new(0, 0, 120, 40);
            let mut buf = Buffer::empty(area);
            app.render(area, &mut buf);
            buf.content().iter().map(|c| c.symbol()).collect::<String>()
        };
        let enter = || Msg::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        // The first row opens the picker.
        app.update(enter());
        app.update(Msg::Paste("src/pasted\n.rs".into()));
        let text = shown(&mut app);
        assert!(text.contains("src/pasted.rs"), "{text}");

        app.fit = Some(crate::codeui::FitView::new(
            crate::engine::FitReport {
                kind: Kind::Members,
                too_small: vec![],
                needed: 0,
                pack_tokens: 0,
                swap_to: vec![],
                can_trim: true,
                has_tests: false,
                tests_cut: 0,
            },
            Some(dir.path()),
        ));
        app.screen = Screen::Fit;
        app.update(enter());
        assert!(shown(&mut app).contains("big.rs"));
        app.update(Msg::Paste("zz-pasted\t".into()));
        // The paste also refreshes the matches under the box.
        let text = shown(&mut app);
        assert!(text.contains("zz-pasted"), "{text}");
        assert!(!text.contains("big.rs "), "{text}");
    }

    fn refusal(who: &str, kind: crate::cli_seats::CliKind) -> crate::engine::SeatProblem {
        crate::engine::SeatProblem {
            leader_capacity_writers: None,
            during_run: false,
            out_of_credits: false,
            proof: false,
            seat: format!("member:{who}"),
            who: who.into(),
            kind,
            outcome: crate::cli_seats::health::CliOutcome::TooBig,
            detail: "The code is about 120.4k tokens. This plan takes about 101.0k per run.".into(),
            candidate: None,
            openrouter_model: "vendor/own".into(),
        }
    }

    fn drawn(app: &mut App) -> String {
        let area = Rect::new(0, 0, 100, 30);
        let mut buf = Buffer::empty(area);
        app.render(area, &mut buf);
        let rows = buf.content().chunks(100);
        rows.map(|r| r.iter().map(|c| c.symbol()).collect::<String>() + "\n")
            .collect()
    }

    #[test]
    fn a_size_refusal_is_said_in_plain_words_and_starts_with_the_smallest() {
        use crate::cli_seats::CliKind;
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let mut app = App::new(Look::plain(), vec![], tx);
        app.mode = Mode::Review;
        app.engine(Ev::RunRooms(vec![
            (CliKind::Antigravity, 29_000),
            (CliKind::Claude, 101_000),
        ]));
        app.engine(Ev::SeatIssue {
            kind: Kind::Members,
            problems: vec![
                refusal("opus", CliKind::Claude),
                refusal("gemini", CliKind::Antigravity),
            ],
        });
        let text = drawn(&mut app);
        assert!(
            text.contains("The code is too big for your plans"),
            "{text}"
        );
        assert!(text.contains("Seat 1 of 2"), "{text}");
        assert!(text.contains("Gemini: Gemini plan"), "{text}");
        assert!(!text.contains("CLI limits"), "{text}");
        app.key_seat(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
        let text = drawn(&mut app);
        assert!(text.contains("Opus: Claude plan"), "{text}");
    }

    #[test]
    fn a_refused_folders_choice_is_in_the_box_again() {
        use crate::cli_seats::CliKind;
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let mut app = App::new(Look::plain(), vec![], tx);
        app.mode = Mode::Review;
        let report = crate::engine::FitReport {
            kind: Kind::Members,
            too_small: vec![],
            needed: 0,
            pack_tokens: 0,
            swap_to: vec![],
            can_trim: true,
            has_tests: false,
            tests_cut: 0,
        };
        app.fit = Some(FitView::new(report, None));
        app.screen = Screen::Fit;
        let enter = || KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
        app.key_fit(enter());
        app.fit.as_mut().unwrap().paste("src/web/");
        app.key_fit(enter());
        app.engine(Ev::SeatIssue {
            kind: Kind::Members,
            problems: vec![refusal("opus", CliKind::Claude)],
        });
        app.key_seat(enter());
        let text = drawn(&mut app);
        assert!(text.contains("src/web/"), "{text}");
    }

    #[tokio::test]
    async fn the_folder_screen_says_when_one_chosen_file_is_too_big() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("big.rs"), "let value = 1;\n".repeat(200)).unwrap();
        let mut view = crate::codeui::RepoView::open(Mode::Review, dir.path())
            .with_rooms(vec![(crate::cli_seats::CliKind::Antigravity, 500)]);
        while view.is_scanning() {
            view.poll();
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
        assert_eq!(view.recommended_label(), "Choose other files (recommended)");
        let mut app = App::new(
            Look::plain(),
            vec![],
            tokio::sync::mpsc::unbounded_channel().0,
        );
        app.repo = Some(view);
        app.screen = Screen::Repo;
        let area = Rect::new(0, 0, 200, 40);
        let mut buf = Buffer::empty(area);
        app.render(area, &mut buf);
        let text: String = buf.content().iter().map(|c| c.symbol()).collect();
        assert!(text.contains("big.rs alone is about"), "{text}");
        assert!(
            text.contains("a paid model is offered if it fits"),
            "{text}"
        );
    }

    fn repo_screen(app: &mut App) -> String {
        for _ in 0..500 {
            app.update(Msg::Tick);
            if !app.repo.as_ref().is_some_and(RepoView::is_scanning) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let area = Rect::new(0, 0, 120, 30);
        let mut buf = Buffer::empty(area);
        app.render(area, &mut buf);
        buf.content().iter().map(|c| c.symbol()).collect()
    }

    #[test]
    fn a_repo_too_big_for_the_plans_recommends_choosing_folders() {
        use crate::cli_seats::CliKind;
        let t = tempfile::tempdir().unwrap();
        for folder in ["big", "small"] {
            std::fs::create_dir(t.path().join(folder)).unwrap();
        }
        std::fs::write(t.path().join("big/a.rs"), "fn a() {}\n".repeat(400)).unwrap();
        for n in 0..5 {
            std::fs::write(t.path().join(format!("small/{n}.rs")), "fn b() {}\n").unwrap();
        }
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut app = App::new(Look::plain(), vec![], tx);
        app.set_base(t.path().to_owned());
        app.set_plan_rooms(vec![(CliKind::Claude, 700)]);
        app.open_repo(Mode::Review);
        let screen = repo_screen(&mut app);
        assert!(
            screen.contains("Choose folders or files (recommended)"),
            "{screen}"
        );
        assert!(
            screen.contains("up to about 700 per run (Claude"),
            "{screen}"
        );
        assert!(!screen.contains("Read this repo (recommended)"), "{screen}");
        // One number for one thing: the one compared with the limit.
        assert_eq!(screen.matches(" tokens").count(), 1, "{screen}");

        let key =
            |app: &mut App, code| app.update(Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)));
        key(&mut app, KeyCode::Enter);
        for c in "small/".chars() {
            key(&mut app, KeyCode::Char(c));
        }
        key(&mut app, KeyCode::Enter);
        let screen = repo_screen(&mut app);
        assert!(screen.contains("Only         small/"), "{screen}");
        assert!(!screen.contains("Too big"), "{screen}");
        let size = codepack::build(
            t.path(),
            &codepack::PackOptions {
                only: vec!["small/".into()],
                ..Default::default()
            },
        )
        .unwrap()
        .text_size();
        let counted = crate::codeui::plan_tokens(&[(CliKind::Claude, 700)], size).unwrap();
        let shown = format!("lines, about {} tokens", codepack::fmt_tokens(counted));
        assert!(screen.contains(&shown), "{shown}\n{screen}");
        assert!(rx.try_recv().is_err(), "choosing folders sends nothing");
        key(&mut app, KeyCode::Enter);
        assert!(
            matches!(rx.try_recv().unwrap(), Cmd::SubmitCode(job) if job.opts.only == ["small/"])
        );
        assert_eq!(app.code_only, ["small/"]);
    }

    #[test]
    fn a_finished_or_new_pricing_forgets_the_seat_it_waited_for() {
        use crate::cli_seats::CliKind;
        let mut app = App::new(
            Look::plain(),
            vec![],
            tokio::sync::mpsc::unbounded_channel().0,
        );
        let ends = [
            Ev::PricingCancelled(Kind::Members),
            Ev::SeatIssue {
                kind: Kind::Members,
                problems: vec![],
            },
            Ev::Quote {
                kind: Kind::Members,
                quote: crate::money::Quote {
                    title: String::new(),
                    lines: vec![],
                    contingent: vec![],
                    extra: None,
                },
                skipped: vec![],
                requires_price_approval: true,
            },
            Ev::Failed {
                kind: Kind::Members,
                message: "no".into(),
            },
        ];
        for end in ends {
            app.engine(Ev::SeatBusy(Some(CliKind::Codex)));
            app.engine(end);
            assert!(app.seat_busy.is_none());
        }
        // The fit question ends a price check too.
        app.engine(Ev::SeatBusy(Some(CliKind::Codex)));
        app.engine(Ev::Fit(crate::engine::FitReport {
            kind: Kind::Members,
            too_small: vec![],
            needed: 0,
            pack_tokens: 0,
            swap_to: vec![],
            can_trim: true,
            has_tests: false,
            tests_cut: 0,
        }));
        assert!(app.seat_busy.is_none());
        // A recovery choice that prices again opens a clean screen.
        app.engine(Ev::SeatIssue {
            kind: Kind::Members,
            problems: vec![crate::engine::SeatProblem {
                leader_capacity_writers: None,
                during_run: false,
                out_of_credits: false,
                proof: false,
                seat: "member:gemini".into(),
                who: "gemini".into(),
                kind: CliKind::Antigravity,
                outcome: crate::cli_seats::health::CliOutcome::ApiBilling,
                detail: "billing".into(),
                candidate: None,
                openrouter_model: "vendor/own".into(),
            }],
        });
        app.seat_busy = Some((CliKind::Codex, app.clock));
        app.key_seat(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert_eq!(app.screen, Screen::Pricing(Kind::Members));
        assert!(app.seat_busy.is_none());
    }

    #[test]
    fn code_size_choices_include_both_trims_and_path_choice_opens_typeahead() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut app = App::new(Look::plain(), vec![], tx);
        app.mode = Mode::Review;
        app.seat_issue = Some((
            Kind::Members,
            crate::engine::SeatProblem {
                leader_capacity_writers: None,
                during_run: false,
                out_of_credits: false,
                proof: false,
                seat: "member:muse".into(),
                who: "muse".into(),
                kind: crate::cli_seats::CliKind::Muse,
                outcome: crate::cli_seats::health::CliOutcome::TooBig,
                detail: "too big".into(),
                candidate: None,
                openrouter_model: "vendor/own".into(),
            },
        ));
        let offers_tests = |app: &App| {
            app.seat_options()
                .iter()
                .any(|o| o.starts_with("Leave out"))
        };
        // Offered only once the engine says it would get the code through.
        assert!(!offers_tests(&app));
        app.engine(Ev::LeaveTestsOut(false));
        assert!(!offers_tests(&app));
        app.engine(Ev::LeaveTestsOut(true));
        let options = app.seat_options();
        assert_eq!(
            options,
            [
                "Limit to some folders or files (type-ahead) (recommended)",
                "Leave out the tests and price again",
                "Use this seat's OpenRouter model (price shown next)",
                "Back",
            ]
        );
        // With no paid model that can take the code, none is offered.
        app.seat_issue.as_mut().unwrap().1.openrouter_model.clear();
        assert!(app.seat_options().iter().all(|o| !o.contains("OpenRouter")));
        app.seat_selected = options
            .iter()
            .position(|o| o.starts_with("Limit to some folders"))
            .unwrap();
        app.key_seat(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert_eq!(app.screen, Screen::Fit);
        assert!(rx.try_recv().is_err());
    }
}

/// Cutting the code is free, so those choices lead and Back closes the list.
fn trim_first(options: &mut Vec<crate::engine::RecoveryOption>, limit: &str, no_tests: bool) {
    use crate::engine::{RecoveryAction, RecoveryOption};
    options.retain(|o| o.action != RecoveryAction::Back);
    for option in options.iter_mut() {
        option.recommended = false;
    }
    options.insert(
        0,
        RecoveryOption::suggested(limit, RecoveryAction::LimitPaths),
    );
    if no_tests {
        options.insert(
            1,
            RecoveryOption::new(
                "Leave out the tests and price again",
                RecoveryAction::NoTests,
            ),
        );
    }
    options.push(RecoveryOption::new("Back", RecoveryAction::Back));
}

/// Paths are suggestions only. SeatPin applies the full trust rules before execution.
fn seat_path_completions(input: &str) -> Vec<String> {
    let (dir, prefix) = input.rsplit_once('/').map_or((".", input), |(d, p)| {
        (if d.is_empty() { "/" } else { d }, p)
    });
    let mut found: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with(prefix))
        .map(|e| {
            format!(
                "{}{}",
                e.path().display(),
                if e.path().is_dir() { "/" } else { "" }
            )
        })
        .collect();
    found.sort();
    found.truncate(20);
    found
}

#[cfg(test)]
mod seats_keyboard_regression {
    use super::*;
    #[test]
    fn seats_screen_routes_paste_enter_and_escape_to_typed_commands() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut app = App::new(Look::plain(), vec![], tx);
        let mut view = crate::cli_seats::walkthrough::View::unavailable("test");
        view.input = Some("Type a model".into());
        app.update(Msg::Engine(Ev::SeatsConfig(Some(view))));
        assert_eq!(app.screen, Screen::Seats);
        app.update(Msg::Paste("example-model".into()));
        app.key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        assert!(matches!(
            rx.try_recv().unwrap(),
            Cmd::SeatsConfigure(crate::cli_seats::walkthrough::Action::Back)
        ));
        app.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(
            matches!(rx.try_recv().unwrap(),Cmd::SeatsConfigure(crate::cli_seats::walkthrough::Action::Input(v)) if v=="example-model")
        );
        app.update(Msg::Engine(Ev::SeatsConfig(None)));
        assert_eq!(app.screen, Screen::Menu);
    }
}
