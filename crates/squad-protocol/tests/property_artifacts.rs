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
proptest! {
    #![proptest_config(squad_test_support::property::config())]
    #[test]
    fn property_negative_nancy_artifacts(value in squad_test_support::property::json(), kind in prop::sample::select(vec!["negative_nancy.attack", "negative_nancy.revision", "negative_nancy.report"])) {
        if let Err(error) = squad_protocol::negative_nancy::validate_artifact(kind, &value) {
            prop_assert!(!error.message.is_empty());
        }
    }
}
proptest! {
    #![proptest_config(squad_test_support::property::config())]
    #[test]
    fn property_forecast_artifacts(value in squad_test_support::property::json(), kind in prop::sample::select(vec!["forecast.setup", "forecast.frame", "forecast.estimate", "forecast.revise", "forecast.cruxes", "forecast.bundle", "forecast.aggregate", "forecast.report"])) {
        if let Err(error) = squad_protocol::forecast::validate_artifact(kind, &value) {
            prop_assert!(!error.message.is_empty());
        }
    }
}
proptest! {
    #![proptest_config(squad_test_support::property::config())]
    #[test]
    fn property_forge_artifacts(value in squad_test_support::property::json(), kind in prop::sample::select(vec!["forge.draft", "forge.rank", "forge.fuse", "forge.judge", "forge.labels", "forge.tally", "forge.report"])) {
        if let Err(error) = squad_protocol::forge::validate_artifact(kind, &value) {
            prop_assert!(!error.message.is_empty());
        }
    }
}
proptest! {
    #![proptest_config(squad_test_support::property::config())]
    #[test]
    fn property_trace_artifacts(value in squad_test_support::property::json(), kind in prop::sample::select(vec!["trace.extract", "trace.merge", "trace.verify", "trace.assemble", "trace.quote_checks", "trace.ledger", "trace.report"])) {
        if let Err(error) = squad_protocol::trace::validate_artifact(kind, &value) {
            prop_assert!(!error.message.is_empty());
        }
    }
}
proptest! {
    #![proptest_config(squad_test_support::property::config())]
    #[test]
    fn property_bass_ackwards_prd_artifacts(value in squad_test_support::property::json(), kind in prop::sample::select(vec!["done", "freeze", "tree", "version", "review", "must_have", "finalize", "apply", "checks", "saved", "report", "definition", "setup"])) {
        if let Err(error) = squad_protocol::bass_ackwards_prd::validate_artifact(kind, &value) {
            prop_assert!(!error.message.is_empty());
        }
    }
}
proptest! {
    #![proptest_config(squad_test_support::property::config())]
    #[test]
    fn property_rank_artifacts(value in squad_test_support::property::json(), kind in prop::sample::select(vec!["rank.compare", "rank.explain", "rank.tally", "rank.report"])) {
        if let Err(error) = squad_protocol::rank::validate_artifact(kind, &value) {
            prop_assert!(!error.message.is_empty());
        }
    }
}
proptest! {
    #![proptest_config(squad_test_support::property::config())]
    #[test]
    fn property_blow_it_up_artifacts(value in squad_test_support::property::json(), kind in prop::sample::select(vec!["blow_it_up.attack", "blow_it_up.challenge", "blow_it_up.rule", "blow_it_up.report", "blow_it_up.pool", "blow_it_up.tally", "blow_it_up.case"])) {
        if let Err(error) = squad_protocol::blow_it_up::validate_artifact(kind, &value) {
            prop_assert!(!error.message.is_empty());
        }
    }
}
proptest! {
    #![proptest_config(squad_test_support::property::config())]
    #[test]
    fn property_negotiate_artifacts(value in squad_test_support::property::json(), kind in prop::sample::select(vec!["negotiate.map", "negotiate.brief", "negotiate.package", "negotiate.move", "negotiate.counter", "negotiate.playbook", "negotiate.turn", "negotiate.roles", "negotiate.report"])) {
        if let Err(error) = squad_protocol::negotiate::validate_artifact(kind, &value) {
            prop_assert!(!error.message.is_empty());
        }
    }
}
proptest! {
    #![proptest_config(squad_test_support::property::config())]
    #[test]
    fn property_readback_artifacts(value in squad_test_support::property::json(), kind in prop::sample::select(vec!["readback.interpret", "readback.diff", "readback.rewrite", "readback.report"])) {
        if let Err(error) = squad_protocol::readback::validate_artifact(kind, &value) {
            prop_assert!(!error.message.is_empty());
        }
    }
}
proptest! {
    #![proptest_config(squad_test_support::property::config())]
    #[test]
    fn property_tune_artifacts(value in squad_test_support::property::json(), kind in prop::sample::select(vec!["tune.cases", "tune.freeze", "tune.mutate", "tune.score", "tune.execute", "tune.suite", "tune.candidate", "tune.digest", "tune.generation", "tune.holdout", "tune.report"])) {
        if let Err(error) = squad_protocol::tune::validate_artifact(kind, &value) {
            prop_assert!(!error.message.is_empty());
        }
    }
}
proptest! {
    #![proptest_config(squad_test_support::property::config())]
    #[test]
    fn property_decide_artifacts(value in squad_test_support::property::json(), kind in prop::sample::select(vec!["decide.options", "decide.shortlist", "decide.criteria", "decide.freeze", "decide.score", "decide.explain", "decide.matrix", "decide.rubric", "decide.report"])) {
        if let Err(error) = squad_protocol::decide::validate_artifact(kind, &value) {
            prop_assert!(!error.message.is_empty());
        }
    }
}
