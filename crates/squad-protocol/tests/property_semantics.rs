//! Semantic validation must diagnose malformed declared values without panicking.
use proptest::prelude::*;
use squad_protocol::validation;

macro_rules! semantic {
    ($name:ident, $ty:ty) => {
        proptest! {
            #![proptest_config(squad_test_support::property::config())]
            #[test]
            fn $name(value in squad_test_support::property::schema_json(validation::schema::<$ty>())) {
                if let Ok(decoded) = validation::decode::<$ty>(&value)
                    && let Err(error) = decoded.validate() {
                    prop_assert!(!error.message.trim().is_empty());
                }
            }
        }
    };
}
semantic!(
    property_bass_ackwards_prd_bassackwardsprddocument,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdDocument
);
semantic!(
    property_bass_ackwards_prd_bassackwardsprdtree,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdTree
);
semantic!(
    property_blow_it_up_blowitupcasematerial,
    squad_protocol::blow_it_up::BlowItUpCaseMaterial
);
semantic!(
    property_blow_it_up_blowitupchallenge,
    squad_protocol::blow_it_up::BlowItUpChallenge
);
semantic!(
    property_blow_it_up_blowitupruling,
    squad_protocol::blow_it_up::BlowItUpRuling
);
semantic!(
    property_census_censuspreflight,
    squad_protocol::census::CensusPreflight
);
semantic!(
    property_census_censusreport,
    squad_protocol::census::CensusReport
);
semantic!(
    property_census_censussetup,
    squad_protocol::census::CensusSetup
);
semantic!(
    property_crosscheck_crosscheckgrid,
    squad_protocol::crosscheck::CrosscheckGrid
);
semantic!(
    property_crosscheck_crosscheckpreflight,
    squad_protocol::crosscheck::CrosscheckPreflight
);
semantic!(
    property_debate_debateestimate,
    squad_protocol::debate::DebateEstimate
);
semantic!(
    property_debate_debatepreflight,
    squad_protocol::debate::DebatePreflight
);
semantic!(
    property_debate_debatesetup,
    squad_protocol::debate::DebateSetup
);
semantic!(
    property_debate_debatestate,
    squad_protocol::debate::DebateState
);
semantic!(
    property_debugging_debuggingselection,
    squad_protocol::debugging::DebuggingSelection
);
semantic!(
    property_debugging_debuggingsetup,
    squad_protocol::debugging::DebuggingSetup
);
semantic!(
    property_debugging_debuggingtestproposal,
    squad_protocol::debugging::DebuggingTestProposal
);
semantic!(
    property_decide_decidecriteria,
    squad_protocol::decide::DecideCriteria
);
semantic!(
    property_decide_decidefreeze,
    squad_protocol::decide::DecideFreeze
);
semantic!(
    property_decide_decidescores,
    squad_protocol::decide::DecideScores
);
semantic!(
    property_decide_decideshortlist,
    squad_protocol::decide::DecideShortlist
);
semantic!(
    property_envelopes_committedenvelope,
    squad_protocol::envelopes::CommittedEnvelope
);
semantic!(
    property_envelopes_producerenvelope,
    squad_protocol::envelopes::ProducerEnvelope
);
semantic!(
    property_envelopes_usagerecord,
    squad_protocol::envelopes::UsageRecord
);
semantic!(
    property_forecast_forecastframe,
    squad_protocol::forecast::ForecastFrame
);
semantic!(property_forge_forgestate, squad_protocol::forge::ForgeState);
semantic!(
    property_grill_grillquestion,
    squad_protocol::grill::GrillQuestion
);
semantic!(property_grill_grillsetup, squad_protocol::grill::GrillSetup);
semantic!(property_grill_grillstate, squad_protocol::grill::GrillState);
semantic!(
    property_negotiate_negotiatesetup,
    squad_protocol::negotiate::NegotiateSetup
);
semantic!(
    property_probe_probecasematerial,
    squad_protocol::probe::ProbeCaseMaterial
);
semantic!(
    property_probe_probepreflight,
    squad_protocol::probe::ProbePreflight
);
semantic!(property_probe_probesetup, squad_protocol::probe::ProbeSetup);
semantic!(property_rank_ranksetup, squad_protocol::rank::RankSetup);
semantic!(
    property_readback_readbackinterpretation,
    squad_protocol::readback::ReadbackInterpretation
);
semantic!(
    property_readback_readbackledger,
    squad_protocol::readback::ReadbackLedger
);
semantic!(
    property_readback_readbackrewrite,
    squad_protocol::readback::ReadbackRewrite
);
semantic!(
    property_readback_readbacksetup,
    squad_protocol::readback::ReadbackSetup
);
semantic!(
    property_survey_surveycompleteness,
    squad_protocol::survey::SurveyCompleteness
);
semantic!(
    property_survey_surveypreflight,
    squad_protocol::survey::SurveyPreflight
);
semantic!(
    property_survey_surveyselection,
    squad_protocol::survey::SurveySelection
);
semantic!(
    property_survey_surveysetup,
    squad_protocol::survey::SurveySetup
);
semantic!(
    property_survey_surveystate,
    squad_protocol::survey::SurveyState
);
semantic!(
    property_tournament_tournamentstate,
    squad_protocol::tournament::TournamentState
);
semantic!(
    property_trace_traceclaims,
    squad_protocol::trace::TraceClaims
);
semantic!(
    property_trace_traceextraction,
    squad_protocol::trace::TraceExtraction
);
semantic!(property_trace_tracesetup, squad_protocol::trace::TraceSetup);
semantic!(
    property_trace_traceverification,
    squad_protocol::trace::TraceVerification
);
semantic!(property_work_work, squad_protocol::work::Work);

proptest! {
    #![proptest_config(squad_test_support::property::config())]
    #[test]
    fn property_tournament_ranking_parser(raw in ".{0,1024}", value in squad_test_support::property::json()) {
        let labels = vec!["A".into(), "B".into()];
        for input in [raw, serde_json::to_string(&value).unwrap()] {
            if let Err(error) = squad_protocol::tournament::TournamentJudgeResponse::from_json(&input, &labels) {
                prop_assert!(!error.message.is_empty());
            }
        }
    }
}

proptest! {
    #![proptest_config(squad_test_support::property::config())]
    #[test]
    fn property_usage_full_range_round_trip(input in any::<u64>(), output in any::<u64>(),
        cost in proptest::option::of(any::<f64>().prop_filter("JSON requires finite costs", |value| value.is_finite()))) {
        let expected = squad_protocol::Usage { input_tokens: input, output_tokens: output, cost_usd: cost };
        let bytes = serde_json::to_vec(&expected).unwrap();
        let decoded: squad_protocol::Usage = serde_json::from_slice(&bytes).unwrap();
        prop_assert_eq!(decoded, expected);
    }
}
