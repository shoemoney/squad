//! A job too big for its plan seats: say how big it is, what the smallest seat takes, and what
//! would fit, in words and in fields.
use super::backend::McpError;
use crate::{
    cli_seats::{health::CliOutcome, plan},
    codepack::{self, PackOptions},
    engine::{PackInfo, SeatProblem, SeatSize},
    money,
};
use serde_json::{Value, json};
use std::{collections::HashMap, path::Path};

/// What was to be sent.
pub(super) enum Job<'a> {
    Code {
        pack: &'a PackInfo,
        focus: &'a [String],
    },
    /// An idea or a question, and what to call it.
    Text { noun: &'static str, text: &'a str },
}

/// One seat's size facts, in KB of the job's own text and in the tokens the seat counts.
struct Fit<'a> {
    problem: &'a SeatProblem,
    kb: u64,
    tokens: u64,
    room_kb: u64,
    room_tokens: u64,
    room_bytes: u64,
}

fn fit<'a>(problem: &'a SeatProblem, size: &SeatSize, job: &Job) -> Option<Fit<'a>> {
    // Refused only because it overflowed before: there is no limit to measure against.
    if size.est_tokens <= size.limit_tokens && size.bytes <= size.cap_bytes {
        return None;
    }
    // `sent` is the job's part of the prompt in bytes, numbered lines and all for code.
    let (bytes, sent, tokens) = match job {
        Job::Code { pack, .. } => (
            pack.bytes,
            pack.size.0,
            plan::code_tokens(problem.kind, pack.size),
        ),
        Job::Text { text, .. } => (
            text.len() as u64,
            text.len(),
            money::input_tokens(text.chars().count()),
        ),
    };
    let room_tokens = size.room(tokens, sent);
    let room_bytes =
        (u128::from(bytes) * u128::from(room_tokens) / u128::from(tokens.max(1))) as u64;
    Some(Fit {
        problem,
        kb: bytes.div_ceil(1024),
        tokens,
        room_kb: room_bytes / 1024,
        room_tokens,
        room_bytes,
    })
}

/// Add the sizes to a seat refusal. `base` stays as it is when no seat's size is known.
pub(super) fn explain(
    mut base: McpError,
    problems: &[SeatProblem],
    sizes: &HashMap<String, SeatSize>,
    job: &Job,
) -> McpError {
    let smallest = problems
        .iter()
        .filter(|p| p.outcome == CliOutcome::TooBig && p.leader_capacity_writers.is_none())
        .filter_map(|p| fit(p, sizes.get(&p.seat)?, job))
        .min_by_key(|f| f.room_tokens);
    let Some(f) = smallest else {
        return base;
    };
    let who = format!("{} ({})", f.problem.who, f.problem.kind.bin_name());
    let noun = match job {
        Job::Code { .. } => "code",
        Job::Text { noun, .. } => noun,
    };
    let fact = format!(
        "The {noun} is about {} KB ({} tokens); the smallest seat, {who}, takes about {} KB ({} tokens) of it.",
        f.kb,
        codepack::fmt_tokens(f.tokens),
        f.room_kb,
        codepack::fmt_tokens(f.room_tokens),
    );
    let mut data = json!({
        "size": {"kb": f.kb, "tokens": f.tokens},
        "room": {"kb": f.room_kb, "tokens": f.room_tokens},
        "seat": {"who": f.problem.who, "kind": f.problem.kind.bin_name()},
    });
    let advice = match job {
        Job::Code { pack, focus } if f.room_kb > 0 => {
            let (largest, suggested) = scope(&pack.repo, focus, &f);
            let example = if suggested.is_empty() {
                ""
            } else {
                ", for example the suggestedFocus list"
            };
            data["largest"] = json!(largest);
            data["suggestedFocus"] = json!(suggested);
            format!(
                "pass focus with files or folders up to about {} KB in all{example}",
                f.room_kb
            )
        }
        Job::Code { .. } => "shorten the request: it leaves no room for code".to_owned(),
        Job::Text { .. } => format!("send a shorter {noun}"),
    };
    if problems.iter().all(|p| p.outcome == CliOutcome::TooBig) {
        base.message = format!(
            "{fact} Nothing was sent.\nNext: {advice} (recommended), or call squad_quote with use_cli_seats: false to price an OpenRouter run."
        );
    } else {
        // Another seat has its own trouble: its words and its next step stay.
        base.message = base.message.replacen("Next:", &format!("{fact} Next:"), 1);
    }
    base.data = Some(data);
    base
}

/// Whether the code of these paths, packed as a focused run would pack it, fits the seat.
fn packs_into(repo: &Path, only: &[String], f: &Fit) -> bool {
    let options = PackOptions {
        include_tests: true,
        only: only.to_vec(),
    };
    codepack::build(repo, &options)
        .is_ok_and(|pack| plan::code_tokens(f.problem.kind, pack.text_size()) <= f.room_tokens)
}

/// The largest files or folders in the scope, and some that fit the seat together.
fn scope(repo: &Path, focus: &[String], f: &Fit) -> (Vec<Value>, Vec<String>) {
    let inside = |path: &str| {
        focus.is_empty()
            || focus.iter().any(|f| {
                let f = f.trim_start_matches("./").trim_end_matches('/');
                f == "." || path == f || path.strip_prefix(f).is_some_and(|r| r.starts_with('/'))
            })
    };
    let files: Vec<_> = codepack::readable_files(repo)
        .into_iter()
        .filter(|(path, _)| inside(path))
        .collect();
    let children = |folder: &str| -> Vec<(String, u64)> {
        // The rest are matches from deeper down and elsewhere.
        let found = codepack::suggest_paths(&files, folder);
        found.paths.into_iter().take(found.continuing).collect()
    };
    // Start where the scope first branches.
    let mut top = children("");
    while let [(only, _)] = top.as_slice()
        && only.ends_with('/')
    {
        top = children(only);
    }
    top.sort_by_key(|(_, bytes)| std::cmp::Reverse(*bytes));
    let largest = top
        .iter()
        .take(6)
        .map(|(path, bytes)| json!({"path": path, "kb": bytes.div_ceil(1024)}))
        .collect();
    let mut left = f.room_bytes;
    let (mut queue, mut suggested) = (top, Vec::new());
    // Each try reads the files, so stop after a few that turn out not to fit.
    let mut misses = 0;
    while !queue.is_empty() && suggested.len() < 5 && misses < 8 {
        let (path, bytes) = queue.remove(0);
        if bytes <= left {
            suggested.push(path.clone());
            if packs_into(repo, &suggested, f) {
                left -= bytes;
                continue;
            }
            suggested.pop();
            misses += 1;
        }
        if path.ends_with('/') {
            queue.extend(children(&path));
            queue.sort_by_key(|(_, bytes)| std::cmp::Reverse(*bytes));
        }
    }
    (largest, suggested)
}
