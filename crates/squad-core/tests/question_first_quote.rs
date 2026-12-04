#[path = "support/m6_room.rs"]
mod support;
use squad_protocol::*;
use support::{fake_openrouter::streaming, *};
use wiremock::{Mock, matchers::{method, path}};

async fn fixture(free: bool) -> Fixture {
    let mut f = Fixture::with_roster(3).await;
    f.config.budget.debate_confirm_usd = 0.;
    f.config.budget.daily_max_usd = if free { 0. } else { 10_000. };
    let models = f.config.agents.iter().map(|a| a.model.clone())
        .chain(std::iter::once(f.config.judge.model.clone()))
        .enumerate().map(|(i, id)| {
            let rate = if free { 0. } else { (i + 1) as f64 * 0.000001 };
            serde_json::json!({"id":id,"context_length":1000000,"top_provider":{"max_completion_tokens":65536},"supported_parameters":["reasoning","response_format","structured_outputs"],"pricing":{"prompt":rate.to_string(),"completion":(rate*2.).to_string()}})
        }).collect::<Vec<_>>();
    f.fake.server.reset().await;
    f.fake.catalog(serde_json::json!({"data":models})).await;
    Mock::given(method("POST")).and(path("/api/v1/chat/completions"))
        .respond_with(streaming("A bounded collected solution.", "stop"))
        .mount(&f.fake.server).await;
    f
}
fn pending(result: RequestResult) -> ContestPreflight {
    match result {
        RequestResult::PendingConfirmation { preflight: PendingPreflight::Contest(p), .. } => p,
        other => panic!("whole-job quote must precede collection: {other:?}"),
    }
}
async fn confirm(room: &squad_core::room::RoomHandle, p: &ContestPreflight) {
    let result = room.submit(Request::ContestConfirm {request_id: EventId::new(), contest_id:p.contest_id,plan_id:p.plan_id}).await;
    assert!(matches!(result,RequestResult::Accepted {..}),"{result:?}");
}

#[tokio::test]
async fn paid_question_first_forms_no_provider_work_until_whole_job_quote_is_accepted() {
    for mode in ["debate", "grill"] {
        let f = fixture(false).await;
        let room = f.open(OpenMode::Interactive).await;
        let quote = pending(room.submit(f.request(&format!("@all ${mode} ${}=1 Compare designs", if mode=="grill" {"GRILL_ROUNDS"} else {"ROUNDS"}))).await);
        assert!(quote.confirmation_required && quote.estimate.reserved_usd > 0.);
        assert_eq!(f.scalar("SELECT COUNT(*) FROM work"),0,"no provider request may be formed before acceptance");
        assert_eq!(f.scalar("SELECT COUNT(*) FROM attempts"),0);
        assert!(f.fake.captured_bodies().await.is_empty());
        assert_eq!(room.state().await.pending_preflights.len(),1);
        confirm(&room,&quote).await;
        f.wait(|| f.scalar("SELECT COUNT(*) FROM events WHERE kind='contest.pick_requested'")==1).await;
        assert_eq!(f.fake.captured_bodies().await.len(),3);
        room.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn whole_job_worst_case_covers_ordinary_collection_plus_selected_native_contest() {
    for mode in ["debate", "grill"] {
        let f = fixture(false).await;
        let room = f.open(OpenMode::Interactive).await;
        let Request::UserMessage {input,parsed,..} = f.request("@all Compare designs") else {unreachable!()};
        room.submit(Request::QuestionStart {input,parsed,preconfirmed:false}).await;
        let ordinary: f64 = f.db().query_row("SELECT worst_case_usd FROM room_questions",[],|r|r.get(0)).unwrap();
        assert!(ordinary>0.);
        let quote = pending(room.submit(f.request(&format!("@all ${mode} ${}=1 Compare designs", if mode=="grill" {"GRILL_ROUNDS"} else {"ROUNDS"}))).await);
        confirm(&room,&quote).await;
        f.wait(|| f.scalar("SELECT COUNT(*) FROM events WHERE kind='contest.pick_requested'")==1).await;
        let pick = room.events_after(None,1000).await.unwrap().into_iter().find_map(|e|match e.content {EnvelopePayload::ContestPickRequested(p)=>Some(p),_=>None}).unwrap();
        // Include the dearest candidates rather than assuming the first pair/leader.
        let names = if mode=="debate" {vec!["member1","member2"]} else {vec!["member2"]};
        let result = room.submit(Request::ContestPick {request_id:EventId::new(),contest_id:pick.contest_id,nicks:names.into_iter().map(|n|n.parse().unwrap()).collect()}).await;
        let contest = if mode=="grill" {pending(result).estimate} else {
            f.wait(||f.scalar("SELECT COUNT(*) FROM events WHERE kind='debate.preflight'")==1).await;
            room.events_after(None,1000).await.unwrap().into_iter().find_map(|e|match e.content {EnvelopePayload::DebatePreflight(p)=>Some(p.estimate),_=>None}).unwrap()
        };
        assert!(quote.estimate.reserved_usd + 1e-9 >= ordinary + contest.reserved_usd,
            "{mode}: whole {} < collection {ordinary} + contest {}",quote.estimate.reserved_usd,contest.reserved_usd);
        assert_eq!(f.fake.captured_bodies().await.len(),3,"later selected-participant review remains before contest calls");
        room.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn free_question_first_runs_without_confirmation_even_at_zero_daily_limit() {
    for mode in ["debate","grill"] {
        let f=fixture(true).await;
        let room=f.open(OpenMode::Interactive).await;
        let result=room.submit(f.request(&format!("@all ${mode} Compare designs"))).await;
        assert!(matches!(result,RequestResult::Accepted {..}),"{result:?}");
        f.wait(||f.scalar("SELECT COUNT(*) FROM events WHERE kind='contest.pick_requested'")==1).await;
        assert_eq!(f.fake.captured_bodies().await.len(),3);
        assert!(room.state().await.pending_preflights.is_empty());
        room.shutdown().await.unwrap();
    }
}
