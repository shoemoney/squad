use squad_protocol::*;
#[test]
fn stale_price_admission_offers_fresh_quote_models_and_cancel_without_spending() {
    let failure =
        squad_core::router::error(ErrorCode::COST_UNKNOWN, "Saved prices need a fresh quote");
    let recovery = failure.recovery.unwrap();
    let selected = recovery
        .options
        .iter()
        .find(|option| option.selected)
        .unwrap();
    assert!(selected.label.to_lowercase().contains("fresh quote"));
    assert_eq!(selected.action, RecoveryAction::Edit);
    assert!(
        recovery
            .options
            .iter()
            .any(|option| option.action == RecoveryAction::Models)
    );
    assert!(
        recovery
            .options
            .iter()
            .any(|option| option.action == RecoveryAction::Cancel)
    );
}
