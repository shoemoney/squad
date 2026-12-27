//! A job too big for its plan seats: say how big it is, what the smallest seat takes, and what
//! would fit, in words and in fields.
use super::backend::McpError;
use crate::{
    cli_seats::{health::CliOutcome, plan},
    codepack,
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
    // Only the token limit has a room to name.
    if size.est_tokens <= size.limit_tokens {
        return None;
    }
    let (bytes, tokens) = match job {
        Job::Code { pack, .. } => (pack.bytes, plan::code_tokens(problem.kind, pack.size)),
        Job::Text { text, .. } => (text.len() as u64, money::input_tokens(text.chars().count())),
    };
    // Squad's instructions, the request and the answer share the seat's limit with the job.
    let room_tokens = size
        .limit_tokens
        .saturating_sub(size.est_tokens.saturating_sub(tokens));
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
            let (largest, suggested) = scope(&pack.repo, focus, f.room_bytes);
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

/// The largest files or folders in the scope, and some that fit `room` bytes together.
fn scope(repo: &Path, focus: &[String], room: u64) -> (Vec<Value>, Vec<String>) {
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
    let children =
        |folder: &str| -> Vec<(String, u64)> { codepack::suggest_paths(&files, folder).paths };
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
    // Room for line numbers and the list of tests left out.
    let mut left = (room / 10 * 9).saturating_sub(8 * 1024);
    let (mut queue, mut suggested) = (top, Vec::new());
    while !queue.is_empty() && suggested.len() < 5 {
        let (path, bytes) = queue.remove(0);
        if bytes <= left {
            left -= bytes;
            suggested.push(path);
        } else if path.ends_with('/') {
            queue.extend(children(&path));
            queue.sort_by_key(|(_, bytes)| std::cmp::Reverse(*bytes));
        }
    }
    (largest, suggested)
}
