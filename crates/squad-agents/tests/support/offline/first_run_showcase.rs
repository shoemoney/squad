//! `first-run-showcase`: the on-ramp recording (docs/demo/first-run.tape).
//!
//! It is the `wizard-free` setup (free key, setup catalogue, every free model answers its check)
//! with three additions that make a watchable clip: the model checks answer one after another
//! (`--delay-ms` apart) so the list fills in model by model, two debaters argue a real question
//! in distinct voices, and a judge writes a verdict worth reading. The debaters are `@ultra`
//! (ship it) and `@gemma` (never on a Friday); any other nick gets a plain stand-in reply.
use super::*;

/// A reply arrives `TYPING_CHARS` characters at a time, `TYPING_MS` apart: about 65 characters a
/// second, slow enough to read as it types.
pub const TYPING_MS: u64 = 45;
const TYPING_CHARS: usize = 3;

/// The question the clip asks. The reply text below answers it, so a different question needs
/// different text.
pub const BRIEF: &str = "Is it ever okay to deploy on a Friday?";

const OPENING: [(&str, &str); 2] = [
    (
        "ultra",
        "Yes. If a deploy can ruin your weekend, the problem is the deploy, not the day. Small changes, a fast rollback and a feature flag make Friday as boring as Tuesday, and boring is the goal.",
    ),
    (
        "gemma",
        "No. Your pipeline is not the only thing that fails; people do. Friday at 5pm means tired reviewers, a thin on-call rota and a weekend of bad sleep for whoever gets paged. Nothing ships on a Friday that cannot wait for Monday.",
    ),
];

const REBUTTAL: [(&str, &str); 2] = [
    (
        "ultra",
        "Fair: people are tired on Fridays. That argues for smaller changes, not a calendar rule. Ban Fridays and the merges pile up for Monday, and Monday's big deploy is the scary one.",
    ),
    (
        "gemma",
        "The pile-up is a fair hit. But a rule nobody can break at 5pm beats a rollback plan nobody has tried at 2am. I will take the slow Monday. A feature flag will not stop a weekend page.",
    ),
];

/// Round score and its reason, per nick.
const ROUND_SCORES: [(&str, u8, &str); 2] = [
    (
        "ultra",
        8,
        "Turns the tired-people objection into an argument for smaller, earlier deploys.",
    ),
    (
        "gemma",
        7,
        "Concedes the pile-up, then leans on a rule instead of answering it.",
    ),
];

/// Criterion scores per nick: fit, feasibility, originality, survivedAttacks.
const CRITERIA: [(&str, [u8; 4]); 2] = [("ultra", [8, 7, 6, 8]), ("gemma", [7, 8, 5, 6])];

const VERDICT: &str = "@ultra wins by a nose. Both agree people get tired on Fridays; @ultra turns that into a reason to ship smaller and sooner, while @gemma's rule only moves the risk to Monday. But @gemma is right that a flag will not stop a weekend page.";
const STEAL: &str = "Keep a rollback you have actually rehearsed, and hold back any Friday change that does not have one.";

fn nick_in(prompt: &str) -> Option<&str> {
    let rest = prompt.split("You are @").nth(1)?;
    let end = rest.find(|c: char| !(c.is_alphanumeric() || c == '_'))?;
    Some(&rest[..end])
}

fn pick<'a>(table: &'a [(&str, &str); 2], nick: &str) -> Option<&'a str> {
    table.iter().find(|(n, _)| *n == nick).map(|(_, t)| *t)
}

/// A model check answers `delay_ms` after the previous model in the picker's order, so the
/// scan screen fills in one row at a time instead of all at once.
pub(super) fn ping_delay(model: &str, delay_ms: u64) -> Duration {
    let id = model.trim_start_matches('~');
    let position = squad_protocol::roster::picker_candidates()
        .iter()
        .position(|c| c.id.trim_start_matches('~') == id)
        .unwrap_or(0) as u64;
    Duration::from_millis(250 + position * delay_ms)
}

pub(super) fn respond(v: &Value) -> Option<ResponseTemplate> {
    let messages = v["messages"].to_string();
    let prompt = v["messages"].as_array()?.last()?["content"].as_str()?;
    if messages.contains("Target-round material, supplied as evidence:")
        || messages.contains("Case record, supplied as evidence:")
    {
        return Some(judge(v, &messages, prompt));
    }
    if prompt.starts_with("Debate ") && messages.contains("round metadata only") {
        let nick = nick_in(prompt)?;
        let table = if prompt.contains("opening round 0") {
            &OPENING
        } else {
            &REBUTTAL
        };
        let text = pick(table, nick).unwrap_or("Here is my position, in one line.");
        return Some(raw_sse(wire::stream_body_chunked(
            text,
            "stop",
            TYPING_CHARS,
        )));
    }
    None
}

fn judge(_: &Value, messages: &str, prompt: &str) -> ResponseTemplate {
    let marker = if messages.contains("Score round ") {
        "Target-round material, supplied as evidence:"
    } else {
        "Case record, supplied as evidence:"
    };
    let data: Value = serde_json::from_str(prompt.split(marker).nth(1).unwrap_or("{}").trim())
        .unwrap_or(Value::Null);
    let nicks: Vec<&str> = data["solutions"]
        .as_array()
        .map(|s| s.iter().filter_map(|s| s["nick"].as_str()).collect())
        .unwrap_or_default();
    if messages.contains("Score round ") {
        let scores = nicks
            .iter()
            .map(|nick| {
                let (score, reason) = ROUND_SCORES
                    .iter()
                    .find(|(n, _, _)| n == nick)
                    .map_or((7, "Held its position."), |(_, s, r)| (*s, *r));
                (nick.to_string(), json!({"score":score,"reason":reason}))
            })
            .collect::<serde_json::Map<_, _>>();
        return judge_reply(json!({"scores":scores}));
    }
    let scores = nicks
        .iter()
        .map(|nick| {
            let values = CRITERIA.iter().find(|(n, _)| n == nick).map_or([6; 4], |(_, s)| *s);
            let criteria = ["fit", "feasibility", "originality", "survivedAttacks"]
                .iter()
                .zip(values)
                .map(|(id, score)| json!({"criterionId":id,"score":score,"reasoning":"Supported by the record."}))
                .collect::<Vec<_>>();
            json!({"nick":nick,"criteria":criteria})
        })
        .collect::<Vec<_>>();
    let winner = if nicks.contains(&"ultra") {
        "ultra"
    } else {
        nicks.first().copied().unwrap_or("ultra")
    };
    judge_reply(json!({
        "winner":winner,"scores":scores,"reasoning":VERDICT,
        "whatToStealFromLoser":[STEAL],"tallyOverrideReason":null
    }))
}

/// A judge's JSON arrives in a few big pieces, not at typing speed.
fn judge_reply(v: Value) -> ResponseTemplate {
    raw_sse(wire::stream_body_chunked(&v.to_string(), "stop", 400))
}
