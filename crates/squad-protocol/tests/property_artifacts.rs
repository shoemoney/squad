use proptest::prelude::*;

proptest! {
    #![proptest_config(squad_test_support::property::config())]
    #[test]
    fn property_debugging_artifacts(value in squad_test_support::property::json(), kind in prop::sample::select(vec!["debug.hypothesize", "debug.merge", "debug.test", "debug.select", "debug.result", "debug.elimination", "debug.report"])) {
        if let Err(error) = squad_protocol::debugging::validate_artifact(kind, &value) {
            prop_assert!(!error.message.is_empty());
        }
    }
}
