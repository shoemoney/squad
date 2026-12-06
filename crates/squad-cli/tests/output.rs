mod support;
use serde_json::json;
use squad_cli::output::Output;
use squad_protocol::*;
use support::*;

#[test]
fn all_mode_preflights_keep_script_estimates_warnings_and_reused_inputs() {
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    let mut output = Output {
        quiet: false,
        json: true,
        stdout: &mut stdout,
        stderr: &mut stderr,
    };
    for kind in [
        ContestKind::Tournament,
        ContestKind::Grill,
        ContestKind::Census,
        ContestKind::Crosscheck,
        ContestKind::Survey,
        ContestKind::Probe,
    ] {
        output
            .preflight(ID.parse().unwrap(), &preflight(kind))
            .unwrap();
    }
    insta::assert_snapshot!(String::from_utf8(stdout).unwrap());
    assert!(stderr.is_empty());
}

#[test]
fn ack_does_not_fabricate_a_cursor_or_message_identity() {
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    Output {
        quiet: false,
        json: true,
        stdout: &mut stdout,
        stderr: &mut stderr,
    }
    .ack(ID.parse().unwrap(), vec![], None)
    .unwrap();
    insta::assert_snapshot!(String::from_utf8(stdout).unwrap(), @r#"{"eventIds":[],"requestId":"01900000-0000-7000-8000-000000000001","schemaVersion":1,"type":"ack"}
"#);
}

// ---- M3.P3.L5.T5 / T7: shared-schema state snapshots ----

fn seeded(
    state_rows: &[(&str, serde_json::Value, bool)],
    day: &str,
    max: i64,
) -> serde_json::Value {
    let temp = tempfile::tempdir().unwrap();
    let db = database(temp.path(), vec![]);
    db.execute(
        "INSERT OR REPLACE INTO vars(name,value) VALUES ('ROUNDS',10),('GRILL_ROUNDS',2),('CENSUS_PASSES',2)",
        [],
    )
    .unwrap();
    db.execute(
        "INSERT INTO scores(nick,wins,losses,trophies) VALUES ('alpha',3,1,2),('beta',1,3,0)",
        [],
    )
    .unwrap();
    db.execute(
        "INSERT INTO spend_daily VALUES ('2026-11-24',4500000,1500000,2)",
        [],
    )
    .unwrap();
    for (kind, state, active) in state_rows {
        db.execute(
            "INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active) VALUES (?,?,1,?,?,?)",
            rusqlite::params![
                state["contestId"].as_str().or_else(|| state["debateId"].as_str()).unwrap(),
                kind,
                state["stateVersion"].as_i64().unwrap_or(1),
                state.to_string(),
                active
            ],
        )
        .unwrap();
    }
    let roster = ["alpha".parse().unwrap(), "beta".parse().unwrap()];
    let state = squad_core::state::snapshot(&db, &roster, &Default::default(), day, max).unwrap();
    let mut value = serde_json::to_value(state).unwrap();
    // Presence timestamps are wall-clock observations; everything else is committed state.
    for participant in value["participants"].as_array_mut().unwrap() {
        participant["observedAt"] = json!("<observed>");
    }
    value
}

#[test]
fn state_json_never_contains_snake_case_wire_names_or_hidden_context() {
    let value = seeded(&[], "2026-11-24", 20_000_000);
    let text = value.to_string();
    for forbidden in [
        "daily_spend",
        "active_contest",
        "pending_preflights",
        "label_map",
        "labelMap",
        "prompt",
    ] {
        assert!(!text.contains(forbidden), "{forbidden}");
    }
    for required in [
        "dailySpend",
        "activeContest",
        "pendingPreflights",
        "scoreboard",
        "trophies",
        "vars",
    ] {
        assert!(value.get(required).is_some(), "{required}");
    }
}

#[test]
fn saved_prd_prints_path_and_emits_export_ready() {
    let saved = event(
        1,
        "contest.artifact",
        json!({
            "contestId":ID,"stepId":ID,"artifactKind":"bass_ackwards_prd.saved",
            "sourceRefs":[],"data":{},"kind":"bass_ackwards_prd","round":0,
            "actor":"system","audience":{"kind":"human"},
            "body":{"filename":"prd-demo.md","path":"/room/exports/prd-demo.md"}
        }),
    );
    for json in [true, false] {
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        Output {
            quiet: false,
            json,
            stdout: &mut stdout,
            stderr: &mut stderr,
        }
        .event(&saved)
        .unwrap();
        let text = String::from_utf8(stdout).unwrap();
        if json {
            assert_eq!(
                serde_json::from_str::<serde_json::Value>(&text).unwrap(),
                serde_json::json!({"schemaVersion":1,"type":"export.ready","scope":"bass_ackwards_prd","filename":"prd-demo.md","path":"/room/exports/prd-demo.md"})
            );
        } else {
            assert_eq!(text, "PRD saved to /room/exports/prd-demo.md\n");
        }
        assert!(stderr.is_empty());
    }
}

#[test]
fn billing_notices_reach_human_quiet_and_json_output() {
    for code in [
        "BILLING_CONSERVATIVE_FINALIZATION",
        "BILLING_CORRECTION_OVER_LIMIT",
    ] {
        let notice = event(
            1,
            "system.notice",
            json!({"code":code,"text":"Retained billing warning: estimated charge; review the saved receipt or cancel."}),
        );
        for quiet in [false, true] {
            for json in [false, true] {
                let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
                Output {
                    quiet,
                    json,
                    stdout: &mut stdout,
                    stderr: &mut stderr,
                }
                .event(&notice)
                .unwrap();
                if json {
                    let value: serde_json::Value = serde_json::from_slice(&stdout).unwrap();
                    assert_eq!(value["event"]["payload"]["code"], code);
                    assert!(stderr.is_empty());
                } else {
                    let text = String::from_utf8(stderr).unwrap();
                    assert!(
                        text.contains("Retained billing warning"),
                        "quiet={quiet}, code={code}: {text}"
                    );
                    assert!(!text.contains(code), "raw notice code is not human copy");
                }
            }
        }
    }
}
