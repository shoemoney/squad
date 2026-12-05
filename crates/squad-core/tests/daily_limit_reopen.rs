//! A persisted approval cannot silently replace a newly configured lower cap.
use squad_core::router::Router;
use squad_protocol::{
    config::{LoadOptions, SquadConfig},
    *,
};
use squad_store::{Store, accounting};
use std::collections::BTreeMap;

fn router(store: &Store, configured: i64) -> Router {
    let root = std::path::PathBuf::from("/nonexistent/squad-daily-limit-fixture");
    let config = SquadConfig::load_with_env(
        &LoadOptions {
            env_file: None,
            data_dir: None,
            working_dir: root.clone(),
            config_dir: Some(root.join("config")),
            default_data_dir: root.join("data"),
        },
        &BTreeMap::from([
            ("OPENROUTER_API_KEY".into(), "fixture-key".into()),
            (
                "SQUAD_DAILY_MAX_USD".into(),
                (configured as f64 / 1e6).to_string(),
            ),
        ]),
    )
    .unwrap();
    let mut router = Router::new(
        store.clone(),
        vec!["alice".parse().unwrap()],
        BTreeMap::new(),
        configured,
    )
    .unwrap();
    router.engine_config = Some(config);
    router
}

fn raise(
    router: &mut Router,
    amount: i64,
) -> squad_store::Result<squad_store::commit::CommitOutcome> {
    router.process(
        Request::RaiseDailyLimit {
            request_id: EventId::new(),
            limit_micros: amount,
        },
        None,
    )
}

#[test]
fn reopened_lower_daily_configuration_refuses_the_old_higher_allowance() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("room.db");
    let store = Store::open(&path).unwrap();
    let mut first = router(&store, 1_000_000);
    raise(&mut first, 5_000_000).unwrap();
    drop(first);
    drop(store);
    let store = Store::open(&path).unwrap();
    let mut reopened = router(&store, 1_000_000);
    reopened.process(Request::Who, None).unwrap();
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let admission = store.call(move |db| accounting::admit(db, &day, 2_000_000, 1_000_000));
    assert!(
        admission.is_err(),
        "a prior $5 approval must not admit $2 under a newly configured $1 limit"
    );
    raise(&mut reopened, 2_000_000)
        .expect("the user can explicitly review and raise the current $1 cap");
}

#[test]
fn explicit_daily_raise_remains_effective_for_following_requests_in_this_session() {
    let store = Store::open(":memory:").unwrap();
    let mut current = router(&store, 1_000_000);
    raise(&mut current, 5_000_000).unwrap();
    current.process(Request::Who, None).unwrap();
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    store
        .call(move |db| accounting::admit(db, &day, 2_000_000, 1_000_000))
        .expect("a same-session explicit $5 approval applies to ledger callers and snapshots too");
    assert!(
        raise(&mut current, 4_000_000).is_err(),
        "the current-session $5 approval remains in force"
    );
}

#[test]
fn current_session_daily_raise_expires_on_the_next_local_day() {
    let store = Store::open(":memory:").unwrap();
    let day = chrono::Local::now().date_naive();
    let mut current = router(&store, 1_000_000).with_accounting_day(day);
    raise(&mut current, 5_000_000).unwrap();
    current = current.with_accounting_day(day.succ_opt().unwrap());
    current.process(Request::Who, None).unwrap();
    raise(&mut current, 2_000_000)
        .expect("a fresh day's configured $1 cap is eligible for an explicit $2 raise");
}
