//! Stable accounting notice codes shared by terminal and machine clients.
use crate::{UsageRecord, WorkId};
/// Normalized full provider charge when token counters are incomplete. This is
/// receipt evidence, never an estimate or an upstream inference subtotal.
pub const AUTHORITATIVE_COST_KEY: &str = "authoritative_cost_usd";
/// Trusted native bridge identity, checked against the durable logical parent.
pub const NATIVE_SEND_START_ID_KEY: &str = "native_send_start_id";
/// Physical send ordinal; the UsageRecord attempt remains the generation ordinal.
pub const NATIVE_SEND_ORDINAL_KEY: &str = "native_send_ordinal";
/// Read the same authoritative cost for settlement and receipt recovery. Token
/// counts need not exist; absent counters must never become fabricated zeroes.
pub fn reported_cost_usd(record: &UsageRecord) -> Option<f64> {
    record
        .usage
        .as_ref()
        .and_then(|usage| usage.cost_usd)
        .or_else(|| {
            record
                .provider_metadata
                .get(AUTHORITATIVE_COST_KEY)
                .and_then(serde_json::Value::as_f64)
        })
        .filter(|cost| cost.is_finite() && *cost >= 0.0)
}

pub const ESTIMATE_NOTICE_CODE: &str = "BILLING_CONSERVATIVE_FINALIZATION";
pub const CORRECTION_NOTICE_CODE: &str = "BILLING_CORRECTION_OVER_LIMIT";
pub const COST_CORRECTION_NOTICE_CODE: &str = "BILLING_COST_CORRECTED";
pub fn is_notice(code: &str) -> bool {
    matches!(
        code,
        ESTIMATE_NOTICE_CODE | CORRECTION_NOTICE_CODE | COST_CORRECTION_NOTICE_CODE
    )
}
fn dollars(micros: i64) -> String {
    format!("${}.{:06}", micros / 1_000_000, micros % 1_000_000)
}
pub fn estimate_notice_text(work: WorkId, micros: i64) -> String {
    format!(
        "Billing estimate finalized: {} for work {work}. No authoritative provider receipt arrived within five minutes. The full reserved maximum now counts toward the original day's spend; this is an estimate, not a provider receipt. A later receipt corrects it automatically. No action is required; continue within the remaining limit, review your provider receipts, or stop the run.",
        dollars(micros)
    )
}
pub fn probe_estimate_notice_text(work: WorkId, micros: i64) -> String {
    format!(
        "Startup model check billing estimate finalized: {} for probe {work}. No authoritative provider receipt is available. The full reserved maximum now counts toward the original day's spend; this is an estimate, not a provider receipt. A later receipt corrects it automatically. No action is required; continue within the remaining limit, review your provider receipts, or stop the run.",
        dollars(micros)
    )
}
pub fn cost_correction_notice_text(
    work: WorkId,
    previous: i64,
    actual: i64,
    was_estimate: bool,
) -> String {
    let previous_kind = if was_estimate {
        "billing estimate"
    } else {
        "previous provider charge"
    };
    format!(
        "A provider receipt corrected work {work}: the {previous_kind} of {} is replaced by an actual charge of {}. The original day's spend now uses the provider receipt. No action is required; continue within the remaining limit, review your provider receipts, or stop the run.",
        dollars(previous),
        dollars(actual)
    )
}
pub fn correction_notice_text(work: WorkId, day: &str, spent: i64, limit: i64) -> String {
    format!(
        "A provider receipt corrected work {work}: spend for {day} is now {}, above its {} daily limit. The actual charge is recorded; further paid requests are blocked. Review your provider receipts, choose free models, or stop the run. Raising the limit requires a separate explicit choice.",
        dollars(spent),
        dollars(limit)
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn estimates_keep_integer_precision_and_clearly_distinguish_receipts() {
        let text = estimate_notice_text(WorkId::new(), 9_007_199_254_740_993);
        assert!(text.contains("$9007199254.740993"));
        assert!(text.contains("estimate, not a provider receipt"));
        assert!(is_notice(ESTIMATE_NOTICE_CODE));
        assert!(is_notice(CORRECTION_NOTICE_CODE));
        assert!(is_notice(COST_CORRECTION_NOTICE_CODE));
        assert!(!is_notice("MODEL_FAILOVER"));
    }
}
