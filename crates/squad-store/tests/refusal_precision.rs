use squad_store::{Store, accounting};

#[test]
fn refusal_preserves_subcent_required_remaining_and_limit() {
    // Explicit display expectations independently cover each rounding role.
    for (amount, upper, remaining, next_required) in [
        (1, "$0.000001", "$0.000001", "$0.000002"),
        (100, "$0.00010", "$0.00010", "$0.00011"),
        (1_200, "$0.0012", "$0.0012", "$0.0013"),
        (9_999, "$0.01", "$0.0099", "$0.01"),
    ] {
        let text = accounting::daily_max_text(amount, Some((0, amount)));
        let exact_equal = if amount == 9_999 { "$0.009999" } else { upper };
        assert!(text.starts_with(&format!("This step may cost up to {exact_equal}; {exact_equal} is left of this session limit of {exact_equal}.")), "{text}");
        assert!(
            accounting::daily_max_text(amount, None).starts_with(&format!(
                "This session limit of {upper} cannot cover this step."
            ))
        );
        let store = Store::open(":memory:").unwrap();
        store
            .call(move |db| {
                let before = accounting::daily(db, "2026-12-04")?;
                let error = accounting::admit(db, "2026-12-04", amount + 1, amount)
                    .unwrap_err()
                    .to_string();
                let shown_left = if amount==9_999 { "$0.009999" } else {remaining};
                let shown_max = if amount==9_999 { "$0.009999" } else {upper};
                assert!(error.contains(&format!("This step may cost up to {next_required}; {shown_left} is left of this session limit of {shown_max}.")), "{error}");
                // Formatting does not alter the ledger or the admission inputs.
                assert_eq!(accounting::daily(db, "2026-12-04")?, before);
                assert_eq!(accounting::reported_micros(amount as f64 / 1e6).unwrap(), amount);
                Ok(())
            })
            .unwrap();
    }
}

#[test]
fn preview_reuses_the_same_session_maximum_everywhere() {
    let shown = accounting::preview_refusal(0.009999, 10000, 9999, 0);
    assert!(
        shown.contains("this session limit of $0.009999."),
        "{shown}"
    );
    assert!(shown.contains("session limit $0.009999."), "{shown}");
    assert!(!shown.contains("session limit $0.01."), "{shown}");
}
