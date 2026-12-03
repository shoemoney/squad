//! Hostile provider bytes must reach a diagnostic, without unwinding.
use proptest::prelude::*;
use schemars::JsonSchema;
use serde::{Serialize, de::DeserializeOwned};
use squad_protocol::validation;

fn malformed<T: JsonSchema + DeserializeOwned + 'static>() {
    let huge = format!("{{\"unexpected\":\"{}\"}}", "界🦀".repeat(40_000));
    for bytes in [
        b"".as_slice(),
        b"{",
        b"{\"x\":",
        b"null",
        b"[]",
        b"42",
        b"\"wrong type\"",
        b"{\"x\":\"\xff\"}",
        huge.as_bytes(),
    ] {
        let result = std::panic::catch_unwind(|| {
            let value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
            validation::decode::<T>(&value).map_err(|e| e.to_string())
        })
        .expect("provider decoder must not panic");
        let error = result.err().expect("malformed contract must be rejected");
        assert!(!error.trim().is_empty(), "decoder must explain its refusal");
    }
}
fn check_generated<T: schemars::JsonSchema + DeserializeOwned + Serialize + PartialEq + 'static>(
    value: &serde_json::Value,
) -> Result<(), TestCaseError> {
    match validation::decode::<T>(value) {
        Ok(decoded) => {
            let encoded = serde_json::to_value(&decoded).unwrap();
            let restored: T = serde_json::from_value(encoded.clone()).unwrap();
            prop_assert!(
                restored == decoded,
                "typed round trip changed the stored value"
            );
            prop_assert_eq!(encoded, serde_json::to_value(restored).unwrap());
        }
        Err(error) => prop_assert!(!error.message.trim().is_empty()),
    }
    Ok(())
}
macro_rules! roundtrip_decoder {
    ($name:ident, $ty:ty) => {
        mod $name {
        use super::*;
        proptest! {
            #![proptest_config(squad_test_support::property::config())]
            #[test]
            fn property_decoding(value in prop_oneof![squad_test_support::property::json(), squad_test_support::property::schema_json(validation::schema::<$ty>())], bytes in prop::collection::vec(any::<u8>(), 0..512)) {
                check_generated::<$ty>(&value)?;
                if let Ok(value) = serde_json::from_slice(&bytes) {
                    check_generated::<$ty>(&value)?;
                }
            }
        }
        }
    };
}
macro_rules! decoder {
    ($name:ident, $ty:ty) => {
        mod $name {
        use super::*;
        #[test]
        fn fixed_malformed() { malformed::<$ty>(); }
        proptest! {
            #![proptest_config(squad_test_support::property::config())]
            #[test]
            fn property_decoding(value in prop_oneof![squad_test_support::property::json(), squad_test_support::property::schema_json(validation::schema::<$ty>())], bytes in prop::collection::vec(any::<u8>(), 0..512)) {
                check_generated::<$ty>(&value)?;
                if let Ok(value) = serde_json::from_slice(&bytes) {
                    check_generated::<$ty>(&value)?;
                }
            }
        }
        }
    };
}
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_state,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdState
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_case_material,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdCaseMaterial
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_setup,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdSetup
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_done_item,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdDoneItem
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_done_list,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdDoneList
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_group,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdGroup
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_grouping,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdGrouping
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_done_entry,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdDoneEntry
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_done,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdDone
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_node,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdNode
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_tree,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdTree
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_provenance,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdProvenance
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_line_item,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdLineItem
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_phase,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdPhase
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_milestone,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdMilestone
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_document,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdDocument
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_comment,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdComment
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_review,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdReview
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_addition,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdAddition
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_must_haves,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdMustHaves
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_decision,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdDecision
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_decisions,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdDecisions
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_patch_decisions,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdPatchDecisions
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_patch_application,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdPatchApplication
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_applied,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdApplied
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_application,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdApplication
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_checks,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdChecks
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_saved,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdSaved
);
decoder!(
    bass_ackwards_prd_bass_ackwards_prd_report,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdReport
);
decoder!(
    blow_it_up_blow_it_up_state,
    squad_protocol::blow_it_up::BlowItUpState
);
decoder!(
    blow_it_up_blow_it_up_setup,
    squad_protocol::blow_it_up::BlowItUpSetup
);
decoder!(
    blow_it_up_blow_it_up_vector,
    squad_protocol::blow_it_up::BlowItUpVector
);
decoder!(
    blow_it_up_blow_it_up_attack,
    squad_protocol::blow_it_up::BlowItUpAttack
);
decoder!(
    blow_it_up_additional_vector,
    squad_protocol::blow_it_up::AdditionalVector
);
decoder!(
    blow_it_up_pooled_vector,
    squad_protocol::blow_it_up::PooledVector
);
decoder!(
    blow_it_up_vector_provenance,
    squad_protocol::blow_it_up::VectorProvenance
);
decoder!(
    blow_it_up_blow_it_up_pool,
    squad_protocol::blow_it_up::BlowItUpPool
);
decoder!(
    blow_it_up_challenge_verdict,
    squad_protocol::blow_it_up::ChallengeVerdict
);
decoder!(
    blow_it_up_blow_it_up_challenge,
    squad_protocol::blow_it_up::BlowItUpChallenge
);
decoder!(
    blow_it_up_vector_tally,
    squad_protocol::blow_it_up::VectorTally
);
decoder!(
    blow_it_up_blow_it_up_tally,
    squad_protocol::blow_it_up::BlowItUpTally
);
decoder!(blow_it_up_finding, squad_protocol::blow_it_up::Finding);
decoder!(
    blow_it_up_killed_note,
    squad_protocol::blow_it_up::KilledNote
);
decoder!(
    blow_it_up_blow_it_up_ruling,
    squad_protocol::blow_it_up::BlowItUpRuling
);
decoder!(
    blow_it_up_ranked_finding,
    squad_protocol::blow_it_up::RankedFinding
);
decoder!(
    blow_it_up_killed_vector,
    squad_protocol::blow_it_up::KilledVector
);
decoder!(
    blow_it_up_skipped_member,
    squad_protocol::blow_it_up::SkippedMember
);
decoder!(
    blow_it_up_blow_it_up_report,
    squad_protocol::blow_it_up::BlowItUpReport
);
decoder!(
    blow_it_up_blow_it_up_case_material,
    squad_protocol::blow_it_up::BlowItUpCaseMaterial
);
decoder!(census_census_plan, squad_protocol::census::CensusPlan);
decoder!(census_census_setup, squad_protocol::census::CensusSetup);
decoder!(census_census_state, squad_protocol::census::CensusState);
decoder!(
    census_census_preflight,
    squad_protocol::census::CensusPreflight
);
decoder!(census_census_find, squad_protocol::census::CensusFind);
decoder!(
    census_census_hunt_output,
    squad_protocol::census::CensusHuntOutput
);
decoder!(census_census_hunt, squad_protocol::census::CensusHunt);
decoder!(census_census_gap, squad_protocol::census::CensusGap);
decoder!(
    census_census_merge_output,
    squad_protocol::census::CensusMergeOutput
);
decoder!(census_census_ledger, squad_protocol::census::CensusLedger);
decoder!(
    census_census_citation,
    squad_protocol::census::CensusCitation
);
decoder!(
    census_census_gap_rating,
    squad_protocol::census::CensusGapRating
);
decoder!(
    census_census_addition,
    squad_protocol::census::CensusAddition
);
decoder!(
    census_census_rating_output,
    squad_protocol::census::CensusRatingOutput
);
decoder!(census_census_rating, squad_protocol::census::CensusRating);
decoder!(
    census_census_final_gap,
    squad_protocol::census::CensusFinalGap
);
decoder!(
    census_census_final_addition,
    squad_protocol::census::CensusFinalAddition
);
decoder!(
    census_census_final_output,
    squad_protocol::census::CensusFinalOutput
);
decoder!(
    census_census_gap_outcome,
    squad_protocol::census::CensusGapOutcome
);
decoder!(census_census_missing, squad_protocol::census::CensusMissing);
decoder!(
    census_census_discovery,
    squad_protocol::census::CensusDiscovery
);
decoder!(census_census_report, squad_protocol::census::CensusReport);
decoder!(
    census_census_case_material,
    squad_protocol::census::CensusCaseMaterial
);
decoder!(
    crosscheck_crosscheck_goal,
    squad_protocol::crosscheck::CrosscheckGoal
);
decoder!(
    crosscheck_crosscheck_setup,
    squad_protocol::crosscheck::CrosscheckSetup
);
decoder!(
    crosscheck_crosscheck_state,
    squad_protocol::crosscheck::CrosscheckState
);
decoder!(
    crosscheck_crosscheck_preflight,
    squad_protocol::crosscheck::CrosscheckPreflight
);
decoder!(
    crosscheck_crosscheck_inventory_item,
    squad_protocol::crosscheck::CrosscheckInventoryItem
);
decoder!(
    crosscheck_crosscheck_inventory_response,
    squad_protocol::crosscheck::CrosscheckInventoryResponse
);
decoder!(
    crosscheck_crosscheck_inventory,
    squad_protocol::crosscheck::CrosscheckInventory
);
decoder!(
    crosscheck_crosscheck_source_item,
    squad_protocol::crosscheck::CrosscheckSourceItem
);
decoder!(
    crosscheck_crosscheck_normalized_item,
    squad_protocol::crosscheck::CrosscheckNormalizedItem
);
decoder!(
    crosscheck_crosscheck_normalization,
    squad_protocol::crosscheck::CrosscheckNormalization
);
decoder!(
    crosscheck_crosscheck_cell,
    squad_protocol::crosscheck::CrosscheckCell
);
decoder!(
    crosscheck_crosscheck_grid,
    squad_protocol::crosscheck::CrosscheckGrid
);
decoder!(
    crosscheck_crosscheck_citation,
    squad_protocol::crosscheck::CrosscheckCitation
);
decoder!(
    crosscheck_crosscheck_cell_review,
    squad_protocol::crosscheck::CrosscheckCellReview
);
decoder!(
    crosscheck_crosscheck_review_response,
    squad_protocol::crosscheck::CrosscheckReviewResponse
);
decoder!(
    crosscheck_crosscheck_review,
    squad_protocol::crosscheck::CrosscheckReview
);
decoder!(
    crosscheck_crosscheck_audit_finding,
    squad_protocol::crosscheck::CrosscheckAuditFinding
);
decoder!(
    crosscheck_crosscheck_missed_case,
    squad_protocol::crosscheck::CrosscheckMissedCase
);
decoder!(
    crosscheck_crosscheck_audit_response,
    squad_protocol::crosscheck::CrosscheckAuditResponse
);
decoder!(
    crosscheck_crosscheck_audit,
    squad_protocol::crosscheck::CrosscheckAudit
);
decoder!(
    crosscheck_crosscheck_addition,
    squad_protocol::crosscheck::CrosscheckAddition
);
decoder!(
    crosscheck_crosscheck_ruling,
    squad_protocol::crosscheck::CrosscheckRuling
);
decoder!(
    crosscheck_crosscheck_acceptance,
    squad_protocol::crosscheck::CrosscheckAcceptance
);
decoder!(
    crosscheck_crosscheck_ledger_cell,
    squad_protocol::crosscheck::CrosscheckLedgerCell
);
decoder!(
    crosscheck_crosscheck_residual_risk,
    squad_protocol::crosscheck::CrosscheckResidualRisk
);
decoder!(
    crosscheck_crosscheck_report,
    squad_protocol::crosscheck::CrosscheckReport
);
decoder!(
    crosscheck_crosscheck_visible_cell,
    squad_protocol::crosscheck::CrosscheckVisibleCell
);
decoder!(
    crosscheck_crosscheck_goal_record,
    squad_protocol::crosscheck::CrosscheckGoalRecord
);
decoder!(
    crosscheck_crosscheck_ruling_record,
    squad_protocol::crosscheck::CrosscheckRulingRecord
);
decoder!(
    debugging_debugging_state,
    squad_protocol::debugging::DebuggingState
);
decoder!(
    debugging_debugging_setup,
    squad_protocol::debugging::DebuggingSetup
);
decoder!(
    debugging_debugging_hypothesis,
    squad_protocol::debugging::DebuggingHypothesis
);
decoder!(
    debugging_debugging_hypotheses,
    squad_protocol::debugging::DebuggingHypotheses
);
decoder!(
    debugging_debugging_merged_hypothesis,
    squad_protocol::debugging::DebuggingMergedHypothesis
);
decoder!(
    debugging_debugging_differential,
    squad_protocol::debugging::DebuggingDifferential
);
decoder!(
    debugging_debugging_prediction,
    squad_protocol::debugging::DebuggingPrediction
);
decoder!(
    debugging_debugging_test,
    squad_protocol::debugging::DebuggingTest
);
decoder!(
    debugging_debugging_test_proposal,
    squad_protocol::debugging::DebuggingTestProposal
);
decoder!(
    debugging_debugging_outcome,
    squad_protocol::debugging::DebuggingOutcome
);
decoder!(
    debugging_debugging_merged_prediction,
    squad_protocol::debugging::DebuggingMergedPrediction
);
decoder!(
    debugging_debugging_not_selected,
    squad_protocol::debugging::DebuggingNotSelected
);
decoder!(
    debugging_debugging_selection,
    squad_protocol::debugging::DebuggingSelection
);
decoder!(
    debugging_debugging_result,
    squad_protocol::debugging::DebuggingResult
);
decoder!(
    debugging_debugging_live_hypothesis,
    squad_protocol::debugging::DebuggingLiveHypothesis
);
decoder!(
    debugging_debugging_elimination,
    squad_protocol::debugging::DebuggingElimination
);
decoder!(
    debugging_debugging_summary,
    squad_protocol::debugging::DebuggingSummary
);
decoder!(
    debugging_debugging_quote_check,
    squad_protocol::debugging::DebuggingQuoteCheck
);
decoder!(
    debugging_debugging_round,
    squad_protocol::debugging::DebuggingRound
);
decoder!(
    debugging_debugging_report,
    squad_protocol::debugging::DebuggingReport
);
decoder!(
    debugging_debugging_ledger_entry,
    squad_protocol::debugging::DebuggingLedgerEntry
);
decoder!(decide_decide_state, squad_protocol::decide::DecideState);
decoder!(
    decide_decide_case_material,
    squad_protocol::decide::DecideCaseMaterial
);
decoder!(decide_decide_setup, squad_protocol::decide::DecideSetup);
decoder!(decide_decide_option, squad_protocol::decide::DecideOption);
decoder!(
    decide_decide_proposed_option,
    squad_protocol::decide::DecideProposedOption
);
decoder!(
    decide_decide_option_proposal,
    squad_protocol::decide::DecideOptionProposal
);
decoder!(decide_decide_source, squad_protocol::decide::DecideSource);
decoder!(
    decide_decide_merged_option,
    squad_protocol::decide::DecideMergedOption
);
decoder!(
    decide_decide_shortlist,
    squad_protocol::decide::DecideShortlist
);
decoder!(
    decide_decide_criterion,
    squad_protocol::decide::DecideCriterion
);
decoder!(
    decide_decide_criteria,
    squad_protocol::decide::DecideCriteria
);
decoder!(
    decide_decide_canonical_criterion,
    squad_protocol::decide::DecideCanonicalCriterion
);
decoder!(decide_decide_freeze, squad_protocol::decide::DecideFreeze);
decoder!(
    decide_decide_weighted_criterion,
    squad_protocol::decide::DecideWeightedCriterion
);
decoder!(decide_decide_rubric, squad_protocol::decide::DecideRubric);
decoder!(decide_decide_cell, squad_protocol::decide::DecideCell);
decoder!(decide_decide_scores, squad_protocol::decide::DecideScores);
decoder!(decide_decide_median, squad_protocol::decide::DecideMedian);
decoder!(decide_decide_total, squad_protocol::decide::DecideTotal);
decoder!(
    decide_decide_leave_out,
    squad_protocol::decide::DecideLeaveOut
);
decoder!(decide_decide_flip, squad_protocol::decide::DecideFlip);
decoder!(decide_decide_matrix, squad_protocol::decide::DecideMatrix);
decoder!(
    decide_decide_flip_condition,
    squad_protocol::decide::DecideFlipCondition
);
decoder!(
    decide_decide_cell_ref,
    squad_protocol::decide::DecideCellRef
);
decoder!(decide_decide_dissent, squad_protocol::decide::DecideDissent);
decoder!(
    decide_decide_explanation,
    squad_protocol::decide::DecideExplanation
);
decoder!(decide_decide_report, squad_protocol::decide::DecideReport);
decoder!(
    forecast_forecast_state,
    squad_protocol::forecast::ForecastState
);
decoder!(
    forecast_forecast_setup,
    squad_protocol::forecast::ForecastSetup
);
decoder!(
    forecast_forecast_frame,
    squad_protocol::forecast::ForecastFrame
);
decoder!(
    forecast_forecast_base_rate,
    squad_protocol::forecast::ForecastBaseRate
);
decoder!(
    forecast_forecast_factor,
    squad_protocol::forecast::ForecastFactor
);
decoder!(
    forecast_forecast_estimate,
    squad_protocol::forecast::ForecastEstimate
);
decoder!(
    forecast_forecast_bundle_entry,
    squad_protocol::forecast::ForecastBundleEntry
);
decoder!(
    forecast_forecast_bundle,
    squad_protocol::forecast::ForecastBundle
);
decoder!(
    forecast_forecast_revision,
    squad_protocol::forecast::ForecastRevision
);
decoder!(
    forecast_forecast_aggregate,
    squad_protocol::forecast::ForecastAggregate
);
decoder!(
    forecast_forecast_crux,
    squad_protocol::forecast::ForecastCrux
);
decoder!(
    forecast_forecast_signpost,
    squad_protocol::forecast::ForecastSignpost
);
decoder!(
    forecast_forecast_cruxes,
    squad_protocol::forecast::ForecastCruxes
);
decoder!(
    forecast_forecast_member_result,
    squad_protocol::forecast::ForecastMemberResult
);
decoder!(
    forecast_forecast_report,
    squad_protocol::forecast::ForecastReport
);
decoder!(
    forecast_forecast_case_material,
    squad_protocol::forecast::ForecastCaseMaterial
);
decoder!(
    forecast_forecast_split,
    squad_protocol::forecast::ForecastSplit
);
decoder!(grill_grill_setup, squad_protocol::grill::GrillSetup);
decoder!(grill_grill_state, squad_protocol::grill::GrillState);
decoder!(grill_grill_question, squad_protocol::grill::GrillQuestion);
decoder!(
    grill_grill_answer_item,
    squad_protocol::grill::GrillAnswerItem
);
decoder!(grill_grill_answer, squad_protocol::grill::GrillAnswer);
decoder!(grill_grill_pass, squad_protocol::grill::GrillPass);
decoder!(grill_grill_plan, squad_protocol::grill::GrillPlan);
decoder!(
    grill_grill_appendix_entry,
    squad_protocol::grill::GrillAppendixEntry
);
decoder!(grill_grill_complete, squad_protocol::grill::GrillComplete);
decoder!(grill_grill_preflight, squad_protocol::grill::GrillPreflight);
decoder!(
    negative_nancy_negative_nancy_state,
    squad_protocol::negative_nancy::NegativeNancyState
);
decoder!(
    negative_nancy_negative_nancy_setup,
    squad_protocol::negative_nancy::NegativeNancySetup
);
decoder!(
    negative_nancy_nancy_reason,
    squad_protocol::negative_nancy::NancyReason
);
decoder!(
    negative_nancy_negative_nancy_attack,
    squad_protocol::negative_nancy::NegativeNancyAttack
);
decoder!(
    negative_nancy_nancy_disposition,
    squad_protocol::negative_nancy::NancyDisposition
);
decoder!(
    negative_nancy_negative_nancy_revision,
    squad_protocol::negative_nancy::NegativeNancyRevision
);
decoder!(
    negative_nancy_reason_occurrence,
    squad_protocol::negative_nancy::ReasonOccurrence
);
decoder!(
    negative_nancy_ranked_reason,
    squad_protocol::negative_nancy::RankedReason
);
decoder!(
    negative_nancy_nancy_finished,
    squad_protocol::negative_nancy::NancyFinished
);
decoder!(
    negative_nancy_negative_nancy_report,
    squad_protocol::negative_nancy::NegativeNancyReport
);
decoder!(
    negotiate_negotiate_state,
    squad_protocol::negotiate::NegotiateState
);
decoder!(
    negotiate_negotiate_setup,
    squad_protocol::negotiate::NegotiateSetup
);
decoder!(
    negotiate_negotiate_interest,
    squad_protocol::negotiate::NegotiateInterest
);
decoder!(
    negotiate_negotiate_zopa,
    squad_protocol::negotiate::NegotiateZopa
);
decoder!(
    negotiate_negotiate_map,
    squad_protocol::negotiate::NegotiateMap
);
decoder!(
    negotiate_negotiate_reservation,
    squad_protocol::negotiate::NegotiateReservation
);
decoder!(
    negotiate_negotiate_counterpart_brief,
    squad_protocol::negotiate::NegotiateCounterpartBrief
);
decoder!(
    negotiate_negotiate_brief,
    squad_protocol::negotiate::NegotiateBrief
);
decoder!(
    negotiate_negotiate_package,
    squad_protocol::negotiate::NegotiatePackage
);
decoder!(
    negotiate_negotiate_move,
    squad_protocol::negotiate::NegotiateMove
);
decoder!(
    negotiate_negotiate_counter,
    squad_protocol::negotiate::NegotiateCounter
);
decoder!(
    negotiate_negotiate_concession,
    squad_protocol::negotiate::NegotiateConcession
);
decoder!(
    negotiate_negotiate_objection,
    squad_protocol::negotiate::NegotiateObjection
);
decoder!(
    negotiate_negotiate_playbook_zopa,
    squad_protocol::negotiate::NegotiatePlaybookZopa
);
decoder!(
    negotiate_negotiate_table_note,
    squad_protocol::negotiate::NegotiateTableNote
);
decoder!(
    negotiate_negotiate_playbook,
    squad_protocol::negotiate::NegotiatePlaybook
);
decoder!(
    negotiate_negotiate_turn,
    squad_protocol::negotiate::NegotiateTurn
);
decoder!(
    negotiate_negotiate_table,
    squad_protocol::negotiate::NegotiateTable
);
decoder!(
    negotiate_negotiate_report,
    squad_protocol::negotiate::NegotiateReport
);
decoder!(
    negotiate_negotiate_case_material,
    squad_protocol::negotiate::NegotiateCaseMaterial
);
decoder!(probe_probe_brief, squad_protocol::probe::ProbeBrief);
decoder!(probe_probe_setup, squad_protocol::probe::ProbeSetup);
decoder!(probe_probe_state, squad_protocol::probe::ProbeState);
decoder!(probe_probe_preflight, squad_protocol::probe::ProbePreflight);
decoder!(
    probe_probe_explanation,
    squad_protocol::probe::ProbeExplanation
);
decoder!(probe_probe_outcome, squad_protocol::probe::ProbeOutcome);
decoder!(probe_probe_check, squad_protocol::probe::ProbeCheck);
decoder!(
    probe_probe_prediction_item,
    squad_protocol::probe::ProbePredictionItem
);
decoder!(
    probe_probe_prediction,
    squad_protocol::probe::ProbePrediction
);
decoder!(
    probe_probe_case_material,
    squad_protocol::probe::ProbeCaseMaterial
);
decoder!(probe_probe_tree, squad_protocol::probe::ProbeTree);
decoder!(
    probe_probe_discarded_check,
    squad_protocol::probe::ProbeDiscardedCheck
);
decoder!(
    probe_probe_inseparable_group,
    squad_protocol::probe::ProbeInseparableGroup
);
decoder!(probe_probe_report, squad_protocol::probe::ProbeReport);
decoder!(rank_rank_state, squad_protocol::rank::RankState);
decoder!(rank_rank_item, squad_protocol::rank::RankItem);
decoder!(rank_rank_pair, squad_protocol::rank::RankPair);
decoder!(rank_rank_deal, squad_protocol::rank::RankDeal);
decoder!(rank_rank_setup, squad_protocol::rank::RankSetup);
decoder!(rank_rank_choice, squad_protocol::rank::RankChoice);
decoder!(rank_rank_batch, squad_protocol::rank::RankBatch);
decoder!(rank_rank_gap, squad_protocol::rank::RankGap);
decoder!(rank_rank_cycle, squad_protocol::rank::RankCycle);
decoder!(rank_rank_tally, squad_protocol::rank::RankTally);
decoder!(rank_rank_top, squad_protocol::rank::RankTop);
decoder!(
    rank_rank_cycle_reading,
    squad_protocol::rank::RankCycleReading
);
decoder!(rank_rank_explanation, squad_protocol::rank::RankExplanation);
decoder!(rank_rank_report, squad_protocol::rank::RankReport);
decoder!(
    rank_rank_case_material,
    squad_protocol::rank::RankCaseMaterial
);
decoder!(
    readback_readback_state,
    squad_protocol::readback::ReadbackState
);
decoder!(
    readback_readback_setup,
    squad_protocol::readback::ReadbackSetup
);
decoder!(
    readback_readback_behaviour,
    squad_protocol::readback::ReadbackBehaviour
);
decoder!(
    readback_readback_edge_case,
    squad_protocol::readback::ReadbackEdgeCase
);
decoder!(
    readback_readback_assumption,
    squad_protocol::readback::ReadbackAssumption
);
decoder!(
    readback_readback_interpretation,
    squad_protocol::readback::ReadbackInterpretation
);
decoder!(
    readback_readback_reading,
    squad_protocol::readback::ReadbackReading
);
decoder!(
    readback_readback_entry,
    squad_protocol::readback::ReadbackEntry
);
decoder!(
    readback_readback_ledger,
    squad_protocol::readback::ReadbackLedger
);
decoder!(
    readback_readback_choices,
    squad_protocol::readback::ReadbackChoices
);
decoder!(
    readback_readback_change,
    squad_protocol::readback::ReadbackChange
);
decoder!(
    readback_readback_rewrite,
    squad_protocol::readback::ReadbackRewrite
);
decoder!(
    readback_readback_convergence,
    squad_protocol::readback::ReadbackConvergence
);
decoder!(
    readback_readback_round_report,
    squad_protocol::readback::ReadbackRoundReport
);
decoder!(
    readback_readback_report,
    squad_protocol::readback::ReadbackReport
);
decoder!(
    readback_readback_case_material,
    squad_protocol::readback::ReadbackCaseMaterial
);
decoder!(trace_trace_state, squad_protocol::trace::TraceState);
decoder!(trace_trace_source, squad_protocol::trace::TraceSource);
decoder!(trace_trace_setup, squad_protocol::trace::TraceSetup);
decoder!(trace_trace_quote, squad_protocol::trace::TraceQuote);
decoder!(
    trace_trace_extracted_claim,
    squad_protocol::trace::TraceExtractedClaim
);
decoder!(
    trace_trace_extraction,
    squad_protocol::trace::TraceExtraction
);
decoder!(
    trace_trace_quote_check,
    squad_protocol::trace::TraceQuoteCheck
);
decoder!(trace_trace_span, squad_protocol::trace::TraceSpan);
decoder!(trace_trace_evidence, squad_protocol::trace::TraceEvidence);
decoder!(
    trace_trace_assigned_claim,
    squad_protocol::trace::TraceAssignedClaim
);
decoder!(trace_trace_claim_ref, squad_protocol::trace::TraceClaimRef);
decoder!(
    trace_trace_canonical_claim,
    squad_protocol::trace::TraceCanonicalClaim
);
decoder!(trace_trace_claims, squad_protocol::trace::TraceClaims);
decoder!(trace_trace_verdict, squad_protocol::trace::TraceVerdict);
decoder!(
    trace_trace_verification,
    squad_protocol::trace::TraceVerification
);
decoder!(
    trace_trace_ledger_entry,
    squad_protocol::trace::TraceLedgerEntry
);
decoder!(trace_trace_ledger, squad_protocol::trace::TraceLedger);
decoder!(trace_trace_paragraph, squad_protocol::trace::TraceParagraph);
decoder!(trace_trace_section, squad_protocol::trace::TraceSection);
decoder!(trace_trace_disputed, squad_protocol::trace::TraceDisputed);
decoder!(trace_trace_brief, squad_protocol::trace::TraceBrief);
decoder!(trace_trace_report, squad_protocol::trace::TraceReport);
decoder!(
    trace_trace_case_material,
    squad_protocol::trace::TraceCaseMaterial
);
decoder!(tune_tune_state, squad_protocol::tune::TuneState);
decoder!(tune_tune_setup, squad_protocol::tune::TuneSetup);
decoder!(tune_tune_test_case, squad_protocol::tune::TuneTestCase);
decoder!(
    tune_tune_criterion_proposal,
    squad_protocol::tune::TuneCriterionProposal
);
decoder!(
    tune_tune_case_proposal,
    squad_protocol::tune::TuneCaseProposal
);
decoder!(
    tune_tune_rubric_criterion,
    squad_protocol::tune::TuneRubricCriterion
);
decoder!(
    tune_tune_dropped_case,
    squad_protocol::tune::TuneDroppedCase
);
decoder!(tune_tune_freeze, squad_protocol::tune::TuneFreeze);
decoder!(tune_tune_frozen_case, squad_protocol::tune::TuneFrozenCase);
decoder!(tune_tune_suite, squad_protocol::tune::TuneSuite);
decoder!(tune_tune_change, squad_protocol::tune::TuneChange);
decoder!(tune_tune_mutation, squad_protocol::tune::TuneMutation);
decoder!(tune_tune_candidate, squad_protocol::tune::TuneCandidate);
decoder!(tune_tune_execution, squad_protocol::tune::TuneExecution);
decoder!(
    tune_tune_criterion_score,
    squad_protocol::tune::TuneCriterionScore
);
decoder!(
    tune_tune_output_score,
    squad_protocol::tune::TuneOutputScore
);
decoder!(tune_tune_case_scores, squad_protocol::tune::TuneCaseScores);
decoder!(tune_tune_score_sheet, squad_protocol::tune::TuneScoreSheet);
decoder!(tune_tune_digest_case, squad_protocol::tune::TuneDigestCase);
decoder!(tune_tune_digest, squad_protocol::tune::TuneDigest);
decoder!(tune_tune_generation, squad_protocol::tune::TuneGeneration);
decoder!(tune_tune_holdout, squad_protocol::tune::TuneHoldout);
decoder!(tune_tune_report, squad_protocol::tune::TuneReport);
decoder!(
    tune_tune_labelled_proposal,
    squad_protocol::tune::TuneLabelledProposal
);
decoder!(
    tune_tune_scoring_output,
    squad_protocol::tune::TuneScoringOutput
);
decoder!(
    tune_tune_scoring_case,
    squad_protocol::tune::TuneScoringCase
);

#[test]
fn damaged_object_containers_fail_without_mutating_a_scalar() {
    for mut value in [
        serde_json::json!(1),
        serde_json::json!([]),
        serde_json::json!({"outer":false}),
    ] {
        let before = value.clone();
        assert!(
            validation::set_field(&mut value, &["outer", "inner"], serde_json::json!(1)).is_err()
        );
        assert_eq!(value, before);
    }
}
proptest::proptest! {
    #[test]
    fn arbitrary_unicode_json_extraction_never_panics(raw in ".{0,2048}") {
        if let Err(error) = validation::json_object(&raw) {
            proptest::prop_assert!(!error.message.is_empty());
        }
    }
}

#[test]
fn incomplete_saved_acceptance_records_return_a_parse_error() {
    use squad_protocol::{parser::*, *};
    let cell = CellId::new();
    let base = RecordSummary {
        event_id: EventId::new(),
        message_id: None,
        seq: Cursor::new(1).unwrap(),
        kind: "crosscheck.state".parse().unwrap(),
        author: Actor::System,
        recipients: vec![Recipient::Me],
        content: r#"{"state":"COMPLETE"}"#.into(),
        in_reply_to_message_id: None,
        contest_id: Some(ContestId::new()),
        case_id: None,
        plan_event_id: Some(EventId::new()),
        grid_event_id: Some(EventId::new()),
        cell_ids: vec![cell],
        state_version: Some(1),
        superseded: false,
        eligible: true,
    };
    for missing in 0..4 {
        let mut record = base.clone();
        match missing {
            0 => record.contest_id = None,
            1 => record.state_version = None,
            2 => record.plan_event_id = None,
            _ => record.grid_event_id = None,
        }
        let context = ParseContext {
            records: vec![record],
            ..Default::default()
        };
        let result = std::panic::catch_unwind(|| {
            Request::from_parsed_with_context(
                EventId::new(),
                ParsedInput::Slash {
                    raw: "/accept cell -- reviewed".into(),
                    action: SlashAction::Accept {
                        cell_ids: vec![cell],
                        reason: "reviewed".into(),
                    },
                },
                &SubmissionMeta::default(),
                &context,
                false,
            )
        })
        .expect("a damaged saved acceptance target must not panic");
        assert!(!result.unwrap_err().message.is_empty());
    }
}

#[test]
fn tune_work_names_reject_unrelated_saved_kinds() {
    use squad_protocol::{WorkKind, tune::*};
    assert!(
        try_work_name(&WorkKind::Reply)
            .unwrap_err()
            .message
            .contains("Tune")
    );
    assert_eq!(work_name(&WorkKind::Reply), "tune.invalid");
    for kind in [
        WorkKind::TuneCases,
        WorkKind::TuneFreeze,
        WorkKind::TuneScore,
        WorkKind::TuneMutate,
        WorkKind::TuneExecute,
    ] {
        assert!(try_work_name(&kind).unwrap().starts_with("tune."));
    }
}

#[test]
fn preflight_call_counts_saturate_at_integer_boundaries() {
    use squad_protocol::*;
    for rounds in [0, 1, 2, u32::MAX - 1, u32::MAX] {
        for opening in [false, true] {
            for judge in [false, true] {
                let plan = DebatePreflight {
                    judge_only: false,
                    debate_id: ContestId::new(),
                    plan_id: PlanId::new(),
                    expires_at: std::time::SystemTime::now().into(),
                    estimate: DebateEstimate {
                        estimated_usd: 0.,
                        reserved_usd: 0.,
                        remaining_usd: 0.,
                        model_calls: 0,
                    },
                    judge_model: None,
                    warning: None,
                    confirmation_required: false,
                    debaters: ["a".parse().unwrap(), "b".parse().unwrap()],
                    rounds,
                    judge_requested: judge,
                    opening_round_required: opening,
                };
                let r = u128::from(rounds);
                let o = u128::from(opening);
                let planned = 2 * (r + o) + if judge { r + 1 } else { 0 };
                let reserved = 4 * (r + o) + if judge { 2 * r + 3 } else { 0 };
                assert_eq!(
                    u128::from(plan.planned_calls()),
                    planned.min(u128::from(u32::MAX))
                );
                assert_eq!(
                    u128::from(plan.reserved_calls()),
                    reserved.min(u128::from(u32::MAX))
                );
            }
        }
        let setup = GrillSetup {
            contest_id: ContestId::new(),
            leader: "a".parse().unwrap(),
            grillers: vec!["b".parse().unwrap()],
            source_message_id: MessageId::new(),
            initial_plan: "Plan".into(),
            focus: String::new(),
            total_rounds: rounds,
        };
        assert_eq!(
            u128::from(setup.normal_calls()),
            (3 * u128::from(rounds)).min(u128::from(u32::MAX))
        );
    }
    for m in [0, 1, 2, 6, 12, usize::MAX] {
        for rounds in [0, 1, 3, u32::MAX] {
            let p = (m / 2).min(3) as u128;
            let calls = 2 * (m as u128) - p + 2 * p * u128::from(rounds) + 2;
            assert_eq!(
                u128::from(negotiate::calls(m, rounds)),
                calls.min(u128::from(u32::MAX))
            );
            assert_eq!(
                u128::from(negotiate::attempts(m, rounds)),
                (2 * calls + 2).min(u128::from(u32::MAX))
            );
        }
    }
}

#[test]
fn survey_counts_saturate_using_wide_arithmetic() {
    for members in [0, 1, 12, u32::MAX as usize, usize::MAX] {
        for collect in [false, true] {
            let m = members as u128;
            let q = u128::from(collect);
            let expected = (
                u32::try_from(q * m + 2 * m + 2).unwrap_or(u32::MAX),
                u32::try_from(2 * q * m + 4 * m + 6).unwrap_or(u32::MAX),
            );
            assert_eq!(
                squad_protocol::SurveyPreflight::counts(members, collect),
                expected
            );
        }
    }
}

roundtrip_decoder!(
    debate_debateestimate,
    squad_protocol::debate::DebateEstimate
);

roundtrip_decoder!(
    debate_debatepreflight,
    squad_protocol::debate::DebatePreflight
);

roundtrip_decoder!(
    debate_preflightstatus,
    squad_protocol::debate::PreflightStatus
);

roundtrip_decoder!(debate_confirmation, squad_protocol::debate::Confirmation);

roundtrip_decoder!(
    debate_debatepreflightresult,
    squad_protocol::debate::DebatePreflightResult
);

roundtrip_decoder!(debate_debateopening, squad_protocol::debate::DebateOpening);

roundtrip_decoder!(debate_forfeitreason, squad_protocol::debate::ForfeitReason);

roundtrip_decoder!(
    debate_debateturnoutcome,
    squad_protocol::debate::DebateTurnOutcome
);

roundtrip_decoder!(debate_debateturn, squad_protocol::debate::DebateTurn);

roundtrip_decoder!(debate_debateverdict, squad_protocol::debate::DebateVerdict);

roundtrip_decoder!(debate_roundscore, squad_protocol::debate::RoundScore);

roundtrip_decoder!(
    debate_debateroundscore,
    squad_protocol::debate::DebateRoundScore
);

roundtrip_decoder!(debate_debatestatus, squad_protocol::debate::DebateStatus);

roundtrip_decoder!(debate_debatestate, squad_protocol::debate::DebateState);

roundtrip_decoder!(
    debate_debatetransition,
    squad_protocol::debate::DebateTransition
);

roundtrip_decoder!(
    debate_debatesolution,
    squad_protocol::debate::DebateSolution
);

roundtrip_decoder!(debate_debatesetup, squad_protocol::debate::DebateSetup);

roundtrip_decoder!(
    debate_adjudicationtopic,
    squad_protocol::debate::AdjudicationTopic
);

roundtrip_decoder!(
    debate_rubriccriterion,
    squad_protocol::debate::RubricCriterion
);

roundtrip_decoder!(
    debate_frozendebaterubric,
    squad_protocol::debate::FrozenDebateRubric
);

roundtrip_decoder!(
    debate_judgeprovenance,
    squad_protocol::debate::JudgeProvenance
);

roundtrip_decoder!(
    debate_debatescoringevidence,
    squad_protocol::debate::DebateScoringEvidence
);

roundtrip_decoder!(
    debate_debateadjudicationbundle,
    squad_protocol::debate::DebateAdjudicationBundle
);

roundtrip_decoder!(debate_criterionid, squad_protocol::debate::CriterionId);

roundtrip_decoder!(
    debate_criterionscore,
    squad_protocol::debate::CriterionScore
);

roundtrip_decoder!(debate_judgescore, squad_protocol::debate::JudgeScore);

roundtrip_decoder!(debate_judgeverdict, squad_protocol::debate::JudgeVerdict);

roundtrip_decoder!(debate_weightedtotal, squad_protocol::debate::WeightedTotal);

roundtrip_decoder!(debate_verdict, squad_protocol::debate::Verdict);

roundtrip_decoder!(
    debate_roundjudgeresponse,
    squad_protocol::debate::RoundJudgeResponse
);

roundtrip_decoder!(identities_contextid, squad_protocol::identities::ContextId);

roundtrip_decoder!(
    debugging_debuggingstatus,
    squad_protocol::debugging::DebuggingStatus
);

roundtrip_decoder!(
    debugging_debuggingprior,
    squad_protocol::debugging::DebuggingPrior
);

roundtrip_decoder!(
    debugging_debuggingeffort,
    squad_protocol::debugging::DebuggingEffort
);

roundtrip_decoder!(
    debugging_debuggingsafety,
    squad_protocol::debugging::DebuggingSafety
);

roundtrip_decoder!(
    debugging_debugginghypothesisstatus,
    squad_protocol::debugging::DebuggingHypothesisStatus
);

roundtrip_decoder!(
    debugging_debuggingtransition,
    squad_protocol::debugging::DebuggingTransition
);

roundtrip_decoder!(
    debugging_debuggingcasematerial,
    squad_protocol::debugging::DebuggingCaseMaterial
);

roundtrip_decoder!(envelopes_mainroom, squad_protocol::envelopes::MainRoom);

roundtrip_decoder!(
    envelopes_finishreason,
    squad_protocol::envelopes::FinishReason
);

roundtrip_decoder!(envelopes_usage, squad_protocol::envelopes::Usage);

roundtrip_decoder!(
    envelopes_envelopebase,
    squad_protocol::envelopes::EnvelopeBase
);

roundtrip_decoder!(
    envelopes_commitfields,
    squad_protocol::envelopes::CommitFields
);

roundtrip_decoder!(
    envelopes_producerenvelope,
    squad_protocol::envelopes::ProducerEnvelope
);

roundtrip_decoder!(
    envelopes_committedenvelope,
    squad_protocol::envelopes::CommittedEnvelope
);

roundtrip_decoder!(
    envelopes_resolvedquote,
    squad_protocol::envelopes::ResolvedQuote
);

roundtrip_decoder!(
    envelopes_usermessageinput,
    squad_protocol::envelopes::UserMessageInput
);

roundtrip_decoder!(
    envelopes_usermessage,
    squad_protocol::envelopes::UserMessage
);

roundtrip_decoder!(
    envelopes_generationidentity,
    squad_protocol::envelopes::GenerationIdentity
);

roundtrip_decoder!(
    envelopes_completedgeneration,
    squad_protocol::envelopes::CompletedGeneration
);

roundtrip_decoder!(envelopes_completion, squad_protocol::envelopes::Completion);

roundtrip_decoder!(
    envelopes_envelopepayload,
    squad_protocol::envelopes::EnvelopePayload
);

roundtrip_decoder!(envelopes_delta, squad_protocol::envelopes::Delta);

roundtrip_decoder!(
    envelopes_presencestatus,
    squad_protocol::envelopes::PresenceStatus
);

roundtrip_decoder!(envelopes_presence, squad_protocol::envelopes::Presence);

roundtrip_decoder!(envelopes_retrykind, squad_protocol::envelopes::RetryKind);

roundtrip_decoder!(
    envelopes_retryaction,
    squad_protocol::envelopes::RetryAction
);

roundtrip_decoder!(
    envelopes_recoverydecision,
    squad_protocol::envelopes::RecoveryDecision
);

roundtrip_decoder!(
    envelopes_recoveryoption,
    squad_protocol::envelopes::RecoveryOption
);

roundtrip_decoder!(
    envelopes_recoveryaction,
    squad_protocol::envelopes::RecoveryAction
);

roundtrip_decoder!(
    envelopes_errorpayload,
    squad_protocol::envelopes::ErrorPayload
);

roundtrip_decoder!(
    envelopes_systemnotice,
    squad_protocol::envelopes::SystemNotice
);

roundtrip_decoder!(
    envelopes_variablechange,
    squad_protocol::envelopes::VariableChange
);

roundtrip_decoder!(envelopes_workstatus, squad_protocol::envelopes::WorkStatus);

roundtrip_decoder!(
    envelopes_workstateevent,
    squad_protocol::envelopes::WorkStateEvent
);

roundtrip_decoder!(
    envelopes_usageoutcome,
    squad_protocol::envelopes::UsageOutcome
);

roundtrip_decoder!(
    envelopes_usagerecord,
    squad_protocol::envelopes::UsageRecord
);

roundtrip_decoder!(
    envelopes_budgetstateevent,
    squad_protocol::envelopes::BudgetStateEvent
);

roundtrip_decoder!(
    envelopes_casematerial,
    squad_protocol::envelopes::CaseMaterial
);

roundtrip_decoder!(envelopes_caseopened, squad_protocol::envelopes::CaseOpened);

roundtrip_decoder!(
    envelopes_casefollowup,
    squad_protocol::envelopes::CaseFollowup
);

roundtrip_decoder!(envelopes_caseruling, squad_protocol::envelopes::CaseRuling);

roundtrip_decoder!(
    envelopes_messagesuperseded,
    squad_protocol::envelopes::MessageSuperseded
);

roundtrip_decoder!(envelopes_score, squad_protocol::envelopes::Score);

roundtrip_decoder!(
    envelopes_scoreschanged,
    squad_protocol::envelopes::ScoresChanged
);

roundtrip_decoder!(
    envelopes_roomcleared,
    squad_protocol::envelopes::RoomCleared
);

roundtrip_decoder!(contest_contestkind, squad_protocol::contest::ContestKind);

roundtrip_decoder!(
    contest_contestselectionstatus,
    squad_protocol::contest::ContestSelectionStatus
);

roundtrip_decoder!(
    contest_contestanswer,
    squad_protocol::contest::ContestAnswer
);

roundtrip_decoder!(
    contest_contestcollecting,
    squad_protocol::contest::ContestCollecting
);

roundtrip_decoder!(
    contest_contestpickrequested,
    squad_protocol::contest::ContestPickRequested
);

roundtrip_decoder!(
    contest_contestpicked,
    squad_protocol::contest::ContestPicked
);

roundtrip_decoder!(
    contest_contestselectionstate,
    squad_protocol::contest::ContestSelectionState
);

roundtrip_decoder!(contest_contestsetup, squad_protocol::contest::ContestSetup);

roundtrip_decoder!(
    contest_genericconteststate,
    squad_protocol::contest::GenericContestState
);

roundtrip_decoder!(contest_conteststate, squad_protocol::contest::ContestState);

roundtrip_decoder!(
    contest_contestpreflight,
    squad_protocol::contest::ContestPreflight
);

roundtrip_decoder!(
    contest_contestpreflightresult,
    squad_protocol::contest::ContestPreflightResult
);

roundtrip_decoder!(
    contest_pendingpreflight,
    squad_protocol::contest::PendingPreflight
);

roundtrip_decoder!(contest_conteststep, squad_protocol::contest::ContestStep);

roundtrip_decoder!(contest_contestmove, squad_protocol::contest::ContestMove);

roundtrip_decoder!(
    contest_contestassignment,
    squad_protocol::contest::ContestAssignment
);

roundtrip_decoder!(
    contest_contestartifact,
    squad_protocol::contest::ContestArtifact
);

roundtrip_decoder!(
    contest_contestreport,
    squad_protocol::contest::ContestReport
);

roundtrip_decoder!(
    contest_contesttransitionsubmission,
    squad_protocol::contest::ContestTransitionSubmission
);

roundtrip_decoder!(
    contest_contesttransition,
    squad_protocol::contest::ContestTransition
);

roundtrip_decoder!(
    contest_artifactaudience,
    squad_protocol::contest::ArtifactAudience
);

roundtrip_decoder!(
    contest_contesthumanrequested,
    squad_protocol::contest::ContestHumanRequested
);

roundtrip_decoder!(
    contest_contesthumananswered,
    squad_protocol::contest::ContestHumanAnswered
);

roundtrip_decoder!(
    crosscheck_crosscheckstatus,
    squad_protocol::crosscheck::CrosscheckStatus
);

roundtrip_decoder!(
    crosscheck_crosschecktransition,
    squad_protocol::crosscheck::CrosscheckTransition
);

roundtrip_decoder!(
    crosscheck_crosschecklens,
    squad_protocol::crosscheck::CrosscheckLens
);

roundtrip_decoder!(
    crosscheck_crosscheckdisposition,
    squad_protocol::crosscheck::CrosscheckDisposition
);

roundtrip_decoder!(
    crosscheck_crosscheckauditverdict,
    squad_protocol::crosscheck::CrosscheckAuditVerdict
);

roundtrip_decoder!(
    crosscheck_crosscheckadditiondecision,
    squad_protocol::crosscheck::CrosscheckAdditionDecision
);

roundtrip_decoder!(
    crosscheck_crosscheckcasematerial,
    squad_protocol::crosscheck::CrosscheckCaseMaterial
);

roundtrip_decoder!(
    negative_nancy_negativenancystatus,
    squad_protocol::negative_nancy::NegativeNancyStatus
);

roundtrip_decoder!(
    negative_nancy_negativenancytransition,
    squad_protocol::negative_nancy::NegativeNancyTransition
);

roundtrip_decoder!(
    negative_nancy_reasonstatus,
    squad_protocol::negative_nancy::ReasonStatus
);

roundtrip_decoder!(census_censusstatus, squad_protocol::census::CensusStatus);

roundtrip_decoder!(
    census_censustransition,
    squad_protocol::census::CensusTransition
);

roundtrip_decoder!(
    census_censusledgerstage,
    squad_protocol::census::CensusLedgerStage
);

roundtrip_decoder!(census_censusvote, squad_protocol::census::CensusVote);

roundtrip_decoder!(
    census_censusdisposition,
    squad_protocol::census::CensusDisposition
);

roundtrip_decoder!(
    config_reasoningeffort,
    squad_protocol::config::ReasoningEffort
);

roundtrip_decoder!(
    forecast_forecaststatus,
    squad_protocol::forecast::ForecastStatus
);

roundtrip_decoder!(
    forecast_forecasttransition,
    squad_protocol::forecast::ForecastTransition
);

roundtrip_decoder!(
    forecast_forecastdirection,
    squad_protocol::forecast::ForecastDirection
);

roundtrip_decoder!(survey_surveystatus, squad_protocol::survey::SurveyStatus);

roundtrip_decoder!(survey_surveysetup, squad_protocol::survey::SurveySetup);

roundtrip_decoder!(survey_surveystate, squad_protocol::survey::SurveyState);

roundtrip_decoder!(
    survey_surveypreflight,
    squad_protocol::survey::SurveyPreflight
);

roundtrip_decoder!(
    survey_surveytransition,
    squad_protocol::survey::SurveyTransition
);

roundtrip_decoder!(survey_surveyclaim, squad_protocol::survey::SurveyClaim);

roundtrip_decoder!(
    survey_surveyextraction,
    squad_protocol::survey::SurveyExtraction
);

roundtrip_decoder!(survey_surveychoice, squad_protocol::survey::SurveyChoice);

roundtrip_decoder!(
    survey_surveyballotitem,
    squad_protocol::survey::SurveyBallotItem
);

roundtrip_decoder!(survey_surveyballot, squad_protocol::survey::SurveyBallot);

roundtrip_decoder!(survey_surveyclaims, squad_protocol::survey::SurveyClaims);

roundtrip_decoder!(survey_surveyvote, squad_protocol::survey::SurveyVote);

roundtrip_decoder!(
    survey_surveyanonymousclaim,
    squad_protocol::survey::SurveyAnonymousClaim
);

roundtrip_decoder!(
    survey_surveyselection,
    squad_protocol::survey::SurveySelection
);

roundtrip_decoder!(survey_surveytally, squad_protocol::survey::SurveyTally);

roundtrip_decoder!(survey_surveyswitch, squad_protocol::survey::SurveySwitch);

roundtrip_decoder!(
    survey_surveyclaimmap,
    squad_protocol::survey::SurveyClaimMap
);

roundtrip_decoder!(survey_surveyband, squad_protocol::survey::SurveyBand);

roundtrip_decoder!(
    survey_surveyreportentry,
    squad_protocol::survey::SurveyReportEntry
);

roundtrip_decoder!(
    survey_surveyreporttext,
    squad_protocol::survey::SurveyReportText
);

roundtrip_decoder!(
    survey_surveycompleteness,
    squad_protocol::survey::SurveyCompleteness
);

roundtrip_decoder!(survey_surveyreport, squad_protocol::survey::SurveyReport);

roundtrip_decoder!(
    survey_surveycasematerial,
    squad_protocol::survey::SurveyCaseMaterial
);

roundtrip_decoder!(forge_forgestatus, squad_protocol::forge::ForgeStatus);

roundtrip_decoder!(forge_forgestate, squad_protocol::forge::ForgeState);

roundtrip_decoder!(
    forge_forgetransition,
    squad_protocol::forge::ForgeTransition
);

roundtrip_decoder!(forge_forgesetup, squad_protocol::forge::ForgeSetup);

roundtrip_decoder!(forge_forgedraft, squad_protocol::forge::ForgeDraft);

roundtrip_decoder!(forge_forgenote, squad_protocol::forge::ForgeNote);

roundtrip_decoder!(forge_forgeballot, squad_protocol::forge::ForgeBallot);

roundtrip_decoder!(
    forge_forgeprovenance,
    squad_protocol::forge::ForgeProvenance
);

roundtrip_decoder!(
    forge_forgehandledflaw,
    squad_protocol::forge::ForgeHandledFlaw
);

roundtrip_decoder!(forge_forgefusion, squad_protocol::forge::ForgeFusion);

roundtrip_decoder!(forge_forgereason, squad_protocol::forge::ForgeReason);

roundtrip_decoder!(forge_forgeseam, squad_protocol::forge::ForgeSeam);

roundtrip_decoder!(forge_forgeverdict, squad_protocol::forge::ForgeVerdict);

roundtrip_decoder!(forge_forgescore, squad_protocol::forge::ForgeScore);

roundtrip_decoder!(forge_forgetally, squad_protocol::forge::ForgeTally);

roundtrip_decoder!(forge_forgereport, squad_protocol::forge::ForgeReport);

roundtrip_decoder!(
    forge_forgecasematerial,
    squad_protocol::forge::ForgeCaseMaterial
);

roundtrip_decoder!(forge_forgelabelmap, squad_protocol::forge::ForgeLabelMap);

roundtrip_decoder!(grill_grillstatus, squad_protocol::grill::GrillStatus);

roundtrip_decoder!(
    grill_grillpassreason,
    squad_protocol::grill::GrillPassReason
);

roundtrip_decoder!(
    grill_grilltransition,
    squad_protocol::grill::GrillTransition
);

roundtrip_decoder!(trace_tracestatus, squad_protocol::trace::TraceStatus);

roundtrip_decoder!(
    trace_traceentailment,
    squad_protocol::trace::TraceEntailment
);

roundtrip_decoder!(trace_tracescope, squad_protocol::trace::TraceScope);

roundtrip_decoder!(
    trace_traceclaimstatus,
    squad_protocol::trace::TraceClaimStatus
);

roundtrip_decoder!(
    trace_tracetransition,
    squad_protocol::trace::TraceTransition
);

roundtrip_decoder!(
    bass_ackwards_prd_bassackwardsprdstatus,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdStatus
);

roundtrip_decoder!(
    bass_ackwards_prd_bassackwardsprdtransition,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdTransition
);

roundtrip_decoder!(
    bass_ackwards_prd_bassackwardsprdedit,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdEdit
);

roundtrip_decoder!(
    tournament_tournamentstatus,
    squad_protocol::tournament::TournamentStatus
);

roundtrip_decoder!(
    tournament_tournamentsetup,
    squad_protocol::tournament::TournamentSetup
);

roundtrip_decoder!(
    tournament_tournamentstate,
    squad_protocol::tournament::TournamentState
);

roundtrip_decoder!(
    tournament_tournamententry,
    squad_protocol::tournament::TournamentEntry
);

roundtrip_decoder!(
    tournament_tournamentjudgeentry,
    squad_protocol::tournament::TournamentJudgeEntry
);

roundtrip_decoder!(
    tournament_tournamentjudgeresponse,
    squad_protocol::tournament::TournamentJudgeResponse
);

roundtrip_decoder!(
    tournament_tournamentrank,
    squad_protocol::tournament::TournamentRank
);

roundtrip_decoder!(
    tournament_tournamentranking,
    squad_protocol::tournament::TournamentRanking
);

roundtrip_decoder!(
    tournament_tournamentresult,
    squad_protocol::tournament::TournamentResult
);

roundtrip_decoder!(
    tournament_tournamentplacement,
    squad_protocol::tournament::TournamentPlacement
);

roundtrip_decoder!(
    tournament_tournamentchampion,
    squad_protocol::tournament::TournamentChampion
);

roundtrip_decoder!(
    tournament_tournamentcasematerial,
    squad_protocol::tournament::TournamentCaseMaterial
);

roundtrip_decoder!(
    tournament_tournamentblindentry,
    squad_protocol::tournament::TournamentBlindEntry
);

roundtrip_decoder!(
    tournament_tournamentjudgment,
    squad_protocol::tournament::TournamentJudgment
);

roundtrip_decoder!(
    tournament_tournamentpreflight,
    squad_protocol::tournament::TournamentPreflight
);

roundtrip_decoder!(
    tournament_tournamenttransition,
    squad_protocol::tournament::TournamentTransition
);

roundtrip_decoder!(
    tournament_tournamentjury,
    squad_protocol::tournament::TournamentJury
);

roundtrip_decoder!(
    tournament_tournamentballot,
    squad_protocol::tournament::TournamentBallot
);

roundtrip_decoder!(
    tournament_tournamentpeerscore,
    squad_protocol::tournament::TournamentPeerScore
);

roundtrip_decoder!(
    tournament_tournamentpeerround,
    squad_protocol::tournament::TournamentPeerRound
);

roundtrip_decoder!(rank_rankstatus, squad_protocol::rank::RankStatus);

roundtrip_decoder!(rank_ranktransition, squad_protocol::rank::RankTransition);

roundtrip_decoder!(rank_rankwinner, squad_protocol::rank::RankWinner);

roundtrip_decoder!(
    blow_it_up_blowitupstatus,
    squad_protocol::blow_it_up::BlowItUpStatus
);

roundtrip_decoder!(
    blow_it_up_blowituptransition,
    squad_protocol::blow_it_up::BlowItUpTransition
);

roundtrip_decoder!(blow_it_up_severity, squad_protocol::blow_it_up::Severity);

roundtrip_decoder!(
    blow_it_up_likelihood,
    squad_protocol::blow_it_up::Likelihood
);

roundtrip_decoder!(blow_it_up_verdict, squad_protocol::blow_it_up::Verdict);

roundtrip_decoder!(
    blow_it_up_vectorstatus,
    squad_protocol::blow_it_up::VectorStatus
);

roundtrip_decoder!(
    blow_it_up_rebuttalstatus,
    squad_protocol::blow_it_up::RebuttalStatus
);

roundtrip_decoder!(
    negotiate_negotiatestatus,
    squad_protocol::negotiate::NegotiateStatus
);

roundtrip_decoder!(
    negotiate_negotiatetransition,
    squad_protocol::negotiate::NegotiateTransition
);

roundtrip_decoder!(
    negotiate_negotiatebasis,
    squad_protocol::negotiate::NegotiateBasis
);

roundtrip_decoder!(
    negotiate_negotiateresponse,
    squad_protocol::negotiate::NegotiateResponse
);

roundtrip_decoder!(
    negotiate_negotiateoverlap,
    squad_protocol::negotiate::NegotiateOverlap
);

roundtrip_decoder!(
    negotiate_negotiateoutcome,
    squad_protocol::negotiate::NegotiateOutcome
);

roundtrip_decoder!(
    readback_readbackstatus,
    squad_protocol::readback::ReadbackStatus
);

roundtrip_decoder!(
    readback_readbacktransition,
    squad_protocol::readback::ReadbackTransition
);

roundtrip_decoder!(errors_errorcode, squad_protocol::errors::ErrorCode);

roundtrip_decoder!(probe_probestatus, squad_protocol::probe::ProbeStatus);

roundtrip_decoder!(
    probe_probetransition,
    squad_protocol::probe::ProbeTransition
);

roundtrip_decoder!(probe_probenode, squad_protocol::probe::ProbeNode);

roundtrip_decoder!(probe_probeinput, squad_protocol::probe::ProbeInput);

roundtrip_decoder!(tune_tunestatus, squad_protocol::tune::TuneStatus);

roundtrip_decoder!(tune_tunetransition, squad_protocol::tune::TuneTransition);

roundtrip_decoder!(tune_tunecasekind, squad_protocol::tune::TuneCaseKind);

roundtrip_decoder!(
    tune_tunecasematerial,
    squad_protocol::tune::TuneCaseMaterial
);

roundtrip_decoder!(work_workkind, squad_protocol::work::WorkKind);

roundtrip_decoder!(work_work, squad_protocol::work::Work);

roundtrip_decoder!(decide_decidestatus, squad_protocol::decide::DecideStatus);

roundtrip_decoder!(
    decide_decidetransition,
    squad_protocol::decide::DecideTransition
);

roundtrip_decoder!(
    capabilities_executorkey,
    squad_protocol::capabilities::ExecutorKey
);

roundtrip_decoder!(
    capabilities_promptref,
    squad_protocol::capabilities::PromptRef
);

roundtrip_decoder!(
    capabilities_historyrole,
    squad_protocol::capabilities::HistoryRole
);

roundtrip_decoder!(
    capabilities_historymetadata,
    squad_protocol::capabilities::HistoryMetadata
);

roundtrip_decoder!(
    capabilities_historyentry,
    squad_protocol::capabilities::HistoryEntry
);

roundtrip_decoder!(
    capabilities_workrecord,
    squad_protocol::capabilities::WorkRecord
);

roundtrip_decoder!(
    capabilities_readererror,
    squad_protocol::capabilities::ReaderError
);

roundtrip_decoder!(
    capabilities_executorbinding,
    squad_protocol::capabilities::ExecutorBinding
);

roundtrip_decoder!(
    capabilities_executiongrant,
    squad_protocol::capabilities::ExecutionGrant
);

roundtrip_decoder!(
    capabilities_historyprojection,
    squad_protocol::capabilities::HistoryProjection
);

roundtrip_decoder!(
    capabilities_barriercommit,
    squad_protocol::capabilities::BarrierCommit
);

roundtrip_decoder!(
    capabilities_judgerepairdata,
    squad_protocol::capabilities::JudgeRepairData
);

roundtrip_decoder!(
    capabilities_patchvalidation,
    squad_protocol::capabilities::PatchValidation
);

roundtrip_decoder!(capabilities_true, squad_protocol::capabilities::True);
