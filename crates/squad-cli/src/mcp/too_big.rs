//! A job too big for its plan seats: say how big it is, what the smallest seat takes, and what
//! would fit, in words and in fields.
use super::backend::McpError;
use crate::{
    cli_seats::{health::CliOutcome, plan},
    codepack::{self, PackedSize},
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
    /// What the seat's byte limit leaves for the job in the prompt.
    spare_bytes: usize,
}

fn fit<'a>(problem: &'a SeatProblem, size: &SeatSize, job: &Job) -> Option<Fit<'a>> {
    // Refused only because it overflowed before: there is no limit to measure against.
    if size.est_tokens <= size.limit_tokens && size.bytes <= size.cap_bytes {
        return None;
    }
    // `sent` is the job's part of the prompt in bytes. A pack tells its characters, so letters
    // of more than one byte are counted from the source and its line numbers.
    let (bytes, sent, tokens) = match job {
        Job::Code { pack, .. } => (
            pack.bytes,
            pack.size.0.max(pack.bytes as usize + pack.size.1 * 7),
            plan::code_tokens(problem.kind, pack.size),
        ),
        Job::Text { text, .. } => (
            text.len() as u64,
            text.len(),
            money::input_tokens(text.chars().count()),
        ),
    };
    let room_tokens = size.room(problem.kind, tokens, sent);
    let room_bytes =
        (u128::from(bytes) * u128::from(room_tokens) / u128::from(tokens.max(1))) as u64;
    let spare_bytes = size
        .cap_bytes
        .saturating_sub(size.bytes.saturating_sub(sent));
    Some(Fit {
        problem,
        kb: bytes.div_ceil(1024),
        tokens,
        room_kb: room_bytes / 1024,
        room_tokens,
        spare_bytes,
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

/// The largest files or folders in the scope, and some that fit the seat together.
fn scope(repo: &Path, focus: &[String], f: &Fit) -> (Vec<Value>, Vec<String>) {
    let inside = |path: &str| {
        focus.is_empty()
            || focus.iter().any(|f| {
                let f = f.trim_start_matches("./").trim_end_matches('/');
                f == "." || path == f || path.strip_prefix(f).is_some_and(|r| r.starts_with('/'))
            })
    };
    let mut files = codepack::readable_files(repo);
    // Tests outside the scope are listed in the pack too.
    let own = codepack::own_size(&files);
    files.retain(|(path, _)| inside(path));
    let children = |folder: &str| -> Vec<(String, u64)> {
        // The rest are matches from deeper down and elsewhere, or of a folder in another case.
        let found = codepack::suggest_paths(&files, folder);
        let mut paths = found.paths;
        paths.truncate(found.continuing);
        paths.retain(|(path, _)| path.starts_with(folder));
        paths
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
    // Measure the real files as they will be packed: short lines take far more than their size.
    let mut sizes = HashMap::new();
    let mut with = |path: &str, total: PackedSize| {
        let only = [path.to_owned()];
        files
            .iter()
            .filter(|f| codepack::under_only(&f.0, &only))
            .fold(total, |total, (file, _)| {
                let size = sizes
                    .entry(file.clone())
                    .or_insert_with(|| codepack::packed_size(repo, file).unwrap_or_default());
                total + *size
            })
    };
    let mut total = own;
    let (mut queue, mut suggested) = (top, Vec::new());
    while !queue.is_empty() && suggested.len() < 5 {
        let (path, bytes) = queue.remove(0);
        // No seat counts fewer than a token for four bytes, so these need no reading.
        if bytes / 4 <= f.room_tokens {
            let more = with(&path, total);
            if plan::code_tokens(f.problem.kind, more.text()) <= f.room_tokens
                && more.bytes <= f.spare_bytes
            {
                total = more;
                suggested.push(path);
                continue;
            }
        }
        if path.ends_with('/') {
            queue.extend(children(&path));
            queue.sort_by_key(|(_, bytes)| std::cmp::Reverse(*bytes));
        }
    }
    (largest, suggested)
}
