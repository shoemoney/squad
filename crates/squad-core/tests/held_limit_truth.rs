use squad_core::router::daily_cap_error;
use squad_protocol::ErrorCode;
use squad_store::{Store, accounting};

#[test]
fn admission_refusal_names_funds_left_after_existing_holds_without_mutating_ledger() {
    let store = Store::open(":memory:").unwrap();
    store.call(|db| {
        let day = "2026-12-04";
        db.execute("INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES (?1,180000,0,0)", [day])?;
        accounting::reserve(db, "other-work-hold", None, day, 2_000_000, 2_500_000)?;
        let before = accounting::daily(db, day)?;
        let changes_before: i64 = db.query_row("SELECT total_changes()", [], |row| row.get(0))?;
        let error = daily_cap_error(db, day, 500_000, 2_500_000);
        let changes_after: i64 = db.query_row("SELECT total_changes()", [], |row| row.get(0))?;
        assert_eq!(error.code, ErrorCode::DAILY_MAX_REACHED);
        let text = error.text.as_str();
        assert!(text.contains("$0.32 is left"), "{text}");
        assert!(text.contains("held for other work $2.00"), "{text}");
        assert!(text.contains("may cost up to $0.50"), "{text}");
        assert!(text.contains("limit of $2.50"), "{text}");
        assert!(text.contains(accounting::SESSION_LIMIT_SCOPE));
        for false_claim in ["reached", "exhausted", "spent $2.50", "$2.32 is left"] {
            assert!(!text.to_lowercase().contains(&false_claim.to_lowercase()), "{text}");
        }
        assert_eq!(accounting::daily(db, day)?, before);
        assert_eq!(changes_before, changes_after);
        assert_eq!(accounting::admit(db, day, 500_000, 2_500_000).unwrap_err().domain_code(), Some(ErrorCode::DAILY_MAX_REACHED));
        Ok(())
    }).unwrap();
}

#[test]
fn zero_held_wrapper_preserves_the_existing_message_exactly() {
    for amounts in [Some((180_000, 500_000)), None] {
        assert_eq!(
            accounting::daily_max_text(2_500_000, amounts),
            accounting::daily_max_text_with_held(2_500_000, amounts, 0)
        );
    }
}

#[test]
fn preview_refusal_leading_left_matches_funds_after_holds() {
    let text = accounting::preview_refusal_with_held(0.4, 500_000, 2_500_000, 180_000, 2_000_000);
    assert!(text.contains("$0.32 is left"), "{text}");
    assert!(
        !text.contains("$2.32 is left"),
        "hold was ignored in leading balance: {text}"
    );
    assert!(text.contains("held for other work $2.00"), "{text}");
    assert!(text.contains("available now $0.32"), "{text}");
}
