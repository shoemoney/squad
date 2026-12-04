//! Process exits through the native Question and prepaid transfer commits.
use super::*;
#[path = "../support/m6_room.rs"]
mod room_fixture;
use room_fixture::Fixture;
use squad_core::router::Router;
use std::collections::BTreeMap;

const QUESTION_CUT_DB: &str = "SQUAD_QUESTION_CUT_DB";
const QUESTION_CUT_OPERATION: &str = "SQUAD_QUESTION_CUT_OPERATION";

#[tokio::test]
async fn question_writer_cut_child() {
    let Some(path) = std::env::var_os(QUESTION_CUT_DB).map(std::path::PathBuf::from) else {
        return;
    };
    let operation = std::env::var(QUESTION_CUT_OPERATION).unwrap();
    let mut f = Fixture::with_roster(1).await;
    f.config.data_dir = path.parent().unwrap().to_path_buf();
    f.config.budget.ordinary_confirm_micros = 0;
    let room = f.open(OpenMode::Interactive).await;
    room.shutdown().await.unwrap();
    let store = Store::open(&path).unwrap();
    let member = f.config.agents[0].clone();
    store.call(|db| {
        RunBudget::open(db, "native-room", None).unwrap();
        db.execute(r#"UPDATE startup_resolution SET snapshot_json=json_set(snapshot_json,'$.roomProbeChoices',json('{"room":{"fixture/member0":true}}'))"#, [])?;
        Ok(())
    }).unwrap();
    let mut router = Router::new(
        store.clone(),
        vec![member.nick.clone()],
        BTreeMap::from([(
            member.nick.to_string(),
            ExecutorBinding {
                model: Text::diagnostic(member.model),
                effort: ReasoningEffort::Low,
            },
        )]),
        20_000_000,
    )
    .unwrap();
    router.engine_config = Some(f.config.clone());
    let action = f.request("@member0 commit the exact question quote");
    let run = squad_core::router::request_id(&action);
    let db =
        Connection::open_with_flags(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let prepared =
        squad_core::router::prepared_action::prepare_action(&db, &f.config, action.clone())
            .unwrap();
    let maximum = prepared
        .ordinary_job_quote(&db, &f.config)
        .unwrap()
        .upper_bound_micros();
    let request = prepared.work()[0].request().clone();
    let input = squad_agents::context::estimate_request(&request);
    drop(db);
    std::fs::write(path.with_extension("quote"), maximum.to_string()).unwrap();
    let confirm = || Request::QuestionConfirm {
        request_id: EventId::new(),
        run_id: run,
        confirm: true,
    };
    if operation != "pending" {
        assert!(matches!(
            router.process(action.clone(), None).unwrap().result,
            RequestResult::PendingConfirmation { .. }
        ));
    }
    if matches!(operation.as_str(), "transfer" | "grant") {
        assert!(matches!(
            router.process(confirm(), None).unwrap().result,
            RequestResult::Accepted { .. }
        ));
    }
    install_trace(&store, &path);
    match operation.as_str() {
        "pending" => assert!(matches!(
            router.process(action, None).unwrap().result,
            RequestResult::PendingConfirmation { .. }
        )),
        "accept" => assert!(matches!(
            router.process(confirm(), None).unwrap().result,
            RequestResult::Accepted { .. }
        )),
        "transfer" | "grant" => {
            let admit = operation == "grant";
            store
                .call(move |db| {
                    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
                    let work: String =
                        tx.query_row("SELECT work_id FROM work", [], |r| r.get(0))?;
                    let owner = ExecutorKey::Member(member.nick);
                    let now = chrono::Utc::now();
                    let day = now
                        .with_timezone(&chrono::Local)
                        .format("%Y-%m-%d")
                        .to_string();
                    let mut grant =
                        squad_store::leases::claim(&tx, work.parse().unwrap(), &owner, now, None)?
                            .unwrap();
                    prepare_native_generation_in(
                        &tx,
                        &mut grant,
                        now,
                        &day,
                        Some(input),
                        20_000_000,
                    )?;
                    tx.commit()?;
                    if admit {
                        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
                        let mut budget = RunBudget::open_in(&tx, &run.to_string(), None).unwrap();
                        let decision = decide_native_send_in(
                            &tx,
                            &mut budget,
                            &grant,
                            request,
                            &AdmissionPolicy {
                                daily_limit_micros: 20_000_000,
                                confirmation_threshold_micros: 0,
                                force_review: false,
                            },
                            None,
                        );
                        let NativeSendDecision::Run(permit) = decision else {
                            panic!("funded Question did not issue a grant: {decision:?}");
                        };
                        tx.commit()?;
                        drop(permit);
                    }
                    Ok(())
                })
                .unwrap();
        }
        _ => unreachable!(),
    }
    assert!(f.fake.captured_bodies().await.is_empty());
    assert!(std::env::var("SQUAD_NATIVE_KILL_TX").is_err());
}

fn launch_question(
    path: &Path,
    operation: &str,
    cut: Option<(usize, &str)>,
) -> std::process::Output {
    let mut cmd = std::process::Command::new(std::env::current_exe().unwrap());
    cmd.args([
        "--exact",
        "question_cuts::question_writer_cut_child",
        "--nocapture",
    ])
    .env(QUESTION_CUT_DB, path)
    .env(QUESTION_CUT_OPERATION, operation);
    if let Some((index, boundary)) = cut {
        cmd.env("SQUAD_NATIVE_KILL_TX", index.to_string())
            .env("SQUAD_NATIVE_KILL_BOUNDARY", boundary);
    }
    cmd.output().unwrap()
}

#[test]
fn question_and_prepaid_transfer_writer_cuts_keep_exact_ownership() {
    for (operation, needle) in [
        ("pending", "INSERT INTO room_questions"),
        ("accept", "UPDATE admission_approvals SET consumed=1"),
        ("transfer", "INSERT INTO attempts("),
        ("grant", "INSERT INTO admission_starts("),
    ] {
        let baseline = tempfile::tempdir().unwrap();
        let path = baseline.path().join("squad.db");
        let result = launch_question(&path, operation, None);
        assert!(
            result.status.success(),
            "{operation}: {}",
            String::from_utf8_lossy(&result.stdout)
        );
        let trace: Vec<Vec<String>> =
            serde_json::from_slice(&std::fs::read(path.with_extension("trace.json")).unwrap())
                .unwrap();
        let target = trace
            .iter()
            .position(|writes| writes.iter().any(|sql| sql.contains(needle)))
            .unwrap();
        for cut in (1..=trace[target].len())
            .map(|n| format!("write:{n}"))
            .chain(["before_commit".into(), "after_commit".into()])
        {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("squad.db");
            let result = launch_question(&path, operation, Some((target, &cut)));
            assert_eq!(
                result.status.code(),
                Some(73),
                "{operation}/{cut}: {result:?}"
            );
            let maximum: i64 = std::fs::read_to_string(path.with_extension("quote"))
                .unwrap()
                .parse()
                .unwrap();
            let committed = cut == "after_commit";
            let funded =
                matches!(operation, "transfer" | "grant") || operation == "accept" && committed;
            let moved = operation == "grant" || operation == "transfer" && committed;
            let granted = operation == "grant" && committed;
            let review = operation != "pending" || committed;
            for _ in 0..2 {
                let mut db = Connection::open(&path).unwrap();
                assert!(restore_admission(&mut db).unwrap().is_empty());
                assert_hold_invariant(&db);
                let rows: (i64, i64, i64, i64, i64, i64, i64) = db
                    .query_row(
                        "SELECT (SELECT COUNT(*) FROM room_questions),
                       (SELECT COUNT(*) FROM admission_approvals WHERE consumed=1),
                       (SELECT COUNT(*) FROM work),(SELECT COUNT(*) FROM attempts),
                       (SELECT COALESCE(SUM(held_micros),0) FROM admission_jobs),
                       (SELECT COALESCE(SUM(amount_micros),0) FROM reservations),
                       (SELECT COUNT(*) FROM admission_starts)",
                        [],
                        |r| {
                            Ok((
                                r.get(0)?,
                                r.get(1)?,
                                r.get(2)?,
                                r.get(3)?,
                                r.get(4)?,
                                r.get(5)?,
                                r.get(6)?,
                            ))
                        },
                    )
                    .unwrap();
                assert_eq!(
                    (rows.0, rows.1, rows.2, rows.3, rows.6),
                    (
                        i64::from(review),
                        i64::from(funded),
                        i64::from(funded),
                        i64::from(moved),
                        i64::from(granted)
                    )
                );
                assert_eq!(rows.4 + rows.5, if funded { maximum } else { 0 });
                assert_eq!(rows.5, if moved { maximum / 2 } else { 0 });
                if granted {
                    let state: String = db
                        .query_row("SELECT state FROM admission_starts", [], |r| r.get(0))
                        .unwrap();
                    assert_eq!(state, "abandoned");
                }
            }
        }
    }
}
