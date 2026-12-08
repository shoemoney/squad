//! `peer-showcase`: a scripted five-entrant, peer-voted tournament for recordings.
//!
//! Run it with five members (`--members 5`) and the nicks claude, fable, gemini, grok and muse on
//! `fixture/member0` to `fixture/member4`, then start `@all $tournament <brief> @peers`. Every
//! entrant writes a distinct pitch per round, every voter scores every other entry with its own
//! critique, and the scores are fixed: muse, grok and gemini go out in rounds 1 to 3, then fable,
//! who revised using the critiques, overtakes claude in the final.
use super::*;

/// A word unique to each author's pitch, used to recognise an entry under its shuffled label.
const MARKERS: [&str; 5] = ["Parity", "Doppel", "EnvGuard", "ContainerCop", "DevMood"];

/// Entry per author (member0..4) and round (1..4). Eliminated authors are never asked again.
const ENTRIES: [[&str; 4]; 5] = [
    [
        "Parity snapshots your exact OS, toolchain and env vars into a lockfile, then replays it in CI. When your laptop and CI disagree, Parity prints the first line that differs.",
        "Parity writes a 2 KB lockfile of OS, toolchain and env hashes and replays it in CI. If laptop and CI differ, it prints the first differing line and the fix.",
        "Parity writes a 2 KB lockfile of OS, toolchain and env hashes and replays it in CI. If laptop and CI differ, it prints the first differing line and the fix.",
        "Parity writes a 2 KB lockfile of OS, toolchain and env hashes, replays it in CI, then prints the first differing line and a fix you can apply with one key.",
    ],
    [
        "Doppel clones the failed machine into a sandbox so any laptop reproduces it.",
        "Doppel clones the failing machine into a sandbox with an allowlist that strips secrets, so any teammate reproduces the bug in one command.",
        "Doppel replays the failure in a secrets-free sandbox and shows a side-by-side diff of your environment and theirs, so the culprit is one glance away.",
        "Doppel replays the failure in a secrets-free sandbox, shows a side-by-side diff, and opens a pull request with the fix. Reproduce, see, fix: one command.",
    ],
    [
        "EnvGuard is a git hook that blocks pushes when your setup drifts.",
        "EnvGuard blocks a drifting push, patches the divergence for you, then reruns your tests to prove the fix before the push goes through.",
        "EnvGuard patches drift, reruns your tests to prove the fix, and keeps a rollback so a bad patch can never reach main.",
        "",
    ],
    [
        "ContainerCop: put everything in a container and the problem is solved by definition.",
        "ContainerCop wraps everything in a container, which sort of solves it.",
        "",
        "",
    ],
    [
        "DevMood is a dashboard that tracks developer happiness and nags about setups.",
        "",
        "",
        "",
    ],
];

/// Median score each entry earns. Voters spread one point either side so no two ballots match.
const BASE: [[u8; 4]; 5] = [
    [8, 9, 8, 8],
    [7, 8, 9, 9],
    [6, 7, 6, 0],
    [4, 4, 0, 0],
    [2, 0, 0, 0],
];

/// Four critiques per entry and round, one for each of the four voters that score it.
const CRITIQUES: [[[&str; 4]; 4]; 5] = [
    [
        [
            "Clear mechanism and a concrete failure output.",
            "Strong idea; say how the snapshot stays small.",
            "Printing the first diff is the right UX.",
            "Credible, but lockfile drift in CI needs an answer.",
        ],
        [
            "Tight and testable; the 2 KB figure makes it credible.",
            "Best pitch so far: mechanism, size and output in two lines.",
            "The one-line fix is a real step beyond reporting.",
            "Good; show a sample of the diff output.",
        ],
        [
            "Solid, but the pitch did not change since last round.",
            "Still strong, yet it ignored last round's feedback.",
            "Same text again; others improved, this did not.",
            "Credible but static; no new idea this round.",
        ],
        [
            "Offers a fix now, but cannot reproduce a teammate's failure.",
            "Suggested fixes help; reproduction is still missing.",
            "Good fix flow, narrower than the other finalist.",
            "Clean and honest, yet less complete overall.",
        ],
    ],
    [
        [
            "Cloning the failing machine is clever; secrets are unaddressed.",
            "Reproducing anywhere is valuable, but how are secrets kept out?",
            "Good hook; the pitch needs a safety story.",
            "Strong concept, light on how it works.",
        ],
        [
            "The secrets allowlist answers my worry; show the diff output.",
            "Much stronger: reproduction plus safety in one sentence.",
            "Clear and safer; the diff would seal it.",
            "Good revision that used the feedback directly.",
        ],
        [
            "The side-by-side diff makes the value visible at a glance.",
            "Best revision in the field: it shows the culprit instantly.",
            "Reproduce, then see why: a complete story.",
            "Sharp and concrete; this overtook the early leader.",
        ],
        [
            "Reproduce, see, fix in one command is the whole pitch.",
            "Opening a pull request closes the loop; most complete entry.",
            "Wins on completeness: it fixes, not just reports.",
            "Strongest end-to-end story of the two finalists.",
        ],
    ],
    [
        [
            "A hook only warns; it cannot fix drift.",
            "Early warnings are useful, but nothing proves the tests pass.",
            "Modest scope; a blocked push is annoying without a fix.",
            "Reasonable idea, thin on mechanism.",
        ],
        [
            "Auto-patching is a real step up from warning.",
            "Rerunning tests to prove the fix is smart.",
            "Better, but auto-patching can cause side effects.",
            "Improved; unclear which divergences it can patch safely.",
        ],
        [
            "A rollback helps, but auto-patching still worries me.",
            "No evidence the patch is safe; weakest of the three.",
            "Safer than before, yet others do more.",
            "Improving, but still behind both rivals.",
        ],
        ["", "", "", ""],
    ],
    [
        [
            "Dismisses the problem instead of answering it.",
            "No mechanism and no user; this is a slogan.",
            "'By definition' is not an argument.",
            "A container is a tool, not a pitch.",
        ],
        [
            "Still no mechanism; 'sort of solves it' is not a pitch.",
            "Barely changed; the feedback was ignored.",
            "Slightly less dismissive, but empty.",
            "Does not explain what makes the container match production.",
        ],
        ["", "", "", ""],
        ["", "", "", ""],
    ],
    [
        [
            "A happiness dashboard does not touch reproducibility.",
            "Off topic: nothing here fixes a failing build.",
            "Vague; no mechanism, no output, no user.",
            "Nagging people is not a tool.",
        ],
        ["", "", "", ""],
        ["", "", "", ""],
        ["", "", "", ""],
    ],
];

fn member_index(model: &str) -> Option<usize> {
    model.strip_prefix("fixture/member")?.parse().ok()
}

/// Extra dwell on top of `--delay-ms`. The entrants of a round finish one after another, spread
/// over about four delays; ballots are collected one at a time, so each gets a short flat dwell and
/// the votes arrive at a steady pace.
pub(super) fn stagger(body: &[u8], delay_ms: u64) -> Duration {
    let Ok(v) = serde_json::from_slice::<Value>(body) else {
        return Duration::ZERO;
    };
    let text = v["messages"]
        .as_array()
        .and_then(|m| m.last())
        .and_then(|m| m["content"].as_str())
        .unwrap_or("");
    if text.contains("You are a peer voter.") {
        return Duration::from_millis(delay_ms / 2);
    }
    let index = v["model"].as_str().and_then(member_index).unwrap_or(0) as u64;
    Duration::from_millis(index * delay_ms)
}

pub(super) fn respond(v: &Value) -> Option<ResponseTemplate> {
    let voter = member_index(v["model"].as_str()?)?;
    let messages = v["messages"].as_array()?;
    let text = |m: &Value| m["content"].as_str().unwrap_or("").to_owned();
    let last = messages.last().map(text).unwrap_or_default();
    if let Some(raw) = last
        .contains("You are a peer voter.")
        .then(|| {
            last.split("Tournament prompt and anonymized answers, supplied as evidence:")
                .nth(1)
        })
        .flatten()
    {
        let data = serde_json::Deserializer::from_str(raw.trim_start())
            .into_iter::<Value>()
            .next()?
            .ok()?;
        let round = (data["round"].as_u64()? as usize).clamp(1, 4);
        let ranking = data["entries"].as_array()?.iter().map(|entry| {
            let answer = entry["answer"].as_str().unwrap_or("");
            let Some(author) = MARKERS.iter().position(|m| answer.contains(m)) else {
                return json!({"label":entry["label"],"score":5,"critique":"Unclear entry."});
            };
            // Position of this voter among the four voters of this author, own seat removed.
            let position = voter - usize::from(voter > author);
            let offset = [-1_i8, 0, 0, 1][(position + author) % 4];
            let score = (BASE[author][round - 1] as i8 + offset).clamp(1, 10);
            json!({"label":entry["label"],"score":score,"critique":CRITIQUES[author][round - 1][position]})
        });
        return Some(structured_judge(
            json!({"ranking":ranking.collect::<Vec<_>>()}),
        ));
    }
    // An entrant: the newest "entering round N" instruction in its history names the round.
    let round = messages.iter().rev().find_map(|m| {
        let t = text(m);
        let rest = t.split("You are entering round ").nth(1)?;
        rest.split_whitespace().next()?.parse::<usize>().ok()
    })?;
    let entry = ENTRIES.get(voter)?.get(round.checked_sub(1)?)?;
    (!entry.is_empty()).then(|| streaming(entry, "stop"))
}
