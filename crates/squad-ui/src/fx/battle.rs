//! The Blow it up battle: a live action log, a director's camera and background fire.
//!
//! Everything here is driven by real events the app feeds in (an attack was sent, text arrived,
//! a strike landed with N defects, a member failed, the ruling arrived). Nothing is invented:
//! verbs vary, numbers never do. Verb choice is a pure function of the nick and the event
//! number, so tests are deterministic. Effects are pure functions of the app clock.
//!
//! Reduced motion (`SQUAD_FX=off`/`lite`) and mono keep the log and the camera following the
//! action, but draw no flashes, no fire and no rotation timer.
use std::{collections::VecDeque, time::Duration};

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
};

use super::milestone::{Motion, Targets};

/// How a log line is coloured; the app maps each to a theme role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// Calm narration: aiming, streaming beats, deflected findings.
    Quiet,
    /// A strike landed, or the scene changes.
    Hit,
    /// A miss, a failure.
    Miss,
    /// Good news: the tally, v2.
    Win,
    /// The leader's scene.
    Bench,
}

/// One line of the battle log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogLine {
    pub glyph: &'static str,
    /// What mono or no-colour terminals show in place of the glyph.
    pub ascii: &'static str,
    pub text: String,
    pub tone: Tone,
    pub at: Duration,
}
impl LogLine {
    /// The line with its emoji.
    pub fn full(&self) -> String {
        format!("{} {}", self.glyph, self.text)
    }
    /// The line with plain ASCII in place of the emoji.
    pub fn plain(&self) -> String {
        format!("{} {}", self.ascii, self.text)
    }
}

type Template = (&'static str, &'static str, &'static str);

/// "{n}" is the attacker, "{h}" the hit count phrase.
const AIM: [Template; 6] = [
    ("🎯", ">", "{n} takes aim at the plan…"),
    ("🔭", ">", "{n} lines up a shot…"),
    ("🧭", ">", "{n} circles the plan…"),
    ("🥊", ">", "{n} steps into the ring…"),
    ("🪖", ">", "{n} loads up…"),
    ("🥷", ">", "{n} sneaks in close…"),
];
const STRIKE: [Template; 12] = [
    ("🔥", "!", "{n} FIRES! {h}"),
    ("🎯", "!", "{n} shoots: {h}"),
    ("👊", "!", "Uppercut by {n}! {h}"),
    ("💣", "!", "{n} drops a bomb: {h}"),
    ("🥋", "!", "{n} lands a flying kick: {h}"),
    ("⚡", "!", "{n} zaps the plan: {h}"),
    ("🔨", "!", "{n} slams the hammer: {h}"),
    ("🏹", "!", "{n} looses an arrow: {h}"),
    ("🌀", "!", "{n} spins a roundhouse: {h}"),
    ("🚀", "!", "{n} launches a missile: {h}"),
    ("🔪", "!", "{n} slashes through: {h}"),
    ("🧨", "!", "{n} lights the fuse: {h}"),
];
const WHIFF: [Template; 3] = [
    ("🫥", "~", "{n} whiffs: 0 hits"),
    ("💨", "~", "{n} swings at air: 0 hits"),
    ("🙈", "~", "{n} finds nothing to hit: 0 hits"),
];
/// What an attacker is doing while its answer streams (the live line, one per attacker).
const DRAFT_VERBS: [&str; 4] = [
    "drafting its strike",
    "winding up",
    "charging a combo",
    "lining up the next blow",
];
const THINK_VERBS: [&str; 3] = [
    "studying the weak spots",
    "sizing up the plan",
    "hunting for cracks",
];
/// The key of the leader's live line.
const RULING_KEY: usize = usize::MAX;

/// A stable pick: the same nick and event number always give the same answer.
pub fn pick(nick: &str, event: usize, len: usize) -> usize {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in nick.bytes().chain(event.to_le_bytes()) {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    (mix(h) % len.max(1) as u64) as usize
}
fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// The verb pools, for tests.
pub fn strike_pool() -> usize {
    STRIKE.len()
}

/// "2.1k chars", "850 chars".
pub fn chars_phrase(n: usize) -> String {
    if n >= 1000 {
        format!("{}.{}k chars", n / 1000, (n % 1000) / 100)
    } else {
        format!("{n} chars")
    }
}
/// "1 hit", "8 hits".
pub fn hits_phrase(n: usize) -> String {
    if n == 1 {
        "1 hit".to_owned()
    } else {
        format!("{n} hits")
    }
}

/// A member's nick as shown: first letter upper case.
pub fn display_nick(nick: &str) -> String {
    let mut chars = nick.trim().chars();
    match chars.next() {
        Some(c) => c.to_uppercase().chain(chars).collect(),
        None => "Someone".to_owned(),
    }
}

/// A friendly name for the leader or any model id: "anthropic/claude-opus-5-5" is "Opus".
pub fn model_name(model: &str) -> String {
    let lower = model.to_lowercase();
    for (key, name) in [
        ("opus", "Opus"),
        ("sonnet", "Sonnet"),
        ("haiku", "Haiku"),
        ("gemini", "Gemini"),
        ("gpt", "GPT"),
        ("grok", "Grok"),
        ("kimi", "Kimi"),
        ("deepseek", "DeepSeek"),
        ("qwen", "Qwen"),
        ("llama", "Llama"),
        ("mistral", "Mistral"),
        ("fable", "Fable"),
        ("claude", "Claude"),
    ] {
        if lower.contains(key) {
            return name.to_owned();
        }
    }
    "The Squad Leader".to_owned()
}

/// What the ruling table says, counted from its rows. Every finding is in exactly one state, so
/// `accepted + rejected + merged + other == found()`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub accepted: usize,
    /// Rejected for a reason other than being a duplicate.
    pub rejected: usize,
    /// Duplicates folded into another finding (a merge verdict, or a rejection that says dup).
    pub merged: usize,
    /// Any other verdict (deferred, partly accepted, unreadable).
    pub other: usize,
}
impl Tally {
    /// Every finding the table ruled on.
    pub fn found(&self) -> usize {
        self.accepted + self.rejected + self.merged + self.other
    }
}

/// Count the verdict of every finding in the leader's ruling table; header and separator rows
/// are not findings. Each distinct attack ID counts once, however many rows name it (a row
/// "B-D1 + C-D1" and a later row "C-D1 | MERGE into B-D1" are one C-D1). When rows disagree on
/// an ID the strongest verdict wins: ACCEPT > MERGE > REJECT > anything else. An ACCEPT whose
/// reason starts "Merged with" or "Merged into" is a merge.
pub fn tally_rulings(rulings: &str) -> Tally {
    // 3 accepted, 2 merged, 1 rejected, 0 other.
    let mut ids: Vec<(String, u8)> = Vec::new();
    let mut put = |id: String, rank: u8| match ids.iter_mut().find(|(k, _)| *k == id) {
        Some((_, r)) => *r = (*r).max(rank),
        None => ids.push((id, rank)),
    };
    for (row_no, row) in rulings
        .lines()
        .filter(|l| l.trim_start().starts_with('|'))
        .enumerate()
    {
        let cells: Vec<&str> = row
            .trim()
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        if cells.len() < 2 || cells.iter().all(|c| c.chars().all(|ch| "-: ".contains(ch))) {
            continue;
        }
        let verdict = cells[1].to_uppercase();
        if matches!(
            verdict.as_str(),
            "VERDICT" | "DECISION" | "RULING" | "STATUS"
        ) {
            continue;
        }
        let dup = |s: &str| {
            let words: Vec<&str> = s
                .split(|c: char| !c.is_alphanumeric())
                .filter(|w| !w.is_empty())
                .collect();
            words.iter().enumerate().any(|(i, w)| {
                matches!(
                    *w,
                    "DUP" | "DUPS" | "DUPLICATE" | "DUPLICATES" | "MERGE" | "MERGED"
                ) && !(i >= 1 && matches!(words[i - 1], "NOT" | "NO" | "NON"))
                    && !(i >= 2 && words[i - 2] == "NOT")
            })
        };
        let rest = cells[2..].join(" ").to_uppercase();
        // Leaders have written ACCEPT on a duplicate, saying so first. One that says it later
        // in the reason is the finding that was kept.
        let reason = rest.trim_start_matches(['*', '_', ' ']);
        let into = reason.strip_prefix("MERGED INTO ");
        let folded = into.is_some() || reason.starts_with("MERGED WITH");
        // "B-D3, C-D1" is two findings in one row.
        let mut row_ids: Vec<String> = cells[0]
            .split([',', '/', '&', ';', '+'])
            .map(|id| id.trim().to_uppercase())
            .filter(|id| !id.is_empty())
            .collect();
        if row_ids.is_empty() {
            // No readable ID: the row still counts once, as its own finding.
            row_ids.push(format!("#row{row_no}"));
        }
        // Folded into a finding of another row, or into the first of this one.
        let elsewhere = into.is_some_and(|rest| {
            let target = rest.split_whitespace().next().unwrap_or_default();
            let target = target.trim_matches(|c: char| !c.is_alphanumeric());
            target.contains(|c: char| c.is_ascii_digit()) && !row_ids.iter().any(|id| id == target)
        });
        let gone = folded && (row_ids.len() == 1 || elsewhere);
        for (i, id) in row_ids.into_iter().enumerate() {
            let rank = if verdict.contains("ACCEPT") {
                // "ACCEPT (merged)" on "B-D1 + C-D1": the first stands, the rest folded into it.
                let merged = if i == 0 {
                    gone
                } else {
                    folded || dup(&verdict)
                };
                if merged { 2 } else { 3 }
            } else if dup(&verdict) || (verdict.contains("REJECT") && dup(&rest)) {
                2
            } else if verdict.contains("REJECT") {
                1
            } else {
                0
            };
            put(id, rank);
        }
    }
    let mut t = Tally::default();
    for (_, rank) in ids {
        match rank {
            3 => t.accepted += 1,
            2 => t.merged += 1,
            1 => t.rejected += 1,
            _ => t.other += 1,
        }
    }
    t
}

/// A shot at the camera: why it cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
    /// An attacker's call went out.
    Start,
    /// Text began to stream, or the rotation moved on.
    Stream,
    /// A strike landed.
    Strike,
    /// An attacker failed.
    Miss,
    /// A fallback model stepped in.
    Fallback,
    /// The leader took the bench.
    Bench,
    /// Blow it up began: the opening blast.
    Blast,
    /// v2 landed: the knockout.
    Victory,
}
impl Cut {
    /// How long the camera holds the shot.
    pub fn hold(self) -> Duration {
        Duration::from_millis(match self {
            Self::Stream => 2000,
            Self::Start => 2500,
            Self::Miss | Self::Fallback => 3000,
            Self::Strike => 4000,
            Self::Bench => 3_600_000,
            Self::Blast | Self::Victory => 1000,
        })
    }
    /// How long the cut itself flashes.
    pub fn flash(self) -> Duration {
        Duration::from_millis(match self {
            Self::Strike => 800,
            Self::Miss | Self::Fallback => 600,
            Self::Bench => 500,
            Self::Blast => 900,
            Self::Victory => 1000,
            Self::Start | Self::Stream => 300,
        })
    }
    fn bigger(self) -> bool {
        matches!(self, Self::Strike | Self::Miss | Self::Fallback)
    }
}

/// One flash on screen: an impact or a camera cut, on one tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Flash {
    /// The tab index: a member, or the Blow it up tab for the leader.
    pub subject: usize,
    pub at: Duration,
    pub kind: Cut,
}

/// The director: cuts to whoever acts, holds the shot, rotates among the active attackers.
#[derive(Clone, Debug)]
pub struct Camera {
    pub auto: bool,
    on: Option<usize>,
    until: Duration,
    queue: VecDeque<(usize, Cut)>,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            auto: true,
            on: None,
            until: Duration::ZERO,
            queue: VecDeque::new(),
        }
    }
}

/// Everything the battle remembers.
#[derive(Clone, Debug, Default)]
pub struct Battle {
    /// A code or design review: the narration says "review" where it would say "PRD".
    pub reviews: bool,
    log: Vec<LogLine>,
    pub camera: Camera,
    flashes: Vec<Flash>,
    /// Whether this run may rotate, flash and burn: set from the motion level before each call.
    pub full: bool,
    /// Event number per attacker, so verbs change over a run.
    events: Vec<usize>,
    /// Whether each attacker has streamed anything yet (the first stream cuts the camera).
    beats: Vec<usize>,
    /// One live progress line per attacker (and the leader), updated in place: `(key, text)`.
    live: Vec<(usize, String)>,
    pub strikes: usize,
    pub misses: usize,
    pub hits: usize,
    /// Findings whose quote check threw them away.
    pub deflects: usize,
    pub leader: Option<String>,
    all_in_done: bool,
    bench_line: Option<usize>,
    /// Real defect count per attacker, once its strike landed.
    pub hits_by: Vec<Option<usize>>,
    victory_at: Option<Duration>,
    last_strike: Option<Duration>,
    /// The clock when the whole battle ended, for the short lingering view.
    pub ended: Option<Duration>,
}

/// How long the fireworks run.
pub const VICTORY: Duration = Duration::from_millis(3200);
const LOG_CAP: usize = 200;

impl Battle {
    /// Forget the last fight and start a new one.
    pub fn reset(&mut self) {
        *self = Self {
            reviews: self.reviews,
            ..Self::default()
        };
    }

    /// What this run calls the document.
    fn doc(&self) -> &'static str {
        if self.reviews { "review" } else { "PRD" }
    }

    /// True once any attacker has acted: fire and flashes wait for a real event.
    pub fn fought(&self) -> bool {
        self.log.len() > 1
    }
    /// True while any flash, blast or victory may still be on screen.
    pub fn drawable(&self) -> bool {
        self.fought() || !self.flashes.is_empty()
    }
    /// The opening blast of Blow it up on tab `subject`.
    pub fn blast(&mut self, now: Duration, subject: usize) {
        self.flashes.push(Flash {
            subject,
            at: now,
            kind: Cut::Blast,
        });
    }
    /// The knockout: a big flash now, fireworks for a few seconds after.
    pub fn victory(&mut self, now: Duration, subject: usize) {
        self.victory_at = Some(now);
        self.flashes.push(Flash {
            subject,
            at: now,
            kind: Cut::Victory,
        });
    }
    /// True while the fireworks run.
    pub fn victory_active(&self, now: Duration) -> bool {
        self.victory_at
            .is_some_and(|t| now >= t && now - t < VICTORY)
    }
    /// The leader's name, learnt from its first prompt; fixes the bench line if it came first.
    pub fn set_leader(&mut self, name: String) {
        if let Some(i) = self.bench_line.filter(|_| self.leader.is_none())
            && let Some(line) = self.log.get_mut(i)
        {
            line.text = format!("{name} takes the bench…");
        }
        if name != "The Squad Leader" {
            self.leader = Some(name);
        }
    }

    pub fn lines(&self) -> &[LogLine] {
        &self.log
    }
    /// The last `n` lines, oldest first.
    pub fn tail(&self, n: usize) -> &[LogLine] {
        &self.log[self.log.len().saturating_sub(n)..]
    }
    pub fn flashes(&self) -> &[Flash] {
        &self.flashes
    }
    /// The tab the camera is on, if it has cut anywhere yet.
    pub fn focus(&self) -> Option<usize> {
        self.camera.on
    }

    fn push(
        &mut self,
        glyph: &'static str,
        ascii: &'static str,
        text: String,
        tone: Tone,
        at: Duration,
    ) {
        self.log.push(LogLine {
            glyph,
            ascii,
            text,
            tone,
            at,
        });
        if self.log.len() > LOG_CAP {
            self.log.remove(0);
        }
    }
    fn next_event(&mut self, member: usize) -> usize {
        if self.events.len() <= member {
            self.events.resize(member + 1, 0);
        }
        self.events[member] += 1;
        self.events[member]
    }
    fn fill(t: Template, n: &str, h: &str, c: &str) -> (&'static str, &'static str, String) {
        (
            t.0,
            t.1,
            t.2.replace("{n}", n).replace("{h}", h).replace("{c}", c),
        )
    }
    #[allow(clippy::too_many_arguments)]
    fn say(
        &mut self,
        pool: &[Template],
        member: usize,
        nick: &str,
        h: &str,
        c: &str,
        tone: Tone,
        now: Duration,
    ) {
        let event = self.next_event(member);
        let name = display_nick(nick);
        let t = pool[pick(nick, event, pool.len())];
        let (g, a, text) = Self::fill(t, &name, h, c);
        self.push(g, a, text, tone, now);
    }

    // ---- the story, one method per real event ----

    /// Blow it up started.
    pub fn begin(&mut self, now: Duration) {
        self.reset();
        self.push(
            "💥",
            "*",
            format!(
                "Blow it up! Every member attacks the Ultimate {}",
                self.doc()
            ),
            Tone::Hit,
            now,
        );
    }
    /// An attacker's call was sent.
    pub fn aim(&mut self, now: Duration, member: usize, nick: &str) -> Option<usize> {
        self.say(&AIM, member, nick, "", "", Tone::Quiet, now);
        self.cue(now, member, Cut::Start)
    }
    /// An attacker has written `total` characters (answer plus thinking) and `thinking` says
    /// whether the last text was reasoning. This never adds a log line: it updates the
    /// attacker's one live line in place.
    pub fn stream(
        &mut self,
        now: Duration,
        member: usize,
        nick: &str,
        total: usize,
        thinking: bool,
    ) -> Option<usize> {
        if self.beats.len() <= member {
            self.beats.resize(member + 1, 0);
        }
        let first = self.beats[member] == 0 && total > 0;
        let mut cut = None;
        if first {
            self.beats[member] = 1;
            cut = self.cue(now, member, Cut::Stream);
        }
        if total > 0 {
            let verbs: &[&str] = if thinking { &THINK_VERBS } else { &DRAFT_VERBS };
            let verb = verbs[pick(nick, usize::from(thinking), verbs.len())];
            self.set_live(
                member,
                format!("{}: {verb} · {}", display_nick(nick), chars_phrase(total)),
            );
        }
        cut
    }
    fn set_live(&mut self, key: usize, text: String) {
        match self.live.iter_mut().find(|(k, _)| *k == key) {
            Some(slot) => slot.1 = text,
            None => {
                self.live.push((key, text));
                self.live.sort_by_key(|(k, _)| *k);
            }
        }
    }
    fn clear_live(&mut self, key: usize) {
        self.live.retain(|(k, _)| *k != key);
    }
    /// The live progress lines, one per attacker that is still working, in member order.
    pub fn live_lines(&self) -> Vec<&str> {
        self.live.iter().map(|(_, t)| t.as_str()).collect()
    }
    /// A strike landed with `hits` real defects.
    pub fn strike(
        &mut self,
        now: Duration,
        member: usize,
        nick: &str,
        hits: usize,
    ) -> Option<usize> {
        self.strikes += 1;
        self.clear_live(member);
        if self.hits_by.len() <= member {
            self.hits_by.resize(member + 1, None);
        }
        self.hits_by[member] = Some(hits);
        self.hits += hits;
        self.last_strike = Some(now);
        if hits == 0 {
            self.say(&WHIFF, member, nick, "", "", Tone::Miss, now);
        } else {
            self.say(
                &STRIKE,
                member,
                nick,
                &hits_phrase(hits),
                "",
                Tone::Hit,
                now,
            );
        }
        self.cue(now, member, Cut::Strike)
    }
    /// A finding the quote check threw away.
    pub fn deflected(&mut self, now: Duration, reason: &str) {
        let why = reason
            .split_once(':')
            .map_or(reason, |(head, _)| head)
            .trim()
            .replace("PRD", self.doc());
        self.push("🔰", "#", format!("deflected: {why}"), Tone::Quiet, now);
    }
    /// A fallback model stepped in for a member whose own model failed.
    pub fn fallback(
        &mut self,
        now: Duration,
        member: usize,
        nick: &str,
        why: &str,
        stand_in: &str,
    ) -> Option<usize> {
        self.misses += 1;
        self.clear_live(member);
        let _ = self.next_event(member);
        self.push(
            "💨",
            "~",
            format!(
                "{} misses ({})… {} steps in!",
                display_nick(nick),
                short(why, 40),
                model_name(stand_in)
            ),
            Tone::Miss,
            now,
        );
        self.cue(now, member, Cut::Fallback)
    }
    /// A member is out of the fight.
    pub fn down(&mut self, now: Duration, member: usize, nick: &str, why: &str) -> Option<usize> {
        self.misses += 1;
        self.clear_live(member);
        let _ = self.next_event(member);
        self.push(
            "💨",
            "~",
            format!("{} is down ({})", display_nick(nick), short(why, 48)),
            Tone::Miss,
            now,
        );
        self.cue(now, member, Cut::Miss)
    }
    /// Every attack is in. Said once.
    pub fn all_in(&mut self, now: Duration, _attackers: usize) {
        if self.all_in_done {
            return;
        }
        self.all_in_done = true;
        self.live.clear();
        let deflected = if self.deflects > 0 {
            format!(" · {} deflected", self.deflects)
        } else {
            String::new()
        };
        self.push(
            "🔔",
            "*",
            format!(
                "All attackers done: {} landed{deflected}",
                hits_phrase(self.hits)
            ),
            Tone::Hit,
            now,
        );
    }
    /// The leader takes the bench; `tab` is the Blow it up tab.
    pub fn bench(&mut self, now: Duration, tab: usize) -> Option<usize> {
        let name = self
            .leader
            .clone()
            .unwrap_or_else(|| "The Squad Leader".to_owned());
        self.push(
            "🔨",
            "=",
            format!("{name} takes the bench…"),
            Tone::Bench,
            now,
        );
        self.bench_line = Some(self.log.len() - 1);
        self.cue(now, tab, Cut::Bench)
    }
    /// The leader has written `total` characters: its one live line updates in place.
    pub fn ruling_beat(&mut self, now: Duration, total: usize, thinking: bool) {
        let _ = now;
        if total == 0 {
            return;
        }
        let name = self
            .leader
            .clone()
            .unwrap_or_else(|| "The Squad Leader".to_owned());
        let verb = if thinking {
            "weighing the evidence"
        } else {
            "writing rulings and patches"
        };
        self.set_live(
            RULING_KEY,
            format!("{name}: {verb} · {}", chars_phrase(total)),
        );
    }
    /// The rulings arrived: flash the real tally.
    pub fn tally(&mut self, now: Duration, t: Tally) {
        self.clear_live(RULING_KEY);
        let mut text = format!("{} accepted · {} rejected", t.accepted, t.rejected);
        if t.other > 0 {
            text.push_str(&format!(" · {} other", t.other));
        }
        if t.merged > 0 {
            text.push_str(&format!(
                " · merged {} duplicate{}",
                t.merged,
                if t.merged == 1 { "" } else { "s" }
            ));
        }
        self.push("✅", "+", text, Tone::Win, now);
    }
    pub fn patching(&mut self, now: Duration, sections: usize) {
        if sections > 0 {
            self.push(
                "🩹",
                "+",
                format!(
                    "Patching {sections} section{}…",
                    if sections == 1 { "" } else { "s" }
                ),
                Tone::Bench,
                now,
            );
        }
    }
    /// The knockout line: the leader ruled, `stuck` hits made it into v2.
    pub fn ko(&mut self, now: Duration, stuck: usize) {
        self.clear_live(RULING_KEY);
        let name = self
            .leader
            .clone()
            .unwrap_or_else(|| "The Squad Leader".to_owned());
        self.push(
            "🥊",
            "*",
            format!(
                "K.O.! {name} rules: {} stick, v2 is forged",
                hits_phrase(stuck)
            ),
            Tone::Win,
            now,
        );
    }
    pub fn v2_ready(&mut self, now: Duration) {
        self.clear_live(RULING_KEY);
        self.push("🎉", "*", "v2 ready".into(), Tone::Win, now);
        self.ended = Some(now);
    }
    pub fn kept_v1(&mut self, now: Duration, why: &str) {
        self.clear_live(RULING_KEY);
        self.push(
            "📌",
            "=",
            format!("v1 stays the Ultimate {}: {}", self.doc(), short(why, 60)),
            Tone::Miss,
            now,
        );
        self.ended = Some(now);
    }
    pub fn ruling_failed(&mut self, now: Duration, why: &str) {
        self.clear_live(RULING_KEY);
        self.push(
            "💥",
            "x",
            format!("The ruling failed: {}", short(why, 60)),
            Tone::Miss,
            now,
        );
        self.ended = Some(now);
    }

    // ---- the camera ----

    /// Something happened to `subject`. Returns the tab to show now, if the camera cuts.
    pub fn cue(&mut self, now: Duration, subject: usize, cut: Cut) -> Option<usize> {
        if matches!(cut, Cut::Strike | Cut::Miss | Cut::Fallback | Cut::Bench) {
            self.flashes.push(Flash {
                subject,
                at: now,
                kind: cut,
            });
        }
        if !self.camera.auto {
            return None;
        }
        if !self.full {
            // Reduced motion: follow the big beats at once, no timers, no queue.
            let follow = cut.bigger() || cut == Cut::Bench || self.camera.on.is_none();
            if follow && self.camera.on != Some(subject) {
                self.camera.on = Some(subject);
                return Some(subject);
            }
            return None;
        }
        let cam = &mut self.camera;
        if cam.on == Some(subject) {
            cam.until = cam.until.max(now + cut.hold());
            return None;
        }
        if cam.on.is_none() || now >= cam.until || cut == Cut::Bench {
            return Some(self.cut_to(now, subject, cut));
        }
        let queued = self.camera.queue.iter().position(|(s, _)| *s == subject);
        if let Some(slot) = queued {
            if !cut.bigger() || self.camera.queue[slot].1.bigger() {
                return None;
            }
            self.camera.queue.remove(slot);
        }
        if cut.bigger() {
            // Big beats go ahead of quiet ones, behind earlier big beats.
            let at = self
                .camera
                .queue
                .iter()
                .position(|(_, c)| !c.bigger())
                .unwrap_or(self.camera.queue.len());
            self.camera.queue.insert(at, (subject, cut));
        } else if self.camera.queue.len() < 8 {
            self.camera.queue.push_back((subject, cut));
        }
        None
    }
    fn cut_to(&mut self, now: Duration, subject: usize, cut: Cut) -> usize {
        self.camera.on = Some(subject);
        self.camera.until = now + cut.hold();
        self.camera.queue.retain(|(s, _)| *s != subject);
        self.flashes.push(Flash {
            subject,
            at: now,
            kind: Cut::Stream,
        });
        subject
    }
    /// Advance the camera to `now`: take the next queued shot or rotate among `active` tabs.
    pub fn poll(&mut self, now: Duration, active: &[usize]) -> Option<usize> {
        self.flashes
            .retain(|f| now.saturating_sub(f.at) < Duration::from_millis(1600) || f.at > now);
        if !self.camera.auto || !self.full || now < self.camera.until {
            return None;
        }
        if let Some((subject, cut)) = self.camera.queue.pop_front() {
            return Some(self.cut_to(now, subject, cut));
        }
        if active.len() > 1 {
            let at = self
                .camera
                .on
                .and_then(|on| active.iter().position(|a| *a == on));
            let next = active[at.map_or(0, |i| (i + 1) % active.len())];
            if self.camera.on != Some(next) {
                return Some(self.cut_to(now, next, Cut::Stream));
            }
        }
        None
    }
    /// A manual Tab, arrow or Enter: the user has the camera.
    pub fn take_over(&mut self) {
        self.camera.auto = false;
        self.camera.queue.clear();
    }
    /// Give the camera back to the director.
    pub fn resume(&mut self) {
        self.camera.auto = true;
        self.camera.on = None;
        self.camera.until = Duration::ZERO;
    }
    /// The on-screen camera hint.
    pub fn camera_hint(&self, no_color: bool) -> String {
        let eye = if no_color { "[cam]" } else { "🎥" };
        if self.camera.auto {
            format!("{eye} Auto-camera on · Tab to take over")
        } else {
            format!("{eye} Auto-camera off · c to turn back on")
        }
    }

    /// True for about 0.7 s after a strike: the hit counter pops.
    pub fn counter_pops(&self, now: Duration) -> bool {
        self.last_strike
            .is_some_and(|t| now >= t && now - t < Duration::from_millis(700))
    }

    /// Heat of the background fire: 0 idle embers up to 1 right after a strike.
    fn heat(&self, now: Duration) -> f32 {
        self.flashes
            .iter()
            .filter(|f| f.kind.bigger() && now >= f.at)
            .map(|f| {
                let age = (now - f.at).as_secs_f32();
                let peak = if f.kind == Cut::Strike { 1.0 } else { 0.55 };
                (peak * (1.0 - age / 1.5)).max(0.0)
            })
            .fold(0.0, f32::max)
    }
}

fn short(text: &str, max: usize) -> String {
    let one: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if one.chars().count() <= max {
        one
    } else {
        let cut: String = one.chars().take(max.saturating_sub(1)).collect();
        format!("{cut}…")
    }
}

// ---- drawing ----

/// Theme roles for the battle effects.
#[derive(Clone, Copy, Debug)]
pub struct BattleCues {
    pub motion: Motion,
    pub color: bool,
    pub success: Color,
    pub accent: Color,
    pub warning: Color,
    pub error: Color,
    pub gold: Color,
}

/// Cells that must stay clear of effects: any cell with text within `dx` columns and one
/// row of it (`dx == None` blocks the whole row band), computed once per frame from the
/// finished screen so a spark never sits against or between lines of text.
fn guard_grid(buf: &Buffer, region: Rect, dx: Option<u16>) -> Vec<bool> {
    let (w, h) = (usize::from(region.width), usize::from(region.height));
    let text = |x: usize, y: usize| buf[(region.x + x as u16, region.y + y as u16)].symbol() != " ";
    let mut grid = vec![false; w * h];
    for y in 0..h {
        let band = (y.saturating_sub(1)..=(y + 1).min(h - 1)).collect::<Vec<_>>();
        let whole_row = dx.is_none() && band.iter().any(|&r| (0..w).any(|x| text(x, r)));
        for x in 0..w {
            let near = match dx {
                None => whole_row,
                Some(d) => {
                    let d = usize::from(d);
                    band.iter()
                        .any(|&r| (x.saturating_sub(d)..=(x + d).min(w - 1)).any(|c| text(c, r)))
                }
            };
            grid[y * w + x] = near;
        }
    }
    grid
}

fn cell_hash(a: u64, b: u64, c: u64) -> u64 {
    mix(a.wrapping_mul(0x9e37_79b1) ^ mix(b.wrapping_mul(0x85eb_ca6b) ^ mix(c)))
}

impl Battle {
    /// The colour a tab's attacker flashes in: one of the theme roles, stable per tab.
    fn action_colour(cues: &BattleCues, subject: usize) -> Color {
        [cues.warning, cues.accent, cues.success, cues.gold][subject % 4]
    }

    /// Flash tab chips and the screen edge for cuts and impacts. Restyles only, never a symbol.
    pub fn draw_flashes(&self, now: Duration, cues: &BattleCues, at: &Targets, buf: &mut Buffer) {
        if cues.motion != Motion::Full || !cues.color || !self.full {
            return;
        }
        let area = at.area.intersection(buf.area);
        for f in &self.flashes {
            if now < f.at {
                continue;
            }
            let age = now - f.at;
            if age >= f.kind.flash() {
                continue;
            }
            // Blink on 60 ms frames so the flash reads as a flash, not a tint.
            let on = (age.as_millis() / 60).is_multiple_of(2);
            let colour = match f.kind {
                Cut::Miss | Cut::Fallback => cues.error,
                Cut::Strike => cues.warning,
                Cut::Bench => cues.accent,
                Cut::Blast => cues.error,
                Cut::Victory => cues.gold,
                _ => Self::action_colour(cues, f.subject),
            };
            if let Some(chip) = at.chip(f.subject) {
                let style = if on {
                    Style::default()
                        .fg(colour)
                        .add_modifier(Modifier::BOLD | Modifier::REVERSED)
                } else {
                    Style::default().fg(colour).add_modifier(Modifier::BOLD)
                };
                for x in chip.x..chip.right() {
                    if buf.area.contains((x, chip.y).into()) {
                        buf[(x, chip.y)].set_style(style);
                    }
                }
            }
            if on && area.width > 3 && area.height > 3 {
                let edge = Style::default().fg(colour).add_modifier(Modifier::BOLD);
                for x in area.x..area.right() {
                    buf[(x, area.y)].set_style(edge);
                    buf[(x, area.bottom() - 1)].set_style(edge);
                }
                for y in area.y..area.bottom() {
                    buf[(area.x, y)].set_style(edge);
                    buf[(area.right() - 1, y)].set_style(edge);
                }
            }
        }
    }

    /// Fire along the bottom, embers and explosion rings, in blank cells only: a cell is free
    /// when it is empty and nothing but blanks (and a two-cell margin) lies left of it in its row
    /// back to the last text, so words and wide glyphs are never touched.
    pub fn draw_background(
        &self,
        now: Duration,
        cues: &BattleCues,
        region: Rect,
        buf: &mut Buffer,
    ) {
        if cues.motion != Motion::Full || !cues.color || !self.full {
            return;
        }
        let region = region.intersection(buf.area);
        if region.width < 4 || region.height < 2 {
            return;
        }
        // First free column of each row.
        let free_from: Vec<u16> = (region.y..region.bottom())
            .map(|y| {
                (region.x..region.right())
                    .rev()
                    .find(|&x| buf[(x, y)].symbol() != " ")
                    .map_or(region.x, |x| (x + 3).min(region.right()))
            })
            .collect();
        // Only rows with no text in them or beside them: sparks never sit between lines.
        let blocked = guard_grid(buf, region, None);
        let free = |buf: &Buffer, x: u16, y: u16| {
            x >= region.x
                && x < region.right()
                && y >= region.y
                && y < region.bottom()
                && x >= free_from[usize::from(y - region.y)]
                && !blocked[usize::from(y - region.y) * usize::from(region.width)
                    + usize::from(x - region.x)]
                && buf[(x, y)].symbol() == " "
        };
        let put = |buf: &mut Buffer, x: u16, y: u16, ch: char, colour: Color| {
            if free(buf, x, y) {
                buf[(x, y)].set_char(ch).set_fg(colour);
            }
        };
        let frame = (now.as_millis() / 90) as u64;
        let heat = self.heat(now);
        // Fire: three rows along the bottom; idle is a low ember flicker.
        // No idle embers: a lone row of dots in empty space reads as artifacting. The fire only
        // burns while a strike is hot, and then it is a full flame.
        for k in 0..if self.fought() && heat > 0.25 {
            3u16.min(region.height)
        } else {
            0
        } {
            let y = region.bottom() - 1 - k;
            let reach = f32::from(3 - k) / 3.0;
            let chance = (heat * reach + if k < 2 { 0.07 } else { 0.02 }).min(0.95);
            for x in region.x..region.right() {
                let r = (cell_hash(u64::from(x), u64::from(y), frame) % 1000) as f32 / 1000.0;
                if r < chance {
                    let (ch, colour) = match (heat > 0.25, k) {
                        (true, 0) => (['▃', '▄', '▅', '▆'][(r * 1000.0) as usize % 4], cues.error),
                        (true, 1) => (
                            ['▂', '▃', '^', '˄'][(r * 1000.0) as usize % 4],
                            cues.warning,
                        ),
                        (true, _) => ('·', cues.gold),
                        (false, _) => (['·', '.', '˙'][(r * 1000.0) as usize % 3], cues.warning),
                    };
                    put(buf, x, y, ch, colour);
                }
            }
        }
        // Explosion rings for strikes and misses, centred at a stable spot in the region.
        for f in self
            .flashes
            .iter()
            .filter(|f| (f.kind.bigger() || f.kind == Cut::Blast) && now >= f.at)
        {
            let age = (now - f.at).as_secs_f32();
            if age > 0.9 {
                continue;
            }
            let h = cell_hash(f.subject as u64, f.at.as_millis() as u64, 7);
            let (cx, cy) = if f.kind == Cut::Blast {
                (
                    f32::from(region.x) + f32::from(region.width) / 2.0,
                    f32::from(region.y) + f32::from(region.height) / 2.0,
                )
            } else {
                (
                    f32::from(region.x) + (h % u64::from(region.width)) as f32,
                    f32::from(region.y) + ((h >> 16) % u64::from(region.height)) as f32,
                )
            };
            let big = matches!(f.kind, Cut::Strike | Cut::Blast);
            let radius = age
                * if f.kind == Cut::Blast {
                    40.0
                } else if big {
                    26.0
                } else {
                    12.0
                };
            let (ch, colour) = if age < 0.3 {
                ('*', if big { cues.warning } else { cues.error })
            } else if age < 0.6 {
                ('+', cues.error)
            } else {
                ('·', cues.gold)
            };
            let reach = radius as u16 + 2;
            let x0 = (cx as u16).saturating_sub(reach).max(region.x);
            let x1 = ((cx as u16) + reach).min(region.right().saturating_sub(1));
            let y0 = (cy as u16).saturating_sub(reach / 2 + 1).max(region.y);
            let y1 = ((cy as u16) + reach / 2 + 1).min(region.bottom().saturating_sub(1));
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let dx = f32::from(x) - cx;
                    let dy = (f32::from(y) - cy) * 2.0;
                    let d = (dx * dx + dy * dy).sqrt();
                    let ring = (d - radius).abs() < 1.1;
                    let core = big && age < 0.2 && d < 1.6;
                    let inner = big && (d - radius * 0.55).abs() < 0.7;
                    if ring || core || inner {
                        put(buf, x, y, if core { '#' } else { ch }, colour);
                    }
                }
            }
        }
    }
}

impl Battle {
    /// Fireworks behind whatever screen is showing, in blank cells only. Rockets rise, burst
    /// and fall as sparks for about three seconds, then stop. Reduced motion draws nothing.
    pub fn draw_victory(&self, now: Duration, cues: &BattleCues, area: Rect, buf: &mut Buffer) {
        if cues.motion != Motion::Full || !cues.color || !self.full {
            return;
        }
        let Some(start) = self.victory_at.filter(|_| self.victory_active(now)) else {
            return;
        };
        let region = area.intersection(buf.area);
        if region.width < 12 || region.height < 6 {
            return;
        }
        let region = Rect::new(
            region.x + 1,
            region.y + 1,
            region.width - 2,
            region.height - 2,
        );
        let free_from: Vec<u16> = (region.y..region.bottom())
            .map(|y| {
                (region.x..region.right())
                    .rev()
                    .find(|&x| buf[(x, y)].symbol() != " ")
                    .map_or(region.x, |x| (x + 3).min(region.right()))
            })
            .collect();
        let blocked = guard_grid(buf, region, Some(3));
        let put = |buf: &mut Buffer, x: f32, y: f32, ch: char, colour: Color| {
            if x < f32::from(region.x) || y < f32::from(region.y) {
                return;
            }
            let (x, y) = (x.round() as u16, y.round() as u16);
            if x < region.right()
                && y < region.bottom()
                && x >= free_from[usize::from(y - region.y)]
                && !blocked[usize::from(y - region.y) * usize::from(region.width)
                    + usize::from(x - region.x)]
                && buf[(x, y)].symbol() == " "
            {
                buf[(x, y)].set_char(ch).set_fg(colour);
            }
        };
        let palette = [
            cues.warning,
            cues.accent,
            cues.success,
            cues.gold,
            cues.error,
        ];
        let t = now - start;
        for i in 0..8u64 {
            let launch = Duration::from_millis(250 + i * 330);
            if t < launch {
                continue;
            }
            let age = (t - launch).as_secs_f32();
            let h = cell_hash(i, 99, 5);
            let cx = f32::from(region.x) + 3.0 + (h % u64::from(region.width - 6)) as f32;
            let floor = f32::from(region.bottom()) - 1.0;
            let peak = f32::from(region.y)
                + 1.0
                + ((h >> 20) % u64::from((region.height / 2).max(1))) as f32;
            let colour = palette[i as usize % palette.len()];
            if age < 0.45 {
                let y = floor - (floor - peak) * (age / 0.45);
                put(buf, cx, y, '|', cues.gold);
                put(buf, cx, y + 1.0, '.', cues.gold);
                continue;
            }
            let life = age - 0.45;
            if life > 1.4 {
                continue;
            }
            let glyph = if life < 0.5 {
                '*'
            } else if life < 0.9 {
                '+'
            } else {
                '·'
            };
            let radius = life * 16.0;
            for k in 0..16u32 {
                let a = f32::from(k as u16) * std::f32::consts::TAU / 16.0;
                let x = cx + a.cos() * radius;
                let y = peak + a.sin() * radius / 2.0 + life * life * 2.5;
                put(buf, x, y, glyph, colour);
            }
            put(buf, cx, peak, if life < 0.3 { '#' } else { '*' }, cues.gold);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T0: Duration = Duration::from_secs(10);
    fn ms(n: u64) -> Duration {
        T0 + Duration::from_millis(n)
    }
    fn full() -> Battle {
        Battle {
            full: true,
            ..Battle::default()
        }
    }

    #[test]
    fn verb_choice_is_deterministic_and_the_pool_is_varied() {
        for event in 0..20 {
            assert_eq!(pick("Gemini", event, 12), pick("Gemini", event, 12));
        }
        let verbs: std::collections::HashSet<usize> = [
            "Gemini", "Claude", "GPT", "Grok", "Haiku", "Kimi", "DeepSeek",
        ]
        .iter()
        .flat_map(|n| (0..6).map(move |e| pick(n, e, strike_pool())))
        .collect();
        assert!(verbs.len() >= 8, "only {} verbs used", verbs.len());
        assert!(strike_pool() >= 10);
    }

    #[test]
    fn every_nick_gets_a_line_with_its_real_count() {
        for nick in [
            "gemini",
            "Claude",
            "x",
            "ünï",
            "a very long nickname indeed",
            "",
        ] {
            let mut b = full();
            b.strike(T0, 0, nick, 6);
            let line = b.lines().last().unwrap().full();
            assert!(line.contains("6 hits"), "{line}");
            assert!(line.contains(&display_nick(nick)), "{line}");
        }
        let mut b = full();
        b.strike(T0, 0, "Kimi", 1);
        assert!(
            b.lines().last().unwrap().text.contains("1 hit")
                && !b.lines().last().unwrap().text.contains("1 hits")
        );
        b.strike(T0, 1, "Grok", 0);
        assert!(b.lines().last().unwrap().text.contains("0 hits"));
    }

    #[test]
    fn each_event_writes_its_own_line_from_real_numbers() {
        let mut b = full();
        b.aim(T0, 0, "Gemini");
        assert!(b.lines()[0].text.contains("Gemini"));
        b.stream(ms(10), 0, "Claude", 2100, false);
        let beat = b.live_lines()[0].to_owned();
        assert!(
            beat.starts_with("Claude: ") && beat.contains("2.1k chars"),
            "{beat}"
        );
        assert_eq!(b.lines().len(), 1, "a tick is not a log line");
        b.strike(ms(20), 0, "Gemini", 8);
        b.deflects = 1;
        b.deflected(ms(21), "quote not found in the PRD: \"x\"");
        assert_eq!(
            b.lines().last().unwrap().text,
            "deflected: quote not found in the PRD"
        );
        b.fallback(
            ms(30),
            1,
            "DeepSeek",
            "HTTP 429",
            "anthropic/claude-haiku-5",
        );
        assert_eq!(
            b.lines().last().unwrap().text,
            "DeepSeek misses (HTTP 429)… Haiku steps in!"
        );
        b.strike(ms(40), 2, "Grok", 9);
        b.all_in(ms(50), 3);
        b.all_in(ms(51), 3);
        let all: Vec<_> = b
            .lines()
            .iter()
            .filter(|l| l.text.starts_with("All attackers"))
            .collect();
        assert_eq!(all.len(), 1, "said once");
        assert_eq!(
            all[0].text,
            "All attackers done: 17 hits landed · 1 deflected"
        );
        b.leader = Some("Opus".into());
        b.bench(ms(60), 6);
        assert_eq!(b.lines().last().unwrap().text, "Opus takes the bench…");
        b.tally(ms(70), tally_rulings("| ID | Verdict | Reason |\n|---|---|---|\n| A-D1 | ACCEPT | ok |\n| B-D1 | REJECT | dup of A-D1 |\n| B-D2 | ACCEPT | ok |"));
        assert_eq!(
            b.lines().last().unwrap().text,
            "2 accepted · 0 rejected · merged 1 duplicate"
        );
        b.patching(ms(80), 5);
        assert_eq!(b.lines().last().unwrap().text, "Patching 5 sections…");
        b.v2_ready(ms(90));
        assert_eq!(b.lines().last().unwrap().text, "v2 ready");
    }

    #[test]
    fn progress_ticks_update_one_live_line_per_attacker_and_never_the_log() {
        let mut b = full();
        b.stream(T0, 0, "Mini", 1600, true);
        b.stream(T0, 0, "Mini", 3000, true);
        b.stream(T0, 0, "Mini", 6000, true);
        b.stream(T0, 1, "Grok", 1600, false);
        assert!(b.lines().is_empty(), "ticks never reach the log");
        let live = b.live_lines();
        assert_eq!(live.len(), 2, "{live:?}");
        assert!(live[0].starts_with("Mini: ") && live[0].ends_with(" · 6.0k chars"));
        assert!(live[1].starts_with("Grok: ") && live[1].ends_with(" · 1.6k chars"));
        b.strike(ms(5), 0, "Mini", 3);
        assert_eq!(
            b.live_lines().len(),
            1,
            "a strike ends that attacker's line"
        );
        assert_eq!(b.lines().len(), 1);
        b.leader = Some("Opus".into());
        b.ruling_beat(ms(6), 2500, true);
        b.ruling_beat(ms(7), 4000, true);
        assert!(
            b.live_lines()
                .iter()
                .any(|l| l == &"Opus: weighing the evidence · 4.0k chars")
        );
        b.v2_ready(ms(8));
        assert_eq!(b.live_lines().len(), 1);
    }

    #[test]
    fn the_camera_cuts_by_events_and_the_clock_in_a_fixed_order() {
        let run = || {
            let mut b = full();
            let mut cuts = Vec::new();
            let mut note = |c: Option<usize>, t: u64| {
                if let Some(c) = c {
                    cuts.push((t, c));
                }
            };
            note(b.aim(ms(0), 0, "A"), 0);
            note(b.aim(ms(10), 1, "B"), 10);
            note(b.aim(ms(20), 2, "C"), 20);
            note(b.strike(ms(30), 2, "C", 3), 30);
            for t in (0..12_000).step_by(100) {
                note(b.poll(ms(t), &[0, 1, 2]), t);
            }
            cuts
        };
        let first = run();
        assert_eq!(first, run(), "same events, same cuts");
        assert_eq!(first[0], (0, 0), "the first event cuts at once");
        // The strike on C was queued behind A's hold and jumps ahead of B.
        assert_eq!(first[1].1, 2, "{first:?}");
        assert_eq!(first[2].1, 1, "{first:?}");
        // Holds: 2.5 s on a start, 4 s on a strike.
        assert_eq!(first[1].0, 2500);
        assert_eq!(first[2].0, 2500 + 4000);
    }

    #[test]
    fn the_camera_rotates_among_active_attackers_and_holds_a_strike_longer() {
        let mut b = full();
        b.camera.auto = true;
        b.aim(ms(0), 0, "A");
        let mut cuts = Vec::new();
        for t in (0..10_000).step_by(100) {
            if let Some(c) = b.poll(ms(t), &[0, 1]) {
                cuts.push((t, c));
            }
        }
        assert_eq!(cuts, vec![(2500, 1), (4500, 0), (6500, 1), (8500, 0)]);
    }

    #[test]
    fn a_manual_key_turns_auto_cutting_off_and_c_turns_it_back_on() {
        let mut b = full();
        b.aim(ms(0), 0, "A");
        b.take_over();
        assert!(!b.camera.auto);
        assert_eq!(b.aim(ms(10), 1, "B"), None);
        assert_eq!(b.strike(ms(20), 1, "B", 4), None);
        for t in (0..10_000).step_by(100) {
            assert_eq!(b.poll(ms(t), &[0, 1]), None);
        }
        assert!(
            b.camera_hint(false)
                .contains("Auto-camera off · c to turn back on")
        );
        b.resume();
        assert!(
            b.camera_hint(false)
                .contains("Auto-camera on · Tab to take over")
        );
        assert_eq!(b.aim(ms(10_100), 1, "B"), Some(1));
    }

    #[test]
    fn reduced_motion_follows_the_big_beats_with_no_timers_and_draws_nothing() {
        let mut b = Battle::default();
        assert!(!b.full);
        assert_eq!(b.aim(ms(0), 0, "A"), Some(0));
        assert_eq!(b.aim(ms(1), 1, "B"), None, "starts do not hop the view");
        assert_eq!(b.strike(ms(2), 1, "B", 2), Some(1));
        for t in (0..10_000).step_by(100) {
            assert_eq!(b.poll(ms(t), &[0, 1]), None, "no rotation");
        }
        for motion in [Motion::Still, Motion::Lite, Motion::Full] {
            let cues = BattleCues {
                motion,
                color: motion != Motion::Still,
                success: Color::Green,
                accent: Color::Blue,
                warning: Color::Yellow,
                error: Color::Red,
                gold: Color::White,
            };
            let area = Rect::new(0, 0, 40, 12);
            let at = Targets {
                area,
                tab_row: Some(1),
                chips: vec![Some(Rect::new(2, 1, 8, 1)), Some(Rect::new(12, 1, 8, 1))],
                writers: 0,
            };
            let mut plain = Buffer::empty(area);
            let mut cued = Buffer::empty(area);
            b.draw_flashes(ms(30), &cues, &at, &mut cued);
            b.draw_background(ms(30), &cues, Rect::new(1, 3, 38, 8), &mut cued);
            // `b.full` is false: nothing may draw, whatever the cues say.
            assert_eq!(plain, cued, "{motion:?}");
            plain = Buffer::empty(area);
            let mut b2 = full();
            b2.strike(ms(0), 1, "B", 3);
            let mut drawn = Buffer::empty(area);
            b2.draw_flashes(ms(30), &cues, &at, &mut drawn);
            b2.draw_background(ms(30), &cues, Rect::new(1, 3, 38, 8), &mut drawn);
            if motion == Motion::Full {
                assert_ne!(plain, drawn, "full motion flashes");
            } else {
                assert_eq!(plain, drawn, "{motion:?} gets no flashes and no fire");
            }
        }
    }

    #[test]
    fn background_fire_never_touches_a_text_cell_or_the_cell_beside_it() {
        let cues = BattleCues {
            motion: Motion::Full,
            color: true,
            success: Color::Green,
            accent: Color::Blue,
            warning: Color::Yellow,
            error: Color::Red,
            gold: Color::White,
        };
        let area = Rect::new(0, 0, 60, 14);
        let mut b = full();
        b.aim(ms(0), 0, "A");
        b.strike(ms(0), 0, "A", 9);
        b.down(ms(0), 1, "B", "HTTP 500");
        for t in (0..1600).step_by(40) {
            let mut base = Buffer::empty(area);
            for (y, text) in ["streaming text here", "", "a 💥 wide glyph", "x"]
                .iter()
                .enumerate()
            {
                base.set_string(2, 3 + y as u16 * 2, text, Style::default());
            }
            let mut drawn = base.clone();
            b.draw_background(ms(t), &cues, Rect::new(1, 2, 58, 11), &mut drawn);
            for y in 0..area.height {
                for x in 0..area.width {
                    let was = base[(x, y)].symbol();
                    if was != " " {
                        assert_eq!(was, drawn[(x, y)].symbol(), "text cell ({x},{y}) at {t}");
                        assert_eq!(base[(x, y)].style(), drawn[(x, y)].style());
                    }
                    // Never within two cells to the right of text on the same row.
                    if drawn[(x, y)].symbol() != was {
                        for dx in 1..=2u16 {
                            if x >= dx {
                                assert!(
                                    base[(x - dx, y)].symbol() == " " || x - dx < 1,
                                    "fire touched ({x},{y}) beside text at {t}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn tally_counts_rows_and_names_unknown_leaders_safely() {
        let t = tally_rulings("no table");
        assert_eq!(t, Tally::default());
        assert_eq!(model_name("openai/mystery-9"), "The Squad Leader");
        assert_eq!(model_name("anthropic/claude-opus-5-5"), "Opus");
    }

    fn cues(motion: Motion) -> BattleCues {
        BattleCues {
            motion,
            color: motion != Motion::Still,
            success: Color::Green,
            accent: Color::Blue,
            warning: Color::Yellow,
            error: Color::Red,
            gold: Color::White,
        }
    }

    #[test]
    fn victory_draws_only_in_blank_cells_ends_on_time_and_is_still_under_reduced_motion() {
        let area = Rect::new(0, 0, 80, 24);
        let mut base = Buffer::empty(area);
        for y in 2..22u16 {
            base.set_string(
                4,
                y,
                "Your plan is ready 💥 stats 12 / 13",
                Style::default(),
            );
        }
        let mut b = full();
        b.victory(ms(0), 6);
        assert!(b.victory_active(ms(3199)) && !b.victory_active(ms(3200)));
        let mut lit = false;
        for t in (0..3200).step_by(80) {
            let mut drawn = base.clone();
            b.draw_victory(ms(t), &cues(Motion::Full), area, &mut drawn);
            for y in 0..area.height {
                for x in 0..area.width {
                    let was = base[(x, y)].symbol();
                    if was != " " {
                        assert_eq!(was, drawn[(x, y)].symbol(), "text cell ({x},{y}) at {t}");
                    } else if drawn[(x, y)].symbol() != " " {
                        lit = true;
                    }
                }
            }
        }
        assert!(lit, "fireworks light some blank cells");
        let mut after = base.clone();
        b.draw_victory(ms(3200), &cues(Motion::Full), area, &mut after);
        b.draw_victory(ms(9000), &cues(Motion::Full), area, &mut after);
        assert_eq!(after, base, "ended on time");
        for motion in [Motion::Still, Motion::Lite] {
            for t in [0, 500, 1500] {
                let mut drawn = base.clone();
                b.draw_victory(ms(t), &cues(motion), area, &mut drawn);
                b.draw_flashes(
                    ms(t),
                    &cues(motion),
                    &Targets {
                        area,
                        ..Targets::default()
                    },
                    &mut drawn,
                );
                assert_eq!(drawn, base, "{motion:?} at {t}: no fireworks, no flash");
            }
        }
    }

    #[test]
    fn tally_matches_whole_words_and_counts_every_id_in_a_row() {
        let t = tally_rulings(
            "| ID | Verdict | Reason |\n|---|---|---|\n\
             | A-D1 | REJECT | emergency access is out of scope |\n\
             | A-D2 | REJECT | not a duplicate |\n\
             | A-D3 | REJECT | dedup already in section 5 |\n\
             | A-D4 | REJECT | dup of A-D1 |\n\
             | A-D5 | REJECT | merged into A-D4 |\n\
             | B-D3, C-D1 | ACCEPT | merged |\n\
             | B-D4 / C-D2 / C-D3 | REJECT | out of scope |",
        );
        assert_eq!((t.accepted, t.rejected, t.merged), (2, 6, 2), "{t:?}");
        assert_eq!(t.found(), 10);
    }

    #[test]
    fn an_accept_that_opens_with_merged_with_is_a_duplicate_not_a_second_finding() {
        let t = tally_rulings(
            "| ID | Verdict | Reason |\n|---|---|---|\n\
             | A-D1 | ACCEPT | Real gap. Merged with B-D1 and C-D1. |\n\
             | B-D1 | ACCEPT | Merged with A-D1. Its note is merged with A-D3. |\n\
             | C-D1 | ACCEPT | Merged with A-D1. |\n\
             | C-D2 | MERGED | into A-D1 |\n\
             | C-D3 | ACCEPT | Merged into A-D1. |",
        );
        assert_eq!((t.accepted, t.merged, t.found()), (1, 4, 5), "{t:?}");
        // Two findings in one row: the first is the one that was kept.
        let t = tally_rulings("| A-D2 + B-D2 | ACCEPT | Merged with B-D2: a real gap. |");
        assert_eq!((t.accepted, t.merged), (1, 1), "{t:?}");
        // Unless both went into the finding of another row.
        let t = tally_rulings(
            "| A-D1 | ACCEPT | Real gap. |\n| B-D1 + C-D1 | ACCEPT | Merged into A-D1. |\n\
             | B-D2 + C-D2 | ACCEPT | Merged into B-D2: a real gap. |\n\
             | B-D3 + C-D3 | ACCEPT | Merged into one finding. |",
        );
        assert_eq!((t.accepted, t.merged), (3, 4), "{t:?}");
    }

    #[test]
    fn a_repeated_id_counts_once_with_accept_over_merge_over_reject() {
        let t = tally_rulings(
            "| ID | Verdict | Reason |\n|---|---|---|\n\
             | B-D1 + C-D1 | ACCEPT (merged) | x |\n\
             | C-D1 | MERGE into B-D1 | same |\n\
             | D-D1 | REJECT | no |\n\
             | D-D1 | MERGE into A-D1 | dup |\n\
             | E-D1 | REJECT | no |\n\
             | E-D1 | ACCEPT | yes |",
        );
        // B-D1 accepted, C-D1 merged (once), D-D1 merged, E-D1 accepted.
        assert_eq!(
            (t.accepted, t.rejected, t.merged, t.other),
            (2, 0, 2, 0),
            "{t:?}"
        );
        assert_eq!(t.found(), 4);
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

    fn battle_effects_never_panic_or_touch_the_border_at_any_size_at(ws: &[u16], hs: &[u16]) {
        for &w in ws {
            for &h in hs {
                let area = Rect::new(0, 0, w, h);
                let mut clean = Buffer::empty(area);
                ratatui::widgets::Widget::render(
                    ratatui::widgets::Block::bordered(),
                    area,
                    &mut clean,
                );
                clean.set_string(2, 2, "text here", Style::default());
                let mut b = full();
                b.aim(ms(0), 0, "A");
                b.strike(ms(0), 0, "A", 9);
                b.down(ms(0), 1, "B", "HTTP 500");
                b.victory(ms(0), 6);
                let at = Targets {
                    area,
                    tab_row: Some(2),
                    chips: vec![Some(Rect::new(1, 2, 5, 1)); 3],
                    writers: 3,
                };
                let inner = Rect::new(1, 1, w - 2, h - 2);
                for t in (0..3400).step_by(100) {
                    let mut buf = clean.clone();
                    b.draw_background(ms(t), &cues(Motion::Full), inner, &mut buf);
                    b.draw_victory(ms(t), &cues(Motion::Full), area, &mut buf);
                    b.draw_flashes(ms(t), &cues(Motion::Full), &at, &mut buf);
                    for y in 0..h {
                        for x in 0..w {
                            if x == 0 || y == 0 || x == w - 1 || y == h - 1 {
                                assert_eq!(
                                    buf[(x, y)].symbol(),
                                    clean[(x, y)].symbol(),
                                    "{w}x{h} t={t} wrote the border at ({x},{y})"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn battle_effects_never_panic_or_touch_the_border_at_any_size() {
        let (ws, hs) = sweep_axes(false);
        battle_effects_never_panic_or_touch_the_border_at_any_size_at(&ws, &hs);
    }

    #[test]
    #[ignore = "exhaustive 10..=60 by 5..=30 sweep; run with --ignored (nightly CI)"]
    fn battle_effects_never_panic_or_touch_the_border_at_any_size_exhaustive() {
        let (ws, hs) = sweep_axes(true);
        battle_effects_never_panic_or_touch_the_border_at_any_size_at(&ws, &hs);
    }

    #[test]
    fn the_ko_line_names_the_leader_and_the_real_count() {
        let mut b = full();
        b.leader = Some("Opus".into());
        b.ko(ms(0), 33);
        assert_eq!(
            b.lines().last().unwrap().text,
            "K.O.! Opus rules: 33 hits stick, v2 is forged"
        );
    }
}
