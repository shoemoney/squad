#[path = "support/committed_progress.rs"]
mod committed_progress;
#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;
#[path = "support/prd_all_quota.rs"]
mod prd_all_quota;
#[path = "support/prd_chain_limits.rs"]
mod prd_chain_limits;
#[path = "support/prd_rejection_disclosure.rs"]
mod prd_rejection_disclosure;
#[path = "support/prd_retained_quota.rs"]
mod prd_retained_quota;
#[path = "support/prd_unknown_result.rs"]
mod prd_unknown_result;
use fake_openrouter::*;
use squad_agents::openrouter::OpenRouterClient;
use squad_core::room::RoomHandle;
// Preserve the mode-recovery harness's local test-attribute shim in nested fixtures.
use squad_protocol::*;
use std::{collections::BTreeMap, time::Duration};
use tokio as quota_test_runtime;
use tokio::test as prd_async_test;
use wiremock::{
    Mock, Request as HttpRequest, Respond, ResponseTemplate,
    matchers::{method, path},
};

struct Fixture {
    _dir: tempfile::TempDir,
    config: SquadConfig,
    fake: FakeOpenRouter,
}
impl Fixture {
    async fn new() -> Self {
        Self::with_answers(Answers).await
    }
    async fn with_answers(answers: impl Respond + 'static) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let options = config::LoadOptions {
            env_file: None,
            data_dir: Some(dir.path().join("data")),
            working_dir: dir.path().into(),
            config_dir: None,
            default_data_dir: dir.path().join("data"),
        };
        let mut config = SquadConfig::load_with_env(
            &options,
            &BTreeMap::from([("OPENROUTER_API_KEY".into(), "fake-key".into())]),
        )
        .unwrap();
        config.agents = (0..6)
            .map(|i| config::AgentConfig {
                nick: nick(&format!("member{i}")),
                model: format!("fixture/member{i}"),
                persona: format!("PERSONA_{i}"),
                reasoning_effort: None,
            })
            .collect();
        config.judge.model = "fixture/judge".into();
        config.budget.daily_max_usd = 200.;
        config.budget.debate_confirm_usd = 100.;
        let fake = FakeOpenRouter::start().await;
        let models=config.agents.iter().map(|a|a.model.clone()).chain(std::iter::once(config.judge.model.clone())).map(|id|serde_json::json!({"id":id,"context_length":1000000,"top_provider":{"max_completion_tokens":65536},"supported_parameters":["reasoning","response_format","structured_outputs"],"pricing":{"prompt":"0.000001","completion":"0.000002"}})).collect::<Vec<_>>();
        fake.catalog(serde_json::json!({"data":models})).await;
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .respond_with(answers)
            .mount(&fake.server)
            .await;
        Self {
            _dir: dir,
            config,
            fake,
        }
    }
    async fn open(&self, mode: OpenMode) -> RoomHandle {
        RoomHandle::open_with_client(
            self.config.clone(),
            "main",
            mode,
            OpenRouterClient::new(&self.fake.base_url(), "fake-key").unwrap(),
        )
        .await
        .unwrap()
    }
    fn db(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.config.data_dir.join("squad.db")).unwrap()
    }
    fn assert_ledger(&self) {
        let mut db = self.db();
        let tx = db.transaction().unwrap();
        let (spent,reserved,unknown):(i64,i64,i64)=tx.query_row("SELECT COALESCE(SUM(spent_micros),0),COALESCE(SUM(reserved_micros),0),COALESCE(SUM(unknown_calls),0) FROM spend_daily",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).unwrap();
        let settled: i64 = tx
            .query_row(
                "SELECT COALESCE(SUM(settled_cost_micros),0) FROM attempts",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let held: i64 = tx
            .query_row(
                "SELECT COALESCE(SUM(amount_micros),0) FROM reservations",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let pending: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM attempts WHERE unresolved=1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!((spent, reserved, unknown), (settled, held, pending));
        assert!(spent >= 0 && reserved >= 0);
    }
    async fn wait(&self, check: impl Fn() -> bool) {
        let db = self.db();
        committed_progress::wait(
            &db,
            Duration::from_secs(90),
            "bass_ackwards_prd_workflows.rs::wait committed progress",
            check,
            || self.assert_ledger(),
            Duration::from_millis(20),
        )
        .await
        .unwrap_or_else(|timeout| {
            let db = self.db();
            let mut q = db
                .prepare("SELECT kind,status,attempt,error_json FROM work")
                .unwrap();
            let rows = q
                .query_map([], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, Option<String>>(3)?,
                    ))
                })
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            panic!("{timeout}; last observed work: {rows:?}")
        });
    }
}
fn nick(s: &str) -> MemberNick {
    s.parse().unwrap()
}
fn request(config: &SquadConfig, text: &str) -> squad_protocol::Request {
    let ctx = parser::ParseContext {
        roster: config.agents.iter().map(|a| a.nick.clone()).collect(),
        ..Default::default()
    };
    let meta = parser::SubmissionMeta::default();
    squad_protocol::Request::from_parsed(
        EventId::new(),
        parse(text, &meta, &ctx).unwrap(),
        &meta,
        false,
    )
    .unwrap()
}

#[path = "../../squad-protocol/tests/bass_ackwards_prd.rs"]
mod fixtures;
use serde_json::{Value, json};
#[derive(Clone)]
struct Answers;
fn extract_data(text: &str) -> Value {
    let (_, tail) = text.split_once("Authorized input: ").expect("input");
    let mut stream = serde_json::Deserializer::from_str(tail).into_iter::<Value>();
    stream.next().unwrap().unwrap()
}
impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: Value = serde_json::from_slice(&r.body).unwrap();
        let text = body["messages"][1]["content"].as_str().unwrap();
        let d = extract_data(text);
        let schema = &body["response_format"]["json_schema"]["schema"]["properties"];
        let mut output = if schema.get("items").is_some() {
            json!({"items":[{"localId":"a","test":"Public page is reachable","verifiedBy":"HTTP request"},{"localId":"b","test":"Outage alerts reach operators","verifiedBy":"Simulated outage"},{"localId":"c","test":"History persists after restart","verifiedBy":"Restart test"}]})
        } else if schema.get("groups").is_some() {
            let mut groups = vec![];
            for local in ["a", "b", "c"] {
                let items = d["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|i| i["ref"].as_str().unwrap().ends_with(&format!(":{local}")))
                    .collect::<Vec<_>>();
                groups.push(json!({"text":items[0]["test"],"sourceRefs":items.iter().map(|i|i["ref"].clone()).collect::<Vec<_>>()}));
            }
            json!({"groups":groups})
        } else if schema.get("nodes").is_some() {
            fixtures::tree()
        } else if schema.get("milestones").is_some() {
            fixtures::document()
        } else if schema.get("comments").is_some() {
            json!({"build":if d["lens"]=="READBACK"{json!("Build the status page and alerts.")}else{Value::Null},"comments":[{"localId":"c","quote":"Deploy the public status page","comment":"Clarify verification","proposed":null},{"localId":"bad","quote":"This quote does not exist anywhere","comment":"Dropped","proposed":null}]})
        } else if schema.get("additions").is_some() {
            json!({"additions":[{"localId":"a","text":"Add operations guide","under":d["keys"]["milestones"][0]["key"],"dependsOn":[],"serves":["D1"],"ownerRole":"Operator","risk":"Missing documentation","why":"Make operations repeatable"}]})
        } else if schema.get("applied").is_some() {
            json!({"applied":d["notes"].as_array().unwrap().iter().map(|n|json!({"note":n["ref"],"appliedTo":[],"conflict":"This fixture records a conflict"})).collect::<Vec<_>>(),"edits":[]})
        } else {
            json!({"decisions":d["sourceIds"].as_array().unwrap().iter().map(|id|json!({"ref":id,"verdict":"reject","reason":"Already covered","appliedTo":[],"removes":[]})).collect::<Vec<_>>(),"edits":[]})
        };
        let scenario = d["endResult"].as_str().unwrap_or("");
        if scenario.contains("CAPTURED_C_MERGE") && schema.get("milestones").is_some() {
            let cases: Vec<Value> =
                serde_json::from_str(include_str!("fixtures/prd-demo-c/merge-replies.json"))
                    .unwrap();
            let index = match body["model"].as_str().unwrap() {
                "fixture/judge" => 0,
                "fixture/member0" => 1,
                "fixture/member1" => 2,
                _ => 3,
            };
            let case = &cases[index];
            return streaming(
                case["reply"].as_str().unwrap(),
                if case["finishReason"] == "length" {
                    "length"
                } else {
                    "stop"
                },
            );
        }

        if scenario.contains("ACCEPT_PATCH") && schema.get("decisions").is_some() {
            let refs = d["sourceIds"].as_array().unwrap();
            if d.get("comments").is_some() {
                let key = &d["document"]["milestones"][0]["phases"][0]["lineItems"][0]["key"];
                output["decisions"][0] = json!({"ref":refs[0],"verdict":"accept","reason":"Clarify verification","appliedTo":[key],"removes":[]});
                output["edits"] = json!([{"op":"setText","key":key,"field":"risk","value":"Tested sparse revision"}]);
            } else {
                let mut line = d["document"]["milestones"][0]["phases"][0]["lineItems"][0].clone();
                line["key"] = Value::Null;
                line["localId"] = json!("operations-guide");
                line["text"] = json!("Publish operations guide");
                line["sources"] = json!([refs[0]]);
                output["decisions"][0] = json!({"ref":refs[0],"verdict":"accept","reason":"Document operations","appliedTo":["operations-guide"],"removes":[]});
                output["edits"] = json!([{"op":"addLine","phaseKey":d["document"]["milestones"][0]["phases"][0]["key"],"line":line}]);
            }
        }
        if scenario.contains("BROKEN_DONE") && schema.get("items").is_some() {
            output = json!({"items":[]});
        }
        if (scenario.contains("BROKEN_REVISE") || scenario.contains("TRUNCATED_REVISE"))
            && schema.get("decisions").is_some()
            && d.get("comments").is_some()
        {
            output["edits"] = json!([{"op":"setText","key":d["document"]["milestones"][0]["phases"][0]["lineItems"][0]["key"],"field":"text","value":"Unauthorized edit"}]);
        }
        if scenario.contains("EMPTY_ROUNDS") {
            if schema.get("comments").is_some() {
                output["comments"] = json!([]);
            }
            if schema.get("additions").is_some() {
                output["additions"] = json!([]);
            }
        }
        if scenario.contains("BROKEN_FINALIZE")
            && schema.get("decisions").is_some()
            && d.get("additions").is_some()
        {
            output["edits"] = json!([{"op":"setText","key":d["document"]["milestones"][0]["phases"][0]["lineItems"][0]["key"],"field":"text","value":"Unauthorized edit"}]);
        }
        let truncated = scenario.contains("TRUNCATED_REVISE")
            && schema.get("decisions").is_some()
            && d.get("comments").is_some();
        let mut content = output.to_string();
        if truncated {
            // Complete edits followed by a missing closing array/object: apply none.
            content.truncate(content.len() - 2);
        }
        // Streaming framing is covered by the transport suite; one chunk keeps
        // this suite focused on durable workflow transitions.
        raw_sse(format!(
            "{}{}data: [DONE]\r\n\r\n",
            event(
                json!({"id":GENERATION,"model":MODEL,"choices":[{"index":0,"delta":{"content":content},"finish_reason":if truncated {"length"} else {"stop"}}]})
            ),
            event(
                json!({"choices":[],"usage":if scenario.contains("NO_COST_RECEIPT") {json!({"prompt_tokens":11,"completion_tokens":17,"total_tokens":28})} else if scenario.contains("BOUNDED_FINALIZATION_FREE") { json!({"prompt_tokens":11,"completion_tokens":17,"total_tokens":28,"cost":0.0}) } else { usage() }})
            )
        ))
    }
}
#[tokio::test]
async fn default_six_members_save_one_file_blind_and_restart_without_calls() {
    let f = Fixture::new().await;
    let room = f.open(OpenMode::Interactive).await;
    let result = room
        .submit(request(
            &f.config,
            "@all $bass_ackwards_prd a self-hosted status page for a small SaaS, live with alerts",
        ))
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    f.wait(|| {
        f.db()
            .query_row("SELECT COUNT(*) FROM contests WHERE active=0", [], |r| {
                r.get::<_, i64>(0)
            })
            .unwrap()
            == 1
    })
    .await;
    let state: String = f
        .db()
        .query_row("SELECT state_json FROM contests", [], |r| r.get(0))
        .unwrap();
    let state: BassAckwardsPrdState = serde_json::from_str(&state).unwrap();
    assert_eq!(state.state, BassAckwardsPrdStatus::Complete, "{state:?}");
    assert_eq!(
        state.terminal_reason.unwrap().as_str(),
        "saved_with_findings"
    );
    let raw: String = f
        .db()
        .query_row(
            "SELECT body FROM bass_ackwards_prd_records WHERE record_key='saved'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let saved: squad_protocol::bass_ackwards_prd::BassAckwardsPrdSaved =
        serde_json::from_str(&raw).unwrap();
    let bytes = std::fs::read(&saved.path).unwrap();
    assert_eq!(bytes.len() as u64, saved.bytes);
    assert!(
        String::from_utf8(bytes)
            .unwrap()
            .contains("## Dependency order")
    );
    let bodies = f.fake.captured_bodies().await;
    assert_eq!(bodies.len(), 28);
    for b in &bodies {
        let text = b["messages"].to_string();
        for a in &f.config.agents {
            assert!(!text.contains(&a.nick.to_string()));
            assert!(!text.contains(&a.model));
            assert!(!text.contains(&a.persona));
        }
        let d = extract_data(b["messages"][1]["content"].as_str().unwrap());
        if d.get("lens").is_some() {
            let lens = d["lens"].as_str().unwrap();
            assert!(["GAPS", "ATTACK", "READBACK"].contains(&lens));
            assert!(d.get("trees").is_none());
        }
        if d.get("comments").is_some() {
            assert!(
                d["comments"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|c| c["localId"].is_null())
            );
            assert!(!d.to_string().contains("This quote does not exist anywhere"));
        }
    }
    let exported = room
        .export(ExportScope::BassAckwardsPrd, Some(state.contest_id))
        .await
        .unwrap();
    assert!(exported.contains("PRD saved to"));
    assert!(exported.contains("This quote does not exist anywhere"));
    room.shutdown().await.unwrap();
    let room = f.open(OpenMode::Interactive).await;
    assert_eq!(f.fake.captured_bodies().await.len(), 28);
    f.assert_ledger();
    room.shutdown().await.unwrap();
}

use squad_core::router::Router;
use std::sync::{Arc, Mutex};
struct Submit {
    router: Arc<Mutex<Router>>,
    owner: ExecutorKey,
}
impl ExecutorSubmit for Submit {
    fn submit(&self, r: ExecutorRequest) -> SubmitFuture<'_> {
        Box::pin(async move {
            self.router
                .lock()
                .unwrap()
                .process(
                    Request::Internal(InternalRequest::Executor(r)),
                    Some(self.owner.clone()),
                )
                .expect("executor commit")
                .result
        })
    }
}
struct NoRender;
impl PromptRenderer for NoRender {
    fn render(&self, _: &PromptRef, _: &BTreeMap<String, String>) -> Result<String, ReaderError> {
        panic!("mode uses its frozen step prompt")
    }
}
struct Harness {
    router: Arc<Mutex<Router>>,
    store: squad_store::Store,
    config: SquadConfig,
    client: OpenRouterClient,
}
impl Harness {
    fn new(f: &Fixture) -> Self {
        std::fs::create_dir_all(&f.config.data_dir).unwrap();
        let store = squad_store::Store::open(f.config.data_dir.join("squad.db")).unwrap();
        let models = f
            .config
            .agents
            .iter()
            .map(|a| a.model.clone())
            .chain(std::iter::once(f.config.judge.model.clone()))
            .collect::<Vec<_>>();
        store.call(move|db|{for model in models{db.execute("INSERT OR IGNORE INTO catalog VALUES(?,1000000,65536,'{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}','[\"response_format\",\"structured_outputs\"]','2026-11-26T00:00:00Z')",[model])?;}Ok(())}).unwrap();
        let bindings = f
            .config
            .agents
            .iter()
            .map(|a| {
                (
                    a.nick.to_string(),
                    ExecutorBinding {
                        model: a.model.parse().unwrap(),
                        effort: ReasoningEffort::Low,
                    },
                )
            })
            .chain(std::iter::once((
                "judge".into(),
                ExecutorBinding {
                    model: f.config.judge.model.parse().unwrap(),
                    effort: ReasoningEffort::Low,
                },
            )))
            .collect();
        let mut router = Router::new(
            store.clone(),
            f.config.agents.iter().map(|a| a.nick.clone()).collect(),
            bindings,
            200000000,
        )
        .unwrap()
        .with_confirmation_threshold(f.config.budget.debate_confirm_usd)
        .unwrap();
        router.engine_config = Some(f.config.clone());
        router.engine_scope = Some(Default::default());
        Self {
            router: Arc::new(Mutex::new(router)),
            store,
            config: f.config.clone(),
            client: OpenRouterClient::new(&f.fake.base_url(), "fake-key").unwrap(),
        }
    }
    fn send(&self, text: &str) -> RequestResult {
        // Exercise owned admission while the public switch remains off until
        // the shared judge-dispatch prerequisite has been integrated.
        if let Some(end) = text.strip_prefix("@all $bass_ackwards_prd ") {
            let config = self.config.clone();
            let raw = text.to_owned();
            let end = end.to_owned();
            let id = EventId::new();
            return self
                .store
                .commit(
                    id,
                    "fixture-admission".into(),
                    id.to_string(),
                    move |tx, g| {
                        let participants = config
                            .agents
                            .iter()
                            .map(|a| a.nick.clone())
                            .collect::<Vec<_>>();
                        let bindings = config
                            .agents
                            .iter()
                            .map(|a| {
                                (
                                    a.nick.to_string(),
                                    ExecutorBinding {
                                        model: a.model.parse().unwrap(),
                                        effort: ReasoningEffort::Low,
                                    },
                                )
                            })
                            .chain(std::iter::once((
                                "judge".into(),
                                ExecutorBinding {
                                    model: config.judge.model.parse().unwrap(),
                                    effort: ReasoningEffort::Low,
                                },
                            )))
                            .collect();
                        let input = UserMessageInput {
                            tournament_entry_tokens: None,
                            message_id: MessageId::from_event(id),
                            text: raw.parse().unwrap(),
                            quote: None,
                            reply_to: None,
                        };
                        let parsed = ParsedInput::BassAckwardsPrd {
                            input: parser::ConversationalInput {
                                raw,
                                quote: vec![],
                                variable_updates: vec![],
                            },
                            participants,
                            end_result: end,
                            today: None,
                        };
                        squad_core::router::bass_ackwards_prd::prepare(
                            tx,
                            g,
                            id,
                            &input,
                            &parsed,
                            &squad_core::router::NewModeAdmission {
                                bindings: &bindings,
                                config: Some(&config),
                                daily_max: 200000000,
                                confirmation_threshold: 100.,
                                preconfirmed: true,
                            },
                        )
                    },
                )
                .unwrap()
                .result;
        }
        let mut router = self.router.lock().unwrap();
        let ctx = router.parse_context().unwrap();
        let meta = Default::default();
        let parsed = parse(text, &meta, &ctx).unwrap();
        router
            .process(
                Request::from_parsed_with_context(EventId::new(), parsed, &meta, &ctx, true)
                    .unwrap(),
                None,
            )
            .unwrap()
            .result
    }
    async fn pump(&self) {
        self.pump_until(None).await;
    }
    async fn pump_until(&self, stop: Option<BassAckwardsPrdStatus>) {
        for _ in 0..64 {
            let state = self.state();
            if stop == Some(state.state) {
                return;
            }
            if state.state.is_terminal() || state.state == BassAckwardsPrdStatus::AwaitingHuman {
                return;
            }
            if state.state == BassAckwardsPrdStatus::Saving {
                squad_core::runtime::bass_ackwards_prd::save_file(
                    &mut self.router.lock().unwrap(),
                    state.contest_id,
                )
                .unwrap();
            } else {
                let id = EventId::new();
                self.store
                    .commit(id, "fixture-engine".into(), id.to_string(), move |tx, g| {
                        squad_core::router::bass_ackwards_prd::drive_move(tx, g, id, state)
                    })
                    .unwrap();
            }
            if stop == Some(self.state().state) {
                return;
            }
            let ids=self.store.call(|db|{let mut q=db.prepare("SELECT work_id FROM work WHERE status='queued' AND runnable=1 ORDER BY rowid")?;Ok(q.query_map([],|r|r.get::<_,String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?)}).unwrap();
            if ids.is_empty() {
                continue;
            }
            for raw in ids {
                self.execute_work(raw.parse().unwrap()).await;
            }
        }
        panic!("script did not settle");
    }
    async fn execute_work(&self, wid: WorkId) {
        self.execute_work_result(wid).await.unwrap();
    }
    async fn execute_work_result(
        &self,
        wid: WorkId,
    ) -> Result<(), squad_agents::agents::ExecutionError> {
        let (w, _) = self
            .store
            .call(move |db| Ok(squad_store::work::template(db, wid)?.unwrap()))
            .unwrap();
        let owner = match &w.target {
            Target::Member(n) => ExecutorKey::Member(n.clone()),
            Target::Judge => ExecutorKey::Case(w.case_id.unwrap()),
        };
        let result = self
            .router
            .lock()
            .unwrap()
            .process(
                Request::Internal(InternalRequest::Executor(ExecutorRequest::Claim {
                    work_id: wid,
                })),
                Some(owner.clone()),
            )
            .unwrap()
            .result;
        let RequestResult::Internal(InternalResult::Claimed(grant)) = result else {
            panic!("{result:?}")
        };
        let readers = Arc::new(squad_store::readers::ScopedReaders::new(
            self.store.clone(),
            owner.clone(),
            grant.epoch,
        ));
        let (_, mailbox) = tokio::sync::mpsc::channel(1);
        let context = AgentContext {
            executor: owner.clone(),
            mailbox,
            history: readers.clone(),
            work: readers,
            submit: Arc::new(Submit {
                router: self.router.clone(),
                owner,
            }),
            render: Arc::new(NoRender),
            cancel: tokio_util::sync::CancellationToken::new(),
        };
        let grant =
            squad_agents::worker::start_attempt_sized(&context, &grant, grant.work.attempt, None)
                .await
                .unwrap();
        let pack = squad_core::prompts::PromptPack::embedded().unwrap();
        squad_core::runtime::bass_ackwards_prd::execute(
            &context,
            &grant,
            &self.client,
            &pack,
            &self.config,
            tokio_util::sync::CancellationToken::new(),
        )
        .await
    }
    fn advance_once(&self) {
        let state = self.state();
        let id = EventId::new();
        self.store
            .commit(id, "fixture-step".into(), id.to_string(), move |tx, g| {
                squad_core::router::bass_ackwards_prd::drive_move(tx, g, id, state)
            })
            .unwrap();
    }
    fn assigned_work(&self) -> BTreeMap<String, WorkId> {
        let step = self.state().step_id.unwrap();
        self.store
            .call(move |db| {
                let mut q = db.prepare(
                    "SELECT target,work_id FROM contest_assignments WHERE step_id=? ORDER BY rowid",
                )?;
                Ok(q.query_map([step.to_string()], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?.parse().unwrap(),
                    ))
                })?
                .collect::<rusqlite::Result<_>>()?)
            })
            .unwrap()
    }
    fn state(&self) -> BassAckwardsPrdState {
        self.store
            .call(|db| {
                let raw: String = db.query_row(
                    "SELECT state_json FROM contests ORDER BY rowid DESC LIMIT 1",
                    [],
                    |r| r.get(0),
                )?;
                Ok(serde_json::from_str(&raw)?)
            })
            .unwrap()
    }
}
#[tokio::test]
async fn owned_engine_and_handlers_complete_28_calls_and_persist_file() {
    let f = Fixture::new().await;
    let h = Harness::new(&f);
    assert!(matches!(
        h.send(
            "@all $bass_ackwards_prd a self-hosted status page for a small SaaS, live with alerts"
        ),
        RequestResult::Accepted { .. }
    ));
    let preflight: Value = h
        .store
        .call(|db| {
            let raw: String = db.query_row("SELECT plan_json FROM contests", [], |r| r.get(0))?;
            Ok(serde_json::from_str(&raw)?)
        })
        .unwrap();
    assert_eq!(preflight["settings"]["memberCalls"], 24);
    assert_eq!(preflight["settings"]["executorCalls"], 0);
    assert_eq!(preflight["settings"]["judgeCalls"], 4);
    h.pump().await;
    let s = h.state();
    assert_eq!(s.state, BassAckwardsPrdStatus::Complete, "{s:?}");
    assert_eq!(s.terminal_reason.unwrap().as_str(), "saved_with_findings");
    for body in f.fake.captured_bodies().await {
        let text = body["messages"].to_string();
        for a in &f.config.agents {
            assert!(!text.contains(&a.nick.to_string()));
            assert!(!text.contains(&a.model));
            assert!(!text.contains(&a.persona));
        }
        let user = body["messages"][1]["content"].as_str().unwrap();
        let data = extract_data(user);
        if let Some(lens) = data["lens"].as_str() {
            for other in ["GAPS", "ATTACK", "READBACK"] {
                assert_eq!(user.contains(other), other == lens);
            }
        }
        if data.get("comments").is_some() {
            assert!(
                !data
                    .to_string()
                    .contains("This quote does not exist anywhere")
            );
        }
    }
    assert_eq!(f.fake.captured_bodies().await.len(), 28);
    let saved = h
        .store
        .call(move |db| {
            squad_store::bass_ackwards_prd::get::<
                squad_protocol::bass_ackwards_prd::BassAckwardsPrdSaved,
            >(db, s.contest_id, "saved")
        })
        .unwrap();
    assert!(
        std::fs::read_to_string(saved.path)
            .unwrap()
            .contains("## Dependency order")
    );
    // Contribution labels come from a persisted seeded permutation, never roster
    // order: the stored label maps equal the digest order of the persisted seed.
    let contest = s.contest_id;
    let (seed, done, trees): (String, BTreeMap<String, String>, BTreeMap<String, String>) = h
        .store
        .call(move |db| {
            Ok((
                squad_store::bass_ackwards_prd::get(db, contest, "label_seed")?,
                squad_store::bass_ackwards_prd::get(db, contest, "done_authors")?,
                squad_store::bass_ackwards_prd::get(db, contest, "tree_authors")?,
            ))
        })
        .unwrap();
    let roster: Vec<String> = f.config.agents.iter().map(|a| a.nick.to_string()).collect();
    let mut differs = false;
    for (stage, authors) in [("DefiningDone", &done), ("BuildingTrees", &trees)] {
        let mut expected = roster.clone();
        expected.sort_by_cached_key(|n| {
            squad_store::commit::digest(&("prd.labels", &seed, stage, n.clone())).unwrap()
        });
        let mut by_label: Vec<_> = authors.iter().collect();
        by_label.sort_by_key(|(l, _)| l[1..].parse::<u32>().unwrap());
        let actual: Vec<String> = by_label.into_iter().map(|(_, n)| n.clone()).collect();
        assert_eq!(actual, expected, "{stage}");
        differs |= actual != roster;
    }
    assert!(differs, "labels must not follow roster order");
    f.assert_ledger();
}

#[tokio::test]
async fn optional_human_notes_resume_and_conflicts_are_saved() {
    let f = Fixture::new().await;
    let h = Harness::new(&f);
    h.send("/set PRD_HUMAN_REVIEW 1");
    h.send("@all $bass_ackwards_prd live page with alerts");
    h.pump().await;
    assert_eq!(h.state().state, BassAckwardsPrdStatus::AwaitingHuman);
    assert_eq!(f.fake.captured_bodies().await.len(), 28);
    h.send("/answer Include the operations team's deployment constraints");
    assert_eq!(h.state().state, BassAckwardsPrdStatus::AwaitingHuman);
    h.send("/continue");
    // Closing the human step is a versioned save: the first state event after the
    // completed answer is the one that clears the step, so the stored change is
    // never a silent state_json edit that no event or version accounts for.
    let (event, stored): (String, String) = h
        .store
        .call(|db| {
            Ok((
                db.query_row(
                    "SELECT payload FROM events WHERE kind='bass_ackwards_prd.state' AND seq > (SELECT MAX(seq) FROM events WHERE kind='contest.human_answered') ORDER BY seq LIMIT 1",
                    [],
                    |r| r.get(0),
                )?,
                db.query_row(
                    "SELECT state_json FROM contests ORDER BY rowid DESC LIMIT 1",
                    [],
                    |r| r.get(0),
                )?,
            ))
        })
        .unwrap();
    let (event, stored): (Value, Value) = (
        serde_json::from_str(&event).unwrap(),
        serde_json::from_str(&stored).unwrap(),
    );
    assert!(
        event["stepId"].is_null(),
        "step cleared by an event: {:?}",
        event["stepId"]
    );
    assert!(event["stateVersion"].as_u64() <= stored["stateVersion"].as_u64());
    let versions: Vec<i64> = h
        .store
        .call(|db| {
            let mut q = db.prepare("SELECT json_extract(payload,'$.stateVersion') FROM events WHERE kind='bass_ackwards_prd.state' AND seq > (SELECT MAX(seq) FROM events WHERE kind='contest.human_answered') ORDER BY seq")?;
            Ok(q.query_map([], |r| r.get::<_, i64>(0))?.collect::<Result<_, _>>()?)
        })
        .unwrap();
    // Closing the step emits its own consecutive version ahead of the events the
    // resumed drive saves (the old direct edit emitted nothing: [23, 24]).
    assert!(
        versions.len() >= 3 && versions.windows(2).all(|w| w[1] == w[0] + 1),
        "{versions:?}"
    );
    h.pump().await;
    assert_eq!(h.state().state, BassAckwardsPrdStatus::Complete);
    assert_eq!(f.fake.captured_bodies().await.len(), 29);
    f.assert_ledger();
}
#[tokio::test]
async fn invalid_member_output_repairs_once_then_fails_quorum_without_file() {
    let f = Fixture::new().await;
    let h = Harness::new(&f);
    h.send("@all $bass_ackwards_prd BROKEN_DONE status page");
    h.pump().await;
    let s = h.state();
    assert_eq!(s.state, BassAckwardsPrdStatus::Failed);
    assert_eq!(s.terminal_reason.unwrap().as_str(), "retained_step_failed");
    let bodies = f.fake.captured_bodies().await;
    assert_eq!(bodies.len(), 12);
    assert!(bodies.iter().any(|b| {
        b["messages"][1]["content"]
            .as_str()
            .unwrap()
            .contains("Repair your prior response")
    }));
    assert!(!f.config.data_dir.join("exports").exists());
    let (notices, before_next_timer): (i64, i64) = h.store.call(|db| {
        Ok((
            db.query_row("SELECT count(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='PRD_STEP_RETRY' AND json_extract(payload,'$.text') LIKE '%PRD done criteria: attempt 1 failed: /items: minItems%Repair attempt 2%'", [], |r|r.get(0))?,
            db.query_row("SELECT count(*) FROM events retry WHERE retry.kind='system.notice' AND json_extract(retry.payload,'$.code')='PRD_STEP_RETRY' AND EXISTS(SELECT 1 FROM events limits WHERE limits.seq>retry.seq AND limits.kind='system.notice' AND json_extract(limits.payload,'$.code')='PROVIDER_LIMITS' AND json_extract(limits.payload,'$.workId')=json_extract(retry.payload,'$.workId'))", [], |r|r.get(0))?,
        ))
    }).unwrap();
    let recorded: Vec<String> = h.store.call(|db| {
        let mut query = db.prepare("SELECT payload FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='PRD_STEP_RETRY'")?;
        Ok(query.query_map([],|row|row.get(0))?.collect::<rusqlite::Result<Vec<_>>>()?)
    }).unwrap();
    assert_eq!(
        notices, 6,
        "each member repair must name its rejected check, purpose and attempt: {recorded:?}"
    );
    assert_eq!(
        before_next_timer, 6,
        "the cause must be committed before the new provider timer"
    );
    f.assert_ledger();
}
#[tokio::test]
async fn revision_exhaustion_saves_last_good_version_and_keeps_failure() {
    for scenario in ["BROKEN_REVISE", "TRUNCATED_REVISE", "BROKEN_FINALIZE"] {
        let f = Fixture::new().await;
        let h = Harness::new(&f);
        h.send(&format!("@all $bass_ackwards_prd {scenario} status page"));
        h.pump().await;
        let s = h.state();
        assert_eq!(s.state, BassAckwardsPrdStatus::Failed);
        assert_eq!(s.terminal_reason.unwrap().as_str(), "judge_failed");
        let saved = h
            .store
            .call(move |db| {
                squad_store::bass_ackwards_prd::get::<
                    squad_protocol::bass_ackwards_prd::BassAckwardsPrdSaved,
                >(db, s.contest_id, "saved")
            })
            .unwrap();
        let text = std::fs::read_to_string(saved.path).unwrap();
        assert!(text.contains("Deploy the public status page"));
        assert!(!text.contains("Unauthorized edit"));
        assert!(text.contains("Incomplete PRD — not a final build specification"));
        if scenario == "BROKEN_FINALIZE" {
            assert!(text.contains("Final must-have additions were not decided or applied"));
        } else {
            assert!(text.contains("Review revisions were not applied"));
            assert!(text.contains("finalization were not completed"));
        }
        f.assert_ledger();
        let version = h
            .store
            .call(move |db| squad_store::bass_ackwards_prd::get::<u32>(db, s.contest_id, "version"))
            .unwrap();
        assert_eq!(version, if scenario == "BROKEN_FINALIZE" { 2 } else { 1 });
    }
}
#[tokio::test]
async fn empty_rounds_release_calls_and_save_failure_retains_report() {
    let f = Fixture::new().await;
    let h = Harness::new(&f);
    std::fs::write(f.config.data_dir.join("exports"), "blocks directory").unwrap();
    h.send("@all $bass_ackwards_prd EMPTY_ROUNDS status page");
    h.pump().await;
    let s = h.state();
    assert_eq!(s.state, BassAckwardsPrdStatus::Complete);
    assert_eq!(s.terminal_reason.unwrap().as_str(), "save_failed");
    assert_eq!(f.fake.captured_bodies().await.len(), 26);
    let report = h
        .store
        .call(move |db| {
            squad_store::bass_ackwards_prd::get::<
                squad_protocol::bass_ackwards_prd::BassAckwardsPrdReport,
            >(db, s.contest_id, "report")
        })
        .unwrap();
    assert!(report.save_error.is_some());
    assert!(report.markdown.contains("## Milestones"));
    f.assert_ledger();
}
#[tokio::test]
async fn stop_waiting_human_releases_claim_and_fences_future_work() {
    let f = Fixture::new().await;
    let h = Harness::new(&f);
    h.send("/set PRD_HUMAN_REVIEW 1");
    h.send("@all $bass_ackwards_prd EMPTY_ROUNDS status page");
    h.pump().await;
    assert_eq!(h.state().state, BassAckwardsPrdStatus::AwaitingHuman);
    h.send("/stop");
    assert_eq!(h.state().state, BassAckwardsPrdStatus::Stopped);
    h.pump().await;
    assert_eq!(f.fake.captured_bodies().await.len(), 26);
    f.assert_ledger();
}

#[tokio::test]
async fn every_stage_checkpoint_and_report_before_write_survive_reopen() {
    let f = Fixture::new().await;
    let mut h = Harness::new(&f);
    h.send("@all $bass_ackwards_prd status page with alerts");
    let mut frozen = None;
    for state in [
        BassAckwardsPrdStatus::DefiningDone,
        BassAckwardsPrdStatus::FreezingDone,
        BassAckwardsPrdStatus::BuildingTrees,
        BassAckwardsPrdStatus::Merging,
        BassAckwardsPrdStatus::Reviewing,
        BassAckwardsPrdStatus::Revising,
        BassAckwardsPrdStatus::MustHaves,
        BassAckwardsPrdStatus::Finalizing,
        BassAckwardsPrdStatus::Checking,
        BassAckwardsPrdStatus::Saving,
    ] {
        h.pump_until(Some(state)).await;
        assert_eq!(h.state().state, state);
        let contest = h.state().contest_id;
        let rotation = h
            .store
            .call(move |db| Ok(squad_store::bass_ackwards_prd::setup(db, contest)?.rotation))
            .unwrap();
        if let Some(prior) = &frozen {
            assert_eq!(prior, &rotation);
        } else {
            frozen = Some(rotation);
        }
        if state == BassAckwardsPrdStatus::Saving {
            assert!(!f.config.data_dir.join("exports").exists());
            let report = h
                .store
                .call(move |db| {
                    squad_store::bass_ackwards_prd::get::<
                        squad_protocol::bass_ackwards_prd::BassAckwardsPrdReport,
                    >(db, contest, "report")
                })
                .unwrap();
            assert!(report.markdown.contains("## Milestones"));
        }
        drop(h);
        h = Harness::new(&f);
        squad_core::router::recovery::recover_on_open_mode(
            &h.store,
            OpenMode::Interactive,
            chrono::Utc::now(),
        )
        .unwrap();
    }
    h.pump().await;
    assert_eq!(h.state().state, BassAckwardsPrdStatus::Complete);
    assert_eq!(f.fake.captured_bodies().await.len(), 28);
    f.assert_ledger();
}

#[tokio::test]
async fn accepted_sparse_revision_and_final_addition_are_saved() {
    let f = Fixture::new().await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(request(
        &f.config,
        "@all $bass_ackwards_prd ACCEPT_PATCH status page",
    ))
    .await;
    f.wait(|| {
        f.db()
            .query_row("SELECT COUNT(*) FROM contests WHERE active=0", [], |r| {
                r.get::<_, i64>(0)
            })
            .unwrap()
            == 1
    })
    .await;
    let db = f.db();
    let state: String = db
        .query_row("SELECT state_json FROM contests", [], |r| r.get(0))
        .unwrap();
    let state: BassAckwardsPrdState = serde_json::from_str(&state).unwrap();
    assert_eq!(state.state, BassAckwardsPrdStatus::Complete, "{state:?}");
    let version: String = db
        .query_row(
            "SELECT body FROM bass_ackwards_prd_records WHERE record_key='version'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(version, "3");
    let raw: String = db
        .query_row(
            "SELECT body FROM bass_ackwards_prd_records WHERE record_key='saved'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let saved: squad_protocol::bass_ackwards_prd::BassAckwardsPrdSaved =
        serde_json::from_str(&raw).unwrap();
    let text = std::fs::read_to_string(saved.path).unwrap();
    assert!(text.contains("Tested sparse revision"));
    assert!(text.contains("Publish operations guide"));
    f.assert_ledger();
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn rejected_five_member_prd_then_smaller_saved_prd_reopens_without_pending_preflight() {
    let f = Fixture::new().await;
    let mut h = Harness::new(&f);
    let config = h.config.clone();
    let id = EventId::new();
    let rejected = h
        .store
        .commit(
            id,
            "fixture-admission".into(),
            "neutral-budget-refusal".into(),
            move |tx, g| {
                let raw =
                    "@all $bass_ackwards_prd an offline queue with bounded admission".to_owned();
                let bindings = config
                    .agents
                    .iter()
                    .map(|a| {
                        (
                            a.nick.to_string(),
                            ExecutorBinding {
                                model: a.model.parse().unwrap(),
                                effort: ReasoningEffort::Low,
                            },
                        )
                    })
                    .chain(std::iter::once((
                        "judge".into(),
                        ExecutorBinding {
                            model: config.judge.model.parse().unwrap(),
                            effort: ReasoningEffort::Low,
                        },
                    )))
                    .collect();
                let input = UserMessageInput {
                    message_id: MessageId::from_event(id),
                    text: raw.clone().parse().unwrap(),
                    quote: None,
                    reply_to: None,
                    tournament_entry_tokens: None,
                };
                let parsed = ParsedInput::BassAckwardsPrd {
                    input: parser::ConversationalInput {
                        raw,
                        quote: vec![],
                        variable_updates: vec![],
                    },
                    participants: config
                        .agents
                        .iter()
                        .take(5)
                        .map(|a| a.nick.clone())
                        .collect(),
                    end_result: "an offline queue with bounded admission".into(),
                    today: None,
                };
                squad_core::router::bass_ackwards_prd::prepare(
                    tx,
                    g,
                    id,
                    &input,
                    &parsed,
                    &squad_core::router::NewModeAdmission {
                        bindings: &bindings,
                        config: Some(&config),
                        daily_max: 0,
                        confirmation_threshold: 0.,
                        preconfirmed: false,
                    },
                )
            },
        )
        .unwrap()
        .result;
    assert!(
        matches!(rejected,RequestResult::Rejected {error,..} if error.code==ErrorCode::DAILY_MAX_REACHED)
    );
    let refused = h.state().contest_id;
    h.config.agents.truncate(3);
    assert!(matches!(
        h.send("@all $bass_ackwards_prd an offline queue with bounded admission"),
        RequestResult::Accepted { .. }
    ));
    h.pump().await;
    let state = h.state();
    assert_eq!(state.state, BassAckwardsPrdStatus::Complete);
    assert_ne!(state.contest_id, refused);
    let saved = h
        .store
        .call(move |db| {
            squad_store::bass_ackwards_prd::get::<
                squad_protocol::bass_ackwards_prd::BassAckwardsPrdSaved,
            >(db, state.contest_id, "saved")
        })
        .unwrap();
    let document = std::fs::read_to_string(&saved.path).unwrap();
    assert!(document.contains("## Dependency order"));
    drop(h);
    let reopened = squad_store::Store::open(f.config.data_dir.join("squad.db")).unwrap();
    reopened.call(move|db| {
        let roster=f.config.agents.iter().map(|a|a.nick.clone()).collect::<Vec<_>>();
        let snapshot=squad_core::state::snapshot(db,&roster,&BTreeMap::new(),"2026-12-03",200_000_000)?;
        assert!(snapshot.pending_preflights.is_empty());
        assert!(snapshot.active_contest.is_none());
        assert_eq!(squad_store::bass_ackwards_prd::state(db,refused)?.state,BassAckwardsPrdStatus::Failed);
        let rejected:i64=db.query_row("SELECT COUNT(*) FROM events WHERE kind='contest.preflight.result' AND json_extract(payload,'$.contestId')=? AND json_extract(payload,'$.status')='rejected'",[refused.to_string()],|r|r.get(0))?;
        assert_eq!(rejected,1);
        Ok(())
    }).unwrap();
    assert_eq!(std::fs::read_to_string(saved.path).unwrap(), document);
}

#[tokio::test]
async fn cancelled_prd_admission_retires_execution_intent_but_restores_exact_input() {
    let mut fixture = Fixture::new().await;
    fixture.config.ping.enabled = false;
    fixture.config.budget.debate_confirm_usd = 0.;
    let room = fixture.open(OpenMode::Interactive).await;
    const COMMAND: &str = "@all $bass_ackwards_prd Preserve the exact original goal\n--\nKeep the existing service working";
    let admission = request(&fixture.config, COMMAND);
    let expected = match &admission {
        Request::UserMessage { input, .. } => input.clone(),
        other => panic!("unexpected admission: {other:?}"),
    };
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(plan),
        ..
    } = room.submit(admission).await
    else {
        panic!("paid PRD must await confirmation");
    };
    let cancelled = room
        .submit(Request::ContestCancel {
            request_id: EventId::new(),
            contest_id: plan.contest_id,
            plan_id: plan.plan_id,
        })
        .await;
    assert!(
        matches!(cancelled, RequestResult::Accepted { .. }),
        "{cancelled:?}"
    );
    let drafts = room.cancelled_admission_inputs().await.unwrap();
    assert_eq!(drafts.get(&plan.contest_id), Some(&expected));
    let (pending, expiry): (Option<String>, Option<String>) = fixture
        .db()
        .query_row(
            "SELECT pending_request_json,expires_at FROM contests WHERE contest_id=?",
            [plan.contest_id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert!(
        pending.is_none() && expiry.is_none(),
        "cancelled draft archive must not remain executable pending intent"
    );
    assert!(fixture.fake.captured_bodies().await.is_empty());
    fixture.assert_ledger();
    room.shutdown().await.unwrap();
}

#[test]
fn startup_repairs_historical_prd_admissions_without_dispatch_or_mutating_history() {
    let dir = tempfile::tempdir().unwrap();
    let store = squad_store::Store::open(dir.path().join("history.db")).unwrap();
    let cancelled = ContestId::new();
    let failed = ContestId::new();
    let complete = ContestId::new();
    let live = ContestId::new();
    let unrelated = ContestId::new();
    let unknown = ContestId::new();
    let input = UserMessageInput {
        message_id: MessageId::new(),
        text: Text::new("Exact historical goal\n--\nKeep every source byte").unwrap(),
        quote: None,
        reply_to: None,
        tournament_entry_tokens: None,
    };
    let expected = input.clone();
    store.call(move |db| {
        for (id, kind, state, reason, active) in [
            (cancelled,"bass_ackwards_prd","STOPPED",Some("cancelled"),false),
            (failed,"bass_ackwards_prd","FAILED",Some("budget_refused"),false),
            (complete,"bass_ackwards_prd","COMPLETE",Some("saved"),false),
            (live,"bass_ackwards_prd","PREFLIGHT",None,true),
            (unrelated,"debate","STOPPED",Some("cancelled"),false),
            (unknown,"bass_ackwards_prd","FUTURE_PRD_STATE",None,false),
        ] {
            let state = serde_json::json!({"contestId":id,"stateVersion":2,"state":state,"stepId":null,"round":0,"artifactEventIds":[],"terminalReason":reason});
            db.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active,pending_request_json,expires_at) VALUES(?,?,(SELECT epoch FROM room_meta),2,?,?,?,?)",rusqlite::params![id.to_string(),kind,state.to_string(),active,serde_json::json!({"input":input,"preconfirmed":false,"max":200000000}).to_string(),"2027-01-01T00:00:00Z"])?;
        }
        Ok(())
    }).unwrap();
    let request_id = EventId::new();
    store
        .commit(
            request_id,
            "historical-test".into(),
            "historical-test".into(),
            move |tx, group| {
                group.push(
                    tx,
                    ProducerEnvelope {
                        base: EnvelopeBase {
                            version: 1,
                            id: EventId::new(),
                            room_id: MainRoom::Main,
                            correlation_id: request_id,
                            causation_id: None,
                            sender: Actor::System,
                            recipients: vec![Recipient::Me],
                            created_at: group.accepted_at,
                        },
                        content: EnvelopePayload::BassAckwardsPrdState(BassAckwardsPrdState {
                            contest_id: failed,
                            state_version: 2,
                            state: BassAckwardsPrdStatus::Failed,
                            step_id: None,
                            round: 0,
                            artifact_event_ids: vec![],
                            terminal_reason: Some(Text::new("budget_refused").unwrap()),
                        }),
                    },
                )?;
                Ok(group.accepted(request_id))
            },
        )
        .unwrap();
    let original_event = store.call(|db| squad_store::events::at(db, 1)).unwrap();
    let before = store
        .call(|db| {
            let mut q = db
                .prepare("SELECT contest_id,state_json,active FROM contests ORDER BY contest_id")?;
            Ok(q.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, bool>(2)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?)
        })
        .unwrap();
    squad_core::router::recovery::recover_on_open_mode(
        &store,
        OpenMode::Interactive,
        "2026-12-03T00:00:00Z".parse().unwrap(),
    )
    .unwrap();
    store.call(move |db| {
        for id in [cancelled,failed,complete] {
            let (pending,expiry):(Option<String>,Option<String>)=db.query_row("SELECT pending_request_json,expires_at FROM contests WHERE contest_id=?",[id.to_string()],|r|Ok((r.get(0)?,r.get(1)?)))?;
            assert!(pending.is_none() && expiry.is_none(),"historical retired PRD still has executable admission intent");
        }
        for id in [live,unrelated,unknown] {
            let retained:bool=db.query_row("SELECT pending_request_json IS NOT NULL AND expires_at IS NOT NULL FROM contests WHERE contest_id=?",[id.to_string()],|r|r.get(0))?;
            assert!(retained,"repair changed live, unrelated or unrecognized state");
        }
        let archived:UserMessageInput=squad_store::bass_ackwards_prd::get(db,cancelled,"cancelled_admission_input")?;
        assert_eq!(archived,expected);
        for id in [failed,complete] { assert!(squad_store::bass_ackwards_prd::optional::<serde_json::Value>(db,id,"cancelled_admission_input")?.is_none()); }
        let mut q=db.prepare("SELECT contest_id,state_json,active FROM contests ORDER BY contest_id")?;
        let after=q.query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,bool>(2)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
        assert_eq!(after,before,"repair must retain historical statuses and bodies");
        assert_eq!(squad_store::events::at(db,1)?,original_event,"startup must preserve the exact immutable event prefix");
        let events:i64=db.query_row("SELECT COUNT(*) FROM events",[],|r|r.get(0))?;
        assert_eq!(events,1,"startup must not fabricate historical events");
        for table in ["work","attempts","reservations"] {
            let count:i64=db.query_row(&format!("SELECT COUNT(*) FROM {table}"),[],|r|r.get(0))?;
            assert_eq!(count,0,"startup repair must not dispatch, bill, or fabricate history");
        }
        Ok(())
    }).unwrap();
}

#[tokio::test]
async fn captured_c_merge_exhaustion_retains_failed_step_without_regenerating_trees() {
    let mut f = Fixture::new().await;
    f.config.agents.truncate(3);
    let h = Harness::new(&f);
    h.send("@all $bass_ackwards_prd CAPTURED_C_MERGE EMPTY_ROUNDS [Staged PRD: use existing bounded stages] public status page");
    h.pump_until(Some(BassAckwardsPrdStatus::Merging)).await;
    let contest = h.state().contest_id;
    let trees: Value = h
        .store
        .call(move |db| squad_store::bass_ackwards_prd::get(db, contest, "trees"))
        .unwrap();
    assert_eq!(trees.as_array().unwrap().len(), 3);
    drop(h);
    let h = Harness::new(&f);
    assert_eq!(
        h.state().state,
        BassAckwardsPrdStatus::Merging,
        "saved merge checkpoint survives restart"
    );
    h.pump().await;
    assert_eq!(
        h.state().state,
        BassAckwardsPrdStatus::Failed,
        "exhausted merge judges must stop at a labelled retained checkpoint"
    );
    let retained: Value = h
        .store
        .call(move |db| squad_store::bass_ackwards_prd::get(db, contest, "trees"))
        .unwrap();
    assert_eq!(
        retained, trees,
        "judge recovery must never rebuild or replace successful trees"
    );
    let checkpoint: Value = h
        .store
        .call(move |db| squad_store::bass_ackwards_prd::get(db, contest, "stage_recovery"))
        .unwrap();
    assert_eq!(checkpoint["stage"], "MERGING");
    assert_eq!(checkpoint["seats"].as_array().unwrap().len(), 1);
    assert!(
        h.store
            .call(move |db| squad_store::bass_ackwards_prd::optional::<Value>(
                db, contest, "document"
            ))
            .unwrap()
            .is_none(),
        "no completed specification is claimed without a usable merge"
    );
    let requests = f.fake.captured_bodies().await;
    let tree_calls = requests
        .iter()
        .filter(|request| {
            request["response_format"]["json_schema"]["schema"]["properties"]
                .get("nodes")
                .is_some()
        })
        .count();
    assert_eq!(
        tree_calls, 3,
        "only the three original successful tree calls may run"
    );
    f.assert_ledger();
}

#[tokio::test]
async fn captured_c_merge_requests_the_actual_frozen_word_and_token_limits() {
    let mut f = Fixture::new().await;
    f.config.agents.truncate(3);
    let h = Harness::new(&f);
    h.send("@all $bass_ackwards_prd CAPTURED_C_MERGE EMPTY_ROUNDS [Staged PRD: bounded stages] public status page");
    h.pump().await;
    let bodies = f.fake.captured_bodies().await;
    let merges = bodies
        .iter()
        .filter(|body| {
            body["response_format"]["json_schema"]["schema"]["properties"]
                .get("milestones")
                .is_some()
        })
        .collect::<Vec<_>>();
    assert!(!merges.is_empty());
    for request in merges {
        let prompt = request["messages"][1]["content"].as_str().unwrap();
        assert!(
            prompt.contains("600 prose words") && prompt.contains("2048 visible tokens"),
            "the admitted C merge was600words/2048tokens; a generic2400-word instruction must not override the frozen request limits"
        );
    }
}

#[tokio::test]
async fn captured_c_changed_judge_reuses_admitted_material_and_trees_after_legacy_restart() {
    let mut f = Fixture::new().await;
    f.config.agents.truncate(3);
    let h = Harness::new(&f);
    let captured: Value =
        serde_json::from_str(include_str!("fixtures/prd-demo-c/input-1.json")).unwrap();
    let goal = format!(
        "CAPTURED_C_MERGE EMPTY_ROUNDS {}",
        captured["endResult"].as_str().unwrap()
    );
    h.send(&format!("@all $bass_ackwards_prd {goal}"));
    h.pump_until(Some(BassAckwardsPrdStatus::Merging)).await;
    let old = h.state().contest_id;
    let original: squad_protocol::bass_ackwards_prd::BassAckwardsPrdSetup = h
        .store
        .call(move |db| squad_store::bass_ackwards_prd::setup(db, old))
        .unwrap();
    let trees: Value = h
        .store
        .call(move |db| squad_store::bass_ackwards_prd::get(db, old, "trees"))
        .unwrap();
    // Restore the legacy failed-merge checkpoint that the released C session retained.
    let id = EventId::new();
    h.store
        .commit(
            id,
            "fixture-legacy-checkpoint".into(),
            id.to_string(),
            move |tx, g| {
                let mut state = squad_store::bass_ackwards_prd::state(tx, old)?;
                let version = state.state_version;
                state.state = BassAckwardsPrdStatus::Failed;
                state.state_version += 1;
                state.terminal_reason = Some(Text::new("judge_failed").unwrap());
                squad_core::router::bass_ackwards_prd::save(tx, g, id, &state, Some(version))?;
                Ok(g.accepted(id))
            },
        )
        .unwrap();
    let question:EventId=h.store.call(move|db|{
        let raw:String=db.query_row("SELECT id FROM events WHERE kind='bass_ackwards_prd.setup' AND json_extract(payload,'$.contestId')=? ORDER BY seq DESC LIMIT 1",[old.to_string()],|row|row.get(0))?;
        Ok(raw.parse().unwrap())
    }).unwrap();
    drop(h);
    f.config.judge.model = "fixture/member2".into();
    let h = Harness::new(&f);
    h.store
        .call(|db| {
            db.execute(
                "UPDATE catalog SET context_length=65536 WHERE slug='fixture/member2'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    let source = SavedFollowup {
        mode: FollowupMode::Prd,
        question,
        plan: None,
        final_entries: vec![],
        findings: vec![],
        participants: f
            .config
            .agents
            .iter()
            .map(|agent| agent.nick.clone())
            .collect(),
        leader: None,
        summary: true,
        prd_staged: true,
        prd_free_roster: false,
    };
    let before = f.fake.captured_bodies().await.len();
    let quote = h
        .router
        .lock()
        .unwrap()
        .process(
            Request::FollowupQuote {
                request_id: EventId::new(),
                source: source.clone(),
            },
            None,
        )
        .unwrap()
        .result;
    assert!(
        !matches!(quote, RequestResult::Rejected { .. }),
        "retained merge must be quoted against its old admitted source: {quote:?}"
    );
    assert_eq!(
        f.fake.captured_bodies().await.len(),
        before,
        "quoting cannot rebuild trees or call a judge"
    );
    let started = h
        .router
        .lock()
        .unwrap()
        .process(
            Request::FollowupStart {
                request_id: EventId::new(),
                source,
            },
            None,
        )
        .unwrap()
        .result;
    assert!(
        !matches!(started, RequestResult::Rejected { .. }),
        "checked retained merge must start: {started:?}"
    );
    h.pump().await;
    let current = h.state();
    assert_ne!(current.contest_id, old);
    assert_eq!(
        current.state,
        BassAckwardsPrdStatus::Failed,
        "an unusable replacement merge stays recoverable rather than silently assembling a final file"
    );
    let setup = h
        .store
        .call(move |db| squad_store::bass_ackwards_prd::setup(db, current.contest_id))
        .unwrap();
    assert_eq!(
        setup.end_result, original.end_result,
        "new judge context must never recompute an admitted summary"
    );
    assert_eq!(setup.today, original.today);
    let retained: Value = h
        .store
        .call(move |db| squad_store::bass_ackwards_prd::get(db, current.contest_id, "trees"))
        .unwrap();
    assert_eq!(retained, trees);
    let rebuilt:i64=h.store.call(move|db|Ok(db.query_row("SELECT COUNT(*) FROM work WHERE contest_id=? AND kind IN ('bass_ackwards_prd.done','bass_ackwards_prd.freeze','bass_ackwards_prd.tree')",[current.contest_id.to_string()],|row|row.get(0))?)).unwrap();
    assert_eq!(
        rebuilt, 0,
        "a retained merge admission never starts earlier successful stages"
    );
    f.assert_ledger();
}

#[tokio::test]
async fn retained_explicit_failed_free_judge_never_selects_paid_room_alternatives() {
    let mut f = Fixture::new().await;
    f.config.agents.truncate(3);
    let h = Harness::new(&f);
    h.send(
        "@all $bass_ackwards_prd EMPTY_ROUNDS [Staged PRD: retained free-judge guard] status page",
    );
    h.pump_until(Some(BassAckwardsPrdStatus::Merging)).await;
    let old = h.state().contest_id;
    let trees: Value = h
        .store
        .call(move |db| squad_store::bass_ackwards_prd::get(db, old, "trees"))
        .unwrap();
    let id = EventId::new();
    h.store
        .commit(
            id,
            "fixture-legacy-free-judge".into(),
            id.to_string(),
            move |tx, g| {
                let mut state = squad_store::bass_ackwards_prd::state(tx, old)?;
                let version = state.state_version;
                state.state = BassAckwardsPrdStatus::Failed;
                state.state_version += 1;
                state.terminal_reason = Some(Text::new("judge_failed").unwrap());
                // This durable inherited physical history also works without a UsageRecord.
                squad_store::bass_ackwards_prd::put(
                    tx,
                    old,
                    "merge_failed_models",
                    &std::collections::BTreeSet::from(["fixture/freejudge".to_owned()]),
                )?;
                squad_core::router::bass_ackwards_prd::save(tx, g, id, &state, Some(version))?;
                Ok(g.accepted(id))
            },
        )
        .unwrap();
    let question:EventId=h.store.call(move|db|{
        let raw:String=db.query_row("SELECT id FROM events WHERE kind='bass_ackwards_prd.setup' AND json_extract(payload,'$.contestId')=? ORDER BY seq DESC LIMIT 1",[old.to_string()],|row|row.get(0))?;
        Ok(raw.parse().unwrap())
    }).unwrap();
    drop(h);
    f.config.judge.model = "fixture/freejudge".into();
    let h = Harness::new(&f);
    h.store.call(|db|{db.execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0\",\"completion\":\"0\"}' WHERE slug='fixture/freejudge'",[])?;Ok(())}).unwrap();
    let source = SavedFollowup {
        mode: FollowupMode::Prd,
        question,
        plan: None,
        final_entries: vec![],
        findings: vec![],
        participants: f
            .config
            .agents
            .iter()
            .map(|agent| agent.nick.clone())
            .collect(),
        leader: None,
        summary: false,
        prd_staged: false,
        prd_free_roster: false,
    };
    let before = f.fake.captured_bodies().await.len();
    let quote = h
        .router
        .lock()
        .unwrap()
        .process(
            Request::FollowupQuote {
                request_id: EventId::new(),
                source: source.clone(),
            },
            None,
        )
        .unwrap()
        .result;
    let RequestResult::Internal(InternalResult::FollowupQuote {
        estimate,
        approval: Some(_),
    }) = quote
    else {
        panic!("expected a checked retained quote: {quote:?}")
    };
    assert_eq!(
        estimate.reserved_usd, 0.,
        "an explicit free judge cannot silently become a paid room member merely because the automatic free-overlay flag is false"
    );
    let started = h
        .router
        .lock()
        .unwrap()
        .process(
            Request::FollowupStart {
                request_id: EventId::new(),
                source,
            },
            None,
        )
        .unwrap()
        .result;
    assert!(
        !matches!(started, RequestResult::Rejected { .. }),
        "zero-cost retained assembly must remain available: {started:?}"
    );
    h.pump().await;
    let current = h.state();
    assert_eq!(current.state, BassAckwardsPrdStatus::Complete);
    assert_eq!(
        f.fake.captured_bodies().await.len(),
        before,
        "no fresh free judge exists, so the retained trees must assemble locally rather than call a paid member"
    );
    let retained: Value = h
        .store
        .call(move |db| squad_store::bass_ackwards_prd::get(db, current.contest_id, "trees"))
        .unwrap();
    assert_eq!(retained, trees);
    let report: squad_protocol::bass_ackwards_prd::BassAckwardsPrdReport = h
        .store
        .call(move |db| squad_store::bass_ackwards_prd::get(db, current.contest_id, "report"))
        .unwrap();
    assert!(report.markdown.contains("assembled without a judge merge"));
    f.assert_ledger();
}

async fn assert_advisory_replay(
    f: &Fixture,
    h: &Harness,
    retained_phrase: &str,
    expected_covered: bool,
) {
    assert_eq!(h.state().state, BassAckwardsPrdStatus::Complete);
    let db = f.db();
    let repairs: i64 = db
        .query_row("SELECT COUNT(*) FROM mode_repairs", [], |r| r.get(0))
        .unwrap();
    assert_eq!(repairs, 0, "prose must never spend a format-repair request");
    let raw: String = db
        .query_row(
            "SELECT body FROM bass_ackwards_prd_records WHERE record_key='document'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let stored: bass_ackwards_prd::BassAckwardsPrdDocument = serde_json::from_str(&raw).unwrap();
    let stored_done: bass_ackwards_prd::BassAckwardsPrdDone =
        squad_store::bass_ackwards_prd::get(&db, h.state().contest_id, "done").unwrap();
    let structural = squad_core::orchestrator::bass_ackwards_prd::checks(&stored, &stored_done);
    let saved_checks: bass_ackwards_prd::BassAckwardsPrdChecks =
        squad_store::bass_ackwards_prd::get(&db, h.state().contest_id, "checks").unwrap();
    assert_eq!(
        saved_checks, structural,
        "prose cannot override declared structure checks"
    );
    assert_eq!(
        saved_checks.covered, expected_covered,
        "coverage reflects only the original declared DoD mapping"
    );
    assert!(saved_checks.dependencies);
    assert!(saved_checks.acyclic);
    let (cost_micros, unresolved) =
        squad_core::router::bass_ackwards_prd::stage_accounting(&db, h.state().contest_id).unwrap();
    let reported: i64 = db
        .query_row(
            "SELECT COALESCE(SUM(reported_cost_micros),0) FROM attempts",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(cost_micros, reported);
    assert_eq!(unresolved, 0);

    assert!(
        raw.contains(retained_phrase),
        "original model prose must remain saved: {raw}"
    );
    let contest = h.state().contest_id;
    let report: bass_ackwards_prd::BassAckwardsPrdReport = h
        .store
        .call(move |db| squad_store::bass_ackwards_prd::get(db, contest, "report"))
        .unwrap();
    if expected_covered {
        assert!(report.markdown.contains("PRD structure checks passed: 4/4"));
    } else {
        assert!(
            report
                .markdown
                .contains("Checks have findings; review the PRD structure checks below.")
        );
    }
    assert!(report.markdown.contains(&format!(
        "PRD stage at save: ${:.6}",
        reported as f64 / 1_000_000.
    )));
    assert!(
        report.markdown.contains("Check this"),
        "advisory notes must be saved and exported: {}",
        report.markdown
    );
    let bodies = f.fake.captured_bodies().await;
    assert!(
        bodies.iter().all(|b| !b["messages"]
            .to_string()
            .contains("Repair your prior response")),
        "no extra repair POST for prose"
    );
    let merges = bodies
        .iter()
        .filter(|b| {
            b["response_format"]["json_schema"]["schema"]["properties"]
                .get("milestones")
                .is_some()
        })
        .count();
    assert_eq!(merges, 1, "original merge is accepted on its first request");
    let finalizers = bodies
        .iter()
        .filter(|body| {
            body["messages"][1]["content"]
                .as_str()
                .map(extract_data)
                .is_some_and(|data| data.get("additions").is_some())
        })
        .count();
    assert_eq!(
        finalizers, 1,
        "finalization accepts the original retained prose without repair requests"
    );
    f.assert_ledger();
}

/// Loopback-only replay: captured prose is retained; heuristic findings never repair.
#[derive(Clone)]
struct QualityReplay {
    repair_succeeds: bool,
    editorial_defect: bool,
    native_defect: bool,
    round_six_defect: bool,
    fixed_review_defect: bool,
}
impl Respond for QualityReplay {
    fn respond(&self, request: &HttpRequest) -> ResponseTemplate {
        let body: Value = serde_json::from_slice(&request.body).unwrap();
        let text = body["messages"][1]["content"].as_str().unwrap();
        let data = extract_data(text);
        let schema = &body["response_format"]["json_schema"]["schema"]["properties"];
        if schema.get("items").is_some() {
            if !self.repair_succeeds {
                let captured: Value = serde_json::from_str(include_str!(
                    "fixtures/prd-quality/captured-task-tracker.json"
                ))
                .unwrap();
                return streaming(&json!({"items":[
                    {"localId":"a","test":captured["done"]["items"][0]["test"],"verifiedBy":"Captured restore check"},
                    {"localId":"b","test":captured["done"]["items"][1]["test"],"verifiedBy":"Captured migration check"},
                    {"localId":"c","test":captured["items"][1]["test"],"verifiedBy":"Captured export check"}
                ]}).to_string(), "stop");
            }
            return streaming(&json!({"items":[
                {"localId":"a","test":"Offline, add a task, edit its title, complete it, search its notes and restart; the exact task and status persist.","verifiedBy":"Browser offline acceptance test"},
                {"localId":"b","test":"Export a backup, change tasks, restore it and compare every persisted field with the exported snapshot.","verifiedBy":"Backup round-trip equality test"},
                {"localId":"c","test":"Inject write and restore failure; recovery retains prior records, rejects stale edits and clears migration backups only after commit.","verifiedBy":"Crash and quota fault tests"}
            ]}).to_string(), "stop");
        }
        if schema.get("nodes").is_some() {
            if !self.repair_succeeds {
                let captured: Value = serde_json::from_str(include_str!(
                    "fixtures/prd-quality/captured-task-tracker.json"
                ))
                .unwrap();
                return streaming(&captured["trees"][0]["tree"].to_string(), "stop");
            }
            let mut tree = fixtures::tree();
            tree["nodes"][0]["deliverable"] =
                json!("Offline task workflow with add, edit, complete and search");
            tree["nodes"][1]["deliverable"] =
                json!("Export and restore validated backup snapshots");
            tree["nodes"][2]["deliverable"] =
                json!("Transactional Store interface with failure recovery and migration cleanup");
            return streaming(&tree.to_string(), "stop");
        }
        if schema.get("milestones").is_none() {
            return Answers.respond(request);
        }
        let f: Value = serde_json::from_str(include_str!(
            "fixtures/prd-quality/captured-task-tracker.json"
        ))
        .unwrap();
        let mut doc = f["document"].clone();
        // Canonicalize captured identities to this replay's newly assigned sources.
        let mut keys = BTreeMap::new();
        for m in doc["milestones"].as_array().unwrap() {
            for p in m["phases"].as_array().unwrap() {
                for l in p["lineItems"].as_array().unwrap() {
                    keys.insert(l["key"].as_str().unwrap().to_owned(), l["localId"].clone());
                }
            }
        }
        for m in doc["milestones"].as_array_mut().unwrap() {
            m["key"] = Value::Null;
            m["provenance"]["sourceLabels"] = data["sourceLabels"].clone();
            for p in m["phases"].as_array_mut().unwrap() {
                p["key"] = Value::Null;
                for l in p["lineItems"].as_array_mut().unwrap() {
                    l["key"] = Value::Null;
                    l["sources"] = json!([data["sourceIds"][0]]);
                    l["serves"] = json!(["D1"]);
                    for dep in l["dependsOn"].as_array_mut().unwrap() {
                        *dep = keys[dep.as_str().unwrap()].clone();
                    }
                }
            }
        }
        if self.repair_succeeds
            && (self.editorial_defect
                || self.native_defect
                || self.round_six_defect
                || self.fixed_review_defect
                || text.contains("Repair your prior response"))
        {
            doc = serde_json::from_str(include_str!(
                "fixtures/prd-quality/repaired-task-tracker.json"
            ))
            .unwrap();
            for m in doc["milestones"].as_array_mut().unwrap() {
                m["provenance"]["sourceLabels"] = data["sourceLabels"].clone();
                for p in m["phases"].as_array_mut().unwrap() {
                    for l in p["lineItems"].as_array_mut().unwrap() {
                        l["sources"] = json!([data["sourceIds"][0]]);
                        l["serves"] = json!(["D1", "D2", "D3"]);
                    }
                }
            }
        }
        if self.editorial_defect && !text.contains("Repair your prior response") {
            let line = &mut doc["milestones"][0]["phases"][0]["lineItems"][0];
            let text = line["text"].as_str().unwrap().to_owned();
            line["text"] = json!(format!(
                "{text} Restore file limit is 16 MB. Implement one-step revert and clear the snapshot after use."
            ));
            line["risk"] = json!(
                "Restore file limit is 5 MB. Snapshot rollback uses a two-slot last/prev ring."
            );
            doc["openQuestions"] = json!(["What is the restore file limit?"]);
        }
        if self.native_defect {
            let f: Value = serde_json::from_str(include_str!(
                "fixtures/prd-quality/reported-native-consistency.json"
            ))
            .unwrap();
            let lines = doc["milestones"][0]["phases"][0]["lineItems"]
                .as_array_mut()
                .unwrap();
            let prior = lines[0]["text"].as_str().unwrap().to_owned();
            lines[0]["text"] = json!(format!("{prior} {}", f["finalTask"].as_str().unwrap()));
            lines[1]["text"] = f["registerTask"].clone();
            lines[1]["dependsOn"] = json!([]);
            lines[1]["precondition"] = json!("The original request is recorded.");
            if text.contains("Repair your prior response") {
                let register = lines[1]["localId"].as_str().unwrap().to_owned();
                let consumer = lines[0]["localId"].as_str().unwrap().to_owned();
                lines[1]["text"] =
                    json!("Creates: unresolved-requirement register. Approve it before Task 1.");
                lines[0]["dependsOn"] = json!([register]);
                lines[0]["precondition"] = json!("Consumes: unresolved-requirement register.");
                assert_ne!(register, consumer);
                let prior = doc["overview"].as_str().unwrap();
                doc["overview"] = json!(format!("{prior} {}", f["replacement"].as_str().unwrap()));
            }
        }
        if self.native_defect {
            let store = doc["milestones"][0]["phases"][0]["lineItems"][0]["localId"].clone();
            let first = &mut doc["milestones"][0]["phases"][0]["lineItems"][0];
            first["text"] = json!(
                first["text"]
                    .as_str()
                    .unwrap()
                    .replace(
                        "Creates: offline shell;",
                        "Creates: offline shell, Store interface;"
                    )
                    .replace("TypeScript PWA", "packaged TypeScript frontend")
                    .replace("versioned shell cache", "bundled offline assets")
            );
            doc["overview"] = json!(doc["overview"].as_str().unwrap().replace(
                "Use the patched IndexedDB/PWA plan as the baseline.",
                "Use the patched native SQLite service plan as the baseline."
            ));
            if text.contains("Repair your prior response") {
                for m in doc["milestones"].as_array_mut().unwrap() {
                    for p in m["phases"].as_array_mut().unwrap() {
                        for line in p["lineItems"].as_array_mut().unwrap() {
                            if line["precondition"]
                                .as_str()
                                .unwrap()
                                .contains("Store interface")
                            {
                                let deps = line["dependsOn"].as_array_mut().unwrap();
                                if !deps.contains(&store) {
                                    deps.push(store.clone());
                                }
                            }
                        }
                    }
                }
            }
        }
        if self.fixed_review_defect {
            let f: Value = serde_json::from_str(include_str!(
                "fixtures/prd-quality/reported-fixed-remedy-reconciliation.json"
            ))
            .unwrap();
            let line = &mut doc["milestones"][0]["phases"][0]["lineItems"][0];
            let prior = line["text"].as_str().unwrap();
            line["text"] = json!(format!("{prior} {}", f["finalTask"].as_str().unwrap()));
            if text.contains("Repair your prior response") {
                let prior = doc["overview"].as_str().unwrap();
                doc["overview"] =
                    json!(format!("{prior} {}", f["reconciliation"].as_str().unwrap()));
            }
        }
        if self.round_six_defect {
            let gate: Value = serde_json::from_str(include_str!(
                "fixtures/prd-quality/reported-aggregate-prerequisites.json"
            ))
            .unwrap();
            let risk: Value = serde_json::from_str(include_str!(
                "fixtures/prd-quality/reported-open-risk-state.json"
            ))
            .unwrap();
            let base = doc["milestones"][0]["phases"][0]["lineItems"][1].clone();
            let core = base["localId"].as_str().unwrap().to_owned();
            let repaired = text.contains("Repair your prior response");
            let mut lock = base.clone();
            lock["localId"] = json!("required_lock");
            lock["text"] = gate["fixes"][0].clone();
            lock["precondition"] = json!("Consumes: Store interface.");
            lock["dependsOn"] = json!([core]);
            lock["risk"] = if repaired {
                risk["pendingRisk"].clone()
            } else {
                risk["badRisk"].clone()
            };
            let mut race = base.clone();
            race["localId"] = json!("preview_race");
            race["text"] = gate["fixes"][1].clone();
            race["precondition"] = json!("Consumes: Store interface.");
            race["dependsOn"] = json!([core]);
            race["risk"] = json!("Race mitigation requires implementation and a regression test.");
            doc["milestones"][0]["phases"][0]["lineItems"]
                .as_array_mut()
                .unwrap()
                .extend([lock, race]);
            let mut unit = base.clone();
            unit["localId"] = json!("unit_gate");
            unit["text"] = if repaired {
                gate["fixedGate"].clone()
            } else {
                gate["badGate"].clone()
            };
            unit["precondition"] = if repaired {
                json!("Consumes: Store interface, mandatory lock hooks, race fix.")
            } else {
                json!("Consumes: Store interface.")
            };
            unit["dependsOn"] = if repaired {
                json!([core, "required_lock", "preview_race"])
            } else {
                json!([core])
            };
            unit["risk"] = json!("Unit evidence is limited to its named producer results.");
            let mut release = base;
            release["localId"] = json!("release_gate");
            release["text"] = gate["release"].clone();
            release["precondition"] = json!("Consumes: unit evidence.");
            release["dependsOn"] = json!(["unit_gate"]);
            release["risk"] = json!("Release must wait for the named unit evidence.");
            doc["milestones"][1]["phases"][0]["lineItems"]
                .as_array_mut()
                .unwrap()
                .extend([unit, release]);
        }
        streaming(&doc.to_string(), "stop")
    }
}
#[tokio::test]
async fn captured_task_tracker_prose_is_saved_with_notes_without_repair() {
    let f = Fixture::with_answers(QualityReplay {
        repair_succeeds: true,
        editorial_defect: false,
        native_defect: false,
        round_six_defect: false,
        fixed_review_defect: false,
    })
    .await;
    let captured: Value = serde_json::from_str(include_str!(
        "fixtures/prd-quality/captured-task-tracker.json"
    ))
    .unwrap();
    let h = Harness::new(&f);
    let command = format!(
        "@all $bass_ackwards_prd {}",
        captured["setup"]["endResult"].as_str().unwrap()
    );
    let result = h.send(&command);
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    h.pump().await;
    assert_advisory_replay(&f, &h, "Restore and Upgrade Gates", false).await;
    let title:String=f.db().query_row("SELECT json_extract(body,'$.title') FROM bass_ackwards_prd_records WHERE record_key='document'",[],|r|r.get(0)).unwrap();
    assert_eq!(
        title,
        "Local-First Task Tracker v1 Restore and Upgrade Gates"
    );
}

#[tokio::test]
async fn captured_prd_prose_does_not_exhaust_or_regenerate() {
    let f = Fixture::with_answers(QualityReplay {
        repair_succeeds: false,
        editorial_defect: false,
        native_defect: false,
        round_six_defect: false,
        fixed_review_defect: false,
    })
    .await;
    let captured: Value = serde_json::from_str(include_str!(
        "fixtures/prd-quality/captured-task-tracker.json"
    ))
    .unwrap();
    let h = Harness::new(&f);
    let result = h.send(&format!(
        "@all $bass_ackwards_prd {}",
        captured["setup"]["endResult"].as_str().unwrap()
    ));
    assert!(matches!(result, RequestResult::Accepted { .. }));
    h.pump().await;
    assert_advisory_replay(&f, &h, "Restore and Upgrade Gates", false).await;
    let title:String=f.db().query_row("SELECT json_extract(body,'$.title') FROM bass_ackwards_prd_records WHERE record_key='document'",[],|r|r.get(0)).unwrap();
    assert_eq!(
        title,
        "Local-First Task Tracker v1 Restore and Upgrade Gates"
    );
}

#[tokio::test]
async fn captured_report_editorial_conflicts_are_notes_without_repair() {
    let f = Fixture::with_answers(QualityReplay {
        repair_succeeds: true,
        editorial_defect: true,
        native_defect: false,
        round_six_defect: false,
        fixed_review_defect: false,
    })
    .await;
    let captured: Value = serde_json::from_str(include_str!(
        "fixtures/prd-quality/captured-task-tracker.json"
    ))
    .unwrap();
    let h = Harness::new(&f);
    assert!(matches!(
        h.send(&format!(
            "@all $bass_ackwards_prd {}",
            captured["setup"]["endResult"].as_str().unwrap()
        )),
        RequestResult::Accepted { .. }
    ));
    h.pump().await;
    assert_advisory_replay(&f, &h, "two-slot", true).await;
    let contest = h.state().contest_id;
    let report: bass_ackwards_prd::BassAckwardsPrdReport = h
        .store
        .call(move |db| squad_store::bass_ackwards_prd::get(db, contest, "report"))
        .unwrap();
    assert!(report.markdown.contains("What is the restore file limit?"));
    assert!(report.markdown.contains("## Risks addressed"));
    assert!(report.markdown.contains("### Historical review evidence"));
    assert!(report.markdown.contains("#### Previously marked addressed"));
    assert_eq!(report.markdown.matches("## Risks addressed").count(), 1);
}

#[tokio::test]
async fn reported_native_remedies_and_prerequisite_prose_are_notes_without_repair() {
    let f = Fixture::with_answers(QualityReplay {
        repair_succeeds: true,
        editorial_defect: false,
        native_defect: true,
        round_six_defect: false,
        fixed_review_defect: false,
    })
    .await;
    let cases: Value = serde_json::from_str(include_str!(
        "fixtures/prd-quality/reported-native-consistency.json"
    ))
    .unwrap();
    let mut goal = format!(
        "Original question:\nDesign a local-first task tracker for one person. It must work offline, let users add, edit, complete and search tasks, and export a backup they can restore. Include concrete acceptance tests, failure recovery, and an implementation plan.\n\nCurrent best version:\n{}\n\nFinding ledger (fixed):",
        format_args!(
            "{} {}",
            cases["finalTask"].as_str().unwrap(),
            cases["registerTask"].as_str().unwrap()
        )
    );
    for (i, handling) in cases["fixedRemedies"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        goal.push_str(&format!("\nSaved evidence {i}\n{}",json!({"status":"fixed","handling":handling,"detail":{"title":"Prior browser safeguard","exploit":"A previous revision could lose a consistent backup."}})));
    }
    let h = Harness::new(&f);
    assert!(matches!(
        h.send(&format!("@all $bass_ackwards_prd {goal}")),
        RequestResult::Accepted { .. }
    ));
    h.pump().await;
    assert_advisory_replay(&f, &h, "before affected work", true).await;
    let contest = h.state().contest_id;
    let report: bass_ackwards_prd::BassAckwardsPrdReport = h
        .store
        .call(move |db| squad_store::bass_ackwards_prd::get(db, contest, "report"))
        .unwrap();
    assert!(report.markdown.contains("#### Previously marked addressed"));
}

#[tokio::test]
async fn reported_aggregate_fixes_and_open_risk_state_are_notes_without_repair() {
    let f = Fixture::with_answers(QualityReplay {
        repair_succeeds: true,
        editorial_defect: false,
        native_defect: false,
        round_six_defect: true,
        fixed_review_defect: false,
    })
    .await;
    let risk: Value = serde_json::from_str(include_str!(
        "fixtures/prd-quality/reported-open-risk-state.json"
    ))
    .unwrap();
    let mut goal = String::from(
        "Original question:\nDesign a local-first task tracker. It must work offline, let users add, edit, complete and search tasks, and export a backup they can restore. Include acceptance tests, failure recovery, and an implementation plan.\n\nCurrent best version:\nAn offline tracker with a mandatory write lock and a preview/confirmation race fix. Unit evidence for core storage and both safety fixes is required before release.\n\nFinding ledger (open):",
    );
    for (i, entry) in risk["history"].as_array().unwrap().iter().enumerate() {
        goal.push_str(&format!("\nSaved evidence {i}\n{entry}"));
    }
    let h = Harness::new(&f);
    assert!(matches!(
        h.send(&format!("@all $bass_ackwards_prd {goal}")),
        RequestResult::Accepted { .. }
    ));
    h.pump().await;
    assert_advisory_replay(&f, &h, "core store and fixes", true).await;
    let contest = h.state().contest_id;
    let report: bass_ackwards_prd::BassAckwardsPrdReport = h
        .store
        .call(move |db| squad_store::bass_ackwards_prd::get(db, contest, "report"))
        .unwrap();
    assert!(report.markdown.contains("#### Previously marked open"));
}

#[tokio::test]
async fn reported_fixed_limits_and_snapshot_remedies_are_notes_without_repair() {
    let f = Fixture::with_answers(QualityReplay {
        repair_succeeds: true,
        editorial_defect: false,
        native_defect: false,
        round_six_defect: false,
        fixed_review_defect: true,
    })
    .await;
    let cases: Value = serde_json::from_str(include_str!(
        "fixtures/prd-quality/reported-fixed-remedy-reconciliation.json"
    ))
    .unwrap();
    let mut goal = format!(
        "Original question:\nDesign a local-first task tracker. It must work offline, let users add, edit, complete and search tasks, and export a backup they can restore. Include acceptance tests, failure recovery, and an implementation plan.\n\nCurrent best version:\n{}\n\nFinding ledger (fixed):",
        cases["finalTask"].as_str().unwrap()
    );
    for (i, handling) in cases["remedies"].as_array().unwrap().iter().enumerate() {
        goal.push_str(&format!("\nSaved evidence {i}\n{}",json!({"status":"fixed","handling":handling,"detail":{"title":"Prior restore safeguard","exploit":"Earlier restore behavior could lose recovery state."}})));
    }
    let h = Harness::new(&f);
    assert!(matches!(
        h.send(&format!("@all $bass_ackwards_prd {goal}")),
        RequestResult::Accepted { .. }
    ));
    h.pump().await;
    assert_advisory_replay(&f, &h, "one-step revert", true).await;
    let contest = h.state().contest_id;
    let report: bass_ackwards_prd::BassAckwardsPrdReport = h
        .store
        .call(move |db| squad_store::bass_ackwards_prd::get(db, contest, "report"))
        .unwrap();
    assert!(report.markdown.contains("#### Previously marked addressed"));
}

/// Retained finalizer captures: prose is advisory; declared references remain binding.
#[test]
fn finalizer_accepts_prose_counterexamples_and_rejects_structural_damage() {
    use squad_core::orchestrator::bass_ackwards_prd::{checks_for_request, quality_findings};
    let original: Value = serde_json::from_str(include_str!(
        "fixtures/free-prd-finalization/retained-validation-input.json"
    ))
    .unwrap();
    for (case, prose) in [
        ("negated positional", "Do not start before task 1"),
        (
            "optional deliverable",
            "Telemetry client is optional; offline logs suffice",
        ),
        ("mixed declaration", "Requires K3; K4 is optional"),
        ("synonym", "Remove saved records"),
    ] {
        let mut data = original.clone();
        data["endResult"] = json!("Must support deletion");
        data["document"]["milestones"][0]["phases"][0]["lineItems"][0]["text"] =
            json!("Build the telemetry client");
        let consumer = &mut data["document"]["milestones"][0]["phases"][0]["lineItems"][1];
        consumer["precondition"] = json!(prose);
        consumer["dependsOn"] = if case == "negated positional" {
            json!(["K3"])
        } else {
            json!([])
        };
        if case == "synonym" {
            for milestone in data["document"]["milestones"].as_array_mut().unwrap() {
                for phase in milestone["phases"].as_array_mut().unwrap() {
                    for line in phase["lineItems"].as_array_mut().unwrap() {
                        line["text"] = json!("Remove saved records");
                    }
                }
            }
            for item in data["done"]["items"].as_array_mut().unwrap() {
                item["test"] = json!("Remove saved records");
            }
        }
        let output = json!({"decisions":data["sourceIds"].as_array().unwrap().iter().map(|id|json!({"ref":id,"verdict":"reject","reason":"Already covered by the retained plan","appliedTo":[],"removes":[]})).collect::<Vec<_>>(),"edits":[]});
        bass_ackwards_prd::validate_output(&WorkKind::BassAckwardsPrdFinalize, &data, &output)
            .unwrap();
        let notes = quality_findings(&WorkKind::BassAckwardsPrdFinalize, &data, &output);
        if case == "mixed declaration" {
            assert!(
                notes
                    .iter()
                    .any(|n| n.contains("K4.precondition") && n.contains("K3")),
                "{notes:?}"
            );
        }
        if case == "synonym" {
            assert!(
                notes.iter().any(|n| n.contains("deletion")),
                "lexical mismatch is advisory: {notes:?}"
            );
        }
        let d: bass_ackwards_prd::BassAckwardsPrdDocument =
            serde_json::from_value(data["document"].clone()).unwrap();
        let done = serde_json::from_value(data["done"].clone()).unwrap();
        let checks = checks_for_request(&d, &done, "Must support deletion");
        assert!(checks.dependencies && checks.acyclic, "{case}: {checks:?}");
        let mut broken = output.clone();
        broken.as_object_mut().unwrap().remove("edits");
        assert!(
            bass_ackwards_prd::validate_output(&WorkKind::BassAckwardsPrdFinalize, &data, &broken)
                .is_err(),
            "missing required field stays rejected"
        );
        let mut broken_data = data.clone();
        broken_data["document"]["milestones"][0]["phases"][0]["lineItems"][0]["dependsOn"] =
            json!(["K999"]);
        assert!(
            bass_ackwards_prd::validate_output(
                &WorkKind::BassAckwardsPrdFinalize,
                &broken_data,
                &output
            )
            .is_err(),
            "declared dangling dependency stays rejected"
        );
        broken_data["document"]["milestones"][0]["phases"][0]["lineItems"][0]["dependsOn"] =
            json!(["K3"]);
        assert!(
            bass_ackwards_prd::validate_output(
                &WorkKind::BassAckwardsPrdFinalize,
                &broken_data,
                &output
            )
            .is_err(),
            "declared cycle stays rejected"
        );
    }
}

#[test]
fn retained_rehearsal_input_allows_explicit_rejection_without_weakening_guards() {
    let data: Value = serde_json::from_str(include_str!(
        "fixtures/free-prd-finalization/retained-validation-input.json"
    ))
    .unwrap();
    let output = json!({"decisions":data["sourceIds"].as_array().unwrap().iter().map(|id|
        json!({"ref":id,"verdict":"reject","reason":"Already covered or conflicts with milestone order","appliedTo":[],"removes":[]})
    ).collect::<Vec<_>>(), "edits":[]});
    squad_protocol::bass_ackwards_prd::validate_output(
        &WorkKind::BassAckwardsPrdFinalize,
        &data,
        &output,
    )
    .expect("retained input is finalizable without accepting unsafe additions");
    let mut missing = output.clone();
    missing["decisions"].as_array_mut().unwrap().pop();
    assert!(
        squad_protocol::bass_ackwards_prd::validate_output(
            &WorkKind::BassAckwardsPrdFinalize,
            &data,
            &missing,
        )
        .is_err(),
        "every supplied addition still needs an explicit decision"
    );
}

#[derive(Clone)]
struct BoundedFinalizationAnswers(std::sync::Arc<std::sync::atomic::AtomicBool>);
impl Respond for BoundedFinalizationAnswers {
    fn respond(&self, request: &HttpRequest) -> ResponseTemplate {
        let body: Value = serde_json::from_slice(&request.body).unwrap();
        let data = extract_data(body["messages"][1]["content"].as_str().unwrap());
        if data.get("additions").is_some() && self.0.load(std::sync::atomic::Ordering::SeqCst) {
            return raw_sse(format!(
                "{}{}data: [DONE]\r\n\r\n",
                event(
                    json!({"id":GENERATION,"model":MODEL,"choices":[{"index":0,"delta":{"content":"{\"decisions\":[],\"edits\":[]}"},"finish_reason":"stop"}]})
                ),
                event(
                    json!({"choices":[],"usage":{"prompt_tokens":11,"completion_tokens":17,"total_tokens":28,"cost":0.0}})
                )
            ));
        }
        Answers.respond(request)
    }
}

#[tokio::test]
async fn finalization_stops_after_two_free_bindings_and_retries_only_retained_checkpoint() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let fail = Arc::new(AtomicBool::new(true));
    let mut f = Fixture::with_answers(BoundedFinalizationAnswers(fail.clone())).await;
    let session_id = "01900000-0000-7000-8000-000000000023";
    let session_root = f._dir.path().join("saved user's root");
    f.config.data_dir = session_root.join("sessions").join(session_id);
    let h = Harness::new(&f);
    h.store
        .call(move |db| {
            db.execute_batch(
                "CREATE TABLE session_meta(id TEXT PRIMARY KEY,created INTEGER,opened INTEGER)",
            )?;
            db.execute("INSERT INTO session_meta VALUES (?,1,1)", [session_id])?;
            Ok(())
        })
        .unwrap();
    h.store.call(|db| {
        db.execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0\",\"completion\":\"0\"}' WHERE slug!='fixture/member0'", [])?;
        for i in 0..6 {
            db.execute("INSERT INTO models(nick,role,roster_order,requested_slug,resolved_slug,context_length,pricing_json,resolved_at) SELECT ?,'member',?,slug,slug,context_length,pricing_json,fetched_at FROM catalog WHERE slug=?", rusqlite::params![format!("member{i}"), i, format!("fixture/member{i}")])?;
        }
        Ok(())
    }).unwrap();
    h.send("@all $bass_ackwards_prd BOUNDED_FINALIZATION_FREE status page");
    h.pump().await;
    let old = h.state();
    assert_eq!(old.state, BassAckwardsPrdStatus::Failed);
    let partial: bass_ackwards_prd::BassAckwardsPrdReport = h
        .store
        .call(move |db| squad_store::bass_ackwards_prd::get(db, old.contest_id, "report"))
        .unwrap();
    let command = format!(
        "squad --data-dir '{}' --resume '{session_id}'",
        session_root.to_string_lossy().replace('\'', "'\"'\"'")
    );
    assert!(
        partial.markdown.contains(&command),
        "saved partial must reopen its exact session, not a fresh room: {}",
        partial.markdown
    );
    assert!(
        partial
            .markdown
            .contains(&format!("Room ID: `main`. PRD ID: `{}`", old.contest_id))
    );
    assert!(
        partial
            .markdown
            .contains(&format!("Session ID: `{session_id}`"))
    );
    assert!(
        partial
            .markdown
            .contains("Final must-have additions were not decided or applied")
    );
    assert!(partial.markdown.contains("### Failure details"));
    assert!(partial.markdown.contains("missing decision"));
    assert!(partial.markdown.contains("rejections/prd"));
    let attempts: Vec<String> = h.store.call(move |db| {
        let mut q = db.prepare("SELECT a.model FROM attempts a JOIN work w ON w.work_id=a.work_id WHERE w.contest_id=? AND w.kind='bass_ackwards_prd.finalize' ORDER BY a.started_at")?;
        Ok(q.query_map([old.contest_id.to_string()], |r| r.get(0))?.collect::<rusqlite::Result<Vec<String>>>()?)
    }).unwrap();
    assert_eq!(
        attempts.len(),
        4,
        "one repair for each of two physical models, not the whole roster"
    );
    let final_work_ids: Vec<String> = h
        .store
        .call(move |db| {
            let mut query = db.prepare(
                "SELECT work_id FROM work WHERE contest_id=? AND kind='bass_ackwards_prd.finalize'",
            )?;
            Ok(query
                .query_map([old.contest_id.to_string()], |row| row.get(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?)
        })
        .unwrap();
    let archives = std::fs::read_dir(f.config.data_dir.join("rejections/prd"))
        .unwrap()
        .map(|entry| {
            serde_json::from_slice::<Value>(&std::fs::read(entry.unwrap().path()).unwrap()).unwrap()
        })
        .filter(|entry| final_work_ids.iter().any(|id| entry["workId"] == *id))
        .collect::<Vec<_>>();
    assert_eq!(
        archives.len(),
        4,
        "every rejected reply, including each last repair, remains private evidence"
    );
    for id in &final_work_ids {
        let mut saved_attempts = archives
            .iter()
            .filter(|entry| entry["workId"] == *id)
            .map(|entry| entry["attempt"].as_u64().unwrap())
            .collect::<Vec<_>>();
        saved_attempts.sort();
        assert_eq!(saved_attempts, vec![1, 2]);
    }
    for archive in &archives {
        assert_eq!(archive["body"], json!("{\"decisions\":[],\"edits\":[]}"));
        assert!(
            archive["rules"]
                .as_str()
                .unwrap()
                .contains("missing decision")
        );
        assert_eq!(archive["bodyTruncated"], json!(false));
        assert_eq!(archive["rulesTruncated"], json!(false));
    }
    h.store
        .call(move |db| {
            for id in final_work_ids {
                let raw: String =
                    db.query_row("SELECT error_json FROM work WHERE work_id=?", [id], |row| {
                        row.get(0)
                    })?;
                let error: ErrorPayload = serde_json::from_str(&raw)?;
                let evidence = &error.recovery.unwrap().details["prdRejectionEvidence"];
                assert!(std::path::Path::new(evidence["path"].as_str().unwrap()).is_file());
                assert!(
                    evidence["rules"]
                        .as_str()
                        .unwrap()
                        .contains("missing decision")
                );
            }
            Ok(())
        })
        .unwrap();
    assert!(
        !attempts.iter().any(|model| model == "fixture/member0"),
        "automatic free recovery cannot select the paid member"
    );
    assert_eq!(
        attempts
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        2
    );
    let (notices, replacement_before_queue): (i64, i64) = h.store.call(move |db| {
        Ok((
            db.query_row("SELECT count(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='PRD_STEP_RETRY' AND json_extract(payload,'$.contestId')=? AND json_extract(payload,'$.text') LIKE '%PRD finalization:%failed: The reply did not clearly accept or reject every proposed change%'", [old.contest_id.to_string()], |r|r.get(0))?,
            db.query_row("SELECT count(*) FROM events retry WHERE retry.kind='system.notice' AND json_extract(retry.payload,'$.code')='PRD_STEP_RETRY' AND json_extract(retry.payload,'$.contestId')=? AND json_extract(retry.payload,'$.text') LIKE '%Replacement attempt 1%' AND EXISTS(SELECT 1 FROM events queued WHERE queued.seq>retry.seq AND queued.kind='work.state' AND json_extract(queued.payload,'$.workId')=json_extract(retry.payload,'$.workId') AND json_extract(queued.payload,'$.status')='queued')", [old.contest_id.to_string()], |r|r.get(0))?,
        ))
    }).unwrap();
    assert_eq!(
        notices, 3,
        "each repair and the one replacement retain their precise cause and purpose"
    );
    h.store.call(move|db| {
        let raw:String=db.query_row("SELECT json_extract(payload,'$.body') FROM events WHERE kind='contest.artifact' AND json_extract(payload,'$.artifactKind')='bass_ackwards_prd.recovery' AND json_extract(payload,'$.contestId')=? ORDER BY seq DESC LIMIT 1",[old.contest_id.to_string()],|r|r.get(0))?;
        let metadata:Value=serde_json::from_str(&raw)?;
        assert_eq!(metadata["seats"][0]["failedModels"].as_array().unwrap().len(),2);
        assert!(squad_store::bass_ackwards_prd::optional::<Value>(db,old.contest_id,"stage_recovery")?.is_none(),"legacy Finalize retains its own lifecycle");
        Ok(())
    }).unwrap();
    assert_eq!(
        replacement_before_queue, 1,
        "a replacement cause must precede its queued timer"
    );
    let replacement_repair_actor: i64 = h.store.call(move |db| Ok(db.query_row(
        "SELECT count(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='PRD_STEP_RETRY' AND json_extract(payload,'$.contestId')=? AND json_extract(payload,'$.text') LIKE 'member1 PRD finalization: attempt 1 failed:%Repair attempt 2%'",
        [old.contest_id.to_string()], |row|row.get(0),
    )?)).unwrap();
    assert_eq!(
        replacement_repair_actor, 1,
        "a judge replacement's repair must name its actual member binding"
    );
    let (question, document, additions): (EventId, Value, Value) = h.store.call(move |db| {
        let raw: String = db.query_row("SELECT id FROM events WHERE kind='bass_ackwards_prd.setup' AND json_extract(payload,'$.contestId')=? ORDER BY seq DESC LIMIT 1", [old.contest_id.to_string()], |r| r.get(0))?;
        Ok((raw.parse().unwrap(), squad_store::bass_ackwards_prd::get(db, old.contest_id, "document")?, squad_store::bass_ackwards_prd::get(db, old.contest_id, "additions")?))
    }).unwrap();
    let source = SavedFollowup {
        mode: FollowupMode::Prd,
        question,
        plan: None,
        final_entries: vec![],
        findings: vec![],
        participants: f.config.agents.iter().map(|a| a.nick.clone()).collect(),
        leader: None,
        summary: false,
        prd_staged: false,
        prd_free_roster: false,
    };
    fail.store(false, Ordering::SeqCst);
    let before = f.fake.captured_bodies().await.len();
    let (frozen_material, frozen_prompt): (Value, Option<PromptRef>) = h.store.call(move |db| {
        let id:String=db.query_row("SELECT work_id FROM work WHERE contest_id=? AND kind='bass_ackwards_prd.finalize' ORDER BY rowid DESC LIMIT 1",[old.contest_id.to_string()],|row|row.get(0))?;
        let work:WorkId=id.parse().unwrap();
        Ok((squad_store::bass_ackwards_prd::get(db,old.contest_id,&format!("work:{work}"))?,squad_store::work::template(db,work)?.unwrap().0.prompt_ref))
    }).unwrap();
    let overrides = f._dir.path().join("changed-prompt-pack");
    std::fs::create_dir_all(&overrides).unwrap();
    std::fs::write(
        overrides.join("bass_ackwards_prd.finalize.md"),
        format!(
            "CHANGED TEMPLATE MUST NOT REPLACE THE SAVED FINALIZER\n{}",
            include_str!("../prompts/bass_ackwards_prd.finalize.md")
        ),
    )
    .unwrap();
    f.config.prompts.directory = Some(overrides);
    f.config.prompts.limits.room_words += 99;
    f.config.prompts.limits.plan_words += 101;
    h.store
        .call(|db| {
            db.execute(
                "UPDATE catalog SET context_length=2000000 WHERE slug='fixture/member2'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    // An explicitly selected paid judge gets a read-only quote for this one
    // retained stage; changing the price class cannot dispatch work by itself.
    drop(h);
    let original_judge = f.config.judge.model.clone();
    f.config.judge.model = "fixture/member0".into();
    let paid = Harness::new(&f);
    let paid_quote = paid
        .router
        .lock()
        .unwrap()
        .process(
            Request::FollowupQuote {
                request_id: EventId::new(),
                source: source.clone(),
            },
            None,
        )
        .unwrap()
        .result;
    if let RequestResult::Internal(InternalResult::FollowupQuote { estimate, approval }) =
        paid_quote
    {
        assert_eq!(estimate.model_calls, 1);
        assert!(estimate.estimated_usd > 0.0 && estimate.reserved_usd > 0.0);
        assert!(approval.is_some());
    } else {
        panic!("paid selection must obtain an exact retained-stage quote: {paid_quote:?}");
    }
    assert_eq!(f.fake.captured_bodies().await.len(), before);
    drop(paid);
    f.config.judge.model = original_judge;
    let h = Harness::new(&f);
    let quote = h
        .router
        .lock()
        .unwrap()
        .process(
            Request::FollowupQuote {
                request_id: EventId::new(),
                source: source.clone(),
            },
            None,
        )
        .unwrap()
        .result;
    assert!(
        !matches!(quote, RequestResult::Rejected { .. }),
        "{quote:?}"
    );
    if let RequestResult::Internal(InternalResult::FollowupQuote { estimate, .. }) = &quote {
        assert_eq!(
            estimate.model_calls, 1,
            "only the retained finalization is quoted"
        );
        assert_eq!(estimate.estimated_usd, 0.0);
        assert_eq!(estimate.reserved_usd, 0.0);
    } else {
        panic!("expected exact stage quote: {quote:?}");
    }
    assert_eq!(
        f.fake.captured_bodies().await.len(),
        before,
        "quoting a retained stage is read only"
    );
    let start = h
        .router
        .lock()
        .unwrap()
        .process(
            Request::FollowupStart {
                request_id: EventId::new(),
                source,
            },
            None,
        )
        .unwrap()
        .result;
    assert!(
        !matches!(start, RequestResult::Rejected { .. }),
        "{start:?}"
    );
    h.pump().await;
    let current = h.state();
    assert_eq!(current.state, BassAckwardsPrdStatus::Complete);
    assert_ne!(current.contest_id, old.contest_id);
    let (kinds, retained_document, retained_additions): (Vec<String>, Value, Value) = h
        .store
        .call(move |db| {
            let mut q = db.prepare("SELECT kind FROM work WHERE contest_id=?")?;
            Ok((
                q.query_map([current.contest_id.to_string()], |r| r.get(0))?
                    .collect::<rusqlite::Result<Vec<_>>>()?,
                squad_store::bass_ackwards_prd::get(db, current.contest_id, "version:2")?,
                squad_store::bass_ackwards_prd::get(db, current.contest_id, "additions")?,
            ))
        })
        .unwrap();
    assert_eq!(
        kinds,
        vec!["bass_ackwards_prd.finalize"],
        "no earlier stage can run again"
    );
    assert_eq!(retained_document, document);
    assert_eq!(retained_additions, additions);
    h.store.call(move |db| {
        let id:String=db.query_row("SELECT work_id FROM work WHERE contest_id=? AND kind='bass_ackwards_prd.finalize'",[current.contest_id.to_string()],|row|row.get(0))?;
        let (work,binding)=squad_store::work::template(db,id.parse().unwrap())?.unwrap();
        let material:Value=squad_store::bass_ackwards_prd::get(db,current.contest_id,&format!("work:{id}"))?;
        for field in ["system","user","data","words","visible"] {
            assert_eq!(material[field],frozen_material[field],"saved finalizer {field} must survive template and room-setting changes byte for byte");
        }
        assert_eq!(work.prompt_ref,frozen_prompt,"the original prompt provenance stays frozen");
        assert_eq!(work.max_output_tokens,Some(frozen_material["visible"].as_u64().unwrap() as u32));
        assert_eq!(material["model"]["id"],json!(binding.model));
        assert_eq!(material["contextLength"],json!(2000000));
        Ok(())
    }).unwrap();
    assert_eq!(f.fake.captured_bodies().await.len(), before + 1);
    let remaining = h
        .store
        .call(move |db| {
            let setup = squad_store::bass_ackwards_prd::setup(db, old.contest_id)?;
            squad_core::router::bass_ackwards_prd::retained_finalization_for_source(
                db,
                None,
                &setup.end_result,
                setup.today.as_deref(),
            )
        })
        .unwrap();
    assert_eq!(
        remaining, None,
        "a successful retained finalization retires old checkpoints"
    );
    f.assert_ledger();
}

struct FinalizationThenFailedHumanApply;
impl Respond for FinalizationThenFailedHumanApply {
    fn respond(&self, request: &HttpRequest) -> ResponseTemplate {
        let body: Value = serde_json::from_slice(&request.body).unwrap();
        let data = extract_data(body["messages"][1]["content"].as_str().unwrap());
        if data.get("notes").is_some()
            || data.get("additions").is_some() && body["model"] == "fixture/judge"
        {
            return raw_sse(format!(
                "{}{}data: [DONE]\r\n\r\n",
                event(
                    json!({"id":GENERATION,"model":MODEL,"choices":[{"index":0,"delta":{"content":"{}"},"finish_reason":"stop"}]})
                ),
                event(
                    json!({"choices":[],"usage":{"prompt_tokens":11,"completion_tokens":17,"total_tokens":28,"cost":0.0}})
                )
            ));
        }
        Answers.respond(request)
    }
}

#[tokio::test]
async fn completed_finalization_is_not_reoffered_when_later_human_note_application_fails() {
    let f = Fixture::with_answers(FinalizationThenFailedHumanApply).await;
    let h = Harness::new(&f);
    h.store.call(|db| {
        db.execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0\",\"completion\":\"0\"}'", [])?;
        for i in 0..6 {
            db.execute("INSERT INTO models(nick,role,roster_order,requested_slug,resolved_slug,context_length,pricing_json,resolved_at) SELECT ?,'member',?,slug,slug,context_length,pricing_json,fetched_at FROM catalog WHERE slug=?", rusqlite::params![format!("member{i}"), i, format!("fixture/member{i}")])?;
        }
        Ok(())
    }).unwrap();
    h.send("/set PRD_HUMAN_REVIEW 1");
    h.send("@all $bass_ackwards_prd BOUNDED_FINALIZATION_FREE status page with alerts");
    h.pump().await;
    assert_eq!(h.state().state, BassAckwardsPrdStatus::AwaitingHuman);
    h.send("/answer Include the operator's deployment constraints");
    h.send("/continue");
    h.pump().await;
    let state = h.state();
    assert_eq!(state.state, BassAckwardsPrdStatus::Failed);
    let (completed, failed, retained): (i64,i64,Option<ContestId>) = h.store.call(move |db| {
        let setup = squad_store::bass_ackwards_prd::setup(db,state.contest_id)?;
        Ok((db.query_row("SELECT count(*) FROM work WHERE contest_id=? AND kind='bass_ackwards_prd.finalize' AND status='completed'", [state.contest_id.to_string()], |r|r.get(0))?, db.query_row("SELECT count(*) FROM work WHERE contest_id=? AND kind='bass_ackwards_prd.finalize' AND status='failed'", [state.contest_id.to_string()], |r|r.get(0))?, squad_core::router::bass_ackwards_prd::retained_finalization_for_source(db,None,&setup.end_result,setup.today.as_deref())?))
    }).unwrap();
    assert_eq!(completed, 1);
    assert_eq!(
        failed, 1,
        "the earlier failed judge must not override the completed finalization"
    );
    assert_eq!(
        retained, None,
        "the missing human-note application cannot become a finalization-only retry"
    );
    f.assert_ledger();
}

#[test]
fn captured_free_finalization_accepts_real_reply_and_preserves_immutable_guards() {
    let fixture: Value = serde_json::from_str(include_str!(
        "fixtures/free-prd-finalization/live-r2-accepted-input.json"
    ))
    .unwrap();
    let output = validation::json_object(include_str!(
        "fixtures/free-prd-finalization/live-r2-accepted.reply.txt"
    ))
    .unwrap();
    let kind = WorkKind::BassAckwardsPrdFinalize;
    let data = &fixture["data"];
    assert_eq!(fixture["finishReasons"], json!(["stop"]));
    squad_protocol::bass_ackwards_prd::validate_output(&kind, data, &output).unwrap();
    assert!(
        squad_agents::agents::bass_ackwards_prd::prose_words(&output)
            <= fixture["words"].as_u64().unwrap() as usize
    );
    assert!(
        squad_core::orchestrator::bass_ackwards_prd::quality_findings(&kind, data, &output)
            .is_empty()
    );

    let mut changed = output.clone();
    let key = data["document"]["milestones"][0]["phases"][0]["lineItems"][0]["key"].clone();
    changed["edits"]
        .as_array_mut()
        .unwrap()
        .push(json!({"op":"setText","key":key,"field":"text","value":"Changed existing text"}));
    assert_eq!(
        squad_protocol::bass_ackwards_prd::validate_output(&kind, data, &changed)
            .unwrap_err()
            .message,
        "final assembly changed existing text"
    );
    let mut missing = output;
    missing["decisions"].as_array_mut().unwrap().pop();
    assert!(squad_protocol::bass_ackwards_prd::validate_output(&kind, data, &missing).is_err());
}

#[tokio::test]
async fn prd_cost_receipt_wait_is_named_before_result_without_repeating_generation() {
    let f = Fixture::new().await;
    Mock::given(method("GET")).and(path("/api/v1/generation"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":{"native_tokens_prompt":11,"native_tokens_completion":17,"total_cost":0.0}})).set_delay(Duration::from_millis(30)))
        .mount(&f.fake.server).await;
    let h = Harness::new(&f);
    h.send("@all $bass_ackwards_prd NO_COST_RECEIPT status page");
    h.pump().await;
    assert_eq!(h.state().state, BassAckwardsPrdStatus::Complete);
    let (pending,done,bad_order):(i64,i64,i64)=h.store.call(|db| Ok((
        db.query_row("SELECT count(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='COST_RECEIPT_WAIT'",[],|r|r.get(0))?,
        db.query_row("SELECT count(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='COST_RECEIPT_DONE'",[],|r|r.get(0))?,
        db.query_row("SELECT count(*) FROM events e JOIN work w ON w.work_id=json_extract(e.payload,'$.workId') WHERE e.kind='system.notice' AND json_extract(e.payload,'$.code')='COST_RECEIPT_DONE' AND e.seq>=w.completed_event_seq",[],|r|r.get(0))?,
    ))).unwrap();
    assert!(pending > 0);
    assert_eq!(pending, done);
    assert_eq!(bad_order, 0);
    assert_eq!(
        f.fake.captured_bodies().await.len(),
        28,
        "cost lookup must not regenerate a reply"
    );
    f.assert_ledger();
}

#[tokio::test]
async fn prd_participant_wait_names_blocker_once_and_preserves_queued_work() {
    let f = Fixture::new().await;
    let h = Harness::new(&f);
    h.send("@member0 finish this earlier reply");
    h.send("@all $bass_ackwards_prd status page");
    for _ in 0..2 {
        let state = h.state();
        assert_eq!(state.state, BassAckwardsPrdStatus::WaitingForParticipants);
        let id = EventId::new();
        h.store
            .commit(id, "fixture-engine".into(), id.to_string(), move |tx, g| {
                squad_core::router::bass_ackwards_prd::drive_move(tx, g, id, state)
            })
            .unwrap();
    }
    let notices:Vec<String>=h.store.call(|db| {
        let mut q=db.prepare("SELECT json_extract(payload,'$.text') FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='PARTICIPANTS_WAIT'")?;
        Ok(q.query_map([],|r|r.get(0))?.collect::<rusqlite::Result<_>>()?)
    }).unwrap();
    assert_eq!(
        notices.len(),
        1,
        "polling the barrier must not duplicate notices"
    );
    assert!(
        notices[0].contains("member0")
            && notices[0].contains("queued")
            && notices[0].contains("No overall time limit")
    );
    assert_eq!(f.fake.captured_bodies().await.len(), 0);
    h.store.call(|db| {db.execute("UPDATE work SET status='cancelled',runnable=0,lease_fence=lease_fence+1 WHERE kind='reply' AND step_id IS NULL",[])?;Ok(())}).unwrap();
    h.pump().await;
    assert_eq!(h.state().state, BassAckwardsPrdStatus::Complete);
}

#[tokio::test]
async fn nancy_participant_gate_wakes_to_name_blocker_without_polling_or_dispatch() {
    let f = Fixture::new().await;
    let h = Harness::new(&f);
    h.send("@member0 finish this earlier reply");
    h.send("@all $negative_nancy --rounds 1 All requests are accepted without authentication.");
    let id: ContestId = h
        .store
        .call(|db| {
            let raw: String = db.query_row(
                "SELECT contest_id FROM contests WHERE kind='negative_nancy'",
                [],
                |r| r.get(0),
            )?;
            Ok(raw.parse().unwrap())
        })
        .unwrap();
    // Normal admission already ran the real engine and published the first wait.
    squad_core::orchestrator::negative_nancy::drive(&mut h.router.lock().unwrap()).unwrap();
    assert!(
        !h.store
            .call(move |db| squad_core::router::negative_nancy::needs_advance(db, id))
            .unwrap(),
        "unchanged blockers must not spin engine receipts"
    );
    let count:i64=h.store.call(|db|Ok(db.query_row("SELECT count(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='PARTICIPANTS_WAIT' AND json_extract(payload,'$.text') LIKE '%member0%'",[],|r|r.get(0))?)).unwrap();
    assert_eq!(count, 1);
    assert_eq!(f.fake.captured_bodies().await.len(), 0);
    h.store.call(|db|{db.execute("UPDATE work SET status='cancelled',runnable=0 WHERE kind='reply' AND step_id IS NULL",[])?;Ok(())}).unwrap();
    assert!(
        h.store
            .call(move |db| squad_core::router::negative_nancy::needs_advance(db, id))
            .unwrap()
    );
}

#[derive(Clone)]
struct RetainedSeatAnswers {
    kind: WorkKind,
    weak_freeze: bool,
    fail: Arc<std::sync::atomic::AtomicBool>,
    counts: Arc<Mutex<BTreeMap<String, usize>>>,
}
impl Respond for RetainedSeatAnswers {
    fn respond(&self, request: &HttpRequest) -> ResponseTemplate {
        use std::sync::atomic::Ordering;
        let body: Value = serde_json::from_slice(&request.body).unwrap();
        let schema = &body["response_format"]["json_schema"]["schema"]["properties"];
        let data = extract_data(body["messages"][1]["content"].as_str().unwrap());
        let matching = match self.kind {
            WorkKind::BassAckwardsPrdDone => schema.get("items").is_some(),
            WorkKind::BassAckwardsPrdFreeze => schema.get("groups").is_some(),
            WorkKind::BassAckwardsPrdTree => schema.get("nodes").is_some(),
            WorkKind::BassAckwardsPrdMerge => schema.get("milestones").is_some(),
            WorkKind::BassAckwardsPrdReview => schema.get("comments").is_some(),
            WorkKind::BassAckwardsPrdRevise => {
                schema.get("decisions").is_some() && data.get("comments").is_some()
            }
            WorkKind::BassAckwardsPrdMustHave => schema.get("additions").is_some(),
            WorkKind::BassAckwardsPrdApply => schema.get("applied").is_some(),
            _ => false,
        };
        if matching && self.fail.load(Ordering::SeqCst) {
            let model = body["model"].as_str().unwrap();
            let mut counts = self.counts.lock().unwrap();
            let count = counts.entry(model.into()).or_default();
            *count += 1;
            let failed = self.kind.new_mode_judge()
                || model == "fixture/member0"
                || (model == "fixture/member1" && *count > 1);
            if failed {
                return streaming("{}", "stop");
            }
        }
        if matching
            && self.kind == WorkKind::BassAckwardsPrdFreeze
            && self.weak_freeze
            && !self.fail.load(Ordering::SeqCst)
        {
            return streaming(&json!({"groups":[{"text":data["items"][0]["test"],"sourceRefs":data["items"].as_array().unwrap().iter().map(|item|item["ref"].clone()).collect::<Vec<_>>()}]}).to_string(),"stop");
        }
        Answers.respond(request)
    }
}

#[tokio::test]
async fn every_retained_prd_stage_retries_failed_seats_with_exact_inputs_and_keeps_siblings() {
    use std::sync::atomic::{AtomicBool, Ordering};
    for failed_kind in [
        WorkKind::BassAckwardsPrdDone,
        WorkKind::BassAckwardsPrdFreeze,
        WorkKind::BassAckwardsPrdTree,
        WorkKind::BassAckwardsPrdMerge,
        WorkKind::BassAckwardsPrdRevise,
        WorkKind::BassAckwardsPrdApply,
    ] {
        let fail = Arc::new(AtomicBool::new(true));
        let mut f = Fixture::with_answers(RetainedSeatAnswers {
            kind: failed_kind.clone(),
            weak_freeze: false,
            fail: fail.clone(),
            counts: Arc::default(),
        })
        .await;
        f.config.agents.truncate(4);
        let h = Harness::new(&f);
        h.store.call(|db| {
            db.execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0\",\"completion\":\"0\"}'",[])?;
            for i in 0..4 {db.execute("INSERT INTO models(nick,role,roster_order,requested_slug,resolved_slug,context_length,pricing_json,resolved_at) SELECT ?,'member',?,slug,slug,context_length,pricing_json,fetched_at FROM catalog WHERE slug=?",rusqlite::params![format!("member{i}"),i,format!("fixture/member{i}")])?;}
            Ok(())
        }).unwrap();
        if failed_kind == WorkKind::BassAckwardsPrdApply {
            h.send("/set PRD_HUMAN_REVIEW 1");
        }
        h.send("@all $bass_ackwards_prd BOUNDED_FINALIZATION_FREE status page");
        h.pump().await;
        if failed_kind == WorkKind::BassAckwardsPrdApply {
            assert_eq!(h.state().state, BassAckwardsPrdStatus::AwaitingHuman);
            h.send("/answer Include the operator's deployment constraints");
            h.send("/continue");
            h.pump().await;
        }
        let old = h.state();
        assert_eq!(
            old.state,
            BassAckwardsPrdStatus::Failed,
            "{failed_kind:?}: {old:?}"
        );
        let (question,checkpoint):(EventId,Value)=h.store.call(move|db| {
            let id:String=db.query_row("SELECT id FROM events WHERE kind='bass_ackwards_prd.setup' AND json_extract(payload,'$.contestId')=?",[old.contest_id.to_string()],|r|r.get(0))?;
            Ok((id.parse().unwrap(),squad_store::bass_ackwards_prd::get(db,old.contest_id,"stage_recovery")?))
        }).unwrap();
        assert_eq!(
            checkpoint["seats"].as_array().unwrap().len(),
            1,
            "only one logical seat should fail: {failed_kind:?} {checkpoint}"
        );
        let failed_models = checkpoint["seats"][0]["failed_models"].as_array().unwrap();
        assert_eq!(
            failed_models.len(),
            2,
            "{failed_kind:?}: exactly one alternate physical binding"
        );
        if !failed_kind.new_mode_judge() {
            assert_eq!(
                checkpoint["accepted"].as_array().unwrap().len(),
                3,
                "accepted siblings must remain available"
            );
        }
        let before = f.fake.captured_bodies().await.len();
        fail.store(false, Ordering::SeqCst);
        if failed_kind == WorkKind::BassAckwardsPrdApply {
            h.send("/set PRD_HUMAN_REVIEW 0");
        }
        let mut source = SavedFollowup {
            mode: FollowupMode::Prd,
            question,
            plan: None,
            final_entries: vec![],
            findings: vec![],
            participants: f.config.agents.iter().map(|a| a.nick.clone()).collect(),
            leader: None,
            summary: false,
            prd_staged: false,
            prd_free_roster: true,
        };
        if failed_kind == WorkKind::BassAckwardsPrdDone {
            source.participants.truncate(3);
        }
        drop(h);
        let original_judge = f.config.judge.model.clone();
        f.config.judge.model = "fixture/member3".into();
        f.db().execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}' WHERE slug='fixture/member3'",[]).unwrap();
        let paid = Harness::new(&f);
        let mut paid_source = source.clone();
        paid_source.prd_free_roster = false;
        let paid_quote = paid
            .router
            .lock()
            .unwrap()
            .process(
                Request::FollowupQuote {
                    request_id: EventId::new(),
                    source: paid_source,
                },
                None,
            )
            .unwrap()
            .result;
        let RequestResult::Internal(InternalResult::FollowupQuote {
            estimate: paid_estimate,
            approval: Some(_),
        }) = paid_quote
        else {
            panic!("{failed_kind:?} exact paid quote: {paid_quote:?}")
        };
        assert!(paid_estimate.estimated_usd > 0. && paid_estimate.reserved_usd > 0.);
        assert_eq!(
            f.fake.captured_bodies().await.len(),
            before,
            "paid quote cannot dispatch"
        );
        let held: i64 = f
            .db()
            .query_row(
                "SELECT COALESCE(SUM(amount_micros),0) FROM reservations",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(held, 0, "read-only quote cannot reserve or spend");
        drop(paid);
        if failed_kind == WorkKind::BassAckwardsPrdApply {
            f.config.judge.model = original_judge.clone();
            f.db().execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}' WHERE slug='fixture/judge'",[]).unwrap();
            let retry_paid = Harness::new(&f);
            let mut paid_source = source.clone();
            paid_source.prd_free_roster = false;
            let quote = retry_paid
                .router
                .lock()
                .unwrap()
                .process(
                    Request::FollowupQuote {
                        request_id: EventId::new(),
                        source: paid_source,
                    },
                    None,
                )
                .unwrap()
                .result;
            let RequestResult::Internal(InternalResult::FollowupQuote {
                estimate,
                approval: Some(_),
            }) = quote
            else {
                panic!("paid-only replacement quote: {quote:?}")
            };
            assert!(
                estimate.estimated_usd > 0.,
                "a failed paid selection may choose another paid binding, never silently change to a free binding"
            );
            assert_eq!(f.fake.captured_bodies().await.len(), before);
            drop(retry_paid);
            f.db().execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0\",\"completion\":\"0\"}' WHERE slug='fixture/judge'",[]).unwrap();
        }
        f.config.judge.model = original_judge;
        f.db().execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0\",\"completion\":\"0\"}' WHERE slug='fixture/member3'",[]).unwrap();
        let h = Harness::new(&f);
        let quote = h
            .router
            .lock()
            .unwrap()
            .process(
                Request::FollowupQuote {
                    request_id: EventId::new(),
                    source: source.clone(),
                },
                None,
            )
            .unwrap()
            .result;
        let RequestResult::Internal(InternalResult::FollowupQuote { estimate, .. }) = quote else {
            panic!("{failed_kind:?} quote: {quote:?}")
        };
        assert_eq!(estimate.reserved_usd, 0.);
        assert_eq!(
            f.fake.captured_bodies().await.len(),
            before,
            "quote is read-only"
        );
        let started = h
            .router
            .lock()
            .unwrap()
            .process(
                Request::FollowupStart {
                    request_id: EventId::new(),
                    source,
                },
                None,
            )
            .unwrap()
            .result;
        assert!(
            !matches!(started, RequestResult::Rejected { .. }),
            "{failed_kind:?}: {started:?}"
        );
        h.pump().await;
        let current = h.state();
        assert_eq!(
            current.state,
            BassAckwardsPrdStatus::Complete,
            "{failed_kind:?}: {current:?}"
        );
        let checkpoint_after = checkpoint.clone();
        h.store.call(move|db| {
            let setup=squad_store::bass_ackwards_prd::setup(db,current.contest_id)?;
            assert_eq!(setup.participants.len(),4,"original participant/quorum semantics are frozen");
            assert_eq!(setup.human_review,failed_kind==WorkKind::BassAckwardsPrdApply,"human policy is frozen even if room setting changed");
            let copied:Value=squad_store::bass_ackwards_prd::get(db,current.contest_id,"retained_stage_checkpoint")?;
            assert_eq!(copied,checkpoint_after,"body/author/failed-history retention");
            let raw:String=db.query_row("SELECT json_extract(payload,'$.body') FROM events WHERE kind='contest.artifact' AND json_extract(payload,'$.artifactKind')='bass_ackwards_prd.recovery' AND json_extract(payload,'$.contestId')=? ORDER BY seq DESC LIMIT 1",[old.contest_id.to_string()],|r|r.get(0))?;
            let metadata:Value=serde_json::from_str(&raw)?;
            assert_eq!(metadata["seats"][0]["failedModels"],copied["seats"][0]["failed_models"],"UI receives only the current logical seat's binding history");
            assert!(metadata["missing"].as_str().unwrap().contains("missing") || metadata["missing"].as_str().unwrap().contains("not applied"));
            let mut q=db.prepare("SELECT work_id FROM work WHERE contest_id=? AND kind=?")?;
            let ids=q.query_map(rusqlite::params![current.contest_id.to_string(),serde_json::to_value(&failed_kind)?.as_str().unwrap()],|r|r.get::<_,String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
            assert_eq!(ids.len(),1,"completed siblings must never dispatch again");
            let plan:String=db.query_row("SELECT plan_json FROM contests WHERE contest_id=?",[current.contest_id.to_string()],|r|r.get(0))?;
            let plan:Value=serde_json::from_str(&plan)?;
            let schema_bytes = bass_ackwards_prd::output_schema(&failed_kind).unwrap().to_string().len();
            let exact_input=copied["seats"][0]["material"]["system"].as_str().unwrap().len()+copied["seats"][0]["material"]["user"].as_str().unwrap().len()+schema_bytes+squad_agents::context::schema_wire_bound(schema_bytes as u64) as usize+160; // rendered input once plus schema, its wire escaping bound and two-message framing
            assert_eq!(plan["settings"]["stepInputBounds"][serde_json::to_value(&failed_kind)?.as_str().unwrap()],json!(exact_input),"rendered projection bytes must be quoted exactly once");
            let first_ordinal:i64=db.query_row("SELECT MIN(s.ordinal) FROM contest_steps s JOIN work w ON w.step_id=s.step_id WHERE w.contest_id=?",[current.contest_id.to_string()],|r|r.get(0))?;
            let expected_ordinal=match failed_kind {WorkKind::BassAckwardsPrdDone=>1,WorkKind::BassAckwardsPrdFreeze=>2,WorkKind::BassAckwardsPrdTree=>3,WorkKind::BassAckwardsPrdMerge=>4,WorkKind::BassAckwardsPrdRevise=>6,WorkKind::BassAckwardsPrdApply=>10,_=>unreachable!()};
            assert_eq!(first_ordinal,expected_ordinal,"no earlier PRD stage may dispatch again");
            let material:Value=squad_store::bass_ackwards_prd::get(db,current.contest_id,&format!("work:{}",ids[0]))?;
            for field in ["system","user","data","words","visible"] {assert_eq!(material[field],copied["seats"][0]["material"][field],"exact retained {field}");}
            let recovered:ContestId=squad_store::bass_ackwards_prd::get(db,old.contest_id,"stage_recovered_by")?;
            assert_eq!(recovered,current.contest_id);
            Ok(())
        }).unwrap();
        f.assert_ledger();
    }
}

#[tokio::test]
async fn optional_prd_review_and_must_have_failures_keep_existing_skip_policy() {
    for failed_kind in [
        WorkKind::BassAckwardsPrdReview,
        WorkKind::BassAckwardsPrdMustHave,
    ] {
        let mut f = Fixture::with_answers(RetainedSeatAnswers {
            kind: failed_kind.clone(),
            weak_freeze: false,
            fail: Arc::new(std::sync::atomic::AtomicBool::new(true)),
            counts: Arc::default(),
        })
        .await;
        f.config.agents.truncate(4);
        let h = Harness::new(&f);
        h.send("@all $bass_ackwards_prd status page");
        h.pump().await;
        let state = h.state();
        assert_eq!(
            state.state,
            BassAckwardsPrdStatus::Complete,
            "{failed_kind:?}: {state:?}"
        );
        h.store
            .call(move |db| {
                assert!(
                    squad_store::bass_ackwards_prd::optional::<Value>(
                        db,
                        state.contest_id,
                        "stage_recovery"
                    )?
                    .is_none()
                );
                let count: i64 = db.query_row(
                    "SELECT count(*) FROM work WHERE contest_id=? AND kind=? AND status='failed'",
                    rusqlite::params![
                        state.contest_id.to_string(),
                        serde_json::to_value(&failed_kind)?.as_str().unwrap()
                    ],
                    |r| r.get(0),
                )?;
                assert_eq!(
                    count, 1,
                    "optional member remains skipped after its own repair"
                );
                Ok(())
            })
            .unwrap();
        f.assert_ledger();
    }
}

#[tokio::test]
async fn unusable_retained_grouping_keeps_both_checkpoints_and_current_recovery_visible() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let fail = Arc::new(AtomicBool::new(true));
    let mut f = Fixture::with_answers(RetainedSeatAnswers {
        kind: WorkKind::BassAckwardsPrdFreeze,
        weak_freeze: true,
        fail: fail.clone(),
        counts: Arc::default(),
    })
    .await;
    f.config.agents.truncate(3);
    let h = Harness::new(&f);
    h.store.call(|db| {
        db.execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0\",\"completion\":\"0\"}'",[])?;
        for i in 0..3 {db.execute("INSERT INTO models(nick,role,roster_order,requested_slug,resolved_slug,context_length,pricing_json,resolved_at) SELECT ?,'member',?,slug,slug,context_length,pricing_json,fetched_at FROM catalog WHERE slug=?",rusqlite::params![format!("member{i}"),i,format!("fixture/member{i}")])?;}
        Ok(())
    }).unwrap();
    h.send("@all $bass_ackwards_prd BOUNDED_FINALIZATION_FREE status page");
    h.pump().await;
    let old = h.state();
    assert_eq!(old.state, BassAckwardsPrdStatus::Failed);
    let question:EventId=h.store.call(move|db| {let id:String=db.query_row("SELECT id FROM events WHERE kind='bass_ackwards_prd.setup' AND json_extract(payload,'$.contestId')=?",[old.contest_id.to_string()],|r|r.get(0))?;Ok(id.parse().unwrap())}).unwrap();
    let source = SavedFollowup {
        mode: FollowupMode::Prd,
        question,
        plan: None,
        final_entries: vec![],
        findings: vec![],
        participants: f.config.agents.iter().map(|a| a.nick.clone()).collect(),
        leader: None,
        summary: false,
        prd_staged: false,
        prd_free_roster: true,
    };
    fail.store(false, Ordering::SeqCst);
    let result = h
        .router
        .lock()
        .unwrap()
        .process(
            Request::FollowupStart {
                request_id: EventId::new(),
                source: source.clone(),
            },
            None,
        )
        .unwrap()
        .result;
    assert!(
        !matches!(result, RequestResult::Rejected { .. }),
        "{result:?}"
    );
    h.pump().await;
    let current = h.state();
    assert_eq!(current.state, BassAckwardsPrdStatus::Failed);
    assert_eq!(
        current.terminal_reason.as_ref().unwrap().as_str(),
        "no_shared_done"
    );
    h.store.call(move|db| {
        assert!(squad_store::bass_ackwards_prd::optional::<ContestId>(db,old.contest_id,"stage_recovered_by")?.is_none(),"schema success must not retire an unusable stage");
        let checkpoint:Value=squad_store::bass_ackwards_prd::get(db,current.contest_id,"stage_recovery")?;
        assert_eq!(checkpoint["seats"].as_array().unwrap().len(),1);
        let notices:i64=db.query_row("SELECT count(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='PRD_STAGE_STOPPED' AND json_extract(payload,'$.contestId')=?",[current.contest_id.to_string()],|r|r.get(0))?;
        assert_eq!(notices,1,"the current result must expose its recovery choices");
        assert_eq!(squad_core::router::bass_ackwards_prd::retained_stage_for_source(db,Some(&source),"unused",None)?,Some(current.contest_id));
        Ok(())
    }).unwrap();
}

fn saved_done_siblings(h: &Harness, ids: Vec<WorkId>) -> Vec<Value> {
    h.store.call(move|db| {
        ids.into_iter().map(|id| {
            let (seq,attempt,raw):(i64,u32,String)=db.query_row("SELECT w.completed_event_seq,w.attempt,e.payload FROM work w JOIN events e ON e.seq=w.completed_event_seq WHERE w.work_id=? AND w.status='completed'",[id.to_string()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
            Ok(json!({"workId":id,"completedSeq":seq,"attempt":attempt,"artifact":serde_json::from_str::<Value>(&raw)?}))
        }).collect()
    }).unwrap()
}

#[tokio::test]
async fn historical_prd_checkpoint_does_not_blacklist_quota_only_bindings() {
    for with_reset in [false, true] {
        let f = Fixture::new().await;
        let h = Harness::new(&f);
        h.send("@all $bass_ackwards_prd BOUNDED_FINALIZATION_FREE status page");
        h.pump_until(Some(BassAckwardsPrdStatus::DefiningDone))
            .await;
        h.advance_once();
        let assigned = h.assigned_work();
        let sibling_ids = vec![assigned["member4"], assigned["member5"]];
        for wid in &sibling_ids {
            h.execute_work(*wid).await;
        }
        let siblings = saved_done_siblings(&h, sibling_ids.clone());
        let contest = h.state().contest_id;
        let current = assigned.clone();
        h.store.call(move|db| {
        let reset=(chrono::Utc::now()+chrono::Duration::hours(1)).timestamp_millis();
        for (nick,code,status,message,prior) in [
            ("member0",ErrorCode::RATE_LIMITED,Some(429),Some(json!({"error":{"message":"free-models-per-day-high-balance","metadata":if with_reset {json!({"quota_reset_ms":reset})}else{json!({})}}}).to_string()),vec![]),
            ("member1",ErrorCode::RATE_LIMITED,Some(429),Some(json!({"error":{"message":"Account quota exhausted","metadata":if with_reset {json!({"limit_source":"openrouter_free_tier_daily","quota_reset_ms":reset})}else{json!({"limit_source":"openrouter_free_tier_daily"})}}}).to_string()),vec!["fixture/previous-genuine-failure"]),
            ("member2",ErrorCode::MODE_INVALID_OUTPUT,None,None,vec![]),
            ("member3",ErrorCode::RATE_LIMITED,Some(429),Some(json!({"error":{"message":"Rate limit exceeded: requests-per-minute","metadata":{"headers":{"X-RateLimit-Reset":reset.to_string()}}}}).to_string()),vec![]),
        ] {
            let wid=current[nick];
            let error:ErrorPayload=serde_json::from_value(json!({"code":code,"text":"Historical saved seat failure","retryable":false,"workId":wid,"contestId":contest,"providerStatus":status,"providerMessage":message}))?;
            let allowance=nick=="member0" || nick=="member1";
            assert_eq!(squad_protocol::free_quota::is_allowance_refusal(&error),allowance,"classification must not depend on a reset");
            assert_eq!(squad_protocol::free_quota::reset_at(&error,chrono::Utc::now().timestamp_millis()).is_some(),with_reset && allowance);
            if allowance && !with_reset {
                let raw:Value=serde_json::from_str(error.provider_message.as_ref().unwrap())?;
                assert!(raw.pointer("/error/metadata/quota_reset_ms").is_none());
                assert!(raw.pointer("/error/metadata/headers/X-RateLimit-Reset").is_none());
            }
            // Reproduce a saved legacy terminal snapshot, then use the real barrier.
            // Writing stage_recovery directly would bypass the faulty classifier.
            db.execute("UPDATE work SET status='failed',runnable=0,attempt=1,error_json=?,scheduling_meta=json_set(scheduling_meta,'$.failedModels',json(?)) WHERE work_id=?",rusqlite::params![serde_json::to_string(&error)?,serde_json::to_string(&prior)?,wid.to_string()])?;
        }
        Ok(())
    }).unwrap();
        h.advance_once();
        assert_eq!(h.state().state, BassAckwardsPrdStatus::Failed);
        h.store.call(move|db| {
        let checkpoint:Value=squad_store::bass_ackwards_prd::get(db,contest,"stage_recovery")?;
        let metadata:String=db.query_row("SELECT json_extract(payload,'$.body') FROM events WHERE kind='contest.artifact' AND json_extract(payload,'$.artifactKind')='bass_ackwards_prd.recovery' AND json_extract(payload,'$.contestId')=? ORDER BY seq DESC LIMIT 1",[contest.to_string()],|r|r.get(0))?;
        let metadata:Value=serde_json::from_str(&metadata)?;
        for (target,expected) in [
            ("member0",json!([])),
            ("member1",json!(["fixture/previous-genuine-failure"])),
            ("member2",json!(["fixture/member2"])),
            ("member3",json!(["fixture/member3"])),
        ] {
            let seat=checkpoint["seats"].as_array().unwrap().iter().find(|seat|seat["target"]==target).unwrap();
            assert_eq!(seat["failed_models"],expected,"{target}, with_reset={with_reset}: account quota must not exhaust a model or erase genuine prior history");
            let ui=metadata["seats"].as_array().unwrap().iter().find(|seat|seat["target"]==target).unwrap();
            assert_eq!(ui["failedModels"],expected,"the visible recovery choices use the same classification");
        }
        let accepted=checkpoint["accepted"].as_array().unwrap();
        assert_eq!(accepted.len(),2);
        for sibling in &siblings {
            let accepted=accepted.iter().find(|value|value[0]["workId"]==sibling["workId"]).unwrap();
            assert_eq!(accepted[1],sibling["artifact"]["body"],"accepted sibling bytes are retained");
            assert_eq!(accepted[0]["target"],sibling["artifact"]["actor"],"accepted sibling author is retained");
        }
        Ok(())
    }).unwrap();
        assert_eq!(saved_done_siblings(&h, sibling_ids).len(), 2);
        assert_eq!(
            f.fake.captured_bodies().await.len(),
            2,
            "classifying historical refusals cannot run a model"
        );
        f.assert_ledger();
    }
}
#[derive(Clone)]
struct MixedPrdQuotaAnswers {
    with_reset: bool,
    raw_quota_response: Arc<Mutex<Option<Value>>>,
    saw_invalid: Arc<std::sync::atomic::AtomicBool>,
    invalid_calls: Arc<std::sync::atomic::AtomicUsize>,
    quota_sent: Arc<std::sync::atomic::AtomicBool>,
    reset: Arc<Mutex<Option<chrono::DateTime<chrono::Utc>>>>,
}
impl Respond for MixedPrdQuotaAnswers {
    fn respond(&self, request: &HttpRequest) -> ResponseTemplate {
        use std::sync::atomic::Ordering;
        let body: Value = serde_json::from_slice(&request.body).unwrap();
        assert!(
            body["response_format"]["json_schema"]["schema"]["properties"]
                .get("items")
                .is_some(),
            "this rehearsal must stop before any later PRD generation"
        );
        let model = body["model"].as_str().unwrap();
        if model == "fixture/member0" && !self.quota_sent.swap(true, Ordering::SeqCst) {
            let mut metadata = json!({"limit_source":"openrouter_free_tier_daily","headers":{"X-RateLimit-Remaining":"0"}});
            if self.with_reset {
                let reset = chrono::Utc::now() + chrono::Duration::seconds(5);
                *self.reset.lock().unwrap() = Some(reset);
                metadata["headers"]["X-RateLimit-Reset"] =
                    reset.timestamp_millis().to_string().into();
            }
            let raw = json!({"error":{"code":429,"message":"Rate limit exceeded: free-models-per-day-high-balance.","metadata":metadata}});
            *self.raw_quota_response.lock().unwrap() = Some(raw.clone());
            return ResponseTemplate::new(429).set_body_json(raw);
        }
        let invalid =
            model == "fixture/member1" && self.invalid_calls.fetch_add(1, Ordering::SeqCst) < 2;
        if invalid {
            self.saw_invalid.store(true, Ordering::SeqCst);
        }
        let answer = if invalid {
            json!({})
        } else {
            json!({"items":[{"localId":"a","test":"Public page is reachable","verifiedBy":"HTTP request"},{"localId":"b","test":"Outage alerts reach operators","verifiedBy":"Simulated outage"},{"localId":"c","test":"History persists after restart","verifiedBy":"Restart test"}]})
        };
        // The one explicitly priced sibling is a synthetic positive-cost control.
        // Every request stays on the loopback fake; the account spends nothing.
        let cost = if model == "fixture/member2" {
            0.000045
        } else {
            0.
        };
        let response = raw_sse(format!(
            "{}{}data: [DONE]\r\n\r\n",
            event(
                json!({"id":GENERATION,"model":model,"choices":[{"index":0,"delta":{"content":answer.to_string()},"finish_reason":"stop"}]})
            ),
            event(
                json!({"choices":[],"usage":{"prompt_tokens":11,"completion_tokens":17,"total_tokens":28,"cost":cost}})
            )
        ));
        if invalid && self.invalid_calls.load(Ordering::SeqCst) == 1 {
            response.set_delay(Duration::from_secs(1))
        } else {
            response
        }
    }
}

/// Simulate elapsed time without waiting an hour or changing model/work outcomes.
/// Only the normalized receipt and reset controls move, by the same offset.
fn expire_normalized_prd_quota_for_test(h: &Harness, quota_work: WorkId) {
    h.store
        .call(move |db| {
            let (work, binding) = squad_store::work::template(db, quota_work)?.unwrap();
            let template_before = serde_json::to_value((&work, &binding))?;
            let contest = work.contest_id.unwrap();
            let material: Value =
                squad_store::bass_ackwards_prd::get(db, contest, &format!("work:{quota_work}"))?;
            let cost_before = squad_core::router::bass_ackwards_prd::stage_accounting(db, contest)?;
            let (raw, meta): (String, String) = db.query_row(
                "SELECT error_json,scheduling_meta FROM work WHERE work_id=?",
                [quota_work.to_string()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            let mut error: ErrorPayload = serde_json::from_str(&raw)?;
            assert!(squad_protocol::free_quota::is_allowance_refusal(&error));
            let mut message: Value =
                serde_json::from_str(error.provider_message.as_ref().unwrap())?;
            let received = message["error"]["metadata"]["quota_received_ms"]
                .as_i64()
                .unwrap();
            let reset = message["error"]["metadata"]["quota_reset_ms"]
                .as_i64()
                .unwrap();
            assert_eq!(
                message["error"]["metadata"]["quota_reset_fallback"],
                json!(true)
            );
            assert_eq!(
                reset - received,
                3_600_000,
                "missing reset is normalized to the anchored one-hour fallback"
            );
            assert!(squad_store::free_quota::active(db, chrono::Utc::now())?.is_some());
            let original_message = message.clone();
            let offset = reset - chrono::Utc::now().timestamp_millis() + 1_000;
            message["error"]["metadata"]["quota_received_ms"] = (received - offset).into();
            message["error"]["metadata"]["quota_reset_ms"] = (reset - offset).into();
            let mut restored = message.clone();
            restored["error"]["metadata"]["quota_received_ms"] = received.into();
            restored["error"]["metadata"]["quota_reset_ms"] = reset.into();
            assert_eq!(
                restored, original_message,
                "only the two normalized clock controls may change"
            );
            error.provider_message = Some(message.to_string());
            db.execute(
                "UPDATE work SET error_json=? WHERE work_id=?",
                rusqlite::params![serde_json::to_string(&error)?, quota_work.to_string()],
            )?;
            assert!(
                squad_store::free_quota::active(db, chrono::Utc::now())?.is_none(),
                "normal scheduler sees the anchored pause expire"
            );
            assert_eq!(
                serde_json::to_value(squad_store::work::template(db, quota_work)?.unwrap())?,
                template_before,
                "clock simulation cannot change the binding or logical work"
            );
            let after_meta: String = db.query_row(
                "SELECT scheduling_meta FROM work WHERE work_id=?",
                [quota_work.to_string()],
                |r| r.get(0),
            )?;
            assert_eq!(
                after_meta, meta,
                "binding budget and failure history stay unchanged"
            );
            assert_eq!(
                squad_store::bass_ackwards_prd::get::<Value>(
                    db,
                    contest,
                    &format!("work:{quota_work}")
                )?,
                material
            );
            assert_eq!(
                squad_core::router::bass_ackwards_prd::stage_accounting(db, contest)?,
                cost_before,
                "clock simulation cannot change billed cost"
            );
            Ok(())
        })
        .unwrap();
}

#[tokio::test]
async fn mixed_prd_quota_resumes_same_seat_while_real_failure_alone_replaces_and_bills_once() {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    for with_reset in [true, false] {
        let answers = MixedPrdQuotaAnswers {
            with_reset,
            raw_quota_response: Arc::default(),
            saw_invalid: Arc::new(AtomicBool::new(false)),
            invalid_calls: Arc::new(AtomicUsize::new(0)),
            quota_sent: Arc::new(AtomicBool::new(false)),
            reset: Arc::default(),
        };
        let mut f = Fixture::with_answers(answers.clone()).await;
        f.config.agents.truncate(4);
        let h = Harness::new(&f);
        h.store.call(|db| {
        db.execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0\",\"completion\":\"0\"}' WHERE slug!='fixture/member2'",[])?;
        for i in 0..4 {db.execute("INSERT INTO models(nick,role,roster_order,requested_slug,resolved_slug,context_length,pricing_json,resolved_at) SELECT ?,'member',?,slug,slug,context_length,pricing_json,fetched_at FROM catalog WHERE slug=?",rusqlite::params![format!("member{i}"),i,format!("fixture/member{i}")])?;}
        Ok(())
    }).unwrap();
        h.send("@all $bass_ackwards_prd current mixed quota regression status page");
        h.pump_until(Some(BassAckwardsPrdStatus::DefiningDone))
            .await;
        h.advance_once();
        let original = h.assigned_work();
        let sibling_ids = vec![original["member2"], original["member3"]];
        for wid in &sibling_ids {
            h.execute_work(*wid).await;
        }
        let siblings = saved_done_siblings(&h, sibling_ids.clone());
        // Start the genuine-invalid call before triggering quota. Its delayed answer
        // settles while the account is paused, as a concurrent real room can do.
        tokio::join!(h.execute_work(original["member1"]), async {
            tokio::time::timeout(Duration::from_secs(10), async {
                while !answers.saw_invalid.load(Ordering::SeqCst) {
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
            })
            .await
            .expect("the genuine failure must be in flight before quota");
            h.execute_work(original["member0"]).await;
        });
        let paused = h.assigned_work();
        assert_ne!(
            paused["member0"], original["member0"],
            "quota owns a resumable continuation"
        );
        assert_eq!(
            paused["member1"], original["member1"],
            "the concurrent genuine failure keeps its own one repair"
        );
        let paused_zero = paused["member0"];
        let contest = h.state().contest_id;
        h.store
            .call(move |db| {
                let (_, binding) = squad_store::work::template(db, paused_zero)?.unwrap();
                assert_eq!(
                    binding.model.as_str(),
                    "fixture/member0",
                    "quota cannot consume or replace this model"
                );
                assert!(squad_store::free_quota::active(db, chrono::Utc::now())?.is_some());
                let eligible = squad_store::leases::eligible_at(db, chrono::Utc::now())?;
                assert!(
                    eligible.is_empty(),
                    "all queued free work waits for the account reset"
                );
                let raw: String = db.query_row(
                    "SELECT scheduling_meta FROM work WHERE work_id=?",
                    [paused_zero.to_string()],
                    |r| r.get(0),
                )?;
                assert_eq!(
                    serde_json::from_str::<Value>(&raw)?
                        .get("failedModels")
                        .cloned()
                        .unwrap_or_else(|| json!([])),
                    json!([])
                );
                assert!(
                    squad_store::bass_ackwards_prd::optional::<Value>(
                        db,
                        contest,
                        "stage_recovery"
                    )?
                    .is_none(),
                    "current quota remains a pause, not a failed checkpoint"
                );
                Ok(())
            })
            .unwrap();
        h.advance_once();
        assert_eq!(h.state().state, BassAckwardsPrdStatus::DefiningDone);
        assert_eq!(saved_done_siblings(&h, sibling_ids.clone()), siblings);
        assert_eq!(
            f.fake.captured_bodies().await.len(),
            4,
            "no hidden account-quota retries or sibling reruns"
        );
        if with_reset {
            let reset = answers.reset.lock().unwrap().unwrap();
            let wait = (reset - chrono::Utc::now()).to_std().unwrap_or_default()
                + Duration::from_millis(50);
            tokio::time::sleep(wait).await;
        } else {
            let raw = answers.raw_quota_response.lock().unwrap().clone().unwrap();
            assert!(
                raw.pointer("/error/metadata/quota_reset_ms").is_none(),
                "the server body itself has no reset"
            );
            assert!(
                raw.pointer("/error/metadata/headers/X-RateLimit-Reset")
                    .is_none()
            );
            assert!(answers.reset.lock().unwrap().is_none());
            expire_normalized_prd_quota_for_test(&h, original["member0"]);
            assert_eq!(
                saved_done_siblings(&h, sibling_ids.clone()),
                siblings,
                "the test clock step cannot alter completed outputs"
            );
        }
        h.execute_work(original["member1"]).await; // real invalid-output repair also fails
        let resumed = h.assigned_work();
        assert_eq!(
            resumed["member0"], paused["member0"],
            "quota continuation remains the same saved work"
        );
        assert_ne!(
            resumed["member1"], original["member1"],
            "only the genuinely failing logical seat changes model"
        );
        let replaced = resumed["member1"];
        let replacement_model = h
            .store
            .call(move |db| {
                let (work, binding) = squad_store::work::template(db, replaced)?.unwrap();
                assert_eq!(work.target, Target::Member(nick("member1")));
                assert!(
                    ["fixture/member0", "fixture/member3"].contains(&binding.model.as_str()),
                    "a free failure cannot silently pick the priced sibling"
                );
                let failed: String = db.query_row(
                "SELECT json_extract(scheduling_meta,'$.failedModels') FROM work WHERE work_id=?",
                [replaced.to_string()],
                |r| r.get(0),
            )?;
                assert_eq!(
                    serde_json::from_str::<Value>(&failed)?,
                    json!(["fixture/member1"])
                );
                Ok(binding.model.to_string())
            })
            .unwrap();
        h.execute_work(resumed["member0"]).await;
        h.execute_work(resumed["member1"]).await;
        h.advance_once();
        assert_eq!(h.state().state, BassAckwardsPrdStatus::FreezingDone);
        assert_eq!(
            saved_done_siblings(&h, sibling_ids.clone()),
            siblings,
            "completed sibling identity, attempt and bytes survive pause and replacement"
        );
        let bodies = f.fake.captured_bodies().await;
        assert_eq!(bodies.len(), 7);
        for (model, count) in [
            (
                "fixture/member0",
                2 + usize::from(replacement_model == "fixture/member0"),
            ),
            ("fixture/member1", 2),
            ("fixture/member2", 1),
            (
                "fixture/member3",
                1 + usize::from(replacement_model == "fixture/member3"),
            ),
        ] {
            assert_eq!(
                bodies.iter().filter(|body| body["model"] == model).count(),
                count,
                "{model}: no accidental rerun"
            );
        }
        let billed = sibling_ids[0];
        let (epoch,usage):(u64,UsageRecord)=h.store.call(move|db| {
        let epoch:i64=db.query_row("SELECT epoch FROM work WHERE work_id=?",[billed.to_string()],|r|r.get(0))?;
        let seq:i64=db.query_row("SELECT seq FROM events WHERE kind='usage.record' AND json_extract(payload,'$.workId')=? ORDER BY seq DESC LIMIT 1",[billed.to_string()],|r|r.get(0))?;
        let EnvelopePayload::UsageRecord(record)=squad_store::events::at(db,seq)?.content else {unreachable!()};
        Ok((u64::try_from(epoch).unwrap(),record))
    }).unwrap();
        let stop_result = h.send("/stop");
        assert!(
            matches!(stop_result, RequestResult::Accepted { .. }),
            "{stop_result:?}"
        );
        assert_eq!(h.state().state, BassAckwardsPrdStatus::Stopped);
        let quota_origin = original["member0"];
        let frozen_hold=h.store.call(move|db| {
            let raw:String=db.query_row("SELECT scheduling_meta FROM work WHERE work_id=?",[quota_origin.to_string()],|r|r.get(0))?;
            let meta:Value=serde_json::from_str(&raw)?;
            let frozen=meta["attemptReservationMicros"].as_i64().unwrap();
            assert!(frozen>0,"the mixed-price fixture has a conservative shared step reservation");
            let mut q=db.prepare("SELECT work_id,attempt,unresolved,amount_micros FROM reservations ORDER BY reservation_id")?;
            let holds=q.query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,i64>(1)?,r.get::<_,bool>(2)?,r.get::<_,i64>(3)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
            assert_eq!(holds,vec![(quota_origin.to_string(),1,true,frozen)],"STOP releases every unstarted hold and preserves only the unreceipted quota attempt");
            Ok(frozen)
        }).unwrap();
        let ledger_before=h.store.call(|db|Ok(db.query_row("SELECT SUM(spent_micros),SUM(reserved_micros),SUM(unknown_calls) FROM spend_daily",[],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,i64>(1)?,r.get::<_,i64>(2)?)))?)).unwrap();
        assert_eq!(ledger_before, (45, frozen_hold, 1));
        for _ in 0..2 {
            squad_core::router::executor::account(
                &h.store,
                ExecutorKey::Member(nick("member2")),
                epoch,
                usage.clone(),
                200000000,
            )
            .unwrap();
        }
        let ledger_after=h.store.call(|db|Ok(db.query_row("SELECT SUM(spent_micros),SUM(reserved_micros),SUM(unknown_calls) FROM spend_daily",[],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,i64>(1)?,r.get::<_,i64>(2)?)))?)).unwrap();
        assert_eq!(
            ledger_after, ledger_before,
            "receipt replay must preserve spent, held budget and unresolved count exactly"
        );
        h.store.call(move|db| {
            let (attempts,cost,unknown):(i64,i64,i64)=db.query_row("SELECT count(*),COALESCE(SUM(reported_cost_micros),0),COALESCE(SUM(unresolved),0) FROM attempts WHERE contest_id=?",[contest.to_string()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
            let mut q=db.prepare("SELECT work_id,attempt,model,provider_request_id,reported_cost_micros,unresolved,outcome FROM attempts WHERE contest_id=? ORDER BY started_at,work_id,attempt")?;
            let diagnostics=q.query_map([contest.to_string()],|r|Ok((r.get::<_,String>(0)?,r.get::<_,i64>(1)?,r.get::<_,String>(2)?,r.get::<_,Option<String>>(3)?,r.get::<_,Option<i64>>(4)?,r.get::<_,bool>(5)?,r.get::<_,String>(6)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
            assert_eq!((attempts,cost,unknown),(7,45,1),"with_reset={with_reset}: one attempt per wire request; the synthetic provider receipt settles once: {diagnostics:?}");
            // Schema28 preserves missing billing metadata as unknown, rather
            // than manufacturing a zero-cost provider receipt for a refusal.
            let pending=diagnostics.iter().filter(|row|row.5).collect::<Vec<_>>();
            assert_eq!(pending.len(),1,"all six answered calls remain settled");
            assert_eq!(pending[0].0,quota_origin.to_string());
            assert_eq!(pending[0].1,1);
            assert_eq!(pending[0].2,"fixture/member0");
            assert!(pending[0].3.is_none() && pending[0].4.is_none());
            assert_eq!(pending[0].6,"failed");
            assert!(diagnostics.iter().filter(|row|!row.5).all(|row|row.3.is_some() && row.4.is_some()));
            let switches:i64=db.query_row("SELECT count(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='MODEL_FAILOVER'",[],|r|r.get(0))?;
            assert_eq!(switches,1,"only the genuine failure replaces its binding");
            // Independent test clock step: exercise the public five-minute
            // lost-ID grace contract without rewriting any attempt timestamp.
            let after_grace=chrono::Utc::now()+chrono::Duration::minutes(6);
            assert_eq!(squad_store::accounting::finalize_lost_ids(db,after_grace)?,vec![(quota_origin,frozen_hold)]);
            let (reported,estimated,settled,unresolved):(Option<i64>,Option<f64>,Option<i64>,bool)=db.query_row("SELECT reported_cost_micros,estimated_cost_usd,settled_cost_micros,unresolved FROM attempts WHERE work_id=? AND attempt=1",[quota_origin.to_string()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)))?;
            assert_eq!(reported,None,"a conservative estimate is never a provider receipt");
            assert_eq!(estimated,Some(frozen_hold as f64/1e6));
            assert_eq!((settled,unresolved),(Some(frozen_hold),false));
            let ledger=||db.query_row("SELECT SUM(spent_micros),SUM(reserved_micros),SUM(unknown_calls) FROM spend_daily",[],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,i64>(1)?,r.get::<_,i64>(2)?)));
            assert_eq!(ledger()?,(45+frozen_hold,0,0));
            assert!(squad_store::accounting::finalize_lost_ids(db,after_grace)?.is_empty(),"grace finalization is idempotent");
            assert_eq!(ledger()?,(45+frozen_hold,0,0));
            let known:i64=db.query_row("SELECT SUM(reported_cost_micros) FROM attempts WHERE contest_id=?",[contest.to_string()],|r|r.get(0))?;
            assert_eq!(known,45,"the synthetic paid provider receipt is still counted exactly once");
            Ok(())
        }).unwrap();
        assert_eq!(
            f.fake.captured_bodies().await.len(),
            7,
            "billing receipt replay cannot send another model request"
        );
        f.assert_ledger();
    }
}

#[derive(Clone)]
struct TruncatedFinalizationStream;
impl Respond for TruncatedFinalizationStream {
    fn respond(&self, request: &HttpRequest) -> ResponseTemplate {
        let body: Value = serde_json::from_slice(&request.body).unwrap();
        let data = extract_data(body["messages"][1]["content"].as_str().unwrap());
        if data.get("additions").is_some() {
            return raw_sse(event(
                json!({"id":GENERATION,"model":MODEL,"choices":[{"index":0,"delta":{"content":"{\"decisions\":["},"finish_reason":null}]}),
            ));
        }
        Answers.respond(request)
    }
}

#[tokio::test]
async fn finalization_transport_eof_keeps_exact_partial_reply_private() {
    let f = Fixture::with_answers(TruncatedFinalizationStream).await;
    let h = Harness::new(&f);
    h.send("@all $bass_ackwards_prd status page with alerts");
    h.pump_until(Some(BassAckwardsPrdStatus::Finalizing)).await;
    h.advance_once();
    let wid = *h.assigned_work().values().next().unwrap();
    assert!(
        matches!(
            h.execute_work_result(wid).await,
            Err(squad_agents::agents::ExecutionError::Reader(
                ReaderError::NotRunnable
            ))
        ),
        "a lost result pauses the executor rather than supplying unusable output"
    );
    let files = std::fs::read_dir(f.config.data_dir.join("rejections/prd"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect::<Vec<_>>();
    let archives = files
        .iter()
        .filter_map(|path| {
            let value: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
            (value["workId"] == wid.to_string()).then_some(value)
        })
        .collect::<Vec<_>>();
    assert_eq!(archives.len(), 1);
    let evidence = &archives[0];
    assert_eq!(evidence["body"], "{\"decisions\":[");
    assert!(evidence["finishReason"].is_null());
    assert_eq!(evidence["layer"], "transport");
    assert!(
        evidence["rules"]
            .as_str()
            .unwrap()
            .contains("before completion")
    );
    h.store
        .call(move |db| {
            let failures: i64 = db.query_row(
                "SELECT count(*) FROM attempts WHERE work_id=? AND outcome='failed'",
                [wid.to_string()],
                |row| row.get(0),
            )?;
            assert!(
                failures > 0,
                "the real transport attempt is durably recorded as failed"
            );
            let mut query =
                db.prepare("SELECT payload FROM events WHERE kind IN ('work.state','error')")?;
            for row in query.query_map([], |r| r.get::<_, String>(0))? {
                let value: Value = serde_json::from_str(&row?)?;
                let error = value.get("error").unwrap_or(&value);
                assert!(
                    !serde_json::to_string(error)?.contains("{\\\"decisions\\\":["),
                    "raw transport output stays in the private archive"
                );
            }
            Ok(())
        })
        .unwrap();
}
