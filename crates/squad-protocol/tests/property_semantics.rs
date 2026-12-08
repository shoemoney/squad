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
    property_bass_ackwards_prd_bassackwardsprdstate,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdState
);
semantic!(
    property_bass_ackwards_prd_bassackwardsprdtree,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdTree
);
semantic!(
    property_blow_it_up_blowitupattack,
    squad_protocol::blow_it_up::BlowItUpAttack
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
    property_blow_it_up_blowitupsetup,
    squad_protocol::blow_it_up::BlowItUpSetup
);
semantic!(
    property_blow_it_up_blowitupstate,
    squad_protocol::blow_it_up::BlowItUpState
);
semantic!(
    property_census_censushuntoutput,
    squad_protocol::census::CensusHuntOutput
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
    property_census_censusstate,
    squad_protocol::census::CensusState
);
semantic!(
    property_crosscheck_crosscheckacceptance,
    squad_protocol::crosscheck::CrosscheckAcceptance
);
semantic!(
    property_crosscheck_crosscheckgrid,
    squad_protocol::crosscheck::CrosscheckGrid
);
semantic!(
    property_crosscheck_crosscheckinventoryresponse,
    squad_protocol::crosscheck::CrosscheckInventoryResponse
);
semantic!(
    property_crosscheck_crosscheckpreflight,
    squad_protocol::crosscheck::CrosscheckPreflight
);
semantic!(
    property_crosscheck_crosschecksetup,
    squad_protocol::crosscheck::CrosscheckSetup
);
semantic!(
    property_crosscheck_crosscheckstate,
    squad_protocol::crosscheck::CrosscheckState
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
    property_debugging_debuggingdifferential,
    squad_protocol::debugging::DebuggingDifferential
);
semantic!(
    property_debugging_debugginghypotheses,
    squad_protocol::debugging::DebuggingHypotheses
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
    property_debugging_debuggingstate,
    squad_protocol::debugging::DebuggingState
);
semantic!(
    property_debugging_debuggingsummary,
    squad_protocol::debugging::DebuggingSummary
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
    property_decide_decideoptionproposal,
    squad_protocol::decide::DecideOptionProposal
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
    property_decide_decidestate,
    squad_protocol::decide::DecideState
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
    property_forecast_forecastestimate,
    squad_protocol::forecast::ForecastEstimate
);
semantic!(
    property_forecast_forecastframe,
    squad_protocol::forecast::ForecastFrame
);
semantic!(
    property_forecast_forecastsetup,
    squad_protocol::forecast::ForecastSetup
);
semantic!(
    property_forecast_forecaststate,
    squad_protocol::forecast::ForecastState
);
semantic!(property_forge_forgestate, squad_protocol::forge::ForgeState);
semantic!(
    property_grill_grillquestion,
    squad_protocol::grill::GrillQuestion
);
semantic!(property_grill_grillsetup, squad_protocol::grill::GrillSetup);
semantic!(property_grill_grillstate, squad_protocol::grill::GrillState);
semantic!(
    property_negative_nancy_negativenancyattack,
    squad_protocol::negative_nancy::NegativeNancyAttack
);
semantic!(
    property_negative_nancy_negativenancysetup,
    squad_protocol::negative_nancy::NegativeNancySetup
);
semantic!(
    property_negative_nancy_negativenancystate,
    squad_protocol::negative_nancy::NegativeNancyState
);
semantic!(
    property_negotiate_negotiatesetup,
    squad_protocol::negotiate::NegotiateSetup
);
semantic!(
    property_negotiate_negotiatestate,
    squad_protocol::negotiate::NegotiateState
);
semantic!(
    property_probe_probecasematerial,
    squad_protocol::probe::ProbeCaseMaterial
);
semantic!(property_probe_probecheck, squad_protocol::probe::ProbeCheck);
semantic!(
    property_probe_probepreflight,
    squad_protocol::probe::ProbePreflight
);
semantic!(property_probe_probesetup, squad_protocol::probe::ProbeSetup);
semantic!(property_probe_probestate, squad_protocol::probe::ProbeState);
semantic!(property_rank_ranksetup, squad_protocol::rank::RankSetup);
semantic!(property_rank_rankstate, squad_protocol::rank::RankState);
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
    property_readback_readbackstate,
    squad_protocol::readback::ReadbackState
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
semantic!(property_trace_tracebrief, squad_protocol::trace::TraceBrief);
semantic!(
    property_trace_traceclaims,
    squad_protocol::trace::TraceClaims
);
semantic!(
    property_trace_traceextraction,
    squad_protocol::trace::TraceExtraction
);
semantic!(property_trace_tracesetup, squad_protocol::trace::TraceSetup);
semantic!(property_trace_tracestate, squad_protocol::trace::TraceState);
semantic!(
    property_trace_traceverification,
    squad_protocol::trace::TraceVerification
);
semantic!(property_tune_tunesetup, squad_protocol::tune::TuneSetup);
semantic!(property_tune_tunestate, squad_protocol::tune::TuneState);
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
    #[test]
    fn property_tournament_valid_ranking_round_trip(scores in prop::collection::vec(1u8..=10, 1..17), critique in "[a-zA-Z ]{1,80}") {
        use squad_protocol::tournament::{TournamentJudgeEntry, TournamentJudgeResponse};
        let labels = (0..scores.len()).map(|i| format!("Candidate {i}")).collect::<Vec<_>>();
        let ranking = scores.iter().zip(&labels).map(|(&score, label)| TournamentJudgeEntry {
            label: label.clone(), score, critique: format!("evidence {critique}")
        }).collect();
        let expected = TournamentJudgeResponse { ranking };
        let raw = serde_json::to_string(&expected).unwrap();
        prop_assert_eq!(TournamentJudgeResponse::from_json(&raw, &labels).unwrap(), expected);
        let mut damaged: serde_json::Value = serde_json::from_str(&raw).unwrap();
        damaged["ranking"][0]["label"] = serde_json::json!("not an authorized label");
        prop_assert!(TournamentJudgeResponse::from_json(&damaged.to_string(), &labels).is_err());
    }
    #[test]
    fn property_round_score_parser(first in 1u8..=10, second in 1u8..=10, reason in "[a-zA-Z ]{1,100}") {
        let debaters = [squad_protocol::Nick::new("alpha").unwrap(), squad_protocol::Nick::new("beta").unwrap()];
        let mut value = serde_json::json!({"scores": {
            "alpha": {"score":first, "reason":format!("evidence {reason}")},
            "beta": {"score":second, "reason":format!("evidence {reason}")}
        }});
        let decoded = squad_protocol::verdict::validate_round_response(&value, &debaters).unwrap();
        prop_assert_eq!(decoded.scores[&debaters[0]].score, first);
        prop_assert_eq!(decoded.scores[&debaters[1]].score, second);
        value["scores"].as_object_mut().unwrap().remove("beta");
        prop_assert!(squad_protocol::verdict::validate_round_response(&value, &debaters).is_err());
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
    #[test]
    fn property_cursor_full_range_round_trip(number in 1i64..=i64::MAX) {
        let expected = squad_protocol::Cursor::new(number).unwrap();
        let encoded = serde_json::to_vec(&expected).unwrap();
        let decoded: squad_protocol::Cursor = serde_json::from_slice(&encoded).unwrap();
        prop_assert_eq!(decoded, expected);
        let leading_zero = serde_json::to_string(&format!("0{number}")).unwrap();
        prop_assert!(serde_json::from_str::<squad_protocol::Cursor>(&leading_zero).is_err());
    }
}
