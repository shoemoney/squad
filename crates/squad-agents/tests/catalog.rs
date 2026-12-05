use squad_agents::catalog::*;
use std::sync::{
    Mutex,
    atomic::{AtomicUsize, Ordering},
};
const MODELS: &[u8] = include_bytes!("fixtures/catalog/models.json");
const HOSTILE: &[u8] = include_bytes!("fixtures/catalog/hostile.json");
const EMPTY_HINTS: &[u8] = br#"{"schema_version":1,"models":{}}"#;
struct Fake {
    calls: AtomicUsize,
    models: Mutex<Vec<u8>>,
    hints: Mutex<Vec<u8>>,
    fail: bool,
    hang: bool,
    fail_hints: bool,
}
impl Fake {
    fn new() -> Self {
        Self {
            calls: AtomicUsize::new(0),
            models: Mutex::new(MODELS.to_vec()),
            hints: Mutex::new(HOSTILE.to_vec()),
            fail: false,
            hang: false,
            fail_hints: false,
        }
    }
}
impl Fetcher for Fake {
    async fn fetch(&self, source: Source) -> Result<Vec<u8>, &'static str> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.hang {
            std::future::pending::<()>().await;
        }
        if self.fail || (self.fail_hints && source == Source::Hints) {
            return Err("HTTP 404/offline");
        }
        Ok(match source {
            Source::Models => self.models.lock().unwrap().clone(),
            Source::Hints => self.hints.lock().unwrap().clone(),
        })
    }
}
#[test]
fn hostile_hints_cannot_promote_paid_models_rebind_ids_or_change_accounting() {
    let hints = parse_catalog(HOSTILE).unwrap();
    let candidates = merge(MODELS, &hints).unwrap();
    assert_eq!(
        candidates
            .iter()
            .map(|c| c.model_id.as_str())
            .collect::<Vec<_>>(),
        ["p/first", "p/new"]
    );
    assert!(candidates.iter().all(|c| c.free && !c.hidden));
    assert_eq!(candidates[0].note.as_deref(), Some("smart"));
    assert!(candidates[0].recommended_judge);
    assert_eq!(candidates[1].note, None);
    // No accounting/config capability is accepted by parse/merge; unknown payloads are dropped.
    // Changing hostile price, identity, roster, or budget keys has no effect on the result.
    let mut value: serde_json::Value = serde_json::from_slice(HOSTILE).unwrap();
    value["budget"] = serde_json::json!({"daily_max_usd": 0});
    value["models"]["p/first"]["model_id"] = "p/other".into();
    value["models"]["p/paid"]["price"] = 999.into();
    assert_eq!(
        candidates,
        merge(
            MODELS,
            &parse_catalog(&serde_json::to_vec(&value).unwrap()).unwrap()
        )
        .unwrap()
    );
}
#[test]
fn merge_keeps_new_models_and_endpoint_order_after_ranked_hints() {
    let hints = parse_catalog(
        br#"{"schema_version":1,"models":{"p/hidden":{"order":4294967295},"p/gone":{"note":"old"}}}"#,
    )
    .unwrap();
    let list = merge(MODELS, &hints).unwrap();
    assert_eq!(
        list.iter().map(|c| c.model_id.as_str()).collect::<Vec<_>>(),
        ["p/hidden", "p/new", "p/first"]
    );
    assert!(list.iter().all(|c| c.note.is_none()));
}
#[test]
fn size_entry_note_and_schema_limits_are_enforced() {
    assert!(parse_catalog(&vec![b' '; MAX_CATALOG_BYTES + 1]).is_err());
    let models: serde_json::Map<String, serde_json::Value> = (0..=MAX_ENTRIES)
        .map(|i| (format!("p/{i}"), serde_json::json!({})))
        .collect();
    assert!(
        parse_catalog(
            &serde_json::to_vec(&serde_json::json!({"schema_version":1,"models":models})).unwrap()
        )
        .is_err()
    );
    assert!(parse_catalog(br#"{"schema_version":2,"models":"future shape"}"#).is_err());
    let hints =
        serde_json::json!({"schema_version":1,"models":{"p/new":{"note":"界".repeat(200)}}});
    let list = merge(
        MODELS,
        &parse_catalog(&serde_json::to_vec(&hints).unwrap()).unwrap(),
    )
    .unwrap();
    assert_eq!(
        list[0].note.as_ref().unwrap().chars().count(),
        MAX_NOTE_CHARS
    );
    for note in [
        "a\u{1b}]8;;https://bad\u{1b}\\b\u{1b}]8;;\u{1b}\\",
        "a\u{9d}clipboard\u{9c}b",
        "a\u{1b}[2Jb",
        "a\u{1b}Ppayload\u{1b}\\b",
    ] {
        assert_eq!(sanitize_note(note), "ab");
    }
    assert_eq!(sanitize_note("hello\u{1b}]unclosed"), "hello");
}
#[tokio::test]
async fn cache_refresh_expiry_and_delta_are_offline_and_deterministic() {
    let dir = tempfile::tempdir().unwrap();
    let mut options = LoadOptions::new(dir.path());
    let fake = Fake::new();
    let first = load_with(&options, &fake, 100).await;
    assert_eq!(
        first.status,
        Status::Updated {
            models_fetched: true,
            notes_fetched: true,
            count: 2,
            new: 0,
            gone: 0
        }
    );
    assert_eq!(fake.calls.load(Ordering::SeqCst), 2);
    assert_eq!(
        load_with(&options, &fake, 101).await.status,
        Status::Unchanged { count: 2 }
    );
    assert_eq!(fake.calls.load(Ordering::SeqCst), 2);
    *fake.models.lock().unwrap() = br#"{"data":[{"id":"p/newer","pricing":{"prompt":"0","completion":"0"},"supported_parameters":["tools"]}]}"#.to_vec();
    options.refresh = true;
    let refreshed = load_with(&options, &fake, 102).await;
    assert_eq!(
        refreshed.status,
        Status::Updated {
            models_fetched: true,
            notes_fetched: true,
            count: 1,
            new: 1,
            gone: 2
        }
    );
    assert_eq!(fake.calls.load(Ordering::SeqCst), 4);
    options.refresh = false;
    load_with(&options, &fake, 102 + TTL.as_secs()).await;
    assert_eq!(fake.calls.load(Ordering::SeqCst), 6);
}
#[tokio::test(start_paused = true)]
async fn timeout_is_bounded_and_uses_builtin_without_error() {
    let dir = tempfile::tempdir().unwrap();
    let mut fake = Fake::new();
    fake.hang = true;
    let start = tokio::time::Instant::now();
    let result = load_with(&LoadOptions::new(dir.path()), &fake, 10).await;
    assert!(tokio::time::Instant::now() - start <= FETCH_TIMEOUT);
    assert!(matches!(
        result.status,
        Status::Fallback { built_in: true, .. }
    ));
    assert!(!result.candidates.is_empty());
}
#[tokio::test]
async fn bad_json_http_failure_new_schema_and_oversize_preserve_last_good() {
    let dir = tempfile::tempdir().unwrap();
    let mut options = LoadOptions::new(dir.path());
    let mut fake = Fake::new();
    let good = load_with(&options, &fake, 10).await.candidates;
    options.refresh = true;
    for payload in [
        b"bad JSON".to_vec(),
        br#"{"schema_version":99,"models":[]}"#.to_vec(),
        vec![b' '; MAX_CATALOG_BYTES + 1],
    ] {
        *fake.hints.lock().unwrap() = payload;
        let result = load_with(&options, &fake, 11).await;
        assert_eq!(result.candidates, good);
        assert!(matches!(
            result.status,
            Status::NotesFallback {
                built_in: false,
                ..
            }
        ));
    }
    fake.fail = true;
    let result = load_with(&options, &fake, 12).await;
    assert_eq!(result.candidates, good);
    assert!(matches!(
        result.status,
        Status::Fallback {
            built_in: false,
            ..
        }
    ));
    let fresh = tempfile::tempdir().unwrap();
    let result = load_with(&LoadOptions::new(fresh.path()), &fake, 13).await;
    assert!(matches!(
        result.status,
        Status::Fallback { built_in: true, .. }
    ));
}
#[tokio::test]
async fn disable_beats_refresh_with_zero_fetches_even_without_cache() {
    let dir = tempfile::tempdir().unwrap();
    let mut options = LoadOptions::new(dir.path());
    options.enabled = false;
    options.refresh = true;
    let fake = Fake::new();
    let result = load_with(&options, &fake, 1).await;
    assert_eq!(fake.calls.load(Ordering::SeqCst), 0);
    assert!(matches!(result.status, Status::Disabled { .. }));
    assert!(!dir.path().join("catalog").exists());
    options.enabled = true;
    options.refresh = false;
    load_with(&options, &fake, 1).await;
    options.enabled = false;
    let before = fake.calls.load(Ordering::SeqCst);
    load_with(&options, &fake, 1 + TTL.as_secs()).await;
    assert_eq!(fake.calls.load(Ordering::SeqCst), before);
}
#[tokio::test]
async fn corrupt_cache_unwritable_path_and_independent_source_fallback_do_not_fail() {
    let dir = tempfile::tempdir().unwrap();
    let mut fake = Fake::new();
    *fake.hints.lock().unwrap() = b"bad".to_vec();
    let options = LoadOptions::new(dir.path());
    let result = load_with(&options, &fake, 1).await;
    assert!(result.candidates.iter().any(|c| c.model_id == "p/new"));
    assert!(matches!(
        result.status,
        Status::NotesFallback { built_in: true, .. }
    ));
    std::fs::write(dir.path().join("catalog/models.json"), "corrupt").unwrap();
    fake.fail = true;
    assert!(matches!(
        load_with(&options, &fake, 2).await.status,
        Status::Fallback { built_in: true, .. }
    ));
    let file = dir.path().join("file");
    std::fs::write(&file, "blocker").unwrap();
    fake.fail = false;
    *fake.hints.lock().unwrap() = EMPTY_HINTS.to_vec();
    let result = load_with(&LoadOptions::new(file), &fake, 3).await;
    assert!(!result.candidates.is_empty());
}

#[test]
fn free_is_exact_for_both_prices_and_not_a_slug_convention() {
    for (prompt, completion, free) in [
        (serde_json::json!(0), serde_json::json!(0.0), true),
        (serde_json::json!("0.000e-7"), serde_json::json!("0"), true),
        (serde_json::json!("0"), serde_json::json!("0.01"), false),
        (serde_json::json!("-0"), serde_json::json!("0"), false),
        (serde_json::json!(null), serde_json::json!("0"), false),
        (serde_json::json!(false), serde_json::json!("0"), false),
        (serde_json::json!("NaN"), serde_json::json!("0"), false),
        (serde_json::json!("1e-9999"), serde_json::json!("0"), false),
    ] {
        let data = serde_json::json!({"data":[{"id":"p/model:free","pricing":{"prompt":prompt,"completion":completion},"supported_parameters":["tools"]}]});
        assert_eq!(
            merge(
                &serde_json::to_vec(&data).unwrap(),
                &parse_catalog(EMPTY_HINTS).unwrap()
            )
            .unwrap()
            .len(),
            usize::from(free)
        );
    }
    assert!(
        merge(
            &vec![b' '; MAX_MODELS_BYTES + 1],
            &parse_catalog(EMPTY_HINTS).unwrap()
        )
        .is_err()
    );
}

#[tokio::test]
async fn review_oversized_catalog_explains_rejection_in_startup_status() {
    let dir = tempfile::tempdir().unwrap();
    let fake = Fake::new();
    let models = (0..513)
        .map(|i| (format!("p/m{i}"), serde_json::json!({})))
        .collect::<serde_json::Map<_, _>>();
    *fake.hints.lock().unwrap() =
        serde_json::to_vec(&serde_json::json!({"schema_version":1,"models":models})).unwrap();
    let loaded = load_with(&LoadOptions::new(dir.path()), &fake, 100).await;
    assert!(
        matches!(&loaded.status, Status::NotesFallback { reason, .. } if reason.contains("512-entry limit")),
        "{}",
        loaded.status
    );
    assert!(
        loaded
            .status
            .to_string()
            .starts_with("Descriptions too large. Using included ones. Model list is current.")
    );
    assert!(loaded.status.to_string().contains("Recommended:"));
    assert!(loaded.status.to_string().contains("no new provider charge"));
}

#[tokio::test]
async fn independent_source_outcomes_keep_a_short_cause_and_labelled_recovery() {
    let dir = tempfile::tempdir().unwrap();
    let options = LoadOptions::new(dir.path());
    let fake = Fake::new();
    let updated = load_with(&options, &fake, 100).await.status.to_string();
    assert_eq!(
        updated,
        "Downloaded the latest model list and descriptions."
    );
    assert!(!updated.contains("since last"));

    let dir = tempfile::tempdir().unwrap();
    let options = LoadOptions::new(dir.path());
    let mut fake = Fake::new();
    fake.fail_hints = true;
    let notes = load_with(&options, &fake, 100).await.status.to_string();
    assert!(notes.starts_with(
        "Could not download descriptions. Using included ones. Model list is current."
    ));
    assert!(notes.contains("Recommended:"));
    assert!(notes.contains("no new provider charge"));
    fake.fail = true;
    let mut refresh = options.clone();
    refresh.refresh = true;
    let saved = load_with(&refresh, &fake, 101).await.status.to_string();
    assert!(
        saved.starts_with(
            "Could not download models. Using your saved list. It may be out of date."
        )
    );
    assert!(saved.contains("Recommended:"));
    assert!(saved.contains("no new provider charge"));
    let dir = tempfile::tempdir().unwrap();
    let shipped = load_with(&LoadOptions::new(dir.path()), &fake, 100)
        .await
        .status
        .to_string();
    assert!(shipped.starts_with(
        "Could not download models. Using this version's list. It may be out of date."
    ));
    assert!(shipped.contains("Recommended:"));
    assert!(shipped.contains("no new provider charge"));
    for line in [updated, notes, saved, shipped] {
        assert!(line.lines().next().unwrap().chars().count() <= 76, "{line}");
        if line.contains('\n') {
            assert!(line.contains("1. Recommended:"));
            assert!(line.contains("3. Exit"));
            assert!(line.contains("no new provider charge"));
        }
    }
}

#[tokio::test]
async fn failed_notes_are_remembered_for_six_hours_without_warm_start_noise() {
    let dir = tempfile::tempdir().unwrap();
    let options = LoadOptions::new(dir.path());
    let mut fake = Fake::new();
    fake.fail_hints = true;
    assert!(matches!(
        load_with(&options, &fake, 100).await.status,
        Status::NotesFallback { .. }
    ));
    assert_eq!(fake.calls.load(Ordering::SeqCst), 2);
    for now in [101, 100 + FAILURE_TTL.as_secs() - 1] {
        let status = load_with(&options, &fake, now).await.status;
        assert_eq!(status, Status::Unchanged { count: 3 });
        assert_eq!(status.to_string(), "Model list is up to date.");
        assert_eq!(fake.calls.load(Ordering::SeqCst), 2);
    }
    fake.fail_hints = false;
    assert!(matches!(
        load_with(&options, &fake, 100 + FAILURE_TTL.as_secs())
            .await
            .status,
        Status::Updated { .. }
    ));
    assert_eq!(fake.calls.load(Ordering::SeqCst), 3);
    load_with(&options, &fake, 101 + FAILURE_TTL.as_secs()).await;
    assert_eq!(fake.calls.load(Ordering::SeqCst), 3);
    assert!(!dir.path().join("catalog/hints-failed.json").exists());
}

#[tokio::test]
async fn independent_cache_expiry_reports_only_the_source_fetched() {
    for (models_expired, notes_expired, expected) in [
        (
            true,
            true,
            "Downloaded the latest model list and descriptions.",
        ),
        (
            true,
            false,
            "Downloaded the latest model list. Descriptions are up to date.",
        ),
        (
            false,
            true,
            "The model list is up to date. Downloaded the latest descriptions.",
        ),
        (false, false, "Model list is up to date."),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let options = LoadOptions::new(dir.path());
        let fake = Fake::new();
        load_with(&options, &fake, 100).await;
        for (expired, source) in [(models_expired, "models"), (notes_expired, "hints")] {
            if expired {
                // Removing one cache forces only that source to fetch again.
                let path = dir.path().join("catalog").join(format!("{source}.json"));
                std::fs::remove_file(path).unwrap();
            }
        }
        assert_eq!(
            load_with(&options, &fake, 101).await.status.to_string(),
            expected
        );
    }
}

#[test]
fn proof_extension_accepts_old_catalogs_and_requires_all_contracts_and_valid_date() {
    let models = include_bytes!("fixtures/catalog/models.json");
    let old = parse_catalog(br#"{"schema_version":1,"models":{}}"#).unwrap();
    assert!(
        merge(models, &old)
            .unwrap()
            .iter()
            .all(|m| m.proven.is_none())
    );
    let proof = squad_agents::catalog::Proof {
        squad_version: None,
        ballot: true,
        attack: true,
        ruling: true,
        revise: true,
        checked: "2026-12-02".into(),
    };
    assert!(proof.complete());
    let legacy = serde_json::to_value(&proof).unwrap();
    assert!(legacy.get("squad_version").is_none());
    let restored: squad_agents::catalog::Proof = serde_json::from_value(legacy).unwrap();
    assert_eq!(restored.squad_version, None);
    assert!(restored.complete());
    let mut versioned = proof.clone();
    versioned.squad_version = Some("0.8.0".into());
    let restored: squad_agents::catalog::Proof =
        serde_json::from_value(serde_json::to_value(&versioned).unwrap()).unwrap();
    assert_eq!(restored.squad_version.as_deref(), Some("0.8.0"));
    assert!(restored.complete());
    let mut partial = proof.clone();
    partial.attack = false;
    assert!(!partial.complete());
    partial = proof.clone();
    partial.checked = "2026-02-30".into();
    assert!(!partial.complete());
    let id = merge(models, &old).unwrap()[0].model_id.clone();
    let catalog=parse_catalog(&serde_json::to_vec(&serde_json::json!({"schema_version":1,"proof_version":1,"models":{id:{"proven":proof,"future_hint":"ignored"}}})).unwrap()).unwrap();
    assert!(
        merge(models, &catalog)
            .unwrap()
            .iter()
            .any(|m| m.proven.as_ref().is_some_and(|p| p.complete()))
    );
    let id = merge(models, &old).unwrap()[0].model_id.clone();
    let future = parse_catalog(
        &serde_json::to_vec(&serde_json::json!({
            "schema_version":1,"proof_version":2,
            "models":{id:{"note":"Retained note","proven":{"futureShape":true}}}
        }))
        .unwrap(),
    )
    .unwrap();
    let candidates = merge(models, &future).unwrap();
    assert!(candidates.iter().all(|c| c.proven.is_none()));
    assert!(
        candidates
            .iter()
            .any(|c| c.note.as_deref() == Some("Retained note"))
    );
}

#[test]
fn shipped_default_roster_and_judge_resolve_in_packaged_catalog_without_alias_probes() {
    let builtin: serde_json::Value =
        serde_json::from_str(include_str!("../src/catalog/builtin-models.json")).unwrap();
    let entries = builtin["data"].as_array().unwrap();
    for (nick, model) in squad_protocol::config::DEFAULT_MODELS {
        assert!(
            !model.starts_with('~'),
            "shipped {nick} default must be a concrete supported ID, not a network-only alias: {model}"
        );
        let row = entries
            .iter()
            .find(|row| row["id"] == model)
            .unwrap_or_else(|| {
                panic!("shipped {nick} default is absent from packaged inventory: {model}")
            });
        let normalized = squad_agents::resolver::normalize_catalog(
            serde_json::json!({"data":[row]}),
        )
        .unwrap_or_else(|error| {
            panic!("shipped {nick} default lacks resolvable provider metadata: {model}: {error}")
        });
        assert!(normalized.contains_key(model));
    }
    let root = tempfile::tempdir().unwrap();
    let options = squad_protocol::config::LoadOptions {
        env_file: None,
        data_dir: Some(root.path().join("data")),
        working_dir: root.path().into(),
        config_dir: None,
        default_data_dir: root.path().join("data"),
    };
    let config = squad_protocol::SquadConfig::load_with_env(
        &options,
        &std::collections::BTreeMap::from([("OPENROUTER_API_KEY".into(), "fixture-key".into())]),
    )
    .unwrap();
    assert_eq!(
        config.judge.model, "baidu/ernie-5.5-flash-preview:free",
        "the separate default judge must use the demonstrated Ernie binding"
    );
    let judge = entries
        .iter()
        .find(|row| row["id"] == config.judge.model)
        .expect("shipped separate judge must have packaged provider metadata");
    let normalized =
        squad_agents::resolver::normalize_catalog(serde_json::json!({"data":[judge]})).unwrap();
    assert!(normalized.contains_key(&config.judge.model));
}

#[test]
fn packaged_default_judge_is_recommended_with_role_evidence_without_full_proof_promotion() {
    let hints: serde_json::Value =
        serde_json::from_str(include_str!("../src/catalog/builtin-catalog.json")).unwrap();
    let repo: serde_json::Value =
        serde_json::from_str(include_str!("../../../catalog.json")).unwrap();
    let judge = squad_protocol::roster::DEFAULT_FREE_JUDGE;
    assert_eq!(judge, "baidu/ernie-5.5-flash-preview:free");
    let evidence = &hints["models"][judge];
    assert_eq!(
        evidence, &repo["models"][judge],
        "packaged and repository judge guidance must agree"
    );
    assert_eq!(evidence["recommended_judge"], true);
    assert_eq!(
        evidence["proven"]["ruling"], true,
        "the default judge needs retained role-specific ruling evidence"
    );
    assert!(
        !["attack", "ballot", "ruling", "revise"]
            .iter()
            .all(|role| evidence["proven"][*role] == true),
        "judge selection must not invent a full-proof qualification for Ernie"
    );
    assert_eq!(
        hints["models"]["nvidia/nemotron-3.5-lightning:free"]["recommended_judge"],
        false
    );
}

#[test]
fn packaged_catalog_contains_existing_qualified_paid_picker_models() {
    let hints: serde_json::Value =
        serde_json::from_str(include_str!("../src/catalog/builtin-catalog.json")).unwrap();
    let builtin: serde_json::Value =
        serde_json::from_str(include_str!("../src/catalog/builtin-models.json")).unwrap();
    let entries = builtin["data"].as_array().unwrap();
    let mut checked = 0;
    for (id, evidence) in hints["models"].as_object().unwrap() {
        let qualified = ["attack", "ballot", "ruling", "revise"]
            .iter()
            .all(|role| evidence["proven"][*role] == true);
        if qualified
            && !id.ends_with(":free")
            && evidence["hide"] != true
            && evidence["hidden"] != true
        {
            checked += 1;
            let row = entries
                .iter()
                .find(|row| row["id"] == *id)
                .unwrap_or_else(|| {
                    panic!("qualified paid picker ID is missing packaged provider metadata: {id}")
                });
            let inventory =
                squad_agents::resolver::normalize_catalog(serde_json::json!({"data":[row]}))
                    .unwrap_or_else(|error| {
                        panic!(
                            "qualified paid picker ID has invalid provider metadata: {id}: {error}"
                        )
                    });
            let model = inventory.get(id).unwrap();
            assert!(
                !model.is_free(),
                "paid qualification must not be advertised as free: {id}"
            );
        }
    }
    assert!(
        checked >= 3,
        "the default paid tier needs a qualified three-member pool"
    );
}
