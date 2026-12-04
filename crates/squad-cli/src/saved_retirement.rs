//! Plain-terminal saved-roster decisions. The fullscreen application owns its input.
use squad_agents::{openrouter::OpenRouterClient, resolver::Catalog};
use squad_core::room::{RoomError, RoomHandle};
use squad_protocol::{ErrorCode, OpenMode, SquadConfig};

/// Resolve retirement choices before a plain command can start work. Keep is
/// proved under an explicit maximum and committed to this session's ledger.
pub async fn open(
    config: SquadConfig,
    mode: OpenMode,
    interactive: bool,
) -> Result<RoomHandle, RoomError> {
    use std::io::IsTerminal;
    let interactive = interactive
        && std::io::stdin().is_terminal()
        && std::io::stdout().is_terminal()
        && std::io::stderr().is_terminal();
    let client = OpenRouterClient::from_config(&config)
        .map_err(|error| RoomError::new(ErrorCode::CONFIG_INVALID, error.to_string()))?;
    let maximum = crate::retirement_backend::Backend::proof_limit(&config);
    open_with_choice(config, mode, client, |id, inventory| {
        if squad_agents::catalog::retirement::reason(id).is_some() {
            squad_agents::catalog::retirement::choose_with_proof_limit(
                id,
                inventory,
                interactive,
                Some(maximum),
            )
        } else {
            squad_agents::catalog::retirement::choose_missing(id, inventory, interactive)
        }
    })
    .await
}

async fn open_with_choice(
    mut config: SquadConfig,
    mode: OpenMode,
    client: OpenRouterClient,
    mut choose: impl FnMut(&str, &Catalog) -> Result<String, String>,
) -> Result<RoomHandle, RoomError> {
    let mut persisted = config.clone();
    let mut replaced = false;
    loop {
        let refusal = match RoomHandle::open_with_client(
            config.clone(),
            "main",
            mode.clone(),
            client.clone(),
        )
        .await
        {
            Ok(room) => {
                if replaced {
                    let save = (|| {
                        let snapshot = crate::sessions::saved_resolution(&config.data_dir)?;
                        let paid = snapshot.as_ref().is_some_and(|snapshot| {
                            snapshot
                                .members
                                .iter()
                                .chain(std::iter::once(&snapshot.judge))
                                .any(|seat| {
                                    seat.model.as_ref().is_some_and(|model| !model.is_free())
                                })
                        });
                        crate::sessions::remember_selected_config(&persisted, paid)
                    })();
                    if let Err(error) = save {
                        let _ = room.shutdown().await;
                        return Err(error);
                    }
                }
                return Ok(room);
            }
            Err(error) => error,
        };
        let retired = refusal.retired_model();
        let Some(id) = retired
            .or_else(|| refusal.missing_model())
            .map(str::to_owned)
        else {
            return Err(refusal);
        };
        let inventory = client.fetch_catalog().await.ok()
            .and_then(|value| squad_agents::resolver::normalize_catalog(value).ok())
            .ok_or_else(|| RoomError::new(refusal.code,
                format!("{}\nCannot confirm current provider inventory. Run `squad setup`, then retry.", refusal.message)))?;
        if retired.is_none() && (inventory.is_empty() || inventory.contains_key(&id)) {
            return Err(refusal);
        }
        let chosen =
            choose(&id, &inventory).map_err(|notice| RoomError::new(refusal.code, notice))?;
        let selected = inventory
            .get(&chosen)
            .filter(|model| {
                if chosen == id {
                    retired.is_some()
                } else {
                    squad_agents::catalog::retirement::reason(&model.id).is_none()
                }
            })
            .ok_or(refusal.clone())?;
        let snapshot = crate::sessions::saved_resolution(&config.data_dir)?;
        let keep = chosen == id;
        let mut affected = false;
        for (index, member) in config.agents.iter_mut().enumerate() {
            let resolved = snapshot
                .as_ref()
                .and_then(|snapshot| {
                    snapshot.members.iter().find(|seat| {
                        seat.nick == member.nick.as_str() && seat.configured == member.model
                    })
                })
                .and_then(|seat| seat.model.as_ref())
                .is_some_and(|model| model.id == id);
            if member.model == id || resolved {
                member.model = chosen.clone();
                if !keep {
                    if !selected.supports_reasoning() {
                        member.reasoning_effort = None;
                    }
                    persisted.agents[index] = member.clone();
                }
                affected = true;
            }
        }
        let judge_resolved = snapshot.as_ref().is_some_and(|snapshot| {
            snapshot.judge.configured == config.judge.model
                && snapshot
                    .judge
                    .model
                    .as_ref()
                    .is_some_and(|model| model.id == id)
        });
        if config.judge.model == id || judge_resolved {
            config.judge.model = chosen;
            if !keep {
                persisted.judge.model = config.judge.model.clone();
            }
            affected = true;
        }
        if !affected {
            return Err(refusal);
        }
        if keep {
            // Freeze the run to the chosen identity; preserve the saved alias
            // and atomically commit its successful proof receipt.
            let maximum = crate::retirement_backend::Backend::proof_limit(&config);
            let receipt = squad_core::prove_retired(
                &persisted,
                &id,
                squad_core::retirement::RetiredProofStart {
                    run_id: squad_protocol::WorkId::new().to_string(),
                    caller_ceiling_usd: maximum,
                    approval: None,
                },
            )
            .await?;
            let paid = crate::sessions::saved_paid_class(&persisted).unwrap_or(false)
                || !selected.is_free();
            let roster = crate::sessions::roster_value(&persisted, paid)?;
            squad_core::retirement::commit_roster(&persisted, roster, Some((&id, &receipt)))?;
        } else {
            let paid = crate::sessions::saved_paid_class(&persisted).unwrap_or(false)
                || !selected.is_free();
            let roster = crate::sessions::roster_value(&persisted, paid)?;
            squad_core::retirement::commit_roster(&persisted, roster, None)?;
            crate::sessions::remember_selected_config(&persisted, paid)?;
            replaced = true;
        }
    }
}

/// Send/plan adapter: JSON and quiet callers never read a retirement decision.
pub struct Runtime<'a> {
    pub inner: &'a crate::adapter::Runtime,
    pub interactive: bool,
}
impl crate::lifecycle::Runtime for Runtime<'_> {
    type Room = std::sync::Arc<RoomHandle>;
    async fn open(
        &self,
        config: SquadConfig,
        policy: crate::room_api::OpenPolicy,
    ) -> Result<Self::Room, crate::room_api::RoomError> {
        open(config, policy.mode, self.interactive)
            .await
            .map(std::sync::Arc::new)
            .map_err(crate::adapter::error)
    }
    async fn tui(&self, room: &Self::Room) -> Result<(), crate::room_api::RoomError> {
        crate::lifecycle::Runtime::tui(self.inner, room).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{body_partial_json, method},
    };

    #[tokio::test]
    async fn unlisted_saved_member_or_judge_gets_replacement_guidance_without_a_post() {
        for (member, judge) in [
            ("fixture/gone", "fixture/free"),
            ("fixture/free", "fixture/gone"),
        ] {
            let root = tempfile::tempdir().unwrap();
            let server = MockServer::start().await;
            Mock::given(method("GET"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "data": [{"id":"fixture/free","context_length":131072,"pricing":{"prompt":"0","completion":"0"}}]
                })))
                .mount(&server)
                .await;
            let mut config = SquadConfig::load_with_env(
                &squad_protocol::config::LoadOptions {
                    env_file: Some("/dev/null".into()),
                    data_dir: Some(root.path().join("data")),
                    working_dir: root.path().into(),
                    config_dir: None,
                    default_data_dir: root.path().join("data"),
                },
                &BTreeMap::from([
                    (
                        "OPENROUTER_API_KEY".into(),
                        "offline-retirement-fixture".into(),
                    ),
                    ("OPENROUTER_BASE_URL".into(), format!("{}/", server.uri())),
                    ("SQUAD_MODEL_A".into(), member.into()),
                    ("SQUAD_JUDGE_MODEL".into(), judge.into()),
                ]),
            )
            .unwrap();
            config.agents.truncate(1);
            let client = OpenRouterClient::from_config(&config).unwrap();
            let mut prompted = false;
            let result = open_with_choice(config, OpenMode::OneShot, client, |id, inventory| {
                assert_eq!(id, "fixture/gone");
                prompted = true;
                squad_agents::catalog::retirement::choose_missing(id, inventory, false)
            })
            .await;
            assert!(prompted);
            let error = result.err().unwrap();
            assert_eq!(error.code, ErrorCode::CONFIG_INVALID);
            assert!(
                error
                    .message
                    .contains("1. Pick a replacement (recommended, preselected)")
            );
            assert!(error.message.contains("2. Cancel"));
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

    struct StrictProof;
    impl wiremock::Respond for StrictProof {
        fn respond(&self, request: &wiremock::Request) -> ResponseTemplate {
            let body: serde_json::Value = serde_json::from_slice(&request.body).unwrap();
            let text = body["messages"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|m| m["content"].as_str())
                .collect::<String>();
            let probe = squad_agents::readiness::Probe::ALL
                .into_iter()
                .find(|probe| text.contains(probe.prompt()))
                .unwrap();
            let prompt = probe.prompt();
            let content = &prompt[prompt.find('{').unwrap()..=prompt.rfind('}').unwrap()];
            ResponseTemplate::new(200).set_body_json(serde_json::json!({"id":uuid::Uuid::new_v4().to_string(),"model":"openrouter/free","usage":{"cost":0},"choices":[{"message":{"content":content}}]}))
        }
    }
    #[tokio::test]
    async fn staged_decisions_preserve_or_replace_the_exact_saved_seat() {
        for alias in [false, true] {
            for choice in ["replace", "keep", "cancel", "paid-target", "mixed"] {
                if !alias && matches!(choice, "paid-target" | "mixed") {
                    continue;
                }
                let root = tempfile::tempdir().unwrap();
                let server = MockServer::start().await;
                let selected = if alias {
                    "fixture/retired-latest"
                } else {
                    "openrouter/free"
                };
                let mut cfg = SquadConfig::load_with_env(
                    &squad_protocol::config::LoadOptions {
                        env_file: None,
                        data_dir: Some(root.path().join("data")),
                        working_dir: root.path().into(),
                        config_dir: None,
                        default_data_dir: root.path().join("data"),
                    },
                    &BTreeMap::from([
                        (
                            "OPENROUTER_API_KEY".into(),
                            "offline-retirement-fixture".into(),
                        ),
                        ("OPENROUTER_BASE_URL".into(), format!("{}/", server.uri())),
                        ("SQUAD_MODEL_A".into(), selected.into()),
                        ("SQUAD_JUDGE_MODEL".into(), "fixture/free".into()),
                        ("SQUAD_PING".into(), "off".into()),
                    ]),
                )
                .unwrap();
                cfg.agents.truncate(1);
                if choice == "mixed" {
                    let mut second = cfg.agents[0].clone();
                    second.nick = "b".parse().unwrap();
                    second.model = "scaledown/toolcall:free".into();
                    cfg.agents.push(second);
                }
                cfg.budget.daily_max_usd = 0.;
                cfg.alias_cache_ttl_seconds = 0;
                std::fs::create_dir_all(&cfg.data_dir).unwrap();
                let roster = cfg.data_dir.join("session-roster.json");
                let original = serde_json::to_string_pretty(&serde_json::json!({
                    "members":cfg.agents.iter().map(|member|serde_json::json!({"nick":member.nick,"model":member.model,"effort":null})).collect::<Vec<_>>(),
                    "judge":"fixture/free","judge_effort":cfg.judge.reasoning_effort,"paid":false,
                }))
                .unwrap();
                std::fs::write(&roster, &original).unwrap();
                Mock::given(method("GET")).respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":[
                    {"id":"openrouter/free","context_length":131072,"pricing":{"prompt":"0","completion":"0"}},
                    {"id":"fixture/free","context_length":131072,"pricing":{"prompt":"0","completion":"0"}},
                    {"id":"aaa/paid","context_length":131072,"pricing":{"prompt":"1","completion":"1"}},
                    {"id":"scaledown/toolcall:free","context_length":131072,"pricing":{"prompt":"0","completion":"0"}}
                ]}))).mount(&server).await;
                Mock::given(method("POST"))
                    .and(body_partial_json(
                        serde_json::json!({"model":"openrouter/free","stream":true}),
                    ))
                    .respond_with(ResponseTemplate::new(500))
                    .expect(0)
                    .mount(&server)
                    .await;
                Mock::given(method("POST")).and(body_partial_json(serde_json::json!({"model":"fixture/retired-latest"})))
                    .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"id":"fixture","model":if choice == "paid-target" {"aaa/paid"} else {"openrouter/free"},"usage":{"cost":0},"choices":[{"message":{"content":"OK"}}]})))
                    .expect(if alias {1} else {0}).mount(&server).await;
                Mock::given(method("POST"))
                    .and(body_partial_json(
                        serde_json::json!({"model":"openrouter/free","stream":false}),
                    ))
                    .respond_with(StrictProof)
                    .with_priority(1)
                    .expect(if matches!(choice, "keep" | "mixed") {
                        4
                    } else {
                        0
                    })
                    .mount(&server)
                    .await;
                let client = OpenRouterClient::from_config(&cfg).unwrap();
                let mut prompts = 0;
                let result = open_with_choice(cfg, OpenMode::OneShot, client, |id, inventory| {
                    prompts += 1;
                    assert!(matches!(id, "openrouter/free" | "scaledown/toolcall:free"));
                    if choice == "mixed" {
                        return squad_agents::catalog::retirement::decide(
                            id,
                            inventory,
                            (id != "openrouter/free").then_some("fixture/free"),
                            id == "openrouter/free",
                        );
                    }
                    match choice {
                        "replace" => squad_agents::catalog::retirement::decide(
                            id,
                            inventory,
                            Some("fixture/free"),
                            false,
                        ),
                        "keep" => {
                            squad_agents::catalog::retirement::decide(id, inventory, None, true)
                        }
                        _ => squad_agents::catalog::retirement::decide(id, inventory, None, false),
                    }
                })
                .await;
                assert_eq!(
                    prompts,
                    if choice == "paid-target" {
                        0
                    } else if choice == "mixed" {
                        2
                    } else {
                        1
                    },
                    "alias={alias} choice={choice}: {:?}",
                    result.as_ref().err().map(|error| &error.message)
                );
                match choice {
                    "mixed" => {
                        result.unwrap().shutdown().await.unwrap();
                        let saved: serde_json::Value =
                            serde_json::from_slice(&std::fs::read(&roster).unwrap()).unwrap();
                        assert_eq!(saved["members"][0]["model"], selected);
                        assert_eq!(saved["members"][1]["model"], "fixture/free");
                        assert_eq!(saved["paid"], false);
                    }
                    "replace" => {
                        result.unwrap().shutdown().await.unwrap();
                        let saved: serde_json::Value =
                            serde_json::from_slice(&std::fs::read(&roster).unwrap()).unwrap();
                        assert_eq!(saved["members"][0]["model"], "fixture/free");
                        assert_eq!(saved["paid"], false);
                    }
                    "keep" => {
                        result.unwrap().shutdown().await.unwrap();
                        assert_eq!(std::fs::read_to_string(&roster).unwrap(), original);
                    }
                    _ => {
                        assert!(result.is_err());
                        assert_eq!(std::fs::read_to_string(&roster).unwrap(), original);
                    }
                }
                for request in server
                    .received_requests()
                    .await
                    .unwrap()
                    .iter()
                    .filter(|request| request.method == "POST")
                {
                    let body: serde_json::Value = serde_json::from_slice(&request.body).unwrap();
                    if body["model"] == "openrouter/free" {
                        assert_eq!(body["stream"], false);
                        assert_eq!(body["max_tokens"], 512);
                    } else {
                        assert_eq!(body["model"], "fixture/retired-latest");
                    }
                    for price in ["prompt", "completion", "request"] {
                        assert_eq!(body["provider"]["max_price"][price].as_f64(), Some(0.));
                    }
                }
            }
        }
    }
}
