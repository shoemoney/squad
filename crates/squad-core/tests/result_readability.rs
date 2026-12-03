#[path = "support/result_readability.rs"]
mod readability;
use readability::{headline_violations, violations};

use squad_core::export::result::{self, ResultMeta};
use squad_protocol::ContestKind;

const MODES: &[(&str, ContestKind)] = &[
    ("survey", ContestKind::Survey),
    ("debate", ContestKind::Debate),
    ("tournament", ContestKind::Tournament),
    ("grill", ContestKind::Grill),
    ("census", ContestKind::Census),
    ("crosscheck", ContestKind::Crosscheck),
    ("probe", ContestKind::Probe),
    ("forge", ContestKind::Forge),
    ("forecast", ContestKind::Forecast),
    ("decide", ContestKind::Decide),
    ("negotiate", ContestKind::Negotiate),
    ("blow_it_up", ContestKind::BlowItUp),
    ("negative_nancy", ContestKind::NegativeNancy),
    ("rank", ContestKind::Rank),
    ("readback", ContestKind::Readback),
    ("debug", ContestKind::Debugging),
    ("trace", ContestKind::Trace),
    ("tune", ContestKind::Tune),
    ("bass_ackwards_prd", ContestKind::BassAckwardsPrd),
];

#[test]
fn every_mode_writes_readable_healthy_and_failed_member_results() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/results");
    assert_eq!(MODES.len(), 19);
    for &(name, kind) in MODES {
        for state in ["healthy", "failed"] {
            let input = std::fs::read_to_string(root.join(format!("{name}.{state}.md"))).unwrap();
            let meta: ResultMeta = serde_json::from_str(
                &std::fs::read_to_string(root.join(format!("{name}.{state}.json"))).unwrap(),
            )
            .unwrap();
            let saved = result::render(&input, kind, &meta);
            assert!(
                headline_violations(&saved).is_empty(),
                "{name}/{state}: {:?}\n{saved}",
                headline_violations(&saved)
            );
            assert!(
                violations(&saved).is_empty(),
                "{name}/{state}: {:?}\n{saved}",
                violations(&saved)
            );
            assert!(
                saved
                    .split_once("\n## Run details\n")
                    .unwrap()
                    .1
                    .lines()
                    .count()
                    <= 32,
                "{name}/{state}: saved Run details must stay short enough to skim"
            );
            // Guard the real export too, so provenance cannot leak upstream.
            assert!(
                violations(&input).is_empty(),
                "export {name}/{state}: {:?}",
                violations(&input)
            );
            if state == "failed" {
                let opening = saved.split("\n\n").nth(1).unwrap().replace('\n', " ");
                assert!(
                    opening.contains(if name == "debate" {
                        "member1"
                    } else {
                        "member5"
                    }) && (opening.contains("did not contribute")
                        || opening.contains("had excluded replies")),
                    "{name}: failure must be disclosed in the outcome: {opening}"
                );
                assert_eq!(
                    saved.matches("could not complete a reply").count(),
                    1,
                    "{name}: disclose failure once"
                );
            }
            if name == "blow_it_up" {
                assert!(
                    saved.contains("1 retained consolidated findings: 1 survived;"),
                    "{saved}"
                );
            }
            if name == "crosscheck" {
                let body = saved.split("\n## Run details\n").next().unwrap();
                assert!(
                    body.contains("Missing handling") && body.contains("Add a concrete control"),
                    "{saved}"
                );
            }
            if name == "census" && state == "healthy" {
                assert!(saved.contains("Found 1 gap;") && saved.contains("gaps still unfound."));
            }
            if name == "probe" {
                let body = saved.split("\n## Run details\n").next().unwrap();
                assert!(
                    body.contains("Remaining possibilities:")
                        && !body.contains("Remaining possibilities: Reference"),
                    "{body}"
                );
            }
        }
    }
}

#[test]
fn guard_rejects_each_forbidden_shape() {
    let valid = "# Outcome\n\nAn answer was selected.\nRead the evidence below.\n\n## Run details\n\n- Contest: 01900000-0000-7000-8000-000000000001\n";
    assert!(violations(valid).is_empty());
    for bad in [
        "deadbeef",
        "01900000-0000-7000-8000-000000000001",
        "MEMBER_RATE_LIMITED",
        "failure_states",
        "operating_conditions",
        "case 0",
        "<details>",
        "<summary>Details</summary>",
        "| A very long table row that extends beyond the seventy-six display cell limit for saved results |",
    ] {
        let broken = valid.replace("Read the evidence below.", bad);
        assert!(!violations(&broken).is_empty(), "guard missed {bad}");
    }
    assert!(!violations(&valid.replacen("# Outcome\n\n", "", 1)).is_empty());
    assert!(
        !violations(&valid.replace("An answer was selected.\nRead the evidence below.", ""))
            .is_empty()
    );
}

#[test]
fn guard_rejects_headlines_that_disagree_with_the_body() {
    for doc in [
        "# Debate\n\n8 criterion scores assessed.\n\n## Full result\n| alpha | clarity | 8/10 | Clear |\n",
        "# Survey\n\n25 unique claims.\n\n## Full result\n\n## Supporting evidence\n\n### Accepted claims\n- One claim.\n",
        "# Blow it up\n\n11 retained consolidated findings: 11 survived.\n\n## Full result\nRebuttal: weakened. Residual: Open.\n",
        "# Crosscheck\n\n1 gap found on the coverage grid.\n\n## Full result\n| gap: Missing handling | 37 |\n",
    ] {
        assert!(!headline_violations(doc).is_empty(), "guard accepted {doc}");
    }
}
