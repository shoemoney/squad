//! One financial admission policy for interactive, headless and provider starts.
//!
//! Admission owns its immediate transaction and atomically consumes durable
//! budget, quote acceptance and hold authority before returning an opaque
//! permit. A review is not permission to send. All amounts are integer
//! microdollars and represent complete bounds, never likely-cost forecasts.
use serde::{Deserialize, Serialize};
mod authority;
mod contract;
mod identity;
mod lifecycle;
pub use identity::InheritedJob;
mod capability_docs;
pub use lifecycle::*;
#[cfg(test)]
mod policy_tests;
pub use authority::*;
pub use contract::{DispatchContract, DispatchSpec, NonstreamSpec};

/// One millionth of a US dollar. Every input must fit the signed ledger range.
pub type MicroUsd = u64;

pub use squad_protocol::constants::DEFAULT_ORDINARY_CONFIRMATION_MICROS;
const MAX_AMOUNT: MicroUsd = i64::MAX as u64;

/// Convert a complete USD bound upward using the ledger's one reservation rule.
pub fn upper_bound_from_usd(usd: f64) -> Result<MicroUsd, Refusal> {
    squad_store::accounting::reservation_micros(usd)
        .map(|amount| amount as MicroUsd)
        .map_err(|_| Refusal::InvalidAmount)
}

/// Convert a hard caller ceiling or confirmation threshold downward. A fraction
/// of a microdollar cannot authorize a whole microdollar reservation. Compare
/// and display the same canonical quote units; never round a ceiling upward.
pub fn ceiling_from_usd(usd: f64) -> Result<MicroUsd, Refusal> {
    let amount = (usd * 1_000_000.0).floor();
    if !usd.is_finite() || usd < 0.0 || !amount.is_finite() || amount >= i64::MAX as f64 {
        return Err(Refusal::InvalidAmount);
    }
    Ok(amount as MicroUsd)
}

/// Whether accepting a default would exceed the configured confirmation threshold.
pub fn exceeds_confirmation_threshold(bound: MicroUsd, threshold: MicroUsd) -> bool {
    bound > threshold
}

/// Check a legacy USD quote with the same integer units used by admission.
pub fn needs_explicit_confirmation(bound_usd: f64, threshold_usd: f64) -> bool {
    match (
        upper_bound_from_usd(bound_usd),
        ceiling_from_usd(threshold_usd),
    ) {
        (Ok(bound), Ok(threshold)) => exceeds_confirmation_threshold(bound, threshold),
        _ => true,
    }
}

/// Class of a priced quote; free quotes must have a zero bound.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PriceClass {
    Free,
    Paid,
}

/// Durable room/job choice, rather than today's inferred catalog price.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PriceClassChoice {
    Free,
    Paid,
    Unknown,
}

/// Immutable exact quote to display, approve and retain.
///
/// Material must include request/plan identity, context/prompt version, models,
/// prices and provider rate ceilings. A repriced model, revised plan or second
/// larger probe needs new material. A slug or display-rounded price alone is
/// insufficient. Equality includes the bound and class as well as material.
/// ```compile_fail
/// use squad_core::admission::Quote;
/// let forged: Quote = serde_json::from_str("{}").unwrap();
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Quote {
    fingerprint: String,
    upper_bound_micros: MicroUsd,
    price_class: PriceClass,
}
impl Quote {
    /// Canonically hash the financial/request contract; never include secrets.
    fn new(
        material: &impl Serialize,
        upper_bound_micros: MicroUsd,
        price_class: PriceClass,
    ) -> Result<Self, Refusal> {
        if upper_bound_micros > MAX_AMOUNT
            || (price_class == PriceClass::Free) != (upper_bound_micros == 0)
        {
            return Err(Refusal::InvalidQuote);
        }
        let material = serde_json::to_value(material).map_err(|_| Refusal::InvalidQuote)?;
        let fingerprint = squad_store::commit::digest(&serde_json::json!({
            "material":material, "upperBoundMicros":upper_bound_micros, "priceClass":price_class
        }))
        .map_err(|_| Refusal::InvalidQuote)?;
        Ok(Self {
            fingerprint,
            upper_bound_micros,
            price_class,
        })
    }
    /// Stable exact-quote identity for an authenticated approval receipt.
    pub fn fingerprint(&self) -> &str {
        &self.fingerprint
    }
    /// Whole approved job amount, including all permitted retries/repairs.
    pub fn upper_bound_micros(&self) -> MicroUsd {
        self.upper_bound_micros
    }
    /// Whether the quoted contract can incur a paid charge.
    pub fn price_class(&self) -> PriceClass {
        self.price_class
    }
}

/// Same-transaction daily ledger snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DailyLimitState {
    pub spent_micros: MicroUsd,
    pub reserved_micros: MicroUsd,
    pub limit_micros: MicroUsd,
    /// This quote's own hold, included in reserved_micros; never another hold.
    /// At most the proposed start's amount is credited, avoiding double counting.
    pub covered_reservation_micros: MicroUsd,
}

/// Trusted operator authority, not an unverified caller-provided receipt.
#[derive(Debug, Clone, Copy)]
enum Approval<'a> {
    None,
    /// Exact displayed/accepted contract and its atomically unused allowance.
    Accepted {
        quote: &'a Quote,
        unused_micros: MicroUsd,
    },
    /// Explicit approval of this evaluation's exact quote, e.g. CLI --yes or
    /// tool confirm=true after server permission. Hard limits still apply.
    /// Persist the resulting exact quote, never this delegation flag: it cannot
    /// silently approve a later larger census plan, new rates or second probe.
    /// This is explicit paid consent when the approved quote is paid.
    CurrentQuote,
}

#[derive(Debug)]
#[cfg_attr(test, derive(Clone, Copy))]
enum ConfirmationCheck {
    AtQuote,
    AlreadyAdmitted {
        _grant: authority::native_sends::ValidatedLogicalGrant,
    },
}

/// Complete policy inputs for a job admission or an invocation within that job.
#[derive(Debug)]
#[cfg_attr(test, derive(Clone, Copy))]
struct AdmissionInput<'a> {
    confirmation: ConfirmationCheck,
    /// Whole job bound at initial admission; complete invocation bound at dispatch.
    pub upper_bound_micros: MicroUsd,
    /// Equality auto-admits; only strictly more than this amount asks.
    pub confirmation_threshold_micros: MicroUsd,
    /// Explicit preview/review request; replaces negative threshold sentinels.
    pub force_review: bool,
    pub daily: DailyLimitState,
    pub recorded_price_class: PriceClassChoice,
    pub quote: &'a Quote,
    pub approval: Approval<'a>,
    /// Remaining caller allowance for this proposed start, always a hard bound.
    pub caller_ceiling_micros: Option<MicroUsd>,
}

/// Why the returned exact quote must be approved before anything starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalReason {
    AboveThreshold,
    PriceClassChange,
    ChangedQuote,
    ForcedReview,
}

/// Hard refusal: approval cannot waive one of these bounds or invalid state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    ReceiptMismatch,
    PreparedStartOutstanding,
    InvalidAmount,
    InvalidQuote,
    InvalidDailyState,
    AmountOverflow,
    DailyLimitReached,
    ContestApprovalExceeded,
    CallerCeilingExceeded,
    AcceptedQuoteExhausted,
    SessionRetired,
    StaleWork,
    PermitConsumed,
    PaidReceiptChanged,
    ContestPaused,
    ProducerForbidden,
    ApprovalRequired,
}
impl Refusal {
    pub(crate) fn public_code(self) -> squad_protocol::ErrorCode {
        use squad_protocol::ErrorCode;
        match self {
            Self::ReceiptMismatch | Self::InvalidQuote => ErrorCode::INVALID_REFERENCE,
            Self::PreparedStartOutstanding | Self::ApprovalRequired => {
                ErrorCode::INVALID_STATE_TRANSITION
            }
            Self::InvalidAmount => ErrorCode::CONFIG_INVALID,
            Self::InvalidDailyState | Self::AmountOverflow => ErrorCode::INTERNAL_ERROR,
            Self::DailyLimitReached => ErrorCode::DAILY_MAX_REACHED,
            Self::ContestApprovalExceeded
            | Self::CallerCeilingExceeded
            | Self::AcceptedQuoteExhausted => ErrorCode::COST_EXCEEDED_APPROVAL,
            Self::SessionRetired => ErrorCode::SESSION_NOT_FOUND,
            Self::StaleWork | Self::PermitConsumed => ErrorCode::STALE_WORK_ATTEMPT,
            Self::PaidReceiptChanged => ErrorCode::CONTEST_PLAN_STALE,
            Self::ContestPaused => ErrorCode::CONTEST_BUSY,
            Self::ProducerForbidden => ErrorCode::PRODUCER_FORBIDDEN,
        }
    }

    /// True human reason; callers attach their platform's labelled action list.
    pub fn message(self) -> &'static str {
        match self {
            Self::ReceiptMismatch => {
                "This receipt belongs to a different request. [r] Reconcile the matching receipt (recommended); [e] count the reserved estimate; [Esc] keep the charge unresolved and stop."
            }
            Self::PreparedStartOutstanding => {
                "This job still has an unsent prepared request. [c] Cancel that request before replacing the job (recommended); [r] keep the original job; [Esc] stop."
            }
            Self::ApprovalRequired => {
                "A new explicit approval is required before sending. Review the exact quote (recommended), choose cheaper models, or cancel."
            }
            Self::ProducerForbidden => {
                "This executor no longer owns the work. Refresh the room (recommended), or stop this request."
            }
            Self::StaleWork => {
                "This work changed before sending. Refresh the work (recommended), review a new quote, or cancel."
            }
            Self::PermitConsumed => {
                "This send permission has already been used or retired. No provider call was started. [Enter] Return to saved work (recommended); [Esc] cancel."
            }
            Self::PaidReceiptChanged => {
                "The paid approval no longer covers this request. No provider call was started. [r] Review the updated quote (recommended); [k] keep saved work; [Esc] cancel."
            }
            Self::ContestPaused => {
                "This contest is paused because an earlier result is unknown. No provider call was started. [Enter] Keep saved work (recommended); [s] stop the contest; [Esc] cancel."
            }
            Self::SessionRetired => {
                "This session was deleted and cannot start work. Open another session, create a session, or quit."
            }
            Self::InvalidAmount => {
                "This request has no valid financial bound. Refresh its quote, choose a priced model, or cancel."
            }
            Self::InvalidQuote => {
                "This quote does not cover the request. Review a fresh quote, change the request, or cancel."
            }
            Self::InvalidDailyState | Self::AmountOverflow => {
                "The saved budget cannot safely admit this request. Review the ledger, reopen the room, or stop."
            }
            Self::ContestApprovalExceeded => {
                "This call exceeds the contest's remaining approval. No provider call was started. [r] Review a new quote (recommended); [k] keep results and stop; [Esc] cancel."
            }
            Self::DailyLimitReached => {
                "This request does not fit the daily limit. Choose cheaper or free models, review a separately approved limit change, or stop."
            }
            Self::CallerCeilingExceeded => {
                "This request exceeds the caller's hard spending ceiling. Reduce the request, choose cheaper models, or stop."
            }
            Self::AcceptedQuoteExhausted => {
                "The accepted quote has no remaining allowance for this request. Review a fresh quote, choose cheaper models, or stop."
            }
        }
    }
}

/// Persist in the same transaction as reservation/start, before provider I/O.
#[derive(Debug, Clone, PartialEq, Eq)]
struct PolicyPermit {
    pub quote: Quote,
    /// Bound authorized by this decision, not a debit or a replenished budget.
    /// Ledger mutation consumes it once at the appropriate boundary; moving an
    /// existing plan hold into an attempt must not consume the authority twice.
    pub upper_bound_micros: MicroUsd,
    /// Persist only when the financial admission transaction commits.
    pub price_class_choice: PriceClassChoice,
    pub explicitly_approved: bool,
}

/// Exactly three outcomes. NeedsApproval is never permission to send.
#[derive(Debug, Clone, PartialEq, Eq)]
enum PolicyDecision {
    Run(PolicyPermit),
    NeedsApproval {
        quote: Quote,
        reason: ApprovalReason,
    },
    Refuse(Refusal),
}

/// Decide admission without changing the ledger or sending a request.
///
/// Hard caller/daily bounds precede approval. Accepted authority must match the
/// whole quote, and its unused share bounds each later start. A new paid quote
/// above threshold, or changing a free/unknown choice, needs explicit approval.
/// Noninteractive callers return the exact quote and a concrete continuation
/// command on NeedsApproval; they must not auto-confirm that result.
#[must_use]
fn evaluate_policy(input: AdmissionInput<'_>) -> PolicyDecision {
    use PolicyDecision::{NeedsApproval, Refuse, Run};
    let bound = input.upper_bound_micros;
    let quote = input.quote;
    if bound > MAX_AMOUNT
        || quote.upper_bound_micros > MAX_AMOUNT
        || input.confirmation_threshold_micros > MAX_AMOUNT
        || input.caller_ceiling_micros.is_some_and(|n| n > MAX_AMOUNT)
    {
        return Refuse(Refusal::AmountOverflow);
    }
    if (quote.price_class == PriceClass::Paid && bound == 0)
        || bound > quote.upper_bound_micros
        || (quote.price_class == PriceClass::Free) != (quote.upper_bound_micros == 0)
        || quote.fingerprint.is_empty()
    {
        return Refuse(Refusal::InvalidQuote);
    }
    if input.caller_ceiling_micros.is_some_and(|cap| bound > cap) {
        return Refuse(Refusal::CallerCeilingExceeded);
    }
    let daily = input.daily;
    if [
        daily.spent_micros,
        daily.reserved_micros,
        daily.limit_micros,
    ]
    .into_iter()
    .any(|n| n > MAX_AMOUNT)
        || daily.covered_reservation_micros > daily.reserved_micros
    {
        return Refuse(Refusal::InvalidDailyState);
    }
    if bound > 0 {
        let covered = daily.covered_reservation_micros.min(bound);
        let used = daily
            .spent_micros
            .checked_add(daily.reserved_micros - covered)
            .and_then(|n| n.checked_add(bound));
        if daily.spent_micros >= daily.limit_micros || used.is_none_or(|n| n > daily.limit_micros) {
            return Refuse(Refusal::DailyLimitReached);
        }
    }
    let explicit = match input.approval {
        Approval::Accepted {
            quote: accepted,
            unused_micros,
        } => {
            if unused_micros > accepted.upper_bound_micros {
                return Refuse(Refusal::InvalidQuote);
            }
            if accepted != quote {
                return NeedsApproval {
                    quote: quote.clone(),
                    reason: ApprovalReason::ChangedQuote,
                };
            }
            if bound > unused_micros {
                return Refuse(Refusal::AcceptedQuoteExhausted);
            }
            true
        }
        Approval::CurrentQuote => true,
        Approval::None => {
            if quote.price_class == PriceClass::Paid
                && input.recorded_price_class != PriceClassChoice::Paid
            {
                return NeedsApproval {
                    quote: quote.clone(),
                    reason: ApprovalReason::PriceClassChange,
                };
            }
            if input.force_review {
                return NeedsApproval {
                    quote: quote.clone(),
                    reason: ApprovalReason::ForcedReview,
                };
            }
            if matches!(input.confirmation, ConfirmationCheck::AtQuote)
                && exceeds_confirmation_threshold(
                    quote.upper_bound_micros,
                    input.confirmation_threshold_micros,
                )
            {
                return NeedsApproval {
                    quote: quote.clone(),
                    reason: ApprovalReason::AboveThreshold,
                };
            }
            false
        }
    };
    Run(PolicyPermit {
        quote: quote.clone(),
        upper_bound_micros: bound,
        price_class_choice: match quote.price_class {
            PriceClass::Free => PriceClassChoice::Free,
            PriceClass::Paid => PriceClassChoice::Paid,
        },
        explicitly_approved: explicit,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quote(bound: u64, material: &str) -> Quote {
        Quote::new(
            &material,
            bound,
            if bound == 0 {
                PriceClass::Free
            } else {
                PriceClass::Paid
            },
        )
        .unwrap()
    }
    fn input(quote: &Quote) -> AdmissionInput<'_> {
        AdmissionInput {
            confirmation: ConfirmationCheck::AtQuote,
            upper_bound_micros: quote.upper_bound_micros(),
            confirmation_threshold_micros: 10,
            force_review: false,
            daily: DailyLimitState {
                spent_micros: 0,
                reserved_micros: 0,
                limit_micros: 100,
                covered_reservation_micros: 0,
            },
            recorded_price_class: PriceClassChoice::Paid,
            quote,
            approval: Approval::None,
            caller_ceiling_micros: None,
        }
    }
    #[test]
    fn strictly_above_threshold_asks_and_exact_equality_runs() {
        for (cost, asks) in [(0, false), (9, false), (10, false), (11, true)] {
            let q = quote(cost, "job");
            let decision = evaluate_policy(input(&q));
            assert_eq!(
                matches!(
                    decision,
                    PolicyDecision::NeedsApproval {
                        reason: ApprovalReason::AboveThreshold,
                        ..
                    }
                ),
                asks
            );
            if !asks {
                assert!(matches!(decision, PolicyDecision::Run(_)));
            }
        }
    }
    #[test]
    fn daily_exact_fit_runs_and_one_micro_more_refuses_even_when_approved() {
        let q = quote(11, "job");
        for (spent, allowed) in [(89, true), (90, false), (100, false)] {
            let mut i = input(&q);
            i.daily.spent_micros = spent;
            i.approval = Approval::CurrentQuote;
            assert_eq!(
                matches!(evaluate_policy(i), PolicyDecision::Run(_)),
                allowed
            );
            if !allowed {
                assert_eq!(
                    evaluate_policy(i),
                    PolicyDecision::Refuse(Refusal::DailyLimitReached)
                );
            }
        }
    }
    #[test]
    fn own_hold_is_not_counted_twice_and_other_holds_still_count() {
        let q = quote(11, "job");
        let mut i = input(&q);
        i.approval = Approval::CurrentQuote;
        i.daily = DailyLimitState {
            spent_micros: 80,
            reserved_micros: 20,
            limit_micros: 100,
            covered_reservation_micros: 11,
        };
        assert!(matches!(evaluate_policy(i), PolicyDecision::Run(_)));
        i.daily.covered_reservation_micros = 10;
        assert_eq!(
            evaluate_policy(i),
            PolicyDecision::Refuse(Refusal::DailyLimitReached)
        );
        i.daily.covered_reservation_micros = 21;
        assert_eq!(
            evaluate_policy(i),
            PolicyDecision::Refuse(Refusal::InvalidDailyState)
        );
    }
    #[test]
    fn free_and_unknown_choices_cannot_automatically_turn_paid_below_threshold() {
        let q = quote(1, "job");
        for class in [PriceClassChoice::Free, PriceClassChoice::Unknown] {
            let mut i = input(&q);
            i.recorded_price_class = class;
            assert_eq!(
                evaluate_policy(i),
                PolicyDecision::NeedsApproval {
                    quote: q.clone(),
                    reason: ApprovalReason::PriceClassChange
                }
            );
            i.approval = Approval::CurrentQuote;
            let PolicyDecision::Run(permit) = evaluate_policy(i) else {
                panic!("explicit quote approval");
            };
            assert_eq!(permit.price_class_choice, PriceClassChoice::Paid);
        }
    }
    #[test]
    fn accepted_quote_is_exact_and_never_replenishes_unused_authority() {
        let q = quote(20, "job");
        let mut i = input(&q);
        i.upper_bound_micros = 3;
        i.approval = Approval::Accepted {
            quote: &q,
            unused_micros: 4,
        };
        let PolicyDecision::Run(permit) = evaluate_policy(i) else {
            panic!("covered call");
        };
        assert_eq!(permit.upper_bound_micros, 3);
        i.approval = Approval::Accepted {
            quote: &q,
            unused_micros: 2,
        };
        assert_eq!(
            evaluate_policy(i),
            PolicyDecision::Refuse(Refusal::AcceptedQuoteExhausted)
        );
    }
    #[test]
    fn larger_plan_repriced_model_and_second_probe_need_the_new_exact_quote() {
        let old = quote(11, "model:a rates:1 probe:16");
        for new in [
            quote(12, "model:a rates:1 probe:16"),
            quote(11, "model:a rates:2 probe:16"),
            quote(50, "model:a rates:1 probe:2048"),
        ] {
            let mut i = input(&new);
            i.approval = Approval::Accepted {
                quote: &old,
                unused_micros: 11,
            };
            assert_eq!(
                evaluate_policy(i),
                PolicyDecision::NeedsApproval {
                    quote: new.clone(),
                    reason: ApprovalReason::ChangedQuote
                }
            );
        }
    }
    #[test]
    fn explicit_current_quote_still_obeys_daily_and_caller_ceiling() {
        let q = quote(11, "job");
        let mut i = input(&q);
        i.approval = Approval::CurrentQuote;
        i.caller_ceiling_micros = Some(10);
        assert_eq!(
            evaluate_policy(i),
            PolicyDecision::Refuse(Refusal::CallerCeilingExceeded)
        );
        i.caller_ceiling_micros = Some(11);
        assert!(matches!(evaluate_policy(i), PolicyDecision::Run(_)));
        i.daily.limit_micros = 10;
        assert_eq!(
            evaluate_policy(i),
            PolicyDecision::Refuse(Refusal::DailyLimitReached)
        );
    }
    #[test]
    fn free_starts_stay_free_at_exhausted_daily_and_zero_caller_ceiling() {
        let q = quote(0, "free");
        let mut i = input(&q);
        i.recorded_price_class = PriceClassChoice::Free;
        i.daily.spent_micros = 100;
        i.caller_ceiling_micros = Some(0);
        assert!(matches!(evaluate_policy(i), PolicyDecision::Run(_)));
    }
    #[test]
    fn invalid_and_overflowing_amounts_refuse_without_wrapping() {
        assert_eq!(
            Quote::new(&"bad", 1, PriceClass::Free),
            Err(Refusal::InvalidQuote)
        );
        assert_eq!(
            Quote::new(&"bad", 0, PriceClass::Paid),
            Err(Refusal::InvalidQuote)
        );
        let q = quote(1, "job");
        let mut i = input(&q);
        i.upper_bound_micros = u64::MAX;
        assert_eq!(
            evaluate_policy(i),
            PolicyDecision::Refuse(Refusal::AmountOverflow)
        );
        i = input(&q);
        i.daily.spent_micros = MAX_AMOUNT;
        i.daily.reserved_micros = MAX_AMOUNT;
        assert_eq!(
            evaluate_policy(i),
            PolicyDecision::Refuse(Refusal::DailyLimitReached)
        );
    }
    #[test]
    fn canonical_material_order_is_stable_but_scope_and_rates_change_identity() {
        let a = Quote::new(
            &serde_json::json!({"scope":"one","rate":"1"}),
            11,
            PriceClass::Paid,
        )
        .unwrap();
        let b = Quote::new(
            &serde_json::json!({"rate":"1","scope":"one"}),
            11,
            PriceClass::Paid,
        )
        .unwrap();
        let c = Quote::new(
            &serde_json::json!({"scope":"two","rate":"1"}),
            11,
            PriceClass::Paid,
        )
        .unwrap();
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn sub_micro_ceilings_never_round_up_and_invalid_usd_never_saturates() {
        assert_eq!(upper_bound_from_usd(0.0000002), Ok(1));
        assert_eq!(ceiling_from_usd(0.0000002), Ok(0));
        for usd in [-1.0, f64::NAN, f64::INFINITY, f64::MAX] {
            assert_eq!(upper_bound_from_usd(usd), Err(Refusal::InvalidAmount));
            assert_eq!(ceiling_from_usd(usd), Err(Refusal::InvalidAmount));
        }
        let q = quote(1, "fractional ceiling");
        let mut i = input(&q);
        i.caller_ceiling_micros = Some(ceiling_from_usd(0.0000002).unwrap());
        assert_eq!(
            evaluate_policy(i),
            PolicyDecision::Refuse(Refusal::CallerCeilingExceeded)
        );
    }

    #[test]
    fn forced_preview_uses_an_explicit_flag_instead_of_negative_money() {
        for cost in [0, 1] {
            let q = quote(cost, "forced preview");
            let mut i = input(&q);
            i.force_review = true;
            assert_eq!(
                evaluate_policy(i),
                PolicyDecision::NeedsApproval {
                    quote: q.clone(),
                    reason: ApprovalReason::ForcedReview
                }
            );
            i.approval = Approval::Accepted {
                quote: &q,
                unused_micros: cost,
            };
            assert!(matches!(evaluate_policy(i), PolicyDecision::Run(_)));
        }
    }
}
