#[path = "room_support.rs"]
mod support;
use squad_core::room::RoomHandle;
use squad_protocol::{ErrorCode, OpenMode};
use support::*;
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

#[tokio::test]
async fn inventory_membership_cannot_authorize_either_retirement_gate() {
    for alias in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let server = MockServer::start().await;
        Mock::given(method("GET")).respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":[{"id":"openrouter/free","context_length":200000,"pricing":{"prompt":"0","completion":"0"}}]}))).mount(&server).await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(500))
            .expect(0)
            .mount(&server)
            .await;
        let mut cfg = config(root.path());
        for member in &mut cfg.agents {
            member.model = if alias {
                "~fixture/retired"
            } else {
                "openrouter/free"
            }
            .into();
        }
        cfg.judge.model = cfg.agents[0].model.clone();
        if alias {
            std::fs::create_dir_all(&cfg.data_dir).unwrap();
            let store = squad_store::Store::open(cfg.data_dir.join("squad.db")).unwrap();
            let model=squad_agents::resolver::normalize_catalog(serde_json::json!({"data":[{"id":"openrouter/free","context_length":200000,"pricing":{"prompt":"0","completion":"0"}}]})).unwrap().remove("openrouter/free").unwrap();
            let provider = cfg.openrouter_base_url.clone();
            store
                .call(move |db| {
                    db.execute(
                        "INSERT INTO alias_cache VALUES (?,?,?,?)",
                        rusqlite::params![
                            provider,
                            "~fixture/retired",
                            serde_json::to_string(&model).unwrap(),
                            chrono::Utc::now().timestamp()
                        ],
                    )?;
                    Ok(())
                })
                .unwrap();
        }
        let permitted = client(&server)
            .with_retired_model_for_run("openrouter/free")
            .await
            .unwrap();
        let result = RoomHandle::open_with_launcher(
            cfg,
            "main",
            OpenMode::OneShot,
            permitted,
            &Launcher::default(),
        )
        .await;
        let error = match result {
            Ok(room) => {
                room.shutdown().await.unwrap();
                panic!("inventory-only Keep bypassed gate; alias={alias}")
            }
            Err(error) => error,
        };
        assert_eq!(error.code, ErrorCode::MODEL_UNAVAILABLE);
        assert!(error.message.contains("MODEL_RETIRED"));
        assert!(
            server
                .received_requests()
                .await
                .unwrap()
                .iter()
                .all(|r| r.method == "GET")
        );
    }
}

fn receipt_config(root: &std::path::Path, server: &MockServer) -> squad_protocol::SquadConfig {
    let mut cfg = config(root);
    cfg.openrouter_base_url = format!("{}/", server.uri());
    for seat in &mut cfg.agents {
        seat.model = "openrouter/free".into();
    }
    cfg.judge.model = "openrouter/free".into();
    cfg.budget.daily_max_usd = 1.;
    cfg
}
fn inventory(pricing: serde_json::Value) -> serde_json::Value {
    serde_json::json!({"data":[{"id":"openrouter/free","context_length":200000,"top_provider":{"max_completion_tokens":4096},"pricing":pricing}]})
}
#[tokio::test]
async fn proof_limits_and_unpriced_paid_models_form_no_request() {
    for (pricing, maximum, daily) in [
        (
            serde_json::json!({"prompt":"0.000001","completion":"0.000001"}),
            0.,
            1.,
        ),
        (serde_json::json!({}), 1., 1.),
        (
            serde_json::json!({"prompt":"0.000001","completion":"0.000001"}),
            1.,
            0.,
        ),
        (
            serde_json::json!({"prompt":"0","completion":"0"}),
            f64::NAN,
            1.,
        ),
        (serde_json::json!({"prompt":"0","completion":"0"}), -1., 1.),
    ] {
        let root = tempfile::tempdir().unwrap();
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_json(inventory(pricing)))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(500))
            .expect(0)
            .mount(&server)
            .await;
        let mut cfg = receipt_config(root.path(), &server);
        cfg.budget.daily_max_usd = daily;
        assert!(
            squad_core::prove_retired(
                &cfg,
                "openrouter/free",
                squad_core::retirement::RetiredProofStart {
                    run_id: squad_protocol::WorkId::new().to_string(),
                    caller_ceiling_usd: maximum,
                    approval: None
                }
            )
            .await
            .is_err()
        );
        assert!(
            server
                .received_requests()
                .await
                .unwrap()
                .iter()
                .all(|r| r.method == "GET")
        );
    }
}
// This fixture represents the person explicitly accepting the exact returned review.
async fn explicitly_approved_keep(
    cfg: &squad_protocol::SquadConfig,
    maximum: f64,
) -> Result<String, squad_core::room::RoomError> {
    let run_id = squad_protocol::WorkId::new().to_string();
    let initial = squad_core::prove_retired(
        cfg,
        "openrouter/free",
        squad_core::retirement::RetiredProofStart {
            run_id: run_id.clone(),
            caller_ceiling_usd: maximum,
            approval: None,
        },
    )
    .await;
    if !initial
        .as_ref()
        .err()
        .is_some_and(|error| error.message.contains("Approval required"))
    {
        return initial;
    }
    let store = squad_store::Store::open(cfg.data_dir.join("squad.db")).unwrap();
    let run = run_id.clone();
    let approval=store.call(move |db|{
        let id:String=db.query_row("SELECT approval_id FROM admission_approvals WHERE run_id=? AND accepted=0 ORDER BY rowid DESC LIMIT 1",[run],|r|r.get(0))?;
        Ok(squad_core::admission::lookup_review(db,&id).unwrap().accept(db).unwrap())
    }).unwrap();
    squad_core::prove_retired(
        cfg,
        "openrouter/free",
        squad_core::retirement::RetiredProofStart {
            run_id,
            caller_ceiling_usd: maximum,
            approval: Some(approval),
        },
    )
    .await
}
struct StrictProof;
impl wiremock::Respond for StrictProof {
    fn respond(&self, request: &wiremock::Request) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&request.body).unwrap();
        assert_eq!(body["model"], "openrouter/free");
        assert_eq!(body["provider"]["max_price"]["prompt"].as_f64(), Some(1.));
        let prompt = body["messages"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|m| m["content"].as_str())
            .collect::<String>();
        let probe = squad_agents::readiness::Probe::ALL
            .into_iter()
            .find(|p| prompt.contains(p.prompt()))
            .unwrap();
        let prompt = probe.prompt();
        let content = &prompt[prompt.find('{').unwrap()..=prompt.rfind('}').unwrap()];
        ResponseTemplate::new(200).set_body_json(serde_json::json!({"id":uuid::Uuid::new_v4().to_string(),"model":"openrouter/free","usage":{"cost":0.00001},"choices":[{"message":{"content":content}}]}))
    }
}
#[tokio::test]
async fn pending_forged_and_wrong_scope_receipts_never_authorize_but_committed_proof_passes_both_gates()
 {
    let root = tempfile::tempdir().unwrap();
    let server = MockServer::start().await;
    let raw = inventory(serde_json::json!({"prompt":"0.000001","completion":"0.000001"}));
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(raw.clone()))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .respond_with(StrictProof)
        .expect(4)
        .mount(&server)
        .await;
    let mut cfg = receipt_config(root.path(), &server);
    let receipt = explicitly_approved_keep(&cfg, 0.01).await.unwrap();
    let store = squad_store::Store::open(cfg.data_dir.join("squad.db")).unwrap();
    let catalog = squad_agents::resolver::normalize_catalog(raw).unwrap();
    assert!(
        squad_core::retirement::approved_models(&cfg, &store, &catalog)
            .unwrap()
            .is_empty()
    );
    let roster = serde_json::json!({"members":[],"judge":"openrouter/free","keep_receipt":receipt});
    assert!(
        squad_core::retirement::commit_roster(
            &cfg,
            roster.clone(),
            Some(("openrouter/free", "forged"))
        )
        .is_err()
    );
    assert!(
        squad_core::retirement::saved_roster(&cfg.data_dir)
            .unwrap()
            .is_none()
    );
    // A pending proof cannot open even with transport metadata permission.
    let pending = RoomHandle::open_with_launcher(
        cfg.clone(),
        "main",
        OpenMode::OneShot,
        client(&server),
        &Launcher::default(),
    )
    .await;
    assert!(pending.is_err());
    squad_core::retirement::commit_roster(
        &cfg,
        roster.clone(),
        Some(("openrouter/free", &receipt)),
    )
    .unwrap();
    // Repeating the same commit is idempotent and never repeats model calls.
    squad_core::retirement::commit_roster(&cfg, roster, Some(("openrouter/free", &receipt)))
        .unwrap();
    assert_eq!(
        squad_core::retirement::approved_models(&cfg, &store, &catalog)
            .unwrap()
            .len(),
        1
    );
    let mut wrong = cfg.clone();
    wrong.openrouter_base_url.push_str("other/");
    assert!(
        squad_core::retirement::approved_models(&wrong, &store, &catalog)
            .unwrap()
            .is_empty()
    );
    let mut drift = catalog.clone();
    drift.get_mut("openrouter/free").unwrap().output_limit = 32;
    assert!(
        squad_core::retirement::approved_models(&cfg, &store, &drift)
            .unwrap()
            .is_empty()
    );
    let row=store.call(|db|Ok(db.query_row("SELECT COUNT(*),SUM(settled_cost_micros),SUM(state='unknown') FROM admission_starts WHERE start_id IN (SELECT value FROM retirement_proofs,json_each(attempts_json))",[],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,i64>(1)?,r.get::<_,i64>(2)?)))?)).unwrap();
    assert_eq!(row, (4, 40, 0));
    let direct = RoomHandle::open_with_launcher(
        cfg.clone(),
        "main",
        OpenMode::OneShot,
        client(&server),
        &Launcher::default(),
    )
    .await
    .unwrap();
    direct.shutdown().await.unwrap();
    let model = catalog["openrouter/free"].clone();
    let provider = cfg.openrouter_base_url.clone();
    store
        .call(move |db| {
            db.execute(
                "INSERT INTO alias_cache VALUES (?,?,?,?)",
                rusqlite::params![
                    provider,
                    "~fixture/retired",
                    serde_json::to_string(&model).unwrap(),
                    chrono::Utc::now().timestamp()
                ],
            )?;
            Ok(())
        })
        .unwrap();
    for seat in &mut cfg.agents {
        seat.model = "~fixture/retired".into();
    }
    cfg.judge.model = "~fixture/retired".into();
    let alias = RoomHandle::open_with_launcher(
        cfg,
        "main",
        OpenMode::OneShot,
        client(&server),
        &Launcher::default(),
    )
    .await
    .unwrap();
    alias.shutdown().await.unwrap();
    assert_eq!(
        server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .filter(|r| r.method == "POST")
            .count(),
        4
    );
}

#[tokio::test]
async fn failed_strict_identity_billing_and_remaining_cap_checks_never_form_a_followup_request() {
    for failure in ["contract", "identity", "billing", "remaining"] {
        let root = tempfile::tempdir().unwrap();
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_json(inventory(
                serde_json::json!({"prompt":"0.000001","completion":"0.000001"}),
            )))
            .mount(&server)
            .await;
        let prompt = squad_agents::readiness::Probe::Ballot.prompt();
        let content = if failure == "contract" {
            "not a ballot"
        } else {
            &prompt[prompt.find('{').unwrap()..=prompt.rfind('}').unwrap()]
        };
        let mut response = serde_json::json!({"id":"offline-bill","model":if failure=="identity"{"another/model"}else{"openrouter/free"},"usage":{"cost":if failure=="remaining"{0.006}else{0.00001}},"choices":[{"message":{"content":content}}]});
        if failure == "billing" {
            response.as_object_mut().unwrap().remove("usage");
        }
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(response))
            .expect(1)
            .mount(&server)
            .await;
        let cfg = receipt_config(root.path(), &server);
        assert!(
            explicitly_approved_keep(&cfg, 0.006144).await.is_err(),
            "{failure}"
        );
        let diagnostics = squad_store::Store::open(cfg.data_dir.join("squad.db"))
            .unwrap()
            .call(|db| {
                Ok(db
                    .prepare("SELECT ceiling_micros,debited_micros FROM admission_runs")?
                    .query_map([], |r| {
                        Ok((r.get::<_, Option<i64>>(0)?, r.get::<_, i64>(1)?))
                    })?
                    .collect::<Result<Vec<_>, _>>()?)
            })
            .unwrap();
        assert_eq!(
            server
                .received_requests()
                .await
                .unwrap()
                .iter()
                .filter(|r| r.method == "POST")
                .count(),
            1,
            "{failure}; native ceiling/debit: {diagnostics:?}"
        );
        let store = squad_store::Store::open(cfg.data_dir.join("squad.db")).unwrap();
        let catalog = squad_agents::resolver::normalize_catalog(inventory(
            serde_json::json!({"prompt":"0.000001","completion":"0.000001"}),
        ))
        .unwrap();
        assert!(
            squad_core::retirement::approved_models(&cfg, &store, &catalog)
                .unwrap()
                .is_empty()
        );
    }
}

#[tokio::test]
async fn no_ping_headless_open_accepts_committed_alias_pin_without_discovery_post() {
    let root = tempfile::tempdir().unwrap();
    let server = MockServer::start().await;
    let raw = inventory(serde_json::json!({"prompt":"0.000001","completion":"0.000001"}));
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(raw.clone()))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .respond_with(StrictProof)
        .mount(&server)
        .await;
    let mut cfg = receipt_config(root.path(), &server);
    cfg.ping.enabled = false;
    cfg.judge.model = "~fixture/kept-judge".into();
    std::fs::create_dir_all(&cfg.data_dir).unwrap();
    let store = squad_store::Store::open(cfg.data_dir.join("squad.db")).unwrap();
    let catalog = squad_agents::resolver::normalize_catalog(raw).unwrap();
    let pin = serde_json::to_string(&catalog["openrouter/free"]).unwrap();
    let provider = cfg.openrouter_base_url.clone();
    store
        .call(move |db| {
            db.execute(
                "INSERT INTO alias_cache VALUES (?,?,?,?)",
                rusqlite::params![
                    provider,
                    "~fixture/kept-judge",
                    pin,
                    chrono::Utc::now().timestamp()
                ],
            )?;
            Ok(())
        })
        .unwrap();
    let receipt = explicitly_approved_keep(&cfg, 0.01).await.unwrap();
    squad_core::retirement::commit_roster(
        &cfg,
        serde_json::json!({"members": cfg.agents.iter().map(|a| serde_json::json!({"model": a.model})).collect::<Vec<_>>(), "judge": cfg.judge.model}),
        Some(("openrouter/free", &receipt)),
    )
    .unwrap();
    let count_posts = || async {
        server
            .received_requests()
            .await
            .unwrap()
            .into_iter()
            .filter(|r| r.method == "POST")
            .count()
    };
    let proof_posts = count_posts().await;
    assert!(proof_posts > 0);
    let room = RoomHandle::open_headless_with_alias_policy(cfg, true)
        .await
        .unwrap();
    assert_eq!(count_posts().await, proof_posts);
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_committed_keep_pins_the_chosen_concrete_model_when_its_alias_moves() {
    let root = tempfile::tempdir().unwrap();
    let server = MockServer::start().await;
    let mut raw = inventory(serde_json::json!({"prompt":"0.000001","completion":"0.000001"}));
    raw["data"].as_array_mut().unwrap().push(serde_json::json!({"id":"fixture/new-paid","context_length":200000,"pricing":{"prompt":"0.000005","completion":"0.000015"}}));
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(raw.clone()))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .respond_with(StrictProof)
        .expect(4)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(wiremock::matchers::body_partial_json(
            serde_json::json!({"model":"openrouter/free","stream":true}),
        ))
        .respond_with(
            ResponseTemplate::new(404).set_body_json(
                serde_json::json!({"error":{"code":404,"message":"Model not found"}}),
            ),
        )
        .with_priority(1)
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(wiremock::matchers::body_partial_json(serde_json::json!({"model":"~fixture/moving"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"id":"gen-unapproved-alias", "model":"fixture/new-paid", "choices":[{"message":{"content":"ok"}}], "usage":{"cost":0.00001}})))
        .with_priority(1).expect(0).mount(&server).await;
    let mut cfg = receipt_config(root.path(), &server);
    std::fs::create_dir_all(&cfg.data_dir).unwrap();
    for seat in &mut cfg.agents {
        seat.model = "~fixture/moving".into();
    }
    cfg.judge.model = "~fixture/moving".into();
    let store = squad_store::Store::open(cfg.data_dir.join("squad.db")).unwrap();
    let catalog = squad_agents::resolver::normalize_catalog(raw).unwrap();
    let old = catalog["openrouter/free"].clone();
    let provider = cfg.openrouter_base_url.clone();
    store
        .call(move |db| {
            db.execute(
                "INSERT INTO alias_cache VALUES (?,?,?,?)",
                rusqlite::params![
                    provider,
                    "~fixture/moving",
                    serde_json::to_string(&old).unwrap(),
                    chrono::Utc::now().timestamp()
                ],
            )?;
            Ok(())
        })
        .unwrap();
    let receipt = explicitly_approved_keep(&cfg, 0.01).await.unwrap();
    squad_core::retirement::commit_roster(&cfg,serde_json::json!({"members":cfg.agents.iter().map(|a|serde_json::json!({"model":a.model})).collect::<Vec<_>>(),"judge":cfg.judge.model}),Some(("openrouter/free",&receipt))).unwrap();
    let new = catalog["fixture/new-paid"].clone();
    store
        .call(move |db| {
            db.execute(
                "UPDATE alias_cache SET model_json=? WHERE alias='~fixture/moving'",
                [serde_json::to_string(&new).unwrap()],
            )?;
            Ok(())
        })
        .unwrap();
    let launcher = Launcher::default();
    let room = RoomHandle::open_with_launcher(
        cfg.clone(),
        "main",
        OpenMode::OneShot,
        client(&server),
        &launcher,
    )
    .await
    .unwrap();
    let actual = launcher
        .store
        .lock()
        .unwrap()
        .as_ref()
        .unwrap()
        .call(|db| {
            Ok(db.query_row(
                "SELECT resolved_slug FROM models WHERE role='judge'",
                [],
                |r| r.get::<_, String>(0),
            )?)
        })
        .unwrap();
    // A rejected kept model must not repair its original alias, even after the
    // provider and mutable cache have moved it to a paid identity.
    let rejected = catalog["openrouter/free"].clone();
    store
        .call(move |db| {
            db.execute(
                "UPDATE alias_cache SET model_json=? WHERE alias='~fixture/moving'",
                [serde_json::to_string(&rejected).unwrap()],
            )?;
            Ok(())
        })
        .unwrap();
    let kept_client = launcher.client.lock().unwrap().as_ref().unwrap().clone();
    use futures::StreamExt;
    use squad_agents::openrouter::{ChatRequest, DeadlineClass, ExecutionPolicy};
    let events = kept_client
        .stream(
            ChatRequest {
                model: "openrouter/free".into(),
                messages: vec![],
                visible_ceiling: 16,
                published_output_limit: 1024,
                supports_reasoning: false,
                supports_structured_output: false,
                reasoning_effort: squad_protocol::config::ReasoningEffort::Low,
                reasoning_explicit: false,
                response_format: None,
                policy: ExecutionPolicy::SingleAttempt(DeadlineClass::Executor),
            },
            tokio_util::sync::CancellationToken::new(),
        )
        .collect::<Vec<_>>()
        .await;
    assert!(!events.is_empty());
    let posts = server
        .received_requests()
        .await
        .unwrap()
        .into_iter()
        .filter(|r| r.method == "POST")
        .collect::<Vec<_>>();
    assert_eq!(
        posts.len(),
        5,
        "automatic repair sent an unapproved identity request"
    );
    assert!(posts.iter().all(
        |r| serde_json::from_slice::<serde_json::Value>(&r.body).unwrap()["model"]
            == "openrouter/free"
    ));
    let cached: String = store.call(|db| Ok(db.query_row("SELECT json_extract(model_json,'$.id') FROM alias_cache WHERE alias='~fixture/moving'", [], |row|row.get(0))?)).unwrap();
    assert_eq!(
        cached, "openrouter/free",
        "repair changed the kept alias cache"
    );
    room.shutdown().await.unwrap();
    assert_eq!(
        actual, "openrouter/free",
        "Keep silently followed the moved alias"
    );

    store
        .call(|db| {
            db.execute("UPDATE retirement_proofs SET created=0", [])?;
            Ok(())
        })
        .unwrap();
    let expired = RoomHandle::open_with_launcher(
        cfg.clone(),
        "main",
        OpenMode::OneShot,
        client(&server),
        &Launcher::default(),
    )
    .await;
    assert!(
        expired
            .as_ref()
            .err()
            .is_some_and(|error| error.retired_model() == Some("openrouter/free")),
        "Expired Keep followed the moved alias"
    );
    for error in [
        squad_core::retirement::prepare(&cfg).await.err(),
        squad_core::ping::diagnose(&cfg).await.err(),
    ] {
        assert_eq!(
            error
                .expect("expired pin bypassed public preflight")
                .retired_model(),
            Some("openrouter/free")
        );
    }
    assert_eq!(
        server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .filter(|r| r.method == "POST")
            .count(),
        5
    );
}

#[tokio::test]
async fn zero_cost_proof_obeys_the_existing_free_admission_rule_after_paid_budget_is_exhausted() {
    let root = tempfile::tempdir().unwrap();
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(inventory(
            serde_json::json!({"prompt":"0","completion":"0"}),
        )))
        .mount(&server)
        .await;
    let mut cfg = receipt_config(root.path(), &server);
    cfg.budget.daily_max_usd = 0.;
    std::fs::create_dir_all(&cfg.data_dir).unwrap();
    let store = squad_store::Store::open(cfg.data_dir.join("squad.db")).unwrap();
    store
        .call(|db| {
            db.execute(
                "INSERT INTO spend_daily VALUES (?,1000000,0,0)",
                [chrono::Local::now().format("%Y-%m-%d").to_string()],
            )?;
            Ok(())
        })
        .unwrap();
    authorize_retirement(&cfg, &server).await;
    assert!(
        squad_core::retirement::approved_saved_models(
            &cfg,
            &squad_agents::resolver::normalize_catalog(inventory(
                serde_json::json!({"prompt":"0","completion":"0"})
            ))
            .unwrap()
        )
        .unwrap()
        .contains("openrouter/free")
    );
    let daily = store
        .call(|db| {
            squad_store::accounting::daily(db, &chrono::Local::now().format("%Y-%m-%d").to_string())
        })
        .unwrap();
    assert_eq!(
        (
            daily.spent_micros,
            daily.reserved_micros,
            daily.unknown_calls
        ),
        (1000000, 0, 0)
    );
}

#[tokio::test]
async fn unapproved_keep_above_confirmation_threshold_forms_no_request() {
    let root = tempfile::tempdir().unwrap();
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(inventory(
            serde_json::json!({"prompt":"0.000001","completion":"0.000001"}),
        )))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .respond_with(StrictProof)
        .expect(0)
        .mount(&server)
        .await;
    let mut cfg = receipt_config(root.path(), &server);
    cfg.budget.debate_confirm_usd = 0.;
    let result = squad_core::prove_retired(
        &cfg,
        "openrouter/free",
        squad_core::retirement::RetiredProofStart {
            run_id: squad_protocol::WorkId::new().to_string(),
            caller_ceiling_usd: 0.01,
            approval: None,
        },
    )
    .await;
    assert!(
        server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .all(|request| request.method != "POST")
    );
    assert!(result.is_err(), "unapproved Keep returned a receipt");
}

#[tokio::test]
async fn reopen_and_refusal_loops_never_start_keep_proofs_without_choice() {
    let root = tempfile::tempdir().unwrap();
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(inventory(
            serde_json::json!({"prompt":"0","completion":"0"}),
        )))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&server)
        .await;
    let cfg = receipt_config(root.path(), &server);
    for _ in 0..3 {
        let error = RoomHandle::open_with_launcher(
            cfg.clone(),
            "main",
            OpenMode::OneShot,
            client(&server),
            &Launcher::default(),
        )
        .await
        .err()
        .expect("retired open admitted without a choice");
        assert_eq!(error.retired_model(), Some("openrouter/free"));
    }
    assert!(
        server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .all(|r| r.method != "POST")
    );
}

#[tokio::test]
async fn invalid_keep_ceiling_has_public_finite_nonnegative_cause_without_requests() {
    let root = tempfile::tempdir().unwrap();
    let server = MockServer::start().await;
    for maximum in [f64::NAN, f64::INFINITY, -1.] {
        let error = squad_core::prove_retired(
            &receipt_config(root.path(), &server),
            "openrouter/free",
            squad_core::retirement::RetiredProofStart {
                run_id: squad_protocol::WorkId::new().to_string(),
                caller_ceiling_usd: maximum,
                approval: None,
            },
        )
        .await
        .unwrap_err();
        assert_eq!(error.code, ErrorCode::CONFIG_INVALID);
        assert!(error.message.contains("finite nonnegative"));
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn unknown_keep_probe_is_not_replayed_on_same_durable_run() {
    let root = tempfile::tempdir().unwrap();
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(inventory(
            serde_json::json!({"prompt":"0","completion":"0"}),
        )))
        .mount(&server)
        .await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"id":"gen-lost-receipt","model":"openrouter/free","choices":[{"message":{"content":"unreceipted"}}]}))).expect(1).mount(&server).await;
    let cfg = receipt_config(root.path(), &server);
    let run_id = squad_protocol::WorkId::new().to_string();
    for _ in 0..2 {
        assert!(
            squad_core::prove_retired(
                &cfg,
                "openrouter/free",
                squad_core::retirement::RetiredProofStart {
                    run_id: run_id.clone(),
                    caller_ceiling_usd: 0.,
                    approval: None
                }
            )
            .await
            .is_err()
        );
    }
    let store = squad_store::Store::open(cfg.data_dir.join("squad.db")).unwrap();
    assert_eq!(store.call(|db|Ok(db.query_row("SELECT COUNT(*) FROM admission_starts WHERE state='unknown' AND provider_request_id='gen-lost-receipt'",[],|r|r.get::<_,i64>(0))?)).unwrap(),1);
    assert_eq!(
        server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .filter(|r| r.method == "POST")
            .count(),
        1
    );
}
