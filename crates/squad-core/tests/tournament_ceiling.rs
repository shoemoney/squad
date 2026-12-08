//! The Tournament worst-case ceiling for a mixed paid panel (Opus 5.5, GPT-6.2 Sol,
//! Haiku 5.5 entrants, DeepSeek Flash judge): no impossible call is counted and the
//! reservation is never below what the admissible requests can cost.
use rusqlite::Connection;
use squad_core::{
    prompts::PromptPack,
    router::{bounds, tournaments},
};
use squad_protocol::*;
use std::collections::BTreeMap;

/// (slug, context, pricing, max output tokens, per-token input price, per-token output price)
const MODELS: [(&str, i64, &str, i64, f64, f64); 4] = [
    (
        "anthropic/claude-opus-5.5",
        1_000_000,
        r#"{"prompt":"0.000004","completion":"0.00002"}"#,
        128_000,
        4e-6,
        2e-5,
    ),
    (
        "openai/gpt-6.2-sol",
        1_050_000,
        r#"{"prompt":"0.000002","completion":"0.00001"}"#,
        128_000,
        2e-6,
        1e-5,
    ),
    (
        "anthropic/claude-haiku-5.5",
        1_000_000,
        r#"{"prompt":"0.0000001","completion":"0.0000005"}"#,
        128_000,
        1e-7,
        5e-7,
    ),
    (
        "deepseek/deepseek-v4.1-flash",
        1_048_576,
        r#"{"prompt":"0.0000000503","completion":"0.00000048"}"#,
        943_718,
        5.03e-8,
        4.8e-7,
    ),
];

fn db() -> Connection {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE TABLE catalog(slug TEXT,context_length INTEGER,pricing_json TEXT,supported_params_json TEXT,max_output INTEGER);").unwrap();
    for (slug, ctx, pricing, max, _, _) in MODELS {
        db.execute(
            "INSERT INTO catalog VALUES(?,?,?,?,?)",
            rusqlite::params![slug, ctx, pricing, r#"["reasoning"]"#, max],
        )
        .unwrap();
    }
    db
}

fn panel() -> (BTreeMap<String, ExecutorBinding>, Vec<MemberNick>) {
    let b = |m: &str| ExecutorBinding {
        model: m.parse().unwrap(),
        effort: ReasoningEffort::Medium,
    };
    let bindings = BTreeMap::from([
        ("opus".into(), b("anthropic/claude-opus-5.5")),
        ("sol".into(), b("openai/gpt-6.2-sol")),
        ("haiku".into(), b("anthropic/claude-haiku-5.5")),
        ("judge".into(), b("deepseek/deepseek-v4.1-flash")),
    ]);
    let entrants = ["opus", "sol", "haiku"]
        .iter()
        .map(|n| n.parse().unwrap())
        .collect();
    (bindings, entrants)
}

/// Cost of one attempt of `step` on `target`, from the catalog and the step's own
/// bounds only: input bytes are priced one per token and output is visible plus the
/// fixed reasoning allowance. No repair text and no wire schema, so this is a floor.
fn floor(step: &bounds::Step, target: &str, bindings: &BTreeMap<String, ExecutorBinding>) -> f64 {
    let slug = bindings[target].model.as_str();
    let (.., pin, pout) = *MODELS.iter().find(|m| m.0 == slug).unwrap();
    let input = step.template + 160 + step.schema + step.data;
    let reasoning = match step.kind {
        WorkKind::JudgeTournament => constants::REASONING_HIGH_TOKENS,
        _ => constants::REASONING_MEDIUM_TOKENS,
    };
    input as f64 * pin + f64::from(step.visible + reasoning) * pout
}

#[test]
fn counts_match_the_rounds_votes_and_judges_that_can_happen() {
    let pack = PromptPack::from_override_dir(None).unwrap();
    let (_, entrants) = panel();
    let k = entrants.len() as u32; // 3 entrants: rounds 1 and 2 only
    let calls = |jury, kind: WorkKind| -> u32 {
        tournaments::planned_steps(&pack, &entrants, "Write a PRD", 0, jury)
            .unwrap()
            .iter()
            .filter(|s| s.kind == kind)
            .map(|s| s.calls)
            .sum()
    };
    // Answers: k + (k-1) + ... + 2 over k-1 rounds (a survivor field shrinks by one).
    assert_eq!(
        calls(TournamentJury::Judge, WorkKind::Reply),
        k * (k + 1) / 2 - 1
    );
    assert_eq!(
        calls(TournamentJury::Peers, WorkKind::Reply),
        k * (k + 1) / 2 - 1
    );
    // The single judge runs once per round, never once per entrant or per replay.
    assert_eq!(
        calls(TournamentJury::Judge, WorkKind::JudgeTournament),
        k - 1
    );
    // Peers: every entrant votes in every round (k*(k-1)), plus one possible tie-break judge per round.
    assert_eq!(
        calls(TournamentJury::Peers, WorkKind::JudgeTournament),
        k * (k - 1) + (k - 1)
    );
}

#[test]
fn ceiling_is_never_below_the_cost_of_every_admissible_attempt() {
    let db = db();
    let pack = PromptPack::from_override_dir(None).unwrap();
    let (bindings, entrants) = panel();
    for jury in [TournamentJury::Judge, TournamentJury::Peers] {
        let steps = tournaments::planned_steps(&pack, &entrants, "Write a PRD", 0, jury).unwrap();
        let priced = bounds::price(&db, &bindings, &steps).unwrap();
        // Worst admissible request set: every call of every step uses every permitted
        // attempt, and an entry slot is filled by the dearest entrant (Opus) at most
        // as often as there are slots, each other slot by its own model.
        let mut floor_total = 0.0;
        for step in &steps {
            let dearest = std::iter::once(&step.target)
                .chain(&step.alternatives)
                .map(|t| floor(step, t, &bindings))
                .fold(0.0_f64, f64::max);
            floor_total += f64::from(step.calls) * f64::from(step.attempts) * dearest;
        }
        assert!(
            priced.reserved_usd() >= floor_total,
            "{jury:?}: reserved {} < admissible floor {floor_total}",
            priced.reserved_usd()
        );
        // And it is not absurdly loose: the repair text and wire schema it also covers
        // stay well under a doubling of the floor.
        println!(
            "{jury:?} reserved {:.4} floor {floor_total:.4} ratio {:.2}",
            priced.reserved_usd(),
            priced.reserved_usd() / floor_total
        );
        assert!(
            priced.reserved_usd() < floor_total * 1.8,
            "{jury:?} is priced far above its floor"
        );
        assert!(priced.reserved_usd() > priced.estimated_usd);
    }
}
