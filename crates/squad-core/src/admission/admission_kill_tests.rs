//! Kill the actual writer process at transaction checkpoints; Drop cannot help.
use super::*;

fn snapshot(db: &Connection) -> String {
    let mut tables = Vec::new();
    for table in [
        "admission_runs",
        "admission_jobs",
        "admission_approvals",
        "admission_starts",
        "spend_daily",
    ] {
        let mut q = db
            .prepare(&format!("SELECT * FROM {table} ORDER BY rowid"))
            .unwrap();
        let columns = q.column_count();
        let rows = q
            .query_map([], |r| {
                Ok((0..columns)
                    .map(|i| format!("{:?}", r.get_ref(i).unwrap()))
                    .collect::<Vec<_>>())
            })
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        tables.push((table, rows));
    }
    format!("{tables:?}")
}
fn execute(db: &mut Connection, operation: &str) {
    let mut run = RunBudget::open(db, "kill-run", Some(100_000)).unwrap();
    let p = policy(100_000);
    match operation {
        "run" => {}
        "review" => {
            let mut review_policy = policy(100_000);
            review_policy.force_review = true;
            let request = AdmissionRequest::Job(job(db, "job", &["scope"]));
            assert!(matches!(
                decide_admission(db, &mut run, request, &review_policy, None),
                AdmissionDecision::NeedsApproval { .. }
            ));
        }
        "accept" | "fund" | "replace" => {
            let id: String = db
                .query_row("SELECT approval_id FROM admission_approvals WHERE accepted=1 AND consumed=0 ORDER BY rowid DESC LIMIT 1", [], |r| {
                    r.get(0)
                })
                .unwrap();
            let token = lookup_approval(db, &id).unwrap();
            let request = AdmissionRequest::Job(job(db, "job", &["scope"]));
            assert!(matches!(
                decide_admission(db, &mut run, request, &p, Some(token)),
                AdmissionDecision::Run(_)
            ));
        }
        "invoke" => {
            let c = call(db, "job", "scope");
            assert!(matches!(
                decide_admission(db, &mut run, AdmissionRequest::Invocation(c), &p, None),
                AdmissionDecision::Run(_)
            ));
        }
        "send" => {
            let id: String = db
                .query_row("SELECT start_id FROM admission_starts", [], |r| r.get(0))
                .unwrap();
            let c = call(db, "job", "scope");
            assert!(matches!(
                send_gate(db, &id, &c, &p, None).unwrap(),
                GateDecision::Allowed
            ));
        }
        _ => panic!("unknown kill operation"),
    }
}
#[test]
fn admission_writer_kill_child() {
    let Ok(path) = std::env::var("SQUAD_AUTHORITY_KILL_DB") else {
        return;
    };
    let mut db = Connection::open(path).unwrap();
    execute(&mut db, &std::env::var("SQUAD_AUTHORITY_KILL_OP").unwrap());
    panic!("requested authority checkpoint was not reached");
}
fn setup(path: &std::path::Path, operation: &str) {
    let mut db = Connection::open(path).unwrap();
    initialize(&mut db, true);
    if operation == "run" {
        return;
    }
    let mut run = RunBudget::open(&mut db, "kill-run", Some(100_000)).unwrap();
    if matches!(operation, "invoke" | "send" | "replace") {
        drop(funded(
            &mut db,
            &mut run,
            "job",
            &["scope"],
            &policy(100_000),
        ));
    }
    if operation == "replace" {
        // A changed whole-job contract exercises release/delete/debit/reserve.
        db.execute(
            "UPDATE catalog SET pricing_json=?",
            [json!({"prompt":"0.000002","completion":"0"}).to_string()],
        )
        .unwrap();
    }
    if matches!(operation, "accept" | "fund" | "replace") {
        // Review and explicit acceptance are durable prerequisites, outside the
        // transaction under test. The child only consumes this stored receipt.
        let request = AdmissionRequest::Job(job(&db, "job", &["scope"]));
        let mut p = policy(100_000);
        p.force_review = true;
        let AdmissionDecision::NeedsApproval { review, .. } =
            decide_admission(&mut db, &mut run, request, &p, None)
        else {
            panic!("prepare exact accepted review")
        };
        review.accept(&db).unwrap();
    }
    if operation == "send" {
        execute(&mut db, "invoke");
        let today = day();
        let yesterday = (chrono::Local::now() - chrono::Duration::days(1))
            .format("%Y-%m-%d")
            .to_string();
        db.execute("UPDATE admission_starts SET day=?", [&yesterday])
            .unwrap();
        db.execute(
            "UPDATE spend_daily SET day=? WHERE day=?",
            params![yesterday, today],
        )
        .unwrap();
    }
}
#[test]
fn authority_process_kills_recover_atomic_money_and_never_restore_send_permits() {
    for (operation, stages) in [
        ("run", vec!["admission.run_open"]),
        (
            "review",
            vec![
                "admission.review",
                "admission.before_commit",
                "admission.after_commit",
            ],
        ),
        ("accept", vec!["admission.approval"]),
        (
            "fund",
            vec![
                "admission.funding_reserve",
                "admission.funding_debit",
                "admission.funding_job",
                "admission.before_commit",
                "admission.after_commit",
            ],
        ),
        (
            "replace",
            vec![
                "admission.funding_release",
                "admission.funding_delete",
                "admission.funding_debit",
                "admission.funding_reserve",
                "admission.funding_job",
                "admission.before_commit",
                "admission.after_commit",
            ],
        ),
        (
            "invoke",
            vec![
                "admission.job_remaining",
                "admission.start",
                "admission.before_commit",
                "admission.after_commit",
            ],
        ),
        (
            "send",
            vec![
                "send.release_old_day",
                "send.transfer_day",
                "send.unknown",
                "send.mark_sending",
                "send.before_commit",
                "send.after_commit",
            ],
        ),
    ] {
        for stage in stages {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("kill.sqlite");
            setup(&path, operation);
            let mut db = Connection::open(&path).unwrap();
            let before = snapshot(&db);
            // Successful reference is generated on a separate copy, preserving
            // randomized IDs/times only by comparing financial projections below.
            let money_before = money(&db);
            drop(db);
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "admission::authority::tests::kill::admission_writer_kill_child",
                    "--exact",
                    "--nocapture",
                ])
                .env("SQUAD_AUTHORITY_KILL_DB", &path)
                .env("SQUAD_AUTHORITY_KILL_OP", operation)
                .env("SQUAD_ADMISSION_KILL_AT", stage)
                .output()
                .unwrap();
            assert_eq!(
                output.status.code(),
                Some(73),
                "{operation}/{stage}: {} {}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            db = Connection::open(&path).unwrap();
            let committed = stage.ends_with("after_commit");
            if !committed {
                assert_eq!(snapshot(&db), before, "partial commit {operation}/{stage}");
                assert_eq!(money(&db), money_before);
            }
            if committed && matches!(operation, "fund" | "replace" | "invoke") {
                let bound = call(&db, "job", "scope").quote().upper_bound_micros() as i64;
                assert_eq!(
                    money(&db),
                    (0, bound, 0, bound),
                    "whole committed money {operation}/{stage}"
                );
                let (remaining, held): (i64, i64) = db
                    .query_row(
                        "SELECT remaining_micros,held_micros FROM admission_jobs",
                        [],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .unwrap();
                assert_eq!(
                    (remaining, held),
                    if operation == "invoke" {
                        (0, 0)
                    } else {
                        (bound, bound)
                    }
                );
            }
            if committed && operation == "send" {
                assert_eq!(
                    db.query_row("SELECT state FROM admission_starts", [], |r| r
                        .get::<_, String>(0))
                        .unwrap(),
                    "sending"
                );
                assert_eq!(money(&db).2, 1);
            }
            let recoveries = super::super::super::restore_admission(&mut db).unwrap();
            let invalid:i64=db.query_row("SELECT COUNT(*) FROM admission_starts WHERE state NOT IN ('abandoned','unknown','settled')",[],|r|r.get(0)).unwrap();
            assert_eq!(invalid, 0, "recovery {operation}/{stage}");
            let (spent, held, unknown, debit) = money(&db);
            assert_eq!(spent, 0);
            assert_eq!(unknown, recoveries.len() as i64);
            assert_eq!(held, debit);
            if recoveries.is_empty() {
                assert_eq!(held, 0, "unsent money held forever {operation}/{stage}");
            } else {
                assert!(held > 0);
                assert!(
                    recoveries
                        .iter()
                        .all(|r| r.recommended == super::super::super::RecoveryChoice::Reconcile)
                );
            }
            // Calling the private gate here performs no HTTP; recovery's public
            // return type exposes choices only, with no reconstructible permit.
        }
    }
}
fn money(db: &Connection) -> (i64, i64, i64, i64) {
    db.query_row("SELECT COALESCE((SELECT SUM(spent_micros) FROM spend_daily),0),COALESCE((SELECT SUM(reserved_micros) FROM spend_daily),0),COALESCE((SELECT SUM(unknown_calls) FROM spend_daily),0),COALESCE((SELECT SUM(debited_micros) FROM admission_runs),0)",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).unwrap()
}
