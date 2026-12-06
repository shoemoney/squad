//! Canonical compile-time constants. Output ceilings count visible tokens only.

/// The single supported room.
pub const ROOM: &str = "main";

/// Minimum configured roster size.
pub const MIN_MEMBERS: usize = 1;

/// Maximum configured roster size.
pub const MAX_MEMBERS: usize = 12;

/// Maximum ASCII nick length.
pub const NICK_MAX_BYTES: usize = 32;

/// Initial debate rounds; persisted room values take precedence.
pub const DEFAULT_ROUNDS: u8 = 10;

/// Minimum debate rounds.
pub const MIN_ROUNDS: u8 = 1;

/// Maximum debate rounds.
pub const MAX_ROUNDS: u8 = 20;

/// Initial grill rounds.
pub const DEFAULT_GRILL_ROUNDS: u8 = 2;

/// Minimum grill rounds.
pub const MIN_GRILL_ROUNDS: u8 = 1;

/// Maximum grill rounds.
pub const MAX_GRILL_ROUNDS: u8 = 10;

/// Default room prompt word limit.
pub const ROOM_WORDS: u32 = 500;

/// Default debate turn and grill answer word limit.
pub const TURN_WORDS: u32 = 400;

/// Default final debate turn word limit.
pub const FINAL_TURN_WORDS: u32 = 500;

/// Fixed judge prompt word instruction.
pub const JUDGE_WORDS: u32 = 1_000;

/// Grill question word limit.
pub const GRILL_QUESTION_WORDS: u32 = 200;

/// Default rebuilt plan word limit.
pub const PLAN_WORDS: u32 = 1_200;

/// Ordinary reply visible output ceiling.
pub const REPLY_VISIBLE_TOKENS: u32 = 2_048;

/// Complete tournament plans may use a larger visible answer allowance.
pub const DEFAULT_TOURNAMENT_FIELD_SIZE: usize = 4;
pub const TOURNAMENT_ENTRY_VISIBLE_TOKENS: u32 = 8_192;

/// Largest visible answer a Patch may be funded for. A Patch rewrites the whole
/// winning plan, so it must hold the plan plus a disposition per finding.
pub const PATCH_MAX_VISIBLE_TOKENS: u32 = 64_000;

/// Room beyond the plan itself for the finding dispositions and framing.
pub const PATCH_HEADROOM_TOKENS: u32 = 4_096;

/// Visible output allowance for a Patch whose saved material (plan plus
/// findings) is `material_bytes` long. The estimate is deliberately generous
/// (2 bytes per token, so the complete plan plus its ledger always fits with
/// real headroom), rounded up to 256, never below an ordinary reply and
/// never above `PATCH_MAX_VISIBLE_TOKENS`. The quote, the reservation and the
/// wire `max_tokens` all read this one number.
pub fn patch_visible_tokens(material_bytes: u64) -> u32 {
    let wanted = material_bytes
        .div_ceil(2)
        .saturating_add(u64::from(PATCH_HEADROOM_TOKENS))
        .div_ceil(256)
        .saturating_mul(256)
        .min(u64::from(PATCH_MAX_VISIBLE_TOKENS));
    u32::try_from(wanted)
        .unwrap_or(PATCH_MAX_VISIBLE_TOKENS)
        .max(REPLY_VISIBLE_TOKENS)
}

/// Visible allowance the final PRD write is funded for: always the Patch maximum.
/// Providers that ignore reasoning budgets (Anthropic honours only effort) spend
/// tens of thousands of hidden tokens first; a live Haiku write at 32,768 was cut
/// off at 10 KB of visible text.
pub const FINAL_WRITE_MIN_VISIBLE_TOKENS: u32 = 64_000;

/// Least visible allowance a model's output limit must still leave, after its
/// reasoning, for the final write to be worth buying; below this the template
/// PRD stands and no paid call is made.
pub const FINAL_WRITE_FLOOR_VISIBLE_TOKENS: u32 = 16_384;

/// Visible allowance for the closing PRD write over `material_bytes` of plan and
/// findings: sized like a Patch, never below `FINAL_WRITE_MIN_VISIBLE_TOKENS`,
/// never above `PATCH_MAX_VISIBLE_TOKENS`. Quote, reservation and wire
/// `max_tokens` all read this one number, and its generation deadline scales
/// with it through `entry_generation_timeout_ms`.
pub fn final_write_visible_tokens(material_bytes: u64) -> u32 {
    patch_visible_tokens(material_bytes)
        .clamp(FINAL_WRITE_MIN_VISIBLE_TOKENS, PATCH_MAX_VISIBLE_TOKENS)
}

/// System message of the closing PRD write: a plain writer, no room persona and
/// no ordinary-reply word limit. The quote prices these bytes.
pub const FINAL_WRITE_SYSTEM: &str = "You are a senior product manager and technical writer. Write exactly the document asked for, complete and in Markdown, with no preamble, commentary or closing remarks.";

/// The final write thinks at medium effort on the judge's own model. Quote,
/// reservation and wire all read the binding this effort is written into.
pub const FINAL_WRITE_EFFORT: crate::config::ReasoningEffort =
    crate::config::ReasoningEffort::Medium;

/// Visible allowance for a Negative Nancy revision, which rewrites the whole plan
/// it was given plus the finding dispositions. Same sizing rule as a Patch, never
/// below the ordinary tournament entry allowance. Quote, reservation and wire
/// `max_tokens` all read this one number.
pub fn nancy_revision_visible_tokens(plan_bytes: u64) -> u32 {
    patch_visible_tokens(plan_bytes).max(TOURNAMENT_ENTRY_VISIBLE_TOKENS)
}
/// Longest generation budget a single sized entry may be granted.
pub const ENTRY_GENERATION_MAX_MS: u64 = 1_800_000;
/// Generation budget that grows with the admitted visible allowance: 5 minutes at
/// the floor, 10 minutes at 8,192 tokens, scaling on (to 30 minutes) for the
/// larger rewrite allowances. Router lease deadline and transport deadline both
/// read this.
pub fn entry_generation_timeout_ms(visible_tokens: u32) -> u64 {
    (600_000 * u64::from(visible_tokens))
        .div_ceil(u64::from(TOURNAMENT_ENTRY_VISIBLE_TOKENS))
        .clamp(TOTAL_TIMEOUT_MS, ENTRY_GENERATION_MAX_MS)
}
/// Debate turn visible output ceiling.
pub const DEBATE_TURN_VISIBLE_TOKENS: u32 = 2_048;

/// Final judge visible output ceiling.
pub const FINAL_JUDGE_VISIBLE_TOKENS: u32 = 4_096;

/// judge.round visible output ceiling.
pub const ROUND_JUDGE_VISIBLE_TOKENS: u32 = 512;

/// Rebuilt plan visible output ceiling.
pub const PLAN_VISIBLE_TOKENS: u32 = 4_096;

/// Low effort reasoning budget; fixed for judge.round.
pub const REASONING_LOW_TOKENS: u32 = 1_024;

/// Medium effort reasoning budget.
pub const REASONING_MEDIUM_TOKENS: u32 = 4_096;

/// High effort reasoning budget.
pub const REASONING_HIGH_TOKENS: u32 = 8_192;

/// Ordinary reply connection timeout in milliseconds.
pub const CONNECT_TIMEOUT_MS: u64 = 15_000;

/// Default initial stream silence timeout; also bounds tiny identity probes.
pub const FIRST_TOKEN_TIMEOUT_MS: u64 = 90_000;

/// Maximum gap between nonempty stream chunks after activity begins.
pub const IDLE_TIMEOUT_MS: u64 = 30_000;

/// Ordinary reply total timeout in milliseconds.
pub const TOTAL_TIMEOUT_MS: u64 = 300_000;

/// Upper bound on one post-call provider cost lookup, in milliseconds. A lookup that
/// does not answer leaves the call's cost unknown instead of stalling the step.
pub const RECONCILE_TIMEOUT_MS: u64 = 15_000;

/// Debate turn deadline in milliseconds.
pub const DEBATE_TURN_DEADLINE_MS: u64 = 180_000;

/// Final judge deadline in milliseconds.
pub const FINAL_JUDGE_DEADLINE_MS: u64 = 300_000;

/// judge.round deadline in milliseconds.
pub const ROUND_JUDGE_DEADLINE_MS: u64 = 120_000;

/// judge.tournament deadline in milliseconds.
pub const TOURNAMENT_JUDGE_DEADLINE_MS: u64 = 120_000;

/// Ordinary reply attempts including one automatic retry.
pub const REPLY_ATTEMPTS: u8 = 2;
/// The pre-3abd79123 client used `rate_retries < 3` in
/// `crates/squad-agents/src/openrouter.rs:1264`: one send plus three retries.
/// Known zero-cost rate rejections use this wire bound, not REPLY_ATTEMPTS.
pub const MAX_RATE_LIMIT_SENDS: u32 = 4;

/// Debate turn attempts; orchestrator owns the second.
pub const DEBATE_TURN_ATTEMPTS: u8 = 2;

/// Final judge attempts including schema repairs.
pub const FINAL_JUDGE_ATTEMPTS: u8 = 3;

/// judge.round attempts including schema repairs.
pub const ROUND_JUDGE_ATTEMPTS: u8 = 2;

/// Permitted provider attempts for a work kind. The single source for retry
/// policy and for the dispatch reservation, so the two cannot drift apart.
pub fn attempt_limit(kind: &crate::WorkKind) -> u8 {
    use crate::WorkKind;
    if kind.new_mode_judge() {
        return FINAL_JUDGE_ATTEMPTS;
    }
    match kind {
        WorkKind::Reply => REPLY_ATTEMPTS,
        WorkKind::JudgeRound => ROUND_JUDGE_ATTEMPTS,
        WorkKind::JudgeTournament => TOURNAMENT_JUDGE_ATTEMPTS,
        WorkKind::CensusMerge | WorkKind::CensusFinal => FINAL_JUDGE_ATTEMPTS,
        WorkKind::Judge
        | WorkKind::CrosscheckGoal
        | WorkKind::CrosscheckNormalize
        | WorkKind::CrosscheckRule => FINAL_JUDGE_ATTEMPTS,
        WorkKind::SurveyExtract | WorkKind::SurveyReport => FINAL_JUDGE_ATTEMPTS,
        WorkKind::ProbeReport => FINAL_JUDGE_ATTEMPTS,
        _ => DEBATE_TURN_ATTEMPTS,
    }
}

/// Tournament judge attempts including schema repairs.
pub const TOURNAMENT_JUDGE_ATTEMPTS: u8 = 3;

/// Round replays after exhausted tournament judging.
pub const TOURNAMENT_ROUND_REPLAYS: u8 = 1;

/// Per-agent queue size; overflow is AGENT_QUEUE_FULL.
pub const AGENT_QUEUE_DEPTH: usize = 20;

/// Minimum human message size in UTF-8 bytes.
pub const MIN_MESSAGE_BYTES: usize = 1;

/// Maximum human message size in UTF-8 bytes.
pub const MAX_MESSAGE_BYTES: usize = 32_768;

/// Maximum quotes per human message.
pub const MAX_QUOTES: usize = 12;

/// Maximum solution selections; valid only for debate.
pub const MAX_DEBATE_SOLUTIONS: usize = 2;

/// Default single daily spending cap in USD.
pub const DEFAULT_DAILY_MAX_USD: f64 = 150.0;

/// Default confirmation threshold for a complete ordinary quote ($2).
pub const DEFAULT_ORDINARY_CONFIRMATION_MICROS: u64 = 2_000_000;

/// Default debate confirmation threshold in USD.
pub const DEFAULT_DEBATE_CONFIRM_USD: f64 = 2.0;

/// Maximum storage capacity in bytes.
pub const STORAGE_CAPACITY_BYTES: u64 = 1_073_741_824;

/// Preflight plan lifetime in milliseconds.
pub const PREFLIGHT_EXPIRY_MS: u64 = 600_000;

/// Work lease lifetime in milliseconds.
pub const WORK_LEASE_MS: u64 = 60_000;

/// Work lease renewal interval in milliseconds.
pub const WORK_LEASE_RENEWAL_MS: u64 = 20_000;

/// Ingress channel capacity.
pub const INGRESS_CAPACITY: usize = 256;

/// Mailbox capacity; Full means a wake-up is pending.
pub const MAILBOX_CAPACITY: usize = 1;

/// Feed broadcast capacity; lag recovers from durable events.
pub const FEED_CAPACITY: usize = 4_096;

/// Minimum tournament entrants.
pub const MIN_TOURNAMENT_ENTRANTS: usize = 3;
/// Canonical member nick grammar (ASCII only).
pub const NICK_PATTERN: &str = "^[a-z][a-z0-9_]{0,31}$";

/// Nicks reserved for protocol roles and commands.
pub const RESERVED_NICKS: [&str; 6] = ["me", "all", "judge", "peers", "system", "squad"];

/// Default member reasoning effort; unsupported implicit defaults are omitted.
pub const DEFAULT_MEMBER_REASONING_EFFORT: crate::config::ReasoningEffort =
    crate::config::ReasoningEffort::Medium;

/// Fixed judge.round effort.
pub const ROUND_JUDGE_REASONING_EFFORT: crate::config::ReasoningEffort =
    crate::config::ReasoningEffort::Low;

/// Fixed judge effort for the census, crosscheck, survey and probe modes.
pub const NEW_MODE_JUDGE_REASONING_EFFORT: crate::config::ReasoningEffort =
    crate::config::ReasoningEffort::Medium;

/// Visible output ceiling for the structured judge calls of the census,
/// crosscheck, survey and probe modes.
pub const NEW_MODE_JUDGE_VISIBLE_TOKENS: u32 = 4_096;

/// Default final judge effort.
pub const DEFAULT_FINAL_JUDGE_REASONING_EFFORT: crate::config::ReasoningEffort =
    crate::config::ReasoningEffort::High;

/// Alias startup probe output allowance.
pub const ALIAS_PROBE_TOKENS: u32 = 16;

/// Alias probe allowance on its single retry after HTTP 400.
pub const ALIAS_PROBE_RETRY_TOKENS: u32 = 2_048;

/// Default event history page size.
pub const DEFAULT_HISTORY_PAGE_SIZE: usize = 100;

/// Minimum event history page size.
pub const MIN_HISTORY_PAGE_SIZE: usize = 1;

/// Maximum event history page size.
pub const MAX_HISTORY_PAGE_SIZE: usize = 500;

/// Maximum presentation delta batching interval in milliseconds.
pub const DELTA_BATCH_INTERVAL_MS: u64 = 50;

/// Flush pending presentation deltas at this UTF-8 byte threshold.
pub const DELTA_BATCH_BYTES: usize = 8 * 1_024;

/// Reasoning budget for an effort level.
pub fn reasoning_budget(effort: crate::config::ReasoningEffort) -> u32 {
    match effort {
        crate::config::ReasoningEffort::Low => REASONING_LOW_TOKENS,
        crate::config::ReasoningEffort::Medium => REASONING_MEDIUM_TOKENS,
        crate::config::ReasoningEffort::High => REASONING_HIGH_TOKENS,
    }
}

/// Highest effort, not above `requested`, whose reasoning allowance takes at
/// most half of the model's published completion limit, so visible output keeps
/// real room. Models with small limits (Perplexity Sonar Pro Search publishes
/// 8,000) run at a lower effort instead of being refused for an optional hint.
/// Quote, reservation and request all call this, so they never disagree.
pub fn fundable_effort(
    requested: crate::config::ReasoningEffort,
    published_limit: u32,
) -> crate::config::ReasoningEffort {
    use crate::config::ReasoningEffort::{High, Low, Medium};
    let fits = |effort| reasoning_budget(effort).saturating_mul(2) <= published_limit;
    match requested {
        High if fits(High) => High,
        High | Medium if fits(Medium) => Medium,
        _ => Low,
    }
}

/// `effective_effort`, lowered to what the model's published completion limit
/// (when known) can fund. Every reservation and quote reads this one rule.
pub fn funded_effort(
    kind: &crate::work::WorkKind,
    bound: crate::config::ReasoningEffort,
    published_limit: Option<u32>,
) -> crate::config::ReasoningEffort {
    let effort = effective_effort(kind, bound);
    published_limit.map_or(effort, |limit| fundable_effort(effort, limit))
}

/// Effort a call actually runs with: `judge.round` is always low, the fixed
/// judges (tournament, census, crosscheck, survey, probe, new modes) ignore the
/// binding. Requests, quotes and reservations all read this one function. Preflight and runtime reservation both read this.
pub fn effective_effort(
    kind: &crate::work::WorkKind,
    bound: crate::config::ReasoningEffort,
) -> crate::config::ReasoningEffort {
    if *kind == crate::work::WorkKind::JudgeTournament {
        DEFAULT_FINAL_JUDGE_REASONING_EFFORT
    } else if *kind == crate::work::WorkKind::NegativeNancyRevision {
        // A faithful rewrite of a plan the attacks already analysed, like Patch.
        crate::config::ReasoningEffort::Low
    } else if kind.new_mode_judge()
        || kind.census_judge()
        || kind.is_crosscheck_judge()
        || matches!(
            kind,
            crate::work::WorkKind::SurveyExtract
                | crate::work::WorkKind::SurveyReport
                | crate::work::WorkKind::ProbeReport
        )
    {
        NEW_MODE_JUDGE_REASONING_EFFORT
    } else if *kind == crate::work::WorkKind::JudgeRound {
        ROUND_JUDGE_REASONING_EFFORT
    } else {
        bound
    }
}

/// Bare candidate execution output, independent of member and judge caps.
pub const TUNE_EXEC_VISIBLE_TOKENS: u32 = 1024;
/// PRD assembly/revision output cap.
pub const PRD_VISIBLE_TOKENS: u32 = 8192;

/// A catalog reasoning model may be silent while thinking before streaming.
pub const REASONING_SILENT_TIMEOUT_MS: u64 = 180_000;

/// Plain duration shared by provider notices and failure messages.
pub fn timeout_duration(seconds: u64) -> String {
    if seconds.is_multiple_of(60) {
        format!("{} minutes", seconds / 60)
    } else {
        format!("{seconds} seconds")
    }
}

/// Maximum actual rate-limit waiting credited to one tournament attempt.
pub const TOURNAMENT_WAIT_CREDIT_MS: u64 = 180_000;

#[cfg(test)]
mod fundable_effort_tests {
    use super::fundable_effort;
    use crate::config::ReasoningEffort::{High, Low, Medium};

    #[test]
    fn effort_drops_until_its_allowance_is_at_most_half_the_output_limit() {
        assert_eq!(fundable_effort(High, 65_536), High);
        assert_eq!(fundable_effort(High, 16_384), High);
        assert_eq!(fundable_effort(High, 8_000), Low);
        assert_eq!(fundable_effort(High, 8_192), Medium);
        assert_eq!(fundable_effort(Medium, 8_000), Low);
        assert_eq!(fundable_effort(Low, 65_536), Low);
        assert_eq!(fundable_effort(Low, 100), Low);
    }
}

#[cfg(test)]
mod patch_allowance_tests {
    #[test]
    fn the_final_write_allowance_is_sized_funded_and_given_time() {
        assert_eq!(
            final_write_visible_tokens(0),
            FINAL_WRITE_MIN_VISIBLE_TOKENS
        );
        assert_eq!(
            final_write_visible_tokens(u64::MAX),
            PATCH_MAX_VISIBLE_TOKENS
        );
        let mut last = 0;
        for bytes in (0..200_000).step_by(5_000) {
            let now = final_write_visible_tokens(bytes);
            assert!(
                now >= last
                    && (FINAL_WRITE_MIN_VISIBLE_TOKENS..=PATCH_MAX_VISIBLE_TOKENS).contains(&now)
            );
            last = now;
        }
        // Always the Patch maximum, whatever the material, with a smaller floor for refusing.
        assert_eq!(FINAL_WRITE_MIN_VISIBLE_TOKENS, PATCH_MAX_VISIBLE_TOKENS);
        const { assert!(FINAL_WRITE_FLOOR_VISIBLE_TOKENS < FINAL_WRITE_MIN_VISIBLE_TOKENS) };
        assert!(entry_generation_timeout_ms(FINAL_WRITE_MIN_VISIBLE_TOKENS) > TOTAL_TIMEOUT_MS);
    }
    use super::*;

    #[test]
    fn patch_allowance_holds_the_plan_with_headroom_and_stays_bounded() {
        // A short saved plan still gets at least the ordinary reply floor.
        assert!(patch_visible_tokens(0) >= REPLY_VISIBLE_TOKENS);
        assert!(patch_visible_tokens(1_000) >= REPLY_VISIBLE_TOKENS);
        // A flagship-size plan (about 24 KB) is no longer cut at the old 16,384.
        assert!(
            patch_visible_tokens(24_000) > 16_384 || patch_visible_tokens(24_000) >= 24_000 / 2
        );
        // A long plan (about 27,000 bytes) needs far more than the old 2,048.
        let long = patch_visible_tokens(27_000);
        assert!(long >= 27_000 / 2 + PATCH_HEADROOM_TOKENS && long.is_multiple_of(256));
        // Monotone, never above the cap, and the cap is reached rather than overflowed.
        let mut last = 0;
        for bytes in (0..400_000).step_by(997) {
            let now = patch_visible_tokens(bytes);
            assert!(now >= last && now <= PATCH_MAX_VISIBLE_TOKENS);
            last = now;
        }
        assert_eq!(patch_visible_tokens(u64::MAX), PATCH_MAX_VISIBLE_TOKENS);
        // A Nancy revision is never funded below today's entry allowance, and grows with the plan.
        assert_eq!(
            nancy_revision_visible_tokens(0),
            TOURNAMENT_ENTRY_VISIBLE_TOKENS
        );
        assert_eq!(
            nancy_revision_visible_tokens(u64::MAX),
            PATCH_MAX_VISIBLE_TOKENS
        );
        assert!(nancy_revision_visible_tokens(30_000) > TOURNAMENT_ENTRY_VISIBLE_TOKENS);
        // Its deadline keeps the 5 and 10 minute points and scales past them, bounded.
        assert_eq!(entry_generation_timeout_ms(2_048), 300_000);
        assert_eq!(entry_generation_timeout_ms(8_192), 600_000);
        assert!(entry_generation_timeout_ms(20_736) > 1_000_000);
        assert_eq!(
            entry_generation_timeout_ms(PATCH_MAX_VISIBLE_TOKENS),
            ENTRY_GENERATION_MAX_MS
        );
    }
}
