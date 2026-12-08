use super::*;

fn quote(amount: u64) -> Quote {
    Quote::new(
        &"numeric policy matrix",
        amount,
        if amount == 0 {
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

fn assert_run(input: AdmissionInput<'_>) {
    assert!(
        matches!(evaluate_policy(input), PolicyDecision::Run(_)),
        "{input:?}"
    );
}

fn assert_refusal(input: AdmissionInput<'_>, reason: Refusal) {
    assert_eq!(evaluate_policy(input), PolicyDecision::Refuse(reason));
}

fn assert_review(input: AdmissionInput<'_>, reason: ApprovalReason) {
    assert_eq!(
        evaluate_policy(input),
        PolicyDecision::NeedsApproval {
            quote: input.quote.clone(),
            reason,
        }
    );
}

#[test]
fn zero_threshold_one_micro_requires_approval() {
    let paid = quote(1);
    let mut i = input(&paid);
    i.confirmation_threshold_micros = 0;
    assert_review(i, ApprovalReason::AboveThreshold);
    let free = quote(0);
    i = input(&free);
    i.confirmation_threshold_micros = 0;
    assert_run(i);
}

#[test]
fn zero_daily_limit_blocks_paid_but_allows_free_with_either_approval() {
    for amount in [0, 1] {
        let q = quote(amount);
        for approval in [
            Approval::CurrentQuote,
            Approval::Accepted {
                quote: &q,
                unused_micros: amount,
            },
        ] {
            let mut i = input(&q);
            i.daily.limit_micros = 0;
            i.approval = approval;
            if amount == 0 {
                assert_run(i);
            } else {
                assert_refusal(i, Refusal::DailyLimitReached);
            }
        }
    }
}

#[test]
fn paid_dispatch_cannot_claim_zero_bound() {
    let q = quote(1);
    let mut i = input(&q);
    i.upper_bound_micros = 0;
    i.daily.limit_micros = 0;
    i.caller_ceiling_micros = Some(0);
    i.approval = Approval::CurrentQuote;
    assert_refusal(i, Refusal::InvalidQuote);
}

#[test]
fn genuine_second_add_overflow_refuses() {
    // Two signed ledger maxima sum to u64::MAX-1. Adding two really
    // overflows u64; adding one in the older test only reached u64::MAX.
    let q = quote(2);
    let mut i = input(&q);
    i.daily.spent_micros = MAX_AMOUNT;
    i.daily.reserved_micros = MAX_AMOUNT;
    i.daily.limit_micros = MAX_AMOUNT;
    i.approval = Approval::CurrentQuote;
    assert_refusal(i, Refusal::DailyLimitReached);
}

#[test]
fn maximum_integer_exact_fit_runs_and_one_outstanding_micro_refuses() {
    let q = quote(MAX_AMOUNT);
    let mut i = input(&q);
    i.daily.limit_micros = MAX_AMOUNT;
    i.approval = Approval::CurrentQuote;
    assert_run(i);
    i.daily.reserved_micros = 1;
    assert_refusal(i, Refusal::DailyLimitReached);
}

#[test]
fn every_oversized_policy_input_has_a_defined_refusal_even_for_free() {
    for amount in [0, 1] {
        let q = quote(amount);
        for field in ["bound", "threshold", "cap", "quote"] {
            let mut malformed = q.clone();
            if field == "quote" {
                malformed.upper_bound_micros = MAX_AMOUNT + 1;
            }
            let mut i = input(&malformed);
            match field {
                "bound" => i.upper_bound_micros = MAX_AMOUNT + 1,
                "threshold" => i.confirmation_threshold_micros = MAX_AMOUNT + 1,
                "cap" => i.caller_ceiling_micros = Some(MAX_AMOUNT + 1),
                _ => (),
            }
            assert_refusal(i, Refusal::AmountOverflow);
        }
        for field in ["spent", "reserved", "limit"] {
            let mut i = input(&q);
            match field {
                "spent" => i.daily.spent_micros = MAX_AMOUNT + 1,
                "reserved" => i.daily.reserved_micros = MAX_AMOUNT + 1,
                "limit" => i.daily.limit_micros = MAX_AMOUNT + 1,
                _ => unreachable!(),
            }
            assert_refusal(i, Refusal::InvalidDailyState);
        }
    }
    assert_eq!(
        Quote::new(&"oversized", MAX_AMOUNT + 1, PriceClass::Paid),
        Err(Refusal::InvalidQuote)
    );
}

#[test]
fn malformed_private_quote_shapes_still_fail_policy_validation() {
    for (amount, class, fingerprint) in [
        (1, PriceClass::Free, "valid"),
        (0, PriceClass::Paid, "valid"),
        (1, PriceClass::Paid, ""),
    ] {
        let q = Quote {
            upper_bound_micros: amount,
            price_class: class,
            fingerprint: fingerprint.into(),
        };
        assert_refusal(input(&q), Refusal::InvalidQuote);
    }
    let free = quote(0);
    let mut i = input(&free);
    i.daily.covered_reservation_micros = 1;
    assert_refusal(i, Refusal::InvalidDailyState);
}

#[test]
fn covered_hold_is_clamped_to_invocation_and_other_holds_remain_counted() {
    let q = quote(11);
    let mut i = input(&q);
    i.approval = Approval::CurrentQuote;
    i.daily = DailyLimitState {
        spent_micros: 80,
        reserved_micros: 20,
        limit_micros: 100,
        covered_reservation_micros: 20,
    };
    assert_run(i);
    // Crediting all twenty instead of only eleven would wrongly allow this.
    i.daily.spent_micros = 81;
    assert_refusal(i, Refusal::DailyLimitReached);
    i.daily.spent_micros = 80;
    i.daily.covered_reservation_micros = 0;
    assert_refusal(i, Refusal::DailyLimitReached);
}

#[test]
fn accepted_unused_cannot_exceed_quote_and_exact_remaining_share_fits() {
    let q = quote(20);
    let mut i = input(&q);
    i.upper_bound_micros = 3;
    for (unused, refusal) in [
        (21, Some(Refusal::InvalidQuote)),
        (3, None),
        (0, Some(Refusal::AcceptedQuoteExhausted)),
    ] {
        i.approval = Approval::Accepted {
            quote: &q,
            unused_micros: unused,
        };
        if let Some(reason) = refusal {
            assert_refusal(i, reason);
        } else {
            assert_run(i);
        }
    }
}

#[test]
fn mismatch_precedes_exhaustion_but_not_daily_or_caller_limits() {
    let old = quote(20);
    let new = Quote::new(&"different rendered request", 20, PriceClass::Paid).unwrap();
    let mut i = input(&new);
    i.upper_bound_micros = 3;
    i.approval = Approval::Accepted {
        quote: &old,
        unused_micros: 2,
    };
    assert_review(i, ApprovalReason::ChangedQuote);
    i.daily.limit_micros = 2;
    assert_refusal(i, Refusal::DailyLimitReached);
    i.caller_ceiling_micros = Some(2);
    assert_refusal(i, Refusal::CallerCeilingExceeded);
}

#[test]
fn raw_equal_sub_micro_threshold_uses_canonical_units() {
    let q = quote(upper_bound_from_usd(0.0000002).unwrap());
    assert_eq!(q.upper_bound_micros(), 1);
    let mut i = input(&q);
    i.confirmation_threshold_micros = ceiling_from_usd(0.0000002).unwrap();
    assert_eq!(i.confirmation_threshold_micros, 0);
    assert_review(i, ApprovalReason::AboveThreshold);
    for (usd, bound, ceiling) in [
        (0.0, 0, 0),
        (f64::MIN_POSITIVE, 1, 0),
        (f64::from_bits(0.000001_f64.to_bits() - 1), 1, 0),
        (0.000001, 1, 1),
        (f64::from_bits(0.000001_f64.to_bits() + 1), 2, 1),
    ] {
        assert_eq!(upper_bound_from_usd(usd), Ok(bound), "USD {usd:?}");
        assert_eq!(ceiling_from_usd(usd), Ok(ceiling), "USD {usd:?}");
    }
}

#[test]
fn invalid_usd_and_float_range_fail_closed() {
    let signed_boundary_usd = 9_223_372_036_854_775_808_f64 / 1_000_000.0;
    for usd in [
        f64::NEG_INFINITY,
        -f64::MIN_POSITIVE,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::MAX,
        signed_boundary_usd,
    ] {
        assert_eq!(
            upper_bound_from_usd(usd),
            Err(Refusal::InvalidAmount),
            "USD {usd:?}"
        );
        assert_eq!(
            ceiling_from_usd(usd),
            Err(Refusal::InvalidAmount),
            "USD {usd:?}"
        );
    }
    assert_eq!(upper_bound_from_usd(-0.0), Ok(0));
    assert_eq!(ceiling_from_usd(-0.0), Ok(0));
}

#[test]
fn approval_and_cap_never_bypass_daily_refusal() {
    let q = quote(11);
    let changed = Quote::new(&"older quote", 11, PriceClass::Paid).unwrap();
    for approval in [
        Approval::None,
        Approval::CurrentQuote,
        Approval::Accepted {
            quote: &q,
            unused_micros: 11,
        },
        Approval::Accepted {
            quote: &changed,
            unused_micros: 11,
        },
    ] {
        for choice in [
            PriceClassChoice::Paid,
            PriceClassChoice::Free,
            PriceClassChoice::Unknown,
        ] {
            for cap in [None, Some(11), Some(10)] {
                let mut i = input(&q);
                i.approval = approval;
                i.recorded_price_class = choice;
                i.daily.spent_micros = 90;
                i.caller_ceiling_micros = cap;
                assert_refusal(
                    i,
                    if cap == Some(10) {
                        Refusal::CallerCeilingExceeded
                    } else {
                        Refusal::DailyLimitReached
                    },
                );
            }
        }
    }
}

#[test]
fn force_review_and_class_change_have_explicit_precedence() {
    let q = quote(1);
    let mut i = input(&q);
    i.recorded_price_class = PriceClassChoice::Free;
    i.force_review = true;
    i.confirmation_threshold_micros = 0;
    assert_review(i, ApprovalReason::PriceClassChange);
    i.recorded_price_class = PriceClassChoice::Paid;
    assert_review(i, ApprovalReason::ForcedReview);
    i.approval = Approval::CurrentQuote;
    assert_run(i);
}
