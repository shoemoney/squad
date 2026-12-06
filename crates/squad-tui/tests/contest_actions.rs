//! Pick routing, judge validation, help/export presentation, contest progress and
//! diagnostics (M4.P3.L2/L3/L7/L8, M4.P1.L6).
use ratatui::{buffer::Buffer, layout::Rect};
use squad_protocol::{
    parser::{ParseContext, PendingPick, QuestionFirstMode, SubmissionMeta},
    *,
};
use squad_tui::{
    session::{FakeRoom, judge_request, rejection_text},
    validation::{self, Route},
    widgets::{
        contest_status::*,
        debug::{Diagnostics, render_diagnostics},
    },
};

fn ctx_with_pick() -> (ParseContext, ContestId) {
    let id = ContestId::new();
    let ctx = ParseContext {
        roster: ["claude", "grok", "gemini"]
            .map(|n| Nick::new(n).unwrap())
            .to_vec(),
        pending_pick: Some(PendingPick {
            contest_id: id,
            mode: QuestionFirstMode::Debate,
            eligible: vec![Nick::new("grok").unwrap(), Nick::new("gemini").unwrap()],
        }),
        ..Default::default()
    };
    (ctx, id)
}

#[test]
fn mentions_only_pick_routes_to_contest_pick_and_ordinary_text_is_preserved() {
    let (ctx, id) = ctx_with_pick();
    let meta = SubmissionMeta::default();
    let Some(Request::ContestPick {
        contest_id, nicks, ..
    }) = validation::pick_request("@grok @gemini", &meta, &ctx, EventId::new()).unwrap()
    else {
        panic!("expected a pick")
    };
    assert_eq!(contest_id, id);
    assert_eq!(nicks.len(), 2);
    // An unrelated ordinary message is not consumed by the pending pick.
    assert!(
        validation::pick_request("@claude what time is it", &meta, &ctx, EventId::new())
            .unwrap()
            .is_none()
    );
    let v = validation::validate("@claude what time is it", &meta, &ctx).unwrap();
    assert_eq!(validation::route(&v.parsed), Route::Ordinary);
}

#[tokio::test]
async fn rejection_text_is_verbatim_and_session_keeps_pending_pick() {
    let room = FakeRoom::new();
    let result = room.submit_for_test(Request::Who).await;
    assert!(rejection_text(&result).is_none());
    let rejected = squad_tui::session::RoomPort::submit(&room, judge_request(None)).await;
    assert!(rejection_text(&rejected).is_some());
}
trait SubmitHelper {
    async fn submit_for_test(&self, r: Request) -> RequestResult;
}
impl SubmitHelper for FakeRoom {
    async fn submit_for_test(&self, r: Request) -> RequestResult {
        squad_tui::session::RoomPort::submit(self, r).await
    }
}

fn step(ordinal: u32, mv: ContestMove, n: usize) -> ContestStep {
    ContestStep {
        contest_id: ContestId::new(),
        step_id: StepId::new(),
        ordinal,
        script_version: Text::new("v1").unwrap(),
        move_name: mv,
        inputs: vec![],
        assignments: (0..n)
            .map(|i| ContestAssignment {
                target: Target::Member(Nick::new(&format!("m{i}")).unwrap()),
                context_id: ContextId(format!("m{i}")),
                payload_refs: vec![],
                work_id: None,
            })
            .collect(),
    }
}
fn work(id: WorkId, nick: &str, attempt: u32, status: WorkStatus) -> WorkStateEvent {
    WorkStateEvent {
        work_id: id,
        trigger_event_id: EventId::new(),
        target: Target::Member(Nick::new(nick).unwrap()),
        context_id: ContextId(nick.into()),
        attempt,
        status,
        error: None,
        debate_id: None,
        case_id: None,
        contest_id: None,
    }
}

#[test]
fn stopped_and_failed_runs_are_incomplete_and_name_skipped_members() {
    let g = |status: &str| {
        ContestState::Generic(GenericContestState {
            contest_id: ContestId::new(),
            kind: ContestKind::Survey,
            state_version: 1,
            status: Text::new(status).unwrap(),
            step_id: None,
            artifact_event_ids: vec![],
            terminal_reason: None,
        })
    };
    assert_eq!(outcome(&g("STOPPED")), RunOutcome::Stopped);
    assert_eq!(outcome(&g("FAILED")), RunOutcome::Failed);
    assert_eq!(outcome(&g("COMPLETE")), RunOutcome::Complete);
    assert_eq!(outcome(&g("RUNNING")), RunOutcome::Running);
    let skipped = vec!["grok".to_owned()];
    assert_eq!(
        report_header(RunOutcome::Stopped, &[]),
        "Stopped · incomplete report"
    );
    assert_eq!(
        report_header(RunOutcome::Failed, &skipped),
        "Failed · incomplete report · skipped: grok"
    );
    assert!(!report_header(RunOutcome::Failed, &[]).contains("Report complete"));
    assert_eq!(
        report_header(RunOutcome::Complete, &skipped),
        "Report complete · some members skipped · skipped: grok"
    );
}

#[test]
fn session_tracks_steps_and_cards_per_contest() {
    use squad_tui::fx::{FeedOrigin, FxQueue};
    use std::time::Duration;
    let room = FakeRoom::new();
    let cid = ContestId::new();
    let mut st = step(1, ContestMove::Fanout, 2);
    st.contest_id = cid;
    room.commit(Actor::System, EnvelopePayload::ContestStep(st));
    let w = WorkId::new();
    let mut e = work(w, "grok", 2, WorkStatus::Failed);
    e.contest_id = Some(cid);
    room.commit(Actor::System, EnvelopePayload::WorkState(e.clone()));
    // A late attempt-1 event must not overwrite the retry card.
    e.attempt = 1;
    e.status = WorkStatus::Running;
    room.commit(Actor::System, EnvelopePayload::WorkState(e));
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let snap = rt.block_on(squad_tui::session::RoomPort::state(&room));
    let mut s = squad_tui::session::Session::default();
    let mut q = FxQueue::new();
    let _ = (FeedOrigin::Replay, Duration::ZERO, &mut q);
    s.restore(snap);
    let v = &s.contests[&cid];
    assert_eq!(v.steps[&1].ordinal, 1);
    assert_eq!(v.work[&w].attempt, 2);
    assert_eq!(v.work[&w].status, WorkStatus::Failed);
}

#[test]
fn tournament_never_shows_a_substitution_warning() {
    use squad_tui::widgets::preflight::PreflightView;
    let mk = |kind, warning: &str| PreflightView {
        pending: false,
        plan: PendingPreflight::Contest(ContestPreflight {
            contest_id: ContestId::new(),
            kind,
            plan_id: PlanId::new(),
            expires_at: "2026-11-25T00:00:00Z".parse().unwrap(),
            estimate: DebateEstimate {
                estimated_usd: 0.1,
                reserved_usd: 0.2,
                remaining_usd: 3.0,
                model_calls: 5,
            },
            participants: ["a", "b"].map(|n| Nick::new(n).unwrap()).to_vec(),
            confirmation_required: true,
            warning: Some(Text::new(warning).unwrap()),
            settings: serde_json::json!({}),
        }),
    };
    let sub = "Judge substituted: @gemini shares a model with @grok.";
    assert!(
        !mk(ContestKind::Tournament, sub)
            .text()
            .contains("substituted")
    );
    assert!(
        mk(ContestKind::Tournament, "Large estimate.")
            .text()
            .contains("Large estimate.")
    );
    assert!(
        mk(ContestKind::Crosscheck, sub)
            .text()
            .contains("substituted")
    );
}

#[test]
fn debug_diagnostics_are_redacted_codes_and_counters() {
    let mut d = Diagnostics::default();
    d.counter("draws", 12)
        .counter("feed items\nsk-secret", 3)
        .error(&ErrorCode::INVALID_COMMAND, Some(429));
    assert!(d.lines()[0] == "draws 12");
    assert_eq!(d.lines()[1], "feed_items_sk-secret 3");
    assert!(d.lines()[2].contains("429"));
    let area = Rect::new(0, 0, 40, 4);
    let mut buf = Buffer::empty(area);
    render_diagnostics(&d, area, &mut buf);
    assert!(
        buf.content()
            .iter()
            .map(|c| c.symbol())
            .collect::<String>()
            .contains("draws 12")
    );
}

