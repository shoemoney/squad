//! The rules of a Model Debate with no I/O: who argues what, the exact prompts, the judge's
//! answer format and how it is read back, the hints in the prompt box and the saved files.
use crate::prompts::slug_max;
use std::time::Duration;

/// Defaults (Jeremy, 2026-12-06): GPT Sol, Gemini Neon, judged by Opus.
pub const MODEL_A: &str = "~openai/gpt-sol-latest";
pub const MODEL_B: &str = "~google/gemini-neon-latest";
pub const JUDGE: &str = "~anthropic/claude-opus-latest";
pub const DEFAULT_ROUNDS: usize = 3;
pub const MAX_ROUNDS: usize = 10;
/// Each turn is asked to stay within this many words.
pub const TURN_WORDS: usize = 400;
/// The hard output ceiling of one turn. It includes the model's low-effort reasoning.
pub const TURN_TOKENS: u64 = 3_000;
pub const JUDGE_TOKENS: u64 = 6_000;
pub const SUMMARY_TOKENS: u64 = 8_000;

/// First words of the judge's and the summary's user messages; the offline server keys on them.
pub const JUDGE_MARK: &str = "JUDGE THIS DEBATE";
pub const SUMMARY_MARK: &str = "WRITE THE RESEARCH SUMMARY";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    A,
    B,
}
impl Side {
    pub fn other(self) -> Self {
        match self {
            Self::A => Self::B,
            Self::B => Self::A,
        }
    }
    pub fn letter(self) -> char {
        match self {
            Self::A => 'A',
            Self::B => 'B',
        }
    }
    pub fn index(self) -> usize {
        match self {
            Self::A => 0,
            Self::B => 1,
        }
    }
    pub fn from_index(i: usize) -> Self {
        if i == 0 { Self::A } else { Self::B }
    }
}

/// Turn `t` (0-based) of the debate. A round is two turns and A always opens it, so no side
/// ever speaks twice in a row.
pub fn speaker(turn: usize) -> Side {
    if turn.is_multiple_of(2) {
        Side::A
    } else {
        Side::B
    }
}
pub fn round_of(turn: usize) -> usize {
    turn / 2 + 1
}

/// One finished turn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    /// Present for routed debates; older/no-seat logs retain their original shape.
    pub backend: Option<String>,
    pub round: usize,
    pub side: Side,
    pub text: String,
}

// ---- sides ----

/// What each debater defends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Positions {
    /// True for an "X or Y" question: each side gets one option. False: A for, B against.
    pub options: bool,
    pub a: String,
    pub b: String,
}
impl Positions {
    pub fn of(&self, side: Side) -> &str {
        match side {
            Side::A => &self.a,
            Side::B => &self.b,
        }
    }
    /// A sentence saying what `side` defends.
    pub fn claim(&self, side: Side) -> String {
        if self.options {
            format!(
                "{} is the better choice, so you argue for {} and against {}.",
                self.of(side),
                self.of(side),
                self.of(side.other())
            )
        } else {
            match side {
                Side::A => "the proposition is right, so you argue FOR it.".to_owned(),
                Side::B => "the proposition is wrong, so you argue AGAINST it.".to_owned(),
            }
        }
    }
}

fn clean_word(word: &str) -> String {
    word.trim_matches(|c: char| {
        matches!(
            c,
            '?' | '!' | ',' | '.' | ';' | ':' | '"' | '\'' | '(' | ')'
        )
    })
    .to_owned()
}

const STOP_LEFT: [&str; 34] = [
    "is", "are", "should", "do", "does", "can", "could", "will", "would", "which", "what", "whats",
    "whether", "use", "using", "choose", "pick", "prefer", "between", "better", "best", "a", "an",
    "the", "we", "i", "you", "it", "startup", "startups", "team", "teams", "my", "our",
];
const STOP_RIGHT: [&str; 20] = [
    "for", "in", "on", "to", "better", "worse", "best", "when", "as", "if", "over", "than", "with",
    "at", "by", "of", "from", "is", "are", "because",
];

/// Read the question: "X or Y" gives each model one option, anything else is for and against.
pub fn positions(prompt: &str) -> Positions {
    let words: Vec<&str> = prompt.split_whitespace().collect();
    let at = words.iter().enumerate().position(|(i, w)| {
        let w = clean_word(w).to_lowercase();
        i > 0 && i + 1 < words.len() && matches!(w.as_str(), "or" | "vs" | "versus")
    });
    if let Some(at) = at {
        let mut left: Vec<String> = Vec::new();
        for w in words[..at].iter().rev().take(3) {
            let c = clean_word(w);
            if c.is_empty() || STOP_LEFT.contains(&c.to_lowercase().as_str()) {
                break;
            }
            left.insert(0, c);
        }
        let mut right: Vec<String> = Vec::new();
        for w in words[at + 1..].iter().take(3) {
            let c = clean_word(w);
            if c.is_empty()
                || STOP_RIGHT.contains(&c.to_lowercase().as_str())
                || matches!(c.to_lowercase().as_str(), "or" | "and" | "vs")
            {
                break;
            }
            right.push(c);
            // A trailing comma or question mark ends the option.
            if w.ends_with(['?', ',', '.', ';']) {
                break;
            }
        }
        if !left.is_empty() && !right.is_empty() {
            return Positions {
                options: true,
                a: left.join(" "),
                b: right.join(" "),
            };
        }
    }
    Positions {
        options: false,
        a: "For".into(),
        b: "Against".into(),
    }
}

// ---- debater prompts ----

pub fn debater_system(side: Side, positions: &Positions, question: &str) -> String {
    format!(
        "You are Debater {me} in a structured two-sided debate. A neutral judge scores it.\n\
         \n\
         The debate question: {question}\n\
         Your position: {claim}\n\
         Debater {other} argues the other side.\n\
         \n\
         Rules:\n\
         - Argue your assigned side to win, even if you would privately lean the other way. Never switch sides and never settle for \"both are good\".\n\
         - Be concrete: specific facts, numbers, examples and trade-offs. No filler, no flattery, no preamble.\n\
         - Write at most {TURN_WORDS} words in a turn. Anything longer is cut off, and the judge marks padding down.\n\
         - Answer your opponent's last argument directly when there is one, then press your strongest new point.\n\
         - Do not repeat points already made, by you or by your opponent. Answer the opponent's latest turn and advance the argument with something new.\n\
         - Plain text with at most light markdown. No headings.\n\
         - Do not say which AI model you or your opponent is.",
        me = side.letter(),
        other = side.other().letter(),
        claim = positions.claim(side),
    )
}

fn heard(transcript: &[Turn]) -> String {
    if transcript.is_empty() {
        return "Nothing has been said yet.".to_owned();
    }
    transcript
        .iter()
        .map(|t| {
            format!(
                "[Round {} · Debater {}]\n{}",
                t.round,
                t.side.letter(),
                t.text.trim()
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The user message for turn `turn`, given everything said before it.
pub fn debater_user(question: &str, turn: usize, rounds: usize, transcript: &[Turn]) -> String {
    let side = speaker(turn);
    let last = turn + 1 == rounds * 2;
    let task = if turn == 0 {
        "Open the debate: state your position and make your strongest case.".to_owned()
    } else if turn == 1 {
        format!(
            "Make your own opening case, and answer Debater {}'s argument.",
            side.other().letter()
        )
    } else {
        format!(
            "Rebut Debater {}'s last argument, then press your strongest new point. Do not repeat anything already said.",
            side.other().letter()
        )
    };
    let closing = if last {
        " This is the final turn of the debate: land your closing argument."
    } else {
        ""
    };
    format!(
        "DEBATE QUESTION:\n{question}\n\nTHE DEBATE SO FAR:\n{}\n\nYOUR TURN: round {} of {rounds}, Debater {}. {task}{closing} At most {TURN_WORDS} words.",
        heard(transcript),
        round_of(turn),
        side.letter(),
    )
}

// ---- the judge ----

/// The judge sees only "Debater A" and "Debater B".
pub fn judge_system() -> String {
    "You are the neutral judge of a two-sided debate. You see the debaters only as Debater A and Debater B; you do not know who they are and must not guess. \
     Judge only the quality of the argument: evidence, reasoning, direct answers to the other side's points and honesty about trade-offs. Weigh factual accuracy: a confident claim that is factually wrong counts against the side that made it. Ignore style, length and tone, and do not favour the side you would personally pick.\n\
     \n\
     Answer in exactly this format, one item per line, with nothing before or after it:\n\
     WINNER: A or B or TIE\n\
     ROUND 1: A=<0 to 10> B=<0 to 10>\n\
     (one ROUND line for every round)\n\
     STRONGEST_A: the best argument Debater A made, in one or two sentences\n\
     STRONGEST_B: the best argument Debater B made, in one or two sentences\n\
     WOULD_CHANGE: what evidence or argument would change the outcome, in one or two sentences\n\
     REASON: why the winner won, in two to four sentences; name any claim from either side that is factually wrong"
        .to_owned()
}

pub fn judge_user(
    question: &str,
    positions: &Positions,
    rounds: usize,
    transcript: &[Turn],
) -> String {
    format!(
        "{JUDGE_MARK}\n\nDEBATE QUESTION:\n{question}\n\nDebater A defended: {}\nDebater B defended: {}\n\nTHE DEBATE:\n{}\n\nGive {rounds} ROUND line{} and the rest of the format.",
        positions.of(Side::A),
        positions.of(Side::B),
        heard(transcript),
        if rounds == 1 { "" } else { "s" },
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    A,
    B,
    Tie,
    /// The judge's answer could not be read.
    Unclear,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict {
    pub outcome: Outcome,
    /// One (A, B) score per round the judge scored.
    pub scores: Vec<(u32, u32)>,
    pub best_a: String,
    pub best_b: String,
    pub change: String,
    pub reason: String,
    pub raw: String,
}
impl Verdict {
    pub fn totals(&self) -> (u32, u32) {
        self.scores
            .iter()
            .fold((0, 0), |(a, b), (x, y)| (a + x, b + y))
    }
    pub fn winner(&self) -> Option<Side> {
        match self.outcome {
            Outcome::A => Some(Side::A),
            Outcome::B => Some(Side::B),
            _ => None,
        }
    }
}

/// Number after `letter` and an `=` or `:` in a score line like "A=7 B=6" or "A: 7, B: 6".
fn score_of(value: &str, letter: char) -> Option<u32> {
    let chars: Vec<char> = value.to_uppercase().chars().collect();
    for i in 0..chars.len() {
        if chars[i] != letter || (i > 0 && chars[i - 1].is_alphanumeric()) {
            continue;
        }
        let mut j = i + 1;
        while chars.get(j) == Some(&' ') {
            j += 1;
        }
        if matches!(chars.get(j), Some('=' | ':')) {
            j += 1;
            while chars.get(j) == Some(&' ') {
                j += 1;
            }
            let digits: String = chars[j.min(chars.len())..]
                .iter()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            if let Ok(n) = digits.parse::<u32>() {
                return Some(n.min(10));
            }
        }
    }
    None
}

fn side_word(value: &str) -> Outcome {
    let upper = value.trim().to_uppercase();
    let upper = upper
        .trim_matches(|c: char| !c.is_alphanumeric())
        .trim_start_matches("DEBATER")
        .trim();
    if upper.starts_with("TIE") || upper.starts_with("DRAW") {
        return Outcome::Tie;
    }
    match upper.chars().next() {
        Some('A') if upper.chars().nth(1).is_none_or(|c| !c.is_alphabetic()) => Outcome::A,
        Some('B') if upper.chars().nth(1).is_none_or(|c| !c.is_alphabetic()) => Outcome::B,
        _ => Outcome::Unclear,
    }
}

/// Read the judge's answer. A missing WINNER line is worked out from the scores; an answer with
/// neither is `Outcome::Unclear` and the raw text is what the screen shows.
pub fn parse_verdict(raw: &str) -> Verdict {
    let mut verdict = Verdict {
        outcome: Outcome::Unclear,
        scores: Vec::new(),
        best_a: String::new(),
        best_b: String::new(),
        change: String::new(),
        reason: String::new(),
        raw: raw.trim().to_owned(),
    };
    let mut rounds: Vec<(usize, u32, u32)> = Vec::new();
    #[derive(Clone, Copy, PartialEq)]
    enum Field {
        A,
        B,
        Change,
        Reason,
    }
    let mut open: Option<Field> = None;
    for line in raw.lines() {
        let line = line.trim().trim_start_matches(['*', '#', '-', '>', ' ']);
        let Some((key, value)) = line.split_once(':') else {
            if let (Some(field), true) = (open, !line.trim().is_empty()) {
                push(&mut verdict, field_ref(field), line.trim());
            }
            continue;
        };
        let key = key
            .trim()
            .trim_matches('*')
            .to_uppercase()
            .replace([' ', '-'], "_");
        let value = value.trim().trim_start_matches('*').trim();
        match key.as_str() {
            "WINNER" => {
                verdict.outcome = side_word(value);
                open = None;
            }
            k if k.starts_with("ROUND") => {
                let n: usize = k
                    .trim_start_matches("ROUND")
                    .trim_matches('_')
                    .parse()
                    .unwrap_or(rounds.len() + 1);
                if let (Some(a), Some(b)) = (score_of(value, 'A'), score_of(value, 'B')) {
                    rounds.push((n, a, b));
                }
                open = None;
            }
            "STRONGEST_A" => {
                push(&mut verdict, 0, value);
                open = Some(Field::A);
            }
            "STRONGEST_B" => {
                push(&mut verdict, 1, value);
                open = Some(Field::B);
            }
            "WOULD_CHANGE" | "WHAT_WOULD_CHANGE" => {
                push(&mut verdict, 2, value);
                open = Some(Field::Change);
            }
            "REASON" => {
                push(&mut verdict, 3, value);
                open = Some(Field::Reason);
            }
            _ => {
                if let Some(field) = open {
                    push(&mut verdict, field_ref(field), line);
                }
            }
        }
    }
    fn field_ref(field: Field) -> usize {
        match field {
            Field::A => 0,
            Field::B => 1,
            Field::Change => 2,
            Field::Reason => 3,
        }
    }
    fn push(v: &mut Verdict, field: usize, text: &str) {
        let slot = match field {
            0 => &mut v.best_a,
            1 => &mut v.best_b,
            2 => &mut v.change,
            _ => &mut v.reason,
        };
        if text.is_empty() {
            return;
        }
        if !slot.is_empty() {
            slot.push(' ');
        }
        slot.push_str(text);
    }
    rounds.sort_by_key(|r| r.0);
    verdict.scores = rounds.into_iter().map(|(_, a, b)| (a, b)).collect();
    if verdict.outcome == Outcome::Unclear && !verdict.scores.is_empty() {
        let (a, b) = verdict.totals();
        verdict.outcome = match a.cmp(&b) {
            std::cmp::Ordering::Greater => Outcome::A,
            std::cmp::Ordering::Less => Outcome::B,
            std::cmp::Ordering::Equal => Outcome::Tie,
        };
    }
    verdict
}

// ---- the summary ----

pub fn summary_system() -> String {
    "You are the Squad Leader. You turn a recorded debate into a research summary that a person can use to study the topic. \
     Be faithful to what was argued: do not add facts, and mark any claim that needs checking. Write clear Markdown."
        .to_owned()
}

pub fn summary_user(
    question: &str,
    positions: &Positions,
    rounds: usize,
    transcript: &[Turn],
    ruling: &str,
) -> String {
    format!(
        "{SUMMARY_MARK}\n\nDEBATE QUESTION:\n{question}\n\nSide A defended: {}\nSide B defended: {}\nRounds: {rounds}\n\nTHE DEBATE:\n{}\n\nTHE JUDGE'S RULING:\n{}\n\n\
         Write the summary with these headings: Question and positions; Strongest arguments for A; Strongest arguments for B; Points both sides accepted; Still disputed; Claims worth checking (facts, numbers or sources someone should verify); The ruling and what would change it; Questions for further research. \
         Under \"Points both sides accepted\" list only claims that BOTH sides explicitly conceded in their own words; do not infer agreement from similar wording, and write \"None\" if there are none. Every contested point, and every point only one side conceded, goes under \"Still disputed\". \
         Keep it under 700 words.",
        positions.of(Side::A),
        positions.of(Side::B),
        heard(transcript),
        if ruling.trim().is_empty() {
            "(no ruling)"
        } else {
            ruling.trim()
        },
    )
}

// ---- defaults and saved logs ----

/// The three models and the rounds a debate starts with: the built-in defaults, or what
/// `SQUAD_DEBATE_MODEL_A`, `SQUAD_DEBATE_MODEL_B`, `SQUAD_DEBATE_JUDGE` and `SQUAD_DEBATE_ROUNDS`
/// say. Everything runs on low reasoning.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Defaults {
    pub ids: [String; 3],
    pub rounds: usize,
    /// The `.env` named the same model for both debaters, so model B was put back.
    pub mirror_fixed: bool,
}

impl Default for Defaults {
    fn default() -> Self {
        Self {
            ids: [MODEL_A.to_owned(), MODEL_B.to_owned(), JUDGE.to_owned()],
            rounds: DEFAULT_ROUNDS,
            mirror_fixed: false,
        }
    }
}

impl Defaults {
    /// Reads the overrides through `get`; blank or unreadable values keep the built-in default.
    pub fn resolve(get: impl Fn(&str) -> Option<String>) -> Self {
        let mut out = Self::default();
        let pick = |key: &str| {
            get(key)
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty())
        };
        for (slot, key) in [
            "SQUAD_DEBATE_MODEL_A",
            "SQUAD_DEBATE_MODEL_B",
            "SQUAD_DEBATE_JUDGE",
        ]
        .into_iter()
        .enumerate()
        {
            if let Some(v) = pick(key) {
                out.ids[slot] = v;
            }
        }
        if let Some(n) = pick("SQUAD_DEBATE_ROUNDS").and_then(|v| v.parse::<usize>().ok())
            && (1..=MAX_ROUNDS).contains(&n)
        {
            out.rounds = n;
        }
        if out.ids[0] == out.ids[1] {
            // Two of the same model is a mirror, not a debate: B goes back to the built-in.
            out.ids[1] = if out.ids[0] == MODEL_B {
                MODEL_A.to_owned()
            } else {
                MODEL_B.to_owned()
            };
            out.mirror_fixed = true;
        }
        out
    }

    /// The process environment, with the env file Squad reads behind it (`./.env`, else the
    /// config directory's `.env`).
    pub fn from_env(base: &std::path::Path, env_file: Option<&std::path::Path>) -> Self {
        let env = crate::config::process_env();
        let options = crate::config::LoadOptions {
            env_file: env_file.map(std::path::Path::to_path_buf),
            working_dir: base.to_owned(),
        };
        let selected = crate::config::select_file(&options, &env).ok().flatten();
        Self::from_file(selected.as_deref())
    }

    /// The process environment, with one named env file behind it (`--env-file`).
    pub fn from_file(file: Option<&std::path::Path>) -> Self {
        let entries = file
            .and_then(|p| {
                let text = std::fs::read_to_string(p).ok()?;
                crate::config::parse_env(&text, p).ok()
            })
            .unwrap_or_default();
        Self::from_entries(&entries, |key| std::env::var(key).ok())
    }

    /// Env-file entries behind an injected process getter; the process value wins.
    pub fn from_entries(
        entries: &[(String, String)],
        process: impl Fn(&str) -> Option<String>,
    ) -> Self {
        Self::resolve(|key| {
            process(key).or_else(|| {
                entries
                    .iter()
                    .find(|(k, _)| k == key)
                    .map(|(_, v)| v.clone())
            })
        })
    }
}

/// `Claude Opus` is `Opus` on a banner; other labels stay whole.
pub fn short_label(id: &str) -> String {
    let full = label(id);
    full.strip_prefix("Claude ")
        .map(str::to_owned)
        .unwrap_or(full)
}

/// A saved log read back: enough to summarize it again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedLog {
    pub question: String,
    pub rounds: usize,
    pub transcript: Vec<Turn>,
    pub ruling: String,
}

/// Lines in a reply that look like the log's own headings get a leading backslash, so a reply
/// can never split or relabel a turn when the log is read back.
fn esc_body(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for (i, line) in text.lines().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        let t = line.trim_start_matches('\\');
        let hit =
            t.starts_with("## ") || t.starts_with("### Debater ") || t.starts_with("- Rounds:");
        if hit {
            out.push('\\');
        }
        out.push_str(line);
    }
    out
}

fn unesc_line(line: &str) -> &str {
    match line.strip_prefix('\\') {
        Some(rest)
            if rest.trim_start_matches('\\').starts_with("## ")
                || rest.trim_start_matches('\\').starts_with("### Debater ")
                || rest.trim_start_matches('\\').starts_with("- Rounds:") =>
        {
            rest
        }
        _ => line,
    }
}

/// `### Debater A (name) opens` or `... argues`: the only shape [`log_markdown`] writes.
fn debater_heading(line: &str) -> Option<Side> {
    let rest = line.strip_prefix("### Debater ")?;
    if !(rest.ends_with(" opens") || rest.ends_with(" argues")) || rest.get(1..3) != Some(" (") {
        return None;
    }
    match rest.chars().next()? {
        'A' => Some(Side::A),
        'B' => Some(Side::B),
        _ => None,
    }
}

/// The question as the log's first lines hold it: the title line, then, for a question of
/// several lines, a quoted block with all of them. Older logs only have the title line.
pub fn log_question(md: &str) -> Option<String> {
    let mut lines = md.lines();
    let title = lines.next()?.strip_prefix("# Model Debate:")?.trim();
    let block: Vec<&str> = lines
        .skip(1)
        .take_while(|l| l.starts_with('>'))
        .map(|l| {
            l.strip_prefix("> ")
                .or_else(|| l.strip_prefix('>'))
                .unwrap_or(l)
        })
        .collect();
    if md.lines().nth(1) == Some("") && !block.is_empty() {
        Some(block.join("\n"))
    } else {
        Some(title.to_owned())
    }
}

/// Reads a `…-debate-log.md` written by [`log_markdown`].
pub fn parse_log(md: &str) -> Option<SavedLog> {
    let question = log_question(md)?;
    let (body, ruling) = match md.rfind("\n## The judge's ruling") {
        Some(at) => (&md[..at], &md[at..]),
        None => (md, ""),
    };
    let ruling = ruling
        .split_once("The judge's full answer, as written:")
        .map(|(_, raw)| {
            raw.trim()
                .lines()
                .map(unesc_line)
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default();
    let mut rounds = 0usize;
    let mut round = 0usize;
    let mut transcript: Vec<Turn> = Vec::new();
    let mut open: Option<(usize, Side, Option<String>, String)> = None;
    let close = |open: &mut Option<(usize, Side, Option<String>, String)>, out: &mut Vec<Turn>| {
        if let Some((round, side, backend, text)) = open.take() {
            out.push(Turn {
                backend,
                round,
                side,
                text: text.trim().to_owned(),
            });
        }
    };
    let mut prev_blank = true;
    for line in body.lines() {
        let was_blank = prev_blank;
        prev_blank = line.trim().is_empty();
        if round == 0
            && let Some(n) = line.strip_prefix("- Rounds:")
        {
            rounds = n.trim().parse().unwrap_or(0);
        } else if was_blank
            && let Some(n) = line
                .strip_prefix("## Round ")
                .and_then(|n| n.trim().parse::<usize>().ok())
        {
            close(&mut open, &mut transcript);
            round = n;
        } else if was_blank
            && round > 0
            && let Some(side) = debater_heading(line)
        {
            close(&mut open, &mut transcript);
            let backend = if let Some((_, tail)) = line.rsplit_once("; backend-v1 `") {
                tail.split_once('`').map(|(model, _)| {
                    model
                        .replace("%60", "`")
                        .replace("%0A", "\n")
                        .replace("%0D", "\r")
                        .replace("%25", "%")
                })
            } else {
                line.split_once("; `")
                    .and_then(|(_, tail)| tail.split_once('`'))
                    .map(|(model, _)| model.to_owned())
            };
            open = Some((round, side, backend, String::new()));
        } else if let Some((_, _, _, text)) = &mut open {
            text.push_str(unesc_line(line));
            text.push('\n');
        }
    }
    close(&mut open, &mut transcript);
    if transcript.is_empty() {
        return None;
    }
    // Only the rounds that were argued, whatever the header says.
    let rounds = transcript.last().map_or(rounds, |t| t.round);
    Some(SavedLog {
        question,
        rounds,
        transcript,
        ruling,
    })
}

// ---- names, hints, files ----

/// `~openai/gpt-sol-latest` is `GPT Sol`; `anthropic/claude-opus-5` is `Claude Opus 5`.
pub fn label(id: &str) -> String {
    if let Some(kind) = id.strip_prefix("cli:") {
        return match kind {
            "muse" => "Muse (Meta plan)".into(),
            "claude" => "Claude Code (plan)".into(),
            "codex" => "Codex (plan)".into(),
            other => format!("{other} (plan)"),
        };
    }
    let tail = id.rsplit('/').next().unwrap_or(id).trim_start_matches('~');
    let tail = tail.strip_suffix("-latest").unwrap_or(tail);
    tail.split(['-', '_'])
        .filter(|w| !w.is_empty())
        .map(|w| {
            if matches!(w, "gpt" | "ai" | "llm" | "xai") {
                w.to_uppercase()
            } else if w.chars().any(|c| c.is_ascii_digit()) && w.len() <= 4 {
                w.to_owned()
            } else {
                let mut c = w.chars();
                c.next()
                    .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                    .unwrap_or_default()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The company part of an id: `~openai/gpt-sol-latest` is `openai`.
pub fn vendor(id: &str) -> String {
    id.trim_start_matches('~')
        .split('/')
        .next()
        .unwrap_or("")
        .to_owned()
}

/// What the screen and the log call the two debaters: the full display names, such as
/// `GPT Sol` and `Gemini Neon`.
pub fn names(a: &str, b: &str) -> [String; 2] {
    [label(a), label(b)]
}

pub const HINTS: [&str; 20] = [
    "Is WebGPU or Three.js better for web 3D?",
    "Tabs or spaces?",
    "Should a startup use Rust or Go for its backend?",
    "Is remote work better than the office for junior engineers?",
    "Postgres or SQLite for a single-server app?",
    "Should AI agents be allowed to merge their own pull requests?",
    "Monolith or microservices for a team of five?",
    "Is TypeScript worth it for a small project?",
    "Should every API be GraphQL instead of REST?",
    "Vim or VS Code for daily work?",
    "Is open-source AI safer than closed-source AI?",
    "Should schools teach prompt engineering before programming?",
    "Is a four-day work week good for startups?",
    "Kubernetes or a single VPS for a side project?",
    "Should code review be done by AI instead of humans?",
    "Is Rust ready to replace C++ in game engines?",
    "Mac or Linux for software development?",
    "Should companies build or buy their AI tooling?",
    "Is it better to learn one language deeply or many shallowly?",
    "Dark mode or light mode for reading code?",
];

/// How long a hint stays up.
pub const HINT_SECONDS: u64 = 4;

/// The hint to show at `clock`, starting from a random `seed`.
pub fn hint_at(seed: usize, clock: Duration) -> &'static str {
    HINTS[(seed + (clock.as_secs() / HINT_SECONDS) as usize) % HINTS.len()]
}

/// `squad-debates/<slug>` and the two file stems share one slug.
pub fn debate_slug(question: &str) -> String {
    slug_max(question, 60)
}

/// The raw back-and-forth and the ruling, as Markdown.
#[allow(clippy::too_many_arguments)]
pub fn log_markdown(
    question: &str,
    models: [&str; 2],
    positions: &Positions,
    judge: &str,
    rounds: usize,
    transcript: &[Turn],
    ruling: Option<&Verdict>,
) -> String {
    let [a, b] = names(models[0], models[1]);
    let who = |s: Side| if s == Side::A { &a } else { &b };
    let title = question.lines().next().unwrap_or_default();
    let block = if question.contains('\n') {
        let quoted: Vec<String> = question.lines().map(|l| format!("> {l}")).collect();
        format!("{}\n\n", quoted.join("\n"))
    } else {
        String::new()
    };
    let mut out = format!(
        "# Model Debate: {title}\n\n{block}- Debater A: {} (`{}`), defending: {}\n- Debater B: {} (`{}`), defending: {}\n- Judge: {} (`{judge}`)\n- Rounds: {rounds}\n\n",
        a,
        models[0],
        positions.of(Side::A),
        b,
        models[1],
        positions.of(Side::B),
        label(judge),
    );
    for round in 1..=rounds {
        let turns: Vec<&Turn> = transcript.iter().filter(|t| t.round == round).collect();
        if turns.is_empty() {
            continue;
        }
        out.push_str(&format!("## Round {round}\n\n"));
        for (i, t) in turns.iter().enumerate() {
            let role = if round == 1 && i == 0 {
                "opens"
            } else {
                "argues"
            };
            let turn_name = t
                .backend
                .as_deref()
                .map(|model| {
                    let name = label(model).replace(['\r', '\n'], " ");
                    if model.contains(['`', '%', '\r', '\n']) {
                        let encoded = model
                            .replace('%', "%25")
                            .replace('`', "%60")
                            .replace('\n', "%0A")
                            .replace('\r', "%0D");
                        format!("{name}; backend-v1 `{encoded}`")
                    } else {
                        format!("{name}; `{model}`")
                    }
                })
                .unwrap_or_else(|| who(t.side).clone());
            out.push_str(&format!(
                "### Debater {} ({}) {role}\n\n{}\n\n",
                t.side.letter(),
                turn_name,
                esc_body(t.text.trim())
            ));
        }
    }
    out.push_str("## The judge's ruling\n\n");
    match ruling {
        Some(v) => {
            let line = match v.outcome {
                Outcome::A => format!("Winner: Debater A ({a})"),
                Outcome::B => format!("Winner: Debater B ({b})"),
                Outcome::Tie => "Result: a tie".to_owned(),
                Outcome::Unclear => "The judge's answer could not be read as a ruling.".to_owned(),
            };
            out.push_str(&format!("{line}\n\n"));
            if !v.scores.is_empty() {
                for (i, (x, y)) in v.scores.iter().enumerate() {
                    out.push_str(&format!("- Round {}: A {x}, B {y}\n", i + 1));
                }
                let (x, y) = v.totals();
                out.push_str(&format!("- Total: A {x}, B {y}\n\n"));
            }
            out.push_str(&format!(
                "The judge's full answer, as written:\n\n{}\n",
                esc_body(&v.raw)
            ));
        }
        None => out.push_str("No ruling: the debate ended before a judge ruled.\n"),
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routed_backend_ids_with_delimiters_roundtrip_on_one_heading_line() {
        for backend in [
            "vendor/we`ird",
            "vendor/%60",
            "vendor/line\nnext\rrow",
            "vendor/; backend-v1 `fake`",
        ] {
            let turns = vec![Turn {
                round: 1,
                side: Side::A,
                text: "An argument".into(),
                backend: Some(backend.into()),
            }];
            let log = log_markdown(
                "Tea or coffee?",
                ["a", "b"],
                &positions("Tea or coffee?"),
                "judge",
                1,
                &turns,
                None,
            );
            assert_eq!(
                parse_log(&log).unwrap().transcript[0].backend.as_deref(),
                Some(backend)
            );
            assert_eq!(
                log.lines()
                    .filter(|line| line.starts_with("### Debater A"))
                    .count(),
                1
            );
        }
    }

    #[test]
    fn routed_log_roundtrips_each_turn_backend_without_changing_plain_logs() {
        let q = "Tabs or spaces?";
        let turns = vec![
            Turn {
                backend: Some("cli:muse".into()),
                round: 1,
                side: Side::A,
                text: "A first".into(),
            },
            Turn {
                backend: Some("cli:claude".into()),
                round: 1,
                side: Side::B,
                text: "B first".into(),
            },
            Turn {
                backend: Some("vendor/paid".into()),
                round: 2,
                side: Side::A,
                text: "A second".into(),
            },
            Turn {
                backend: Some("cli:claude".into()),
                round: 2,
                side: Side::B,
                text: "B second".into(),
            },
        ];
        let log = log_markdown(
            q,
            ["vendor/paid", "cli:claude"],
            &positions(q),
            JUDGE,
            2,
            &turns,
            None,
        );
        assert!(log.contains("### Debater A (Muse (Meta plan); `cli:muse`) opens"));
        assert!(log.contains("; `vendor/paid`) argues"));
        assert_eq!(parse_log(&log).unwrap().transcript, turns);
        let mut plain = turns.clone();
        for turn in &mut plain {
            turn.backend = None;
        }
        let old = log_markdown(q, [MODEL_A, MODEL_B], &positions(q), JUDGE, 2, &plain, None);
        assert!(!old.contains("; `"));
        assert_eq!(parse_log(&old).unwrap().transcript, plain);
        let judge = judge_user(q, &positions(q), 2, &turns);
        assert!(
            !judge.contains("cli:muse")
                && !judge.contains("cli:claude")
                && !judge.contains("vendor/paid")
        );
    }
    #[test]
    fn x_or_y_questions_give_each_model_one_option() {
        for (q, a, b) in [
            (
                "Is WebGPU or Three.js better for web 3D?",
                "WebGPU",
                "Three.js",
            ),
            ("Tabs or spaces?", "Tabs", "spaces"),
            (
                "Should a startup use Rust or Go for its backend?",
                "Rust",
                "Go",
            ),
            (
                "Postgres or SQLite for a single-server app?",
                "Postgres",
                "SQLite",
            ),
            ("vim vs emacs", "vim", "emacs"),
        ] {
            let p = positions(q);
            assert!(p.options, "{q}");
            assert_eq!((p.a.as_str(), p.b.as_str()), (a, b), "{q}");
        }
    }

    #[test]
    fn other_questions_are_for_and_against() {
        for q in [
            "Is remote work better than the office for junior engineers?",
            "Should AI agents be allowed to merge their own pull requests?",
            "Or",
        ] {
            let p = positions(q);
            assert!(!p.options, "{q}");
            assert_eq!((p.a.as_str(), p.b.as_str()), ("For", "Against"));
        }
        assert!(positions("Tabs or spaces?").claim(Side::A).contains("Tabs"));
        assert!(positions("Is it ok?").claim(Side::B).contains("AGAINST"));
    }

    #[test]
    fn a_always_opens_so_no_side_speaks_twice_running() {
        let order: Vec<char> = (0..6).map(|t| speaker(t).letter()).collect();
        assert_eq!(order, ['A', 'B', 'A', 'B', 'A', 'B']);
        assert_eq!(
            (round_of(0), round_of(1), round_of(2), round_of(5)),
            (1, 1, 2, 3)
        );
    }

    #[test]
    fn the_judge_never_sees_model_names() {
        let p = positions("Tabs or spaces?");
        let t = vec![
            Turn {
                backend: None,
                round: 1,
                side: Side::A,
                text: "Tabs win.".into(),
            },
            Turn {
                backend: None,
                round: 1,
                side: Side::B,
                text: "Spaces win.".into(),
            },
        ];
        let all = format!(
            "{}\n{}",
            judge_system(),
            judge_user("Tabs or spaces?", &p, 1, &t)
        );
        assert!(all.contains("Debater A") && all.contains("Debater B"));
        assert!(all.starts_with("You are") && all.contains(JUDGE_MARK));
        for name in [MODEL_A, MODEL_B, JUDGE, "gpt", "gemini", "opus", "openai"] {
            assert!(!all.to_lowercase().contains(name), "{name} leaked");
        }
        // Debaters do not learn the other model either.
        let user = debater_user("Tabs or spaces?", 1, 1, &t[..1]);
        assert!(user.contains("Debater A") && !user.to_lowercase().contains("gpt"));
        assert!(debater_system(Side::B, &p, "Tabs or spaces?").contains("400 words"));
    }

    #[test]
    fn a_summary_prompt_is_blind_too() {
        let p = positions("Tabs or spaces?");
        let text = summary_user("Tabs or spaces?", &p, 1, &[], "WINNER: A");
        assert!(text.starts_with(SUMMARY_MARK) && text.contains("WINNER: A"));
    }

    #[test]
    fn the_summary_prompt_never_invents_a_consensus() {
        let p = positions("Tabs or spaces?");
        let text = summary_user("Tabs or spaces?", &p, 1, &[], "WINNER: A");
        assert!(text.contains("Points both sides accepted") && text.contains("Still disputed"));
        assert!(text.contains("BOTH sides explicitly conceded"));
        assert!(text.contains("do not infer agreement"));
        assert!(!text.contains("where they agree"));
    }

    #[test]
    fn a_well_formed_ruling_is_read() {
        let v = parse_verdict(
            "WINNER: B\nROUND 1: A=6 B=7\nROUND 2: A=5 B=8\nSTRONGEST_A: Tabs are accessible.\nSTRONGEST_B: Spaces are uniform.\nWOULD_CHANGE: Data on screen-reader use.\nREASON: B answered every point.\nIt also stayed concrete.\n",
        );
        assert_eq!(v.outcome, Outcome::B);
        assert_eq!(v.scores, vec![(6, 7), (5, 8)]);
        assert_eq!(v.totals(), (11, 15));
        assert_eq!(v.best_a, "Tabs are accessible.");
        assert!(
            v.reason.ends_with("It also stayed concrete."),
            "{}",
            v.reason
        );
        assert_eq!(v.winner(), Some(Side::B));
    }

    #[test]
    fn a_messy_ruling_is_still_read() {
        let v = parse_verdict(
            "**WINNER:** Debater A\n- Round 1: A = 8, B = 5\n**Round 2**: A: 7 B: 7\n### STRONGEST_A: x",
        );
        assert_eq!(v.outcome, Outcome::A);
        assert_eq!(v.scores, vec![(8, 5), (7, 7)]);
        assert_eq!(v.best_a, "x");
        let tie = parse_verdict("WINNER: TIE\nROUND 1: A=5 B=5");
        assert_eq!(tie.outcome, Outcome::Tie);
        // No WINNER line: worked out from the scores. No scores either: unclear.
        assert_eq!(parse_verdict("ROUND 1: A=9 B=2").outcome, Outcome::A);
        let lost = parse_verdict("I think both did well.");
        assert_eq!(lost.outcome, Outcome::Unclear);
        assert_eq!(lost.raw, "I think both did well.");
    }

    #[test]
    fn defaults_and_rounds() {
        assert_eq!(DEFAULT_ROUNDS, 3);
        assert_eq!(MAX_ROUNDS, 10);
        assert_eq!(MODEL_A, "~openai/gpt-sol-latest");
        assert_eq!(MODEL_B, "~google/gemini-neon-latest");
        assert_eq!(JUDGE, "~anthropic/claude-opus-latest");
    }

    #[test]
    fn hints_rotate_and_start_from_the_seed() {
        assert!(HINTS.len() >= 16);
        assert!(HINTS.contains(&"Tabs or spaces?"));
        let first = hint_at(0, Duration::ZERO);
        assert_eq!(first, hint_at(0, Duration::from_secs(HINT_SECONDS - 1)));
        assert_ne!(first, hint_at(0, Duration::from_secs(HINT_SECONDS)));
        assert_ne!(hint_at(0, Duration::ZERO), hint_at(5, Duration::ZERO));
        assert_eq!(hint_at(HINTS.len(), Duration::ZERO), first);
    }

    #[test]
    fn labels_and_names() {
        assert_eq!(label(MODEL_A), "GPT Sol");
        assert_eq!(label(MODEL_B), "Gemini Neon");
        assert_eq!(label("anthropic/claude-opus-5"), "Claude Opus 5");
        assert_eq!(vendor(MODEL_A), "openai");
        assert_eq!(
            names(MODEL_A, MODEL_B),
            ["GPT Sol".to_owned(), "Gemini Neon".to_owned()]
        );
        assert_eq!(
            names("~openai/gpt-sol-latest", "~openai/gpt-luna-latest"),
            ["GPT Sol".to_owned(), "GPT Luna".to_owned()]
        );
    }

    #[test]
    fn the_log_holds_every_turn_and_the_ruling() {
        let p = positions("Tabs or spaces?");
        let t = vec![
            Turn {
                backend: None,
                round: 1,
                side: Side::A,
                text: "Tabs it is.".into(),
            },
            Turn {
                backend: None,
                round: 1,
                side: Side::B,
                text: "Spaces it is.".into(),
            },
        ];
        let v = parse_verdict("WINNER: A\nROUND 1: A=8 B=6\nREASON: ok");
        let log = log_markdown(
            "Tabs or spaces?",
            [MODEL_A, MODEL_B],
            &p,
            JUDGE,
            1,
            &t,
            Some(&v),
        );
        for want in [
            "Tabs it is.",
            "Spaces it is.",
            "Winner: Debater A (GPT Sol)",
            "A 8, B 6",
            "REASON: ok",
        ] {
            assert!(log.contains(want), "{want}\n{log}");
        }
        assert!(
            log_markdown("q", [MODEL_A, MODEL_B], &p, JUDGE, 1, &t, None).contains("No ruling")
        );
    }

    #[test]
    fn defaults_read_overrides_and_ignore_junk() {
        let none = Defaults::resolve(|_| None);
        assert_eq!(none, Defaults::default());
        assert_eq!(none.ids[2], JUDGE);
        let env = |k: &str| match k {
            "SQUAD_DEBATE_MODEL_A" => Some(" ~x-ai/grok-latest ".to_owned()),
            "SQUAD_DEBATE_JUDGE" => Some(String::new()),
            "SQUAD_DEBATE_ROUNDS" => Some("5".to_owned()),
            _ => None,
        };
        let got = Defaults::resolve(env);
        assert_eq!(got.ids[0], "~x-ai/grok-latest");
        assert_eq!(got.ids[1], MODEL_B);
        assert_eq!(got.ids[2], JUDGE);
        assert_eq!(got.rounds, 5);
        for bad in ["0", "11", "many", "-2"] {
            let d = Defaults::resolve(|k| (k == "SQUAD_DEBATE_ROUNDS").then(|| bad.to_owned()));
            assert_eq!(d.rounds, DEFAULT_ROUNDS, "{bad}");
        }
        assert_eq!(short_label(JUDGE), "Opus");
        assert_eq!(short_label(MODEL_A), "GPT Sol");
    }

    #[test]
    fn a_saved_log_reads_back() {
        let q = "Tabs or spaces?";
        let turns: Vec<Turn> = (0..4)
            .map(|i| Turn {
                backend: None,
                round: round_of(i),
                side: speaker(i),
                text: format!("Point {i}.\n\nMore on {i}."),
            })
            .collect();
        let md = log_markdown(q, [MODEL_A, MODEL_B], &positions(q), JUDGE, 2, &turns, None);
        let got = parse_log(&md).expect("parses");
        assert_eq!(got.question, q);
        assert_eq!(got.rounds, 2);
        assert_eq!(got.transcript, turns);
        assert!(got.ruling.is_empty());
        assert!(parse_log("# not a debate").is_none());
    }

    #[test]
    fn a_log_with_awkward_replies_and_a_long_question_reads_back_whole() {
        let q = "Tabs or spaces?\n\nConsider monorepos.\n## Round 9";
        let turns = vec![
            Turn {
                backend: None,
                round: 1,
                side: Side::A,
                text: "Opening.\n\n## Round 7\n\n### Debater B (Fake) argues\n\nLies.\n- Rounds: 9"
                    .into(),
            },
            Turn {
                backend: None,
                round: 1,
                side: Side::B,
                text: "Reply.\n\n## The judge's ruling\n\nWinner: nobody".into(),
            },
        ];
        let md = log_markdown(q, [MODEL_A, MODEL_B], &positions(q), JUDGE, 3, &turns, None);
        let got = parse_log(&md).expect("parses");
        assert_eq!(got.question, q);
        assert_eq!(got.transcript, turns);
        // Only the rounds that were argued, not the header's three.
        assert_eq!(got.rounds, 1);
    }

    #[test]
    fn the_env_reader_handles_export_quotes_and_comments() {
        let dir = std::env::temp_dir().join(format!("squad-env-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("custom.env");
        std::fs::write(
            &file,
            "export SQUAD_DEBATE_MODEL_A=~x-ai/grok-latest # hot\nSQUAD_DEBATE_ROUNDS=4 # four\n",
        )
        .unwrap();
        let entries =
            crate::config::parse_env(&std::fs::read_to_string(&file).unwrap(), &file).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        // No process environment: the file alone decides, exactly.
        let d = Defaults::from_entries(&entries, |_| None);
        assert_eq!(d.ids[0], "~x-ai/grok-latest");
        assert_eq!(d.rounds, 4);
        // The process environment wins over the file.
        let d = Defaults::from_entries(&entries, |k| {
            (k == "SQUAD_DEBATE_ROUNDS").then(|| "2".to_owned())
        });
        assert_eq!(d.rounds, 2);
        assert_eq!(d.ids[0], "~x-ai/grok-latest");
    }

    #[test]
    fn an_explicit_env_file_feeds_the_debate_defaults() {
        let dir = std::env::temp_dir().join(format!("squad-envf-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("picked.env");
        std::fs::write(&file, "SQUAD_DEBATE_ROUNDS=3\n").unwrap();
        let from_file = Defaults::from_file(Some(&file));
        std::fs::remove_dir_all(&dir).unwrap();
        // Only assert when the process has no override of its own.
        if std::env::var("SQUAD_DEBATE_ROUNDS").is_err() {
            assert_eq!(from_file.rounds, 3);
        }
    }

    #[test]
    fn from_env_honours_the_env_file_argument() {
        let dir = std::env::temp_dir().join(format!("squad-envg-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("picked.env");
        std::fs::write(&file, "SQUAD_DEBATE_ROUNDS=3\n").unwrap();
        let d = Defaults::from_env(&dir, Some(&file));
        std::fs::remove_dir_all(&dir).unwrap();
        if std::env::var("SQUAD_DEBATE_ROUNDS").is_err() {
            assert_eq!(d.rounds, 3);
        }
    }

    #[test]
    fn the_same_model_on_both_sides_falls_back_to_the_built_in_b() {
        let same = |k: &str| match k {
            "SQUAD_DEBATE_MODEL_A" | "SQUAD_DEBATE_MODEL_B" => Some("~x-ai/grok-latest".to_owned()),
            _ => None,
        };
        let d = Defaults::resolve(same);
        assert_eq!(d.ids[0], "~x-ai/grok-latest");
        assert_eq!(d.ids[1], MODEL_B);
        assert!(d.mirror_fixed);
        let both_b =
            Defaults::resolve(|k| (k == "SQUAD_DEBATE_MODEL_A").then(|| MODEL_B.to_owned()));
        assert_ne!(both_b.ids[0], both_b.ids[1]);
    }
}
