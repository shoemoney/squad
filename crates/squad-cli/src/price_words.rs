//! What the price screen says, shared by the terminal and the web page. The MCP server keeps
//! the engine's notes as they are.
use crate::{
    cli_seats::{CliKind, plan::SeatQuote},
    engine::{AskEv, CombineEv, Ev, Kind, MemberEv, RuleEv},
    modes::Mode,
};

/// The one money line when the whole quote is $0 because it runs on plans.
pub fn free_line(seats: Option<&SeatQuote>, total: u64) -> Option<String> {
    let count = seats?
        .cli
        .iter()
        .filter(|l| l.who != crate::ask::QUOTE_LABEL)
        .count();
    let s = if count == 1 { "seat" } else { "seats" };
    (total == 0 && count > 0)
        .then(|| format!("Free: $0 on OpenRouter. {count} {s} on your plans; uses plan quota."))
}

/// Reviews are not PRDs.
pub fn words(mode: Mode, text: &str) -> String {
    if !matches!(mode, Mode::Review | Mode::Design) {
        return text.to_owned();
    }
    // A path keeps its name: /work/PRD-tools is no review.
    text.split_inclusive(char::is_whitespace)
        .map(|word| match word.contains('/') {
            true => word.to_owned(),
            false => word.replace("PRDs", "reviews").replace("PRD", "review"),
        })
        .collect()
}

/// The engine's own words are shared with the MCP server, so the screens reword them on the
/// way in. What a model wrote is left alone.
pub fn event(mode: Mode, ev: &mut Ev) {
    let say = |text: &mut String| *text = words(mode, text);
    match ev {
        Ev::Failed { message, .. } => say(message),
        Ev::Member(_, ev) | Ev::Attack(_, ev) => match ev {
            MemberEv::Prompt { label, .. } => say(label),
            MemberEv::Retrying(note) | MemberEv::SatOut(note) => say(note),
            MemberEv::Done { warning, .. } => warning.iter_mut().for_each(say),
            MemberEv::Failed { reason, .. } => say(reason),
            _ => {}
        },
        Ev::Combine(ev) => match ev {
            CombineEv::Prompt { label, .. } => say(label),
            CombineEv::Retrying(note) => say(note),
            CombineEv::Done { warning, .. } => warning.iter_mut().for_each(say),
            CombineEv::Failed { reason, .. } => say(reason),
            _ => {}
        },
        Ev::Rule(ev) => match ev {
            RuleEv::Prompt { label, .. } => say(label),
            RuleEv::Retrying(note) => say(note),
            RuleEv::Done {
                kept_v1, warning, ..
            } => kept_v1.iter_mut().chain(warning).for_each(say),
            RuleEv::Failed { reason, .. } => say(reason),
            _ => {}
        },
        Ev::Ask(ev) => match ev {
            AskEv::Retrying(note) => say(note),
            AskEv::Skipped { reason, .. } => say(reason),
            _ => {}
        },
        _ => {}
    }
}

/// The lines under the money line. `free` is whether [`free_line`] is shown; `code_tokens` is
/// the size the start screen shows.
pub fn notes(
    seats: Option<&SeatQuote>,
    notes: &[String],
    free: bool,
    mode: Mode,
    code_tokens: Option<u64>,
) -> Vec<String> {
    let mut out = seats.map_or_else(Vec::new, |s| seat_notes(s, free));
    // What is read sits right under who reads it.
    let code_at = out.len();
    let mut calls = None;
    let mut not_read = None;
    for note in notes {
        if note.starts_with("Not read: ") {
            not_read = Some(note.clone());
            continue;
        }
        if note.starts_with("CLI ") {
            calls = Some(words(mode, note));
            continue;
        }
        if free && note.starts_with("Typical cost:") {
            continue;
        }
        if let Some(line) = code_line(note, code_tokens).filter(|_| free) {
            out.insert(code_at, line);
        } else if let Some(rest) = note.strip_prefix("Possible plan call: ") {
            let paid = rest.split_once("$0 OpenRouter").map_or("", |(_, p)| p);
            let line =
                format!("An incomplete PRD is repaired once on the Squad Leader's plan, $0{paid}.");
            out.push(words(mode, &line));
        } else {
            // The total is pinned under the notes.
            out.push(words(
                mode,
                &note.replace("the worst case above", "the worst-case total below"),
            ));
        }
    }
    // Neither what was left out nor what is left of the day's calls may fall off a short screen.
    let read = usize::from(out.len() > code_at && out[code_at].starts_with("Code read:"));
    for line in [calls, not_read].into_iter().flatten() {
        out.insert(code_at + read, line);
    }
    out.iter().map(|line| whole_cents(line)).collect()
}

/// An estimate is not good to a hundredth of a cent. Every "about $X" becomes whole cents;
/// caps, worst cases and real costs are not estimates and keep their figures.
fn whole_cents(line: &str) -> String {
    let mut parts = line.split("about $");
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let end = part
            .find(|c: char| !c.is_ascii_digit() && c != '.')
            .unwrap_or(part.len());
        // A full stop that ends the sentence is not part of the figure.
        let figure = part[..end].trim_end_matches('.');
        match figure.parse::<f64>() {
            Ok(usd) if usd > 0.0 && usd < 0.01 => out.push_str("less than $0.01"),
            Ok(usd) => out.push_str(&format!("about ${usd:.2}")),
            Err(_) => out.push_str(&format!("about ${figure}")),
        }
        out.push_str(&part[figure.len()..]);
    }
    out
}

fn code_line(note: &str, tokens: Option<u64>) -> Option<String> {
    let rest = note.strip_prefix("Code pack: ")?;
    let (files, _) = rest.split_once(", about ")?;
    let files = match files.strip_prefix("1 files") {
        Some(lines) => format!("1 file{lines}"),
        None => files.to_owned(),
    };
    let tokens = crate::codepack::fmt_tokens(tokens?);
    Some(format!("Code read: {files}, about {tokens} tokens."))
}

fn seat_notes(seats: &SeatQuote, free: bool) -> Vec<String> {
    // The engine's notes end with one line per seat.
    let mut out = seats.notes();
    out.truncate(out.len().saturating_sub(seats.cli.len()));
    if free {
        out.retain(|n| n == crate::cli_seats::prove::MUSE_CONSENT);
        if let Some(n) = seats.savings.cli_typical {
            let n = crate::money::fmt_usd(n);
            out.insert(0, format!("On OpenRouter these seats would be about {n}."));
        }
    }
    for line in &seats.cli {
        let who = match line.who.as_str() {
            "gpt" => "GPT".to_owned(),
            who => {
                let mut chars = who.chars();
                chars.next().map_or_else(String::new, |first| {
                    first.to_uppercase().chain(chars).collect()
                })
            }
        };
        let words = seat_words(line.kind, &line.model, &line.effort);
        out.push(format!("{who}: {words}"));
    }
    out
}

/// What a plan seat runs, as the price screen and doctor say it.
pub fn seat_words(kind: CliKind, model: &str, effort: &str) -> String {
    let effort = if effort.contains(' ') {
        format!("effort {effort}")
    } else {
        format!("{effort} effort")
    };
    format!("{} plan, {model}, {effort}", kind.seat_name())
}

/// What happens after approval. Times are only given where they were measured: an idea's
/// writers at low effort, and a whole Code Review at high effort.
pub fn after(kind: Kind, asking: bool, mode: Mode, seats: Option<&SeatQuote>) -> String {
    let high = seats.is_some_and(|s| s.cli.iter().any(|l| l.effort.starts_with("high")));
    let idea = mode == Mode::Plan && !high;
    let text = match kind {
        Kind::Members if mode == Mode::Review && high => {
            "the reviewers write first, then you combine them. A whole review takes about 20 to 25 minutes."
        }
        Kind::Members if idea => {
            "the writers draft their PRDs in about 4 minutes; then you can combine them."
        }
        Kind::Members => "the writers draft their PRDs; then you can combine them.",
        Kind::Combine if asking && idea => {
            "the leader takes about 30 seconds to find where the writers disagreed, then asks up to 5 questions. Then it combines (usually 3-10 min)."
        }
        Kind::Combine if asking => {
            "the leader finds where the writers disagreed, asks up to 5 questions, then combines."
        }
        Kind::Combine if idea => {
            "the combine usually takes 3-10 min; then you choose Blow it up, build it, read it or exit."
        }
        Kind::Combine => {
            "the leader combines the PRDs; then you choose Blow it up, build it, read it or exit."
        }
        Kind::Blow if idea => {
            "Blow it up usually takes 5-10 min; then your plan is ready to build."
        }
        Kind::Blow => "the writers attack the Ultimate PRD, then the leader rules and rewrites it.",
        Kind::Retry(_) if idea => "the retry usually takes 1-4 min.",
        Kind::Retry(_) => "only that seat is called again.",
    };
    words(mode, &format!("After you approve: {text}"))
}

#[cfg(test)]
pub(crate) mod tests {
    #[test]
    fn a_free_quote_with_no_plan_seat_says_nothing_about_plans() {
        let mut none = seats("high");
        none.cli.clear();
        assert_eq!(super::free_line(Some(&none), 0), None);
    }

    #[test]
    fn estimates_are_whole_cents_and_caps_are_not_touched() {
        let notes = [
            "Typical cost: about $0.1404 (most runs land near this).",
            "If these seats were OpenRouter: about $0.0031 typical",
            "On OpenRouter these seats would be about $0.5144.",
            "Worst case up to $0.2734; spent $0.0831.",
        ]
        .map(str::to_owned);
        assert_eq!(
            super::notes(None, &notes, false, super::Mode::Plan, None),
            [
                "Typical cost: about $0.14 (most runs land near this).",
                "If these seats were OpenRouter: less than $0.01 typical",
                "On OpenRouter these seats would be about $0.51.",
                "Worst case up to $0.2734; spent $0.0831.",
            ]
        );
    }

    #[test]
    fn a_review_rewords_prds_but_never_a_path() {
        let said = "/work/PRD-tools is not a folder. No PRD written, two PRDs missing.";
        assert_eq!(
            words(Mode::Review, said),
            "/work/PRD-tools is not a folder. No review written, two reviews missing."
        );
        assert_eq!(words(Mode::Plan, said), said);
    }

    use super::*;
    use crate::cli_seats::plan::{CliLine, Savings};

    pub(crate) fn seats(effort: &str) -> SeatQuote {
        let line = |who: &str, kind, model: &str| CliLine {
            who: who.into(),
            kind,
            model: model.into(),
            version: "2.1.346 (Claude Code)".into(),
            effort: effort.into(),
        };
        SeatQuote {
            cli: vec![
                line("opus", CliKind::Claude, "claude-opus-5-6"),
                line("gemini", CliKind::Antigravity, "gemini-4-neon-high"),
                line("gpt", CliKind::Codex, "gpt-6.3-astra"),
            ],
            savings: Savings {
                baseline_typical: Some(1_070_000),
                cli_typical: Some(1_070_000),
                pct: Some(100),
                openrouter_typical: 0,
            },
        }
    }

    #[test]
    fn an_all_plan_quote_says_money_and_each_seat_once() {
        let s = seats("high");
        assert_eq!(
            free_line(Some(&s), 0).unwrap(),
            "Free: $0 on OpenRouter. 3 seats on your plans; uses plan quota."
        );
        assert_eq!(free_line(Some(&s), 1), None);
        assert_eq!(free_line(None, 0), None);
        let text = notes(
            Some(&s),
            &[
                "Code pack: 3 files, 1040 lines, about 25.7k tokens at most (x); read by 3 calls in this step, sent first so it can be cached.".into(),
                "Possible plan call: a PRD missing sections is repaired on the Squad Leader's plan (claude, low effort) · $0 OpenRouter".into(),
            ],
            true,
            Mode::Review,
            Some(20_000),
        );
        assert_eq!(
            text,
            [
                "On OpenRouter these seats would be about $1.07.",
                "Opus: Claude plan, claude-opus-5-6, high effort",
                "Gemini: Gemini plan, gemini-4-neon-high, high effort",
                "GPT: ChatGPT plan, gpt-6.3-astra, high effort",
                "Code read: 3 files, 1040 lines, about 20.0k tokens.",
                "An incomplete review is repaired once on the Squad Leader's plan, $0.",
            ]
        );
    }

    #[test]
    fn one_file_is_not_files() {
        let note = "Code pack: 1 files, 2 lines, about 9 tokens at most (x)";
        assert_eq!(
            super::code_line(note, Some(9)).unwrap(),
            "Code read: 1 file, 2 lines, about 9 tokens."
        );
    }

    #[test]
    fn a_mixed_quote_keeps_every_money_fact() {
        let pack = "Code pack: 1 files, 2 lines, about 9 tokens at most (x)".to_owned();
        let text = notes(
            Some(&seats("low")),
            &[
                pack.clone(),
                "Possible plan call: x · $0 OpenRouter; if that fails, the priced repair on OpenRouter".into(),
            ],
            false,
            Mode::Plan,
            Some(5),
        )
        .join("\n");
        for fact in [
            "3 seats on your plans · $0 OpenRouter · spends plan quota",
            "If these seats were OpenRouter: about $1.07 typical",
            "Estimated OpenRouter saving: $1.07 (100%)",
            "An incomplete PRD is repaired once on the Squad Leader's plan, $0; if that fails, the priced repair on OpenRouter.",
            &pack,
        ] {
            assert!(text.contains(fact), "{fact}\n{text}");
        }
        assert!(!text.contains("2.1.346"), "{text}");
    }

    #[test]
    fn the_time_promised_follows_the_mode_and_the_effort() {
        let (low, high) = (seats("low"), seats("high"));
        let after = |kind, mode, s| super::after(kind, false, mode, Some(s));
        assert!(after(Kind::Members, Mode::Plan, &low).contains("PRDs in about 4 minutes"));
        let review = after(Kind::Members, Mode::Review, &high);
        assert!(
            review.contains("A whole review takes about 20 to 25 minutes"),
            "{review}"
        );
        for (kind, mode, s) in [
            (Kind::Members, Mode::Review, &low),
            (Kind::Members, Mode::Feature, &high),
            (Kind::Combine, Mode::Review, &high),
            (Kind::Blow, Mode::Feature, &high),
        ] {
            let text = after(kind, mode, s);
            assert!(!text.contains("min"), "{text}");
            assert!(mode != Mode::Review || !text.contains("PRD"), "{text}");
        }
    }
}
