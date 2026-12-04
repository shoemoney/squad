//! Stable accounting notice codes shared by terminal and machine clients.
use crate::WorkId;
pub const ESTIMATE_NOTICE_CODE: &str = "BILLING_CONSERVATIVE_FINALIZATION";
pub const CORRECTION_NOTICE_CODE: &str = "BILLING_CORRECTION_OVER_LIMIT";
pub fn is_notice(code: &str) -> bool {
    matches!(code, ESTIMATE_NOTICE_CODE | CORRECTION_NOTICE_CODE)
}
fn dollars(micros: i64) -> String {
    format!("${}.{:06}", micros / 1_000_000, micros % 1_000_000)
}
pub fn estimate_notice_text(work: WorkId, micros: i64) -> String {
    format!(
        "Billing estimate finalized: {} for work {work}. The provider request ID was lost and no receipt arrived within five minutes. The full reserved maximum now counts toward the original day's spend; this is an estimate, not a provider receipt. A later receipt corrects it automatically. No action is required; continue within the remaining limit, review your provider receipts, or stop the run.",
        dollars(micros)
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
        assert!(!is_notice("MODEL_FAILOVER"));
    }
}
