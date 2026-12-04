use squad_store::{Store, accounting};

#[test]
fn refusal_preserves_subcent_required_remaining_and_limit() {
    for amount in [1, 100, 1_200, 9_999] {
        let expected = format!("${:.6}", amount as f64 / 1e6);
        let text = accounting::daily_max_text(amount, Some((0, amount)));
        assert_eq!(text.matches(&expected).count(), 3, "{text}");
        assert!(accounting::daily_max_text(amount, None).contains(&expected));
        let store = Store::open(":memory:").unwrap();
        store
            .call(move |db| {
                let error = accounting::admit(db, "2026-12-04", amount + 1, amount)
                    .unwrap_err()
                    .to_string();
                assert_eq!(error.matches(&expected).count(), 2, "{error}");
                let required = if amount + 1 == 10_000 {
                    "$0.01".to_owned()
                } else {
                    format!("${:.6}", (amount + 1) as f64 / 1e6)
                };
                assert!(error.contains(&required), "{error}");
                Ok(())
            })
            .unwrap();
    }
}
