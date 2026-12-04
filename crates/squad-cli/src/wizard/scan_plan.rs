//! One unbilled metadata snapshot determines both scan consent and probe targets.
use squad_agents::resolver::{CatalogSnapshot, PinnedModel, ResolutionSnapshot};
use squad_protocol::roster::PickerCandidate;
use std::collections::BTreeSet;

pub(super) struct ScanPlan {
    pub snapshot: ResolutionSnapshot,
    pub paid_models: BTreeSet<String>,
    pub paid_roles: usize,
    pub skipped: Vec<String>,
    pub bound_usd: f64,
}

impl ScanPlan {
    pub fn build(
        catalog: CatalogSnapshot,
        candidates: &[PickerCandidate],
        judge: &str,
        include_paid: bool,
    ) -> Self {
        let mut paid_models = BTreeSet::new();
        let mut paid_roles = 0;
        let mut skipped = Vec::new();
        let mut bound_usd = 0.;
        let mut pin = |nick: &str, requested: &str, free_hint: bool| {
            // Metadata lookup is unbilled. An alias absent from this exact
            // snapshot is skipped rather than making an undisclosed identity call.
            let listed = (!requested.starts_with('~'))
                .then(|| catalog.models.get(requested))
                .flatten();
            let priced = listed.and_then(|model| {
                squad_store::accounting::CatalogPrices::for_model(
                    &model.id,
                    &model.pricing,
                    &model.supported_parameters,
                )
                .ok()
                .map(|prices| (model, prices))
            });
            let mut error = None;
            let retired = squad_agents::catalog::retirement::reason(requested);
            let model = if let Some(reason) = retired {
                let notice = squad_agents::catalog::retirement::message(
                    requested,
                    &reason,
                    listed.is_some(),
                );
                skipped.push(format!("{nick}: {notice}"));
                error = Some(notice);
                None
            } else {
                match priced {
                    Some((model, _)) if !include_paid && !model.is_free() => {
                        error = Some("not checked; paid scan not approved".into());
                        None
                    }
                    Some((model, prices)) => {
                        if !model.is_free() {
                            paid_roles += 1;
                            paid_models.insert(model.id.clone());
                            // One reachability ping, then a ballot and at most one
                            // repair. The ping's 32/2048 allowance also covers the
                            // smaller nonreasoning ping. Fixed/search fees are in cost().
                            bound_usd += prices.cost(32, u64::from(model.output_limit.min(2048)))
                                + 2. * prices.cost(
                                    u64::from(squad_agents::readiness::INPUT_TOKENS),
                                    u64::from(
                                        model.output_limit.min(squad_agents::readiness::TOKENS),
                                    ),
                                );
                        }
                        Some(model.clone())
                    }
                    None => {
                        let reason = if requested.starts_with('~') {
                            "alias needs a concrete model choice"
                        } else if listed.is_some() {
                            "price unavailable"
                        } else {
                            "not found"
                        };
                        skipped.push(format!("{nick}: {reason}"));
                        error = Some(format!("not checked; {reason} in the quoted catalog"));
                        None
                    }
                }
            };
            PinnedModel {
                nick: nick.into(),
                configured: requested.into(),
                free: model.as_ref().map_or(free_hint, |model| model.is_free()),
                model,
                error,
                probes: vec![],
            }
        };
        let members = candidates
            .iter()
            .filter(|candidate| !candidate.hidden)
            .filter(|candidate| {
                include_paid
                    || catalog
                        .models
                        .get(candidate.id.trim_start_matches('~'))
                        .map_or(candidate.free, |model| model.is_free())
            })
            .map(|candidate| pin(&candidate.nick, &candidate.id, candidate.free))
            .collect();
        let judge_free_hint = candidates
            .iter()
            .any(|candidate| candidate.id == judge && candidate.free);
        let judge = pin("judge", judge, judge_free_hint);
        Self {
            snapshot: ResolutionSnapshot {
                catalog,
                cached: false,
                members,
                judge,
                diagnostics: vec![],
            },
            paid_models,
            paid_roles,
            skipped,
            bound_usd,
        }
    }

    pub fn consent(&self, budget: f64) -> String {
        let bound = (self.bound_usd.min(budget) * 100.).ceil() / 100.;
        format!(
            "Paid option only: at most ${bound:.2} for {} paid models ({} model-role checks). Includes one ping and up to two ballot/readiness requests per role, with fees. {} unavailable or unpriced roles skipped; no generation calls for them. Daily budget: ${budget:.2}; its limit can stop checks early.",
            self.paid_models.len(),
            self.paid_roles,
            self.skipped.len()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use squad_agents::resolver::Model;
    use squad_protocol::config::{LoadOptions, SquadConfig};
    use std::collections::BTreeMap;
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{method, path},
    };

    fn candidate(nick: &str, id: &str) -> PickerCandidate {
        PickerCandidate {
            nick: nick.into(),
            id: id.into(),
            free: false,
            hidden: false,
            note: None,
            order: 0,
        }
    }
    #[test]
    fn retired_saved_member_and_judge_have_no_scan_request_target() {
        let retired = model(
            "openrouter/free",
            serde_json::json!({"prompt":"0","completion":"0"}),
        );
        let plan = ScanPlan::build(
            CatalogSnapshot {
                fetched_at: 1,
                models: BTreeMap::from([(retired.id.clone(), retired)]),
            },
            &[candidate("saved", "openrouter/free")],
            "openrouter/free",
            true,
        );
        assert!(
            plan.snapshot.members[0].model.is_none(),
            "a member request target was formed"
        );
        assert!(
            plan.snapshot.judge.model.is_none(),
            "a judge request target was formed"
        );
        assert_eq!(plan.bound_usd, 0.);
        assert!(plan.skipped.iter().any(|v| v.contains("MODEL_RETIRED")));
    }
    fn model(id: &str, pricing: serde_json::Value) -> Model {
        Model {
            id: id.into(),
            context_length: 100_000,
            output_limit: 4096,
            supported_parameters: vec![],
            reasoning_efforts: vec![],
            pricing,
        }
    }
    #[test]
    fn unknown_unpriced_and_unlisted_aliases_have_no_generation_target() {
        let models = [
            model(
                "fixture/paid",
                serde_json::json!({"prompt":"0", "completion":"0", "request":"0.001"}),
            ),
            model(
                "fixture/unpriced",
                serde_json::json!({"prompt":"-1", "completion":"0"}),
            ),
        ]
        .into_iter()
        .map(|model| (model.id.clone(), model))
        .collect();
        let candidates = [
            candidate("paid", "fixture/paid"),
            candidate("bad", "fixture/unpriced"),
            candidate("missing", "fixture/absent"),
            candidate("alias", "~fixture/absent-latest"),
        ];
        let plan = ScanPlan::build(
            CatalogSnapshot {
                fetched_at: 1,
                models,
            },
            &candidates,
            "fixture/paid",
            true,
        );
        assert_eq!(plan.paid_models.len(), 1);
        assert_eq!(
            plan.paid_roles, 2,
            "a duplicate judge role is quoted as an additional check"
        );
        assert_eq!(plan.skipped.len(), 3);
        assert_eq!(
            plan.snapshot
                .members
                .iter()
                .filter(|seat| seat.model.is_some())
                .count(),
            1
        );
        assert!(
            (plan.bound_usd - 0.006).abs() < 1e-12,
            "two roles each allow ping and ballot repair, including fixed request fees"
        );
        assert!(
            plan.consent(5.)
                .contains("1 paid models (2 model-role checks)")
        );
        assert!(
            plan.consent(5.)
                .contains("3 unavailable or unpriced roles skipped")
        );
    }

    #[test]
    fn missing_free_model_stays_a_visible_unavailable_free_seat() {
        let mut missing = candidate("missingfree", "fixture/missing-free");
        missing.free = true;
        let plan = ScanPlan::build(
            CatalogSnapshot {
                fetched_at: 1,
                models: Default::default(),
            },
            &[missing],
            "fixture/missing-free",
            false,
        );
        assert_eq!(plan.snapshot.members.len(), 1);
        let seat = &plan.snapshot.members[0];
        assert!(seat.free && seat.model.is_none());
        assert!(seat.error.as_deref().unwrap().contains("not found"));
        assert!(plan.paid_models.is_empty() && plan.bound_usd == 0.);
    }

    #[tokio::test]
    async fn frozen_scan_dispatches_only_quoted_targets_without_metadata_refresh_or_preapproval_calls()
     {
        let server = MockServer::start().await;
        let root = tempfile::tempdir().unwrap();
        let config = SquadConfig::load_with_env(
            &LoadOptions {
                env_file: None,
                data_dir: Some(root.path().join("data")),
                working_dir: root.path().into(),
                config_dir: None,
                default_data_dir: root.path().join("data"),
            },
            &BTreeMap::from([
                ("OPENROUTER_API_KEY".into(), "fixture-key".into()),
                (
                    "OPENROUTER_BASE_URL".into(),
                    format!("{}/api/v1/", server.uri()),
                ),
                ("SQUAD_DAILY_MAX_USD".into(), "5".into()),
                ("SQUAD_PING".into(), "on".into()),
            ]),
        )
        .unwrap();
        Mock::given(method("GET"))
            .and(path("/api/v1/models"))
            .respond_with(ResponseTemplate::new(500))
            .expect(0)
            .mount(&server)
            .await;
        let reply = serde_json::json!({"choices":[{"message":{"role":"assistant", "content":"invalid ballot; exercise the bounded repair"}}],
            "usage":{"prompt_tokens":1,"completion_tokens":1,"total_tokens":2,"cost":0.001}});
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .respond_with(ResponseTemplate::new(200).set_body_json(reply))
            .mount(&server)
            .await;
        let models = [
            model(
                "fixture/paid",
                serde_json::json!({"prompt":"0", "completion":"0", "request":"0.001"}),
            ),
            model(
                "fixture/judge",
                serde_json::json!({"prompt":"0", "completion":"0", "request":"0.001"}),
            ),
            model(
                "fixture/unpriced",
                serde_json::json!({"prompt":"-1", "completion":"0"}),
            ),
        ]
        .into_iter()
        .map(|model| (model.id.clone(), model))
        .collect();
        let plan = ScanPlan::build(
            CatalogSnapshot {
                fetched_at: 1,
                models,
            },
            &[
                candidate("paid", "fixture/paid"),
                candidate("bad", "fixture/unpriced"),
                candidate("absent", "fixture/absent"),
            ],
            "fixture/judge",
            true,
        );
        let free_plan = ScanPlan::build(
            plan.snapshot.catalog.clone(),
            &[candidate("paid", "fixture/paid")],
            "fixture/judge",
            false,
        );
        squad_core::ping::diagnose_snapshot_with_progress(&config, &free_plan.snapshot, &|_| {})
            .await
            .unwrap();
        assert!(
            server.received_requests().await.unwrap().is_empty(),
            "plan construction and consent are generation-free"
        );
        assert_eq!(plan.paid_roles, 2);
        assert!((plan.bound_usd - 0.006).abs() < 1e-12);
        let report =
            squad_core::ping::diagnose_snapshot_with_progress(&config, &plan.snapshot, &|_| {})
                .await
                .unwrap();
        let requests = server.received_requests().await.unwrap();
        assert_eq!(
            requests.len(),
            6,
            "each approved role permits one ping and two readiness attempts"
        );
        for request in &requests {
            let body: serde_json::Value = serde_json::from_slice(&request.body).unwrap();
            assert!(matches!(
                body["model"].as_str(),
                Some("fixture/paid" | "fixture/judge")
            ));
        }
        assert!(
            report
                .models
                .iter()
                .filter(|result| result.model != "fixture/paid" && result.model != "fixture/judge")
                .all(|result| !result.ok && !result.price_known)
        );
        let db = rusqlite::Connection::open(config.data_dir.join("squad.db")).unwrap();
        let spent: i64 = db
            .query_row(
                "SELECT COALESCE(SUM(spent_micros),0) FROM spend_daily",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(
            spent <= (plan.bound_usd * 1e6).round() as i64,
            "accounted scan cost must stay within the same quoted role bound"
        );
    }
}
