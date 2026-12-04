//! F1 lifecycle inventory uses the protocol enums, with exhaustive matches.
//! Adding a protocol phase requires a matching help entry at compile time.
use super::HelpContext;

#[derive(Clone, Debug)]
pub struct ModePhase {
    pub context: HelpContext,
    pub wire: String,
    pub label: String,
    pub answer: &'static str,
}

pub fn mode_phases() -> &'static [ModePhase] {
    static PHASES: std::sync::OnceLock<Vec<ModePhase>> = std::sync::OnceLock::new();
    PHASES.get_or_init(build_mode_phases)
}

fn build_mode_phases() -> Vec<ModePhase> {
    let mut phases = Vec::new();
    macro_rules! add {
        ($context:ident, $module:ident::$status:ident, [$($variant:ident),+]) => {{
            use squad_protocol::$module::$status;
            for status in [$($status::$variant),+] {
                // Deliberately exhaustive: a new variant must acquire help.
                let name = match status { $($status::$variant => stringify!($variant)),+ };
                let wire = serde_json::to_value(status).expect("phase serialization")
                    .as_str().expect("phase string").to_owned();
                phases.push(ModePhase {
                    context: HelpContext::$context,
                    wire,
                    label: words(name),
                    answer: phase_answer(name),
                });
            }
        }};
    }
    add!(
        Debate,
        debate::DebateStatus,
        [
            Preparing,
            AwaitingConfirmation,
            WaitingForDebaters,
            RoundRunning,
            RoundCommitting,
            Judging,
            Stopping,
            Completed,
            CompleteUnjudged,
            Stopped,
            Failed,
            Rejected,
            Cancelled,
            Expired
        ]
    );
    add!(
        Grill,
        grill::GrillStatus,
        [
            Preflight,
            WaitingForParticipants,
            Questioning,
            Answering,
            Rebuilding,
            Complete,
            Stopped,
            Failed
        ]
    );
    add!(
        Tournament,
        tournament::TournamentStatus,
        [
            Preflight,
            WaitingForEntrants,
            Answering,
            Judging,
            Eliminating,
            Complete,
            Stopped,
            Failed
        ]
    );
    add!(
        Census,
        census::CensusStatus,
        [
            Preflight,
            WaitingForParticipants,
            Hunting,
            Merging,
            Rating,
            Finalizing,
            WaitingForPlan,
            Reporting,
            Complete,
            Stopped,
            Failed
        ]
    );
    add!(
        Crosscheck,
        crosscheck::CrosscheckStatus,
        [
            Preflight,
            WaitingForParticipants,
            Extracting,
            Inventorying,
            BuildingGrid,
            Reviewing,
            Auditing,
            Ruling,
            Reporting,
            Complete,
            Stopped,
            Failed
        ]
    );
    add!(
        Survey,
        survey::SurveyStatus,
        [
            Preflight,
            WaitingForParticipants,
            Collecting,
            Extracting,
            Voting,
            Selecting,
            Revoting,
            Reporting,
            Complete,
            Stopped,
            Failed
        ]
    );
    add!(
        Probe,
        probe::ProbeStatus,
        [
            Preflight,
            WaitingForParticipants,
            Proposing,
            Predicting,
            Reporting,
            Complete,
            Stopped,
            Failed
        ]
    );
    add!(
        Forge,
        forge::ForgeStatus,
        [
            Preflight,
            WaitingForParticipants,
            Drafting,
            Ranking,
            Fusing,
            Judging,
            Reporting,
            Complete,
            Stopped,
            Failed
        ]
    );
    add!(
        Forecast,
        forecast::ForecastStatus,
        [
            Preflight,
            WaitingForParticipants,
            Framing,
            Forecasting,
            Revising,
            Aggregating,
            Explaining,
            Reporting,
            Complete,
            Stopped,
            Failed
        ]
    );
    add!(
        Decide,
        decide::DecideStatus,
        [
            Preflight,
            WaitingForParticipants,
            ProposingOptions,
            Shortlisting,
            ProposingCriteria,
            Freezing,
            Scoring,
            Computing,
            Explaining,
            Reporting,
            Complete,
            Stopped,
            Failed
        ]
    );
    add!(
        Negotiate,
        negotiate::NegotiateStatus,
        [
            Preflight,
            WaitingForParticipants,
            Mapping,
            Briefing,
            Packaging,
            Rehearsing,
            WritingPlaybook,
            Reporting,
            Complete,
            Stopped,
            Failed
        ]
    );
    add!(
        BlowItUp,
        blow_it_up::BlowItUpStatus,
        [
            Preflight,
            WaitingForParticipants,
            Attacking,
            Challenging,
            Ruling,
            Reporting,
            Complete,
            Stopped,
            Failed
        ]
    );
    add!(
        NegativeNancy,
        negative_nancy::NegativeNancyStatus,
        [
            Preflight,
            WaitingForParticipants,
            Attacking,
            Revising,
            Complete,
            Stopped,
            Failed
        ]
    );
    add!(
        Readback,
        readback::ReadbackStatus,
        [
            Preflight,
            WaitingForParticipants,
            Interpreting,
            Diffing,
            AwaitingHuman,
            Rewriting,
            Reporting,
            Complete,
            Stopped,
            Failed
        ]
    );
    add!(
        Debugging,
        debugging::DebuggingStatus,
        [
            Preflight,
            WaitingForParticipants,
            Hypothesizing,
            Merging,
            ProposingTests,
            Selecting,
            AwaitingHuman,
            Eliminating,
            Reporting,
            Complete,
            Stopped,
            Failed
        ]
    );
    add!(
        Trace,
        trace::TraceStatus,
        [
            Preflight,
            WaitingForParticipants,
            Extracting,
            Merging,
            Verifying,
            Assembling,
            Reporting,
            Complete,
            Stopped,
            Failed
        ]
    );
    add!(
        Rank,
        rank::RankStatus,
        [
            Preflight,
            WaitingForParticipants,
            Comparing,
            Aggregating,
            Explaining,
            Reporting,
            Complete,
            Stopped,
            Failed
        ]
    );
    add!(
        Tune,
        tune::TuneStatus,
        [
            Preflight,
            WaitingForParticipants,
            BuildingCases,
            Freezing,
            Executing,
            Scoring,
            Mutating,
            HoldoutExecuting,
            HoldoutScoring,
            Reporting,
            Complete,
            Stopped,
            Failed
        ]
    );
    add!(
        BassAckwardsPrd,
        bass_ackwards_prd::BassAckwardsPrdStatus,
        [
            Preflight,
            WaitingForParticipants,
            DefiningDone,
            FreezingDone,
            BuildingTrees,
            Merging,
            Reviewing,
            Revising,
            MustHaves,
            Finalizing,
            AwaitingHuman,
            Applying,
            Checking,
            Saving,
            Complete,
            Stopped,
            Failed
        ]
    );
    phases
}

pub(crate) fn words(name: &str) -> String {
    let mut label = String::new();
    for (i, c) in name.chars().enumerate() {
        if i > 0 && c.is_uppercase() {
            label.push(' ');
        }
        label.push(if i == 0 { c } else { c.to_ascii_lowercase() });
    }
    label
}

fn phase_answer(name: &str) -> &'static str {
    match name {
        "Preflight" | "Preparing" | "AwaitingConfirmation" => {
            "Review the members and cost. Read the recommended choice; y explicitly approves a ready plan, and Enter follows this screen’s default."
        }
        "WaitingForParticipants" | "WaitingForDebaters" | "WaitingForEntrants" | "AwaitingPick" => {
            "Choose the eligible member names and press Enter. Use /stop to cancel this selection."
        }
        "WaitingForPlan" => {
            "Read the findings. /continue keeps this plan; /continue \"replacement plan\" revises it. /stop cancels."
        }
        "AwaitingHuman" | "WaitingForHuman" | "HumanReview" => {
            "Read the pending question and answer with /answer. Use /continue only after checking what skipping this answer means."
        }
        "Complete" | "Completed" => {
            "Review the result. Save useful evidence with /save, or start another task."
        }
        "CompleteUnjudged" => {
            "Arguments are ready without a ruling. Review them or request a judge with the contest identifier."
        }
        "Failed" => {
            "The contest could not finish. Inspect the failure and retained evidence before starting it again."
        }
        "Stopped" | "Cancelled" | "Expired" | "Rejected" => {
            "The contest has ended. Review partial evidence or start again; no further answer is required."
        }
        "Attacking" => {
            "Models are finding reasons the plan could fail. Read progress or use /stop to end this run."
        }
        "Revising" | "Rewriting" => {
            "The plan is being revised from the findings. Wait for the revised version or use /stop."
        }
        "Judging" | "FinalJudging" | "Ruling" => {
            "The judge is reviewing the evidence. Wait for the ruling or use /stop."
        }
        "Voting" => "Votes are being collected. Review received votes in details or use /stop.",
        "Reporting" => "The final report is being prepared. Wait for the result or use /stop.",
        "RoundRunning" => "Debaters are writing this round. Read their replies or use /stop.",
        "RoundCommitting" => {
            "This round is being recorded before the next begins. Wait or use /stop."
        }
        "Stopping" => {
            "Stopping is in progress. Wait for the final status; partial evidence stays in the room."
        }
        "Questioning" => "Reviewers are preparing questions about the plan. Wait or use /stop.",
        "Answering" => "Models are writing answers. Read replies as they arrive or use /stop.",
        "Rebuilding" => {
            "The author is rebuilding the plan from questions and answers. Wait or use /stop."
        }
        "Eliminating" => {
            "The weakest entries or explanations are being removed. Review the surviving evidence or use /stop."
        }
        "Hunting" => "Models are looking for independent findings in the plan. Wait or use /stop.",
        "Merging" => {
            "Overlapping findings are being combined. Wait for the combined evidence or use /stop."
        }
        "Rating" => "Models are rating the findings. Wait for the ratings or use /stop.",
        "Finalizing" => "The result is being finalized. Wait for the next review or use /stop.",
        "Extracting" => "Claims are being extracted from the supplied material. Wait or use /stop.",
        "Inventorying" => "Evidence is being inventoried before review. Wait or use /stop.",
        "BuildingGrid" => "The claim review grid is being built. Wait for reviews or use /stop.",
        "Reviewing" => {
            "Models are reviewing the proposed result. Wait for their findings or use /stop."
        }
        "Auditing" => "The evidence is being audited for gaps. Wait for the ruling or use /stop.",
        "Collecting" => "Independent answers are being collected. Read replies or use /stop.",
        "Selecting" => {
            "The next claims or tests are being selected. Wait for the next step or use /stop."
        }
        "Revoting" => {
            "Models are voting again on selected claims. Wait for the final votes or use /stop."
        }
        "Proposing" => "Models are proposing explanations. Wait for predictions or use /stop.",
        "Predicting" => {
            "Models are predicting what each explanation would imply. Wait for the report or use /stop."
        }
        "Drafting" => "Independent drafts are being written. Wait to compare them or use /stop.",
        "Ranking" => "Drafts are being ranked before combination. Wait or use /stop.",
        "Fusing" => {
            "The strongest parts of the drafts are being combined. Wait for the artifact or use /stop."
        }
        "Framing" => "The future event and deadline are being made precise. Wait or use /stop.",
        "Forecasting" => {
            "Models are estimating probabilities independently. Wait for revisions or use /stop."
        }
        "Aggregating" => {
            "Independent scores are being combined. Wait for explanations or use /stop."
        }
        "Explaining" => {
            "Models are explaining the combined result. Wait for the report or use /stop."
        }
        "ProposingOptions" => {
            "Possible choices are being proposed. Wait for the shortlist or use /stop."
        }
        "Shortlisting" => "The options are being narrowed. Wait for criteria or use /stop.",
        "ProposingCriteria" => {
            "Models are proposing the scoring criteria. Wait for the rubric or use /stop."
        }
        "Freezing" => "The evaluation rules are being fixed before scoring. Wait or use /stop.",
        "Scoring" => "Models are scoring against the fixed criteria. Wait for scores or use /stop.",
        "Computing" => "The final decision scores are being computed. Wait or use /stop.",
        "Mapping" => {
            "Models are mapping each side’s interests. Wait for private briefs or use /stop."
        }
        "Briefing" => {
            "Private negotiation roles are being prepared. Wait for packages or use /stop."
        }
        "Packaging" => "Possible offers are being packaged. Wait for the rehearsal or use /stop.",
        "Rehearsing" => "Models are rehearsing negotiations. Wait for the playbook or use /stop.",
        "WritingPlaybook" => {
            "The negotiation playbook is being written. Wait for the report or use /stop."
        }
        "Challenging" => {
            "Models are challenging attacks to see which survive. Wait for rulings or use /stop."
        }
        "Interpreting" => {
            "Models are reading the specification independently. Wait for ambiguities or use /stop."
        }
        "Diffing" => {
            "Differences between readings are being identified. Wait for your review prompt or use /stop."
        }
        "Hypothesizing" => {
            "Models are proposing possible causes. Wait for test proposals or use /stop."
        }
        "ProposingTests" => {
            "Models are proposing tests you can run. Wait for the chosen test or use /stop."
        }
        "Verifying" => {
            "Claims are being checked against source quotations. Wait for evidence or use /stop."
        }
        "Assembling" => "Verified claims are being assembled into the answer. Wait or use /stop.",
        "Comparing" => "Items are being compared in pairs. Wait for the order or use /stop.",
        "BuildingCases" => {
            "Test cases are being built for the prompt. Wait for evaluation or use /stop."
        }
        "Executing" => {
            "The prompt is running against training cases. Wait for scores or use /stop."
        }
        "Mutating" => {
            "Candidate prompt improvements are being proposed. Wait for evaluation or use /stop."
        }
        "HoldoutExecuting" => {
            "The retained prompt is running against held-out cases. Wait or use /stop."
        }
        "HoldoutScoring" => {
            "Held-out results are being scored. Wait for the final report or use /stop."
        }
        "DefiningDone" => {
            "Models are defining the desired outcome. Wait for the agreed target or use /stop."
        }
        "FreezingDone" => "The desired outcome is being fixed before planning. Wait or use /stop.",
        "BuildingTrees" => {
            "Models are working backward from the outcome to requirements. Wait or use /stop."
        }
        "MustHaves" => {
            "Essential requirements are being separated from optional work. Wait or use /stop."
        }
        "Applying" => {
            "Your review notes are being applied. Wait for the revised requirements or use /stop."
        }
        "Checking" => "The requirements are being checked for consistency. Wait or use /stop.",
        "Saving" => {
            "The document is being saved. Wait for its destination; inspect any write error before retrying."
        }
        _ => "",
    }
}

/// The help reader calls this through task_context, so tests and F1 share routing.
pub fn phase_help(context: HelpContext, wire: &str) -> Option<ModePhase> {
    mode_phases()
        .iter()
        .find(|p| p.context == context && p.wire == wire)
        .cloned()
        .or_else(|| {
            selection_phases()
                .into_iter()
                .find(|p| p.context == context && p.wire == wire)
        })
}

pub fn selection_phases() -> Vec<ModePhase> {
    use squad_protocol::ContestSelectionStatus as S;
    [S::CollectingAnswers, S::AwaitingPick, S::Failed, S::Stopped].into_iter().map(|status| {
        let (label, answer) = match status {
            S::CollectingAnswers => ("Collecting answers", "Members are answering before selection. Wait for eligible names or use /stop."),
            S::AwaitingPick => ("Choose participants", "Choose exactly the requested number of eligible member names and press Enter. Use /stop to cancel selection."),
            S::Failed => ("Selection failed", "Too few usable answers remain. Review failed members and start the task again with available models."),
            S::Stopped => ("Selection stopped", "Selection has ended. Review retained answers or start another task."),
        };
        ModePhase { context: HelpContext::Pick, wire: serde_json::to_value(status).unwrap().as_str().unwrap().into(), label: label.into(), answer }
    }).collect()
}

pub fn selection_surface(app: &crate::app::App) -> Option<String> {
    let mut lines = if let Some(pick) = &app.session.pick {
        let request = &pick.request;
        let mut lines = vec![format!(
            "Choose exactly {} eligible member name(s). Type only the @names, then Enter. /stop cancels selection; Ctrl+C stops active work and keeps the session open.",
            request.required_picks
        )];
        if request.eligible.is_empty() {
            lines.push("No eligible names were supplied. Use /stop, inspect model failures and start again with working models.".into());
        } else {
            lines.push(format!(
                "Eligible now: {}",
                request
                    .eligible
                    .iter()
                    .map(|name| format!("@{name}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        lines
    } else if let Some(squad_protocol::ContestState::Selection(state)) =
        &app.session.snapshot.context.active_contest
    {
        let wire = serde_json::to_value(&state.state).ok()?;
        let phase = phase_help(HelpContext::Pick, wire.as_str()?)?;
        vec![
            format!(
                "{}: {} Ctrl+C stops active work and keeps the room open; when idle it quits (unsaved draft asks).",
                phase.label, phase.answer
            ),
            format!(
                "{} of {} addressed members have supplied answers. The room will name eligible participants when selection opens.",
                state.answers.len(),
                state.addressed.len()
            ),
        ]
    } else {
        return None;
    };
    if let Some(feedback) = &app.session.last_error {
        lines.push(format!(
            "Correct this before choosing again: {}",
            crate::markdown::sanitize(feedback)
        ));
    }
    if let Some(row) = crate::pause::default_row(&app.session.snapshot.context) {
        lines.insert(0, row);
    }
    Some(lines.join("\n"))
}
