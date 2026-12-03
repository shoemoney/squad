use proptest::prelude::*;
use squad_core::export::result;
use squad_protocol::ContestKind::*;

proptest! {
    #![proptest_config(squad_test_support::property::config())]
    #[test]
    fn property_export_fixture_mutations(bytes in prop_oneof![
        squad_test_support::property::mutated(include_bytes!("snapshots/export__debate.snap")),
        squad_test_support::property::mutated(include_bytes!("snapshots/export__tournament.snap")),
        squad_test_support::property::mutated(include_bytes!("snapshots/probe_export__committed_probe_export_snapshot_and_scope_matching.snap"))
    ]) {
        let source = String::from_utf8_lossy(&bytes);
        for kind in [Tune,BassAckwardsPrd,Forge,Forecast,Decide,Negotiate,BlowItUp,NegativeNancy,
                     Readback,Debugging,Trace,Rank,Debate,Tournament,Grill,Census,Crosscheck,Survey,Probe] {
            let rendered = result::render(&source, kind, &Default::default());
            prop_assert!(!rendered.is_empty());
        }
        let _ = result::outcome_summary(&source);
        prop_assert_eq!(result::line_count(&source), source.lines().count());
    }
    #[test]
    fn property_prd_filename(source in ".{0,2048}") {
        let slug = squad_core::orchestrator::bass_ackwards_prd::slug(&source);
        prop_assert!(!slug.is_empty() && slug.len() <= 48);
        prop_assert!(slug.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'));
    }
}
