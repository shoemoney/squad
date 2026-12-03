use squad_core::{
    prompts::PromptPack,
    router::{bounds, negotiate, survey},
};
use squad_protocol::*;
use std::collections::BTreeMap;
fn catalog() -> (rusqlite::Connection, BTreeMap<String, ExecutorBinding>) {
    let db = rusqlite::Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE TABLE catalog(slug TEXT,context_length INTEGER,pricing_json TEXT,supported_params_json TEXT,max_output INTEGER);INSERT INTO catalog VALUES('fixture/model',1000000,'{\"prompt\":\"0\",\"completion\":\"0\"}','[]',16384)").unwrap();
    let models = ["a", "b", "c", "d", "judge"]
        .into_iter()
        .map(|n| {
            (
                n.to_owned(),
                ExecutorBinding {
                    model: Text::new("fixture/model").unwrap(),
                    effort: ReasoningEffort::Low,
                },
            )
        })
        .collect();
    (db, models)
}
#[test]
fn enormous_survey_history_bounds_refuse_context_without_wrapping() {
    let pack = PromptPack::embedded().unwrap();
    let setup = SurveySetup {
        contest_id: ContestId::new(),
        question_message_id: MessageId::new(),
        question: Text::new("Question").unwrap(),
        participants: vec!["a".parse().unwrap()],
        answers: vec![],
        collect: true,
    };
    let (db, models) = catalog();
    for history in [0, u64::MAX - 1, u64::MAX] {
        let steps = survey::steps(
            &pack,
            &setup,
            &BTreeMap::from([("a".into(), history)]),
            (300, 600),
        )
        .unwrap();
        let reply = steps.iter().find(|s| s.kind == WorkKind::Reply).unwrap();
        let price = bounds::price(&db, &models, &steps);
        if history == 0 {
            assert!(price.is_ok());
        } else {
            assert_eq!(reply.data, u64::MAX);
            let error = price.expect_err("unrepresentable history must be refused");
            assert!(
                matches!(error,squad_store::StoreError::Refusal(ref e) if e.code==ErrorCode::CONTEXT_TOO_LARGE),
                "{error}"
            );
            assert!(!error.to_string().is_empty());
        }
    }
}
#[test]
fn overflowing_negotiation_call_products_reach_a_typed_refusal() {
    let participants = ["a", "b", "c", "d"].map(|n| n.parse().unwrap());
    let steps = negotiate::steps(
        &participants,
        "our side",
        "counterpart",
        &[100; 6],
        300,
        u32::MAX,
    );
    assert!(steps.iter().any(|s| s.calls == u32::MAX));
    let (db, models) = catalog();
    let error =
        bounds::price(&db, &models, &steps).expect_err("enormous call plan must be refused");
    assert!(!error.to_string().is_empty());
}

#[test]
fn tournament_prompt_word_budgets_preserve_the_full_configured_range() {
    let pack = PromptPack::embedded().unwrap();
    let state = TournamentState {
        contest_id: ContestId::new(),
        state: TournamentStatus::Preflight,
        state_version: 1,
        round: 1,
        replay: 0,
        survivors: ["a", "b", "c"].map(|nick| nick.parse().unwrap()).to_vec(),
        eliminated: vec![],
        terminal_reason: None,
    };
    for words in [1, u32::from(u16::MAX), u32::from(u16::MAX) + 1, u32::MAX] {
        let values = pack.tournament_entry_values(&state, words);
        assert_eq!(
            values
                .get("room_word_limit")
                .and_then(serde_json::Value::as_u64),
            Some(u64::from(words))
        );
    }
}
