//! Conservative editorial checks and reconciliation of historical review remedies.
use squad_protocol::bass_ackwards_prd::*;
use std::{collections::BTreeSet, sync::LazyLock};
fn words(s: &str) -> BTreeSet<String> {
    let stop = "a an the is are be to of for with by in on and or what which how whether should would could can do does we it its this that after before confirm decide define choose policy question implement implementation need needs risk risks remain remains";
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(|s| {
            let s = s.to_lowercase();
            match s.as_str() {
                "snapshots" => "snapshot".into(),
                "limits" => "limit".into(),
                "restoring" | "restored" => "restore".into(),
                _ => s,
            }
        })
        .filter(|s| s.len() > 2 && !stop.split_whitespace().any(|w| w == s))
        .collect()
}
fn quantities(s: &str) -> BTreeSet<String> {
    let normalized = s
        .to_lowercase()
        .replace("two-slot", "2 slots")
        .replace("two slots", "2 slots");
    static PATTERN: LazyLock<Option<regex::Regex>> = LazyLock::new(|| {
        regex::Regex::new(r"\b[0-9]+(?:\.[0-9]+)?\s*(?:mib|mb|gib|gb|slots?)\b").ok()
    });
    let Some(pattern) = PATTERN.as_ref() else {
        return BTreeSet::new();
    };
    pattern
        .find_iter(&normalized)
        .map(|m| m.as_str().split_whitespace().collect())
        .collect()
}
pub fn conflicting_claim(claim: &str, task: &str) -> bool {
    let q = quantities(claim);
    let c = claim.to_lowercase();
    let ring_claim = c.contains("snapshot")
        && (c.contains("two-slot") || c.contains("last/prev") || c.contains("ring"));
    if q.is_empty() && !ring_claim {
        return false;
    }
    let t = quantities(task);
    let numeric = !q.is_empty()
        && !t.is_empty()
        && q.is_disjoint(&t)
        && words(claim).intersection(&words(task)).count() >= 2;
    let task = task.to_lowercase();
    let ring = ring_claim
        && task.contains("snapshot")
        && (task.contains("one-step revert") || task.contains("after use"))
        && (task.contains("clear") || task.contains("discard") || task.contains("consume"));
    numeric || ring
}

pub fn answered_question(question: &str, d: &BassAckwardsPrdDocument) -> bool {
    let q = words(question);
    q.len() >= 2
        && d.lines().iter().any(|line| {
            let task = words(&line.text);
            q.is_subset(&task)
                && !line.text.contains('?')
                && !line.text.split(|c: char| !c.is_alphanumeric()).any(|w| {
                    matches!(
                        w.to_lowercase().as_str(),
                        "choose"
                            | "select"
                            | "determine"
                            | "decide"
                            | "investigate"
                            | "measure"
                            | "define"
                            | "resolve"
                            | "assess"
                            | "evaluate"
                            | "confirm"
                    )
                })
                && !conflicting_claim(question, &line.text)
        })
}
pub fn editorial_findings(d: &BassAckwardsPrdDocument) -> Vec<String> {
    let mut out = Vec::new();
    for (i, line) in d.lines().iter().enumerate() {
        if !line.risk.trim().is_empty()
            && d.lines()
                .iter()
                .any(|task| conflicting_claim(&line.risk, &task.text))
        {
            out.push(format!("Task {} risk contradicts final deliverables; reconcile the risk without reverting final requirements.",i+1));
        }
    }
    for (i, q) in d.open_questions.iter().enumerate() {
        if answered_question(q, d) {
            out.push(format!("Open question {} is already answered by a final task; remove it or state the genuinely unresolved remainder.",i+1));
        } else if d.lines().iter().any(|t| conflicting_claim(q, &t.text)) {
            out.push(format!("Open question {} repeats a superseded design or limit; reconcile it against final tasks.",i+1));
        }
    }
    out
}
/// Historical fixed-finding prose must never be presented as the current design.
/// Keep the source record intact; construct current risk sections from final tasks.
pub fn reconciled_view(
    setup: &BassAckwardsPrdSetup,
    d: &BassAckwardsPrdDocument,
) -> (BassAckwardsPrdSetup, BassAckwardsPrdDocument, String) {
    let mut setup = setup.clone();
    setup.end_result = setup
        .end_result
        .split("\n\nFinding ledger (")
        .next()
        .unwrap_or(&setup.end_result)
        .to_owned();
    let doc = d.clone();
    let mut risks = BTreeSet::new();
    for line in d.lines() {
        if !line.risk.trim().is_empty()
            && !d
                .lines()
                .iter()
                .any(|t| conflicting_claim(&line.risk, &t.text))
        {
            risks.insert(line.risk.clone());
        }
    }
    let body = if risks.is_empty() {
        "- No additional task risks recorded.\n".into()
    } else {
        risks
            .into_iter()
            .map(|r| format!("- {r}\n"))
            .collect::<String>()
    };
    let sections = format!(
        "\n## Risks addressed\nFinal mitigation requirements are specified by the tasks above. Imported finding dispositions are historical evidence, not assertions about the final design or verified implementation.\n\n## Risks still open\n{body}"
    );
    (setup, doc, sections)
}
/// Only flag explicit browser/native alternatives absent from the final tasks.
/// This is a bounded lexical guard, not a general architecture equivalence test.
pub fn review_findings(d: &BassAckwardsPrdDocument, material: &str) -> Vec<String> {
    let normalize = |s: &str| s.to_lowercase().replace('-', " ");
    let tasks = normalize(
        &d.lines()
            .iter()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>()
            .join("\n"),
    );
    let sqlite =
        tasks.contains("sqlite") && (tasks.contains("native") || tasks.contains("single owner"));
    let streaming = tasks.contains("native streaming");
    if !sqlite && !streaming {
        return Vec::new();
    }
    let mut claims = Vec::new();
    for chunk in material.split("\nSaved evidence ").skip(1) {
        let Some((_, raw)) = chunk.split_once('\n') else {
            continue;
        };
        let Some(Ok(finding)) = serde_json::Deserializer::from_str(raw)
            .into_iter::<serde_json::Value>()
            .next()
        else {
            continue;
        };
        if finding.get("status").and_then(serde_json::Value::as_str) == Some("fixed")
            && let Some(handling) = finding.get("handling").and_then(serde_json::Value::as_str)
        {
            claims.push(normalize(handling));
        }
    }
    // Editable risk fields must obey the same final-design reconciliation.
    claims.extend(d.lines().iter().map(|l| normalize(&l.risk)));
    let statements = std::iter::once(d.overview.as_str())
        .chain(d.lines().into_iter().map(|l| l.risk.as_str()))
        .map(normalize)
        .collect::<Vec<_>>();
    let alternatives = [
        ("indexeddb", "sqlite", sqlite),
        ("broadcastchannel", "sqlite", sqlite),
        ("memory mode mirror", "sqlite", sqlite),
        ("web worker", "native streaming", streaming),
    ];
    let mut out = Vec::new();
    for (old, replacement, active) in alternatives {
        if !active || tasks.contains(old) || !claims.iter().any(|c| c.contains(old)) {
            continue;
        }
        let reconciled = statements.iter().chain(claims.iter()).any(|text| {
            text.split(['.', ';', '\n']).any(|sentence| {
                sentence.contains(old)
                    && sentence.contains(replacement)
                    && !sentence.contains('?')
                    && ["supersed", "replac", "instead", "retir", "no longer"]
                        .iter()
                        .any(|verb| sentence.contains(verb))
            })
        });
        if !reconciled {
            out.push(format!("A historical remedy prescribes {old}, absent from final {replacement} tasks. Explicitly reconcile its replacement safeguards in the overview or task risks; do not restore the obsolete design."));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn document() -> BassAckwardsPrdDocument {
        serde_json::from_str(include_str!(
            "../../tests/fixtures/prd-quality/repaired-task-tracker.json"
        ))
        .unwrap()
    }
    #[test]
    fn reported_stale_slot_and_size_claims_conflict_with_final_tasks() {
        assert!(conflicting_claim(
            "Snapshot rollback uses a two-slot last/prev ring.",
            "Implement one-step revert and clear the snapshot after use."
        ));
        assert!(conflicting_claim(
            "Restore file limit is 5 MB.",
            "Restore file limit is 16 MB."
        ));
        assert!(!conflicting_claim(
            "Restore file limit is 16 MB.",
            "Restore file limit is 16 MB."
        ));
    }
    #[test]
    fn answered_questions_fail_while_unresolved_questions_remain() {
        let mut d = document();
        d.milestones[0].phases[0].line_items[0].text = "Restore file limit is 16 MB.".into();
        d.open_questions = vec![
            "What is the restore file limit?".into(),
            "Which supported browsers?".into(),
        ];
        assert!(answered_question(&d.open_questions[0], &d));
        assert!(!answered_question(&d.open_questions[1], &d));
        assert_eq!(editorial_findings(&d).len(), 1);
    }
    #[test]
    fn stale_risks_and_answered_questions_fail_candidate_repair_gate() {
        let mut d = document();
        let line = &mut d.milestones[0].phases[0].line_items[0];
        line.text = "Restore file limit is 16 MB. Implement one-step revert and clear the snapshot after use.".into();
        line.risk =
            "Restore file limit is 5 MB. Snapshot rollback uses a two-slot last/prev ring.".into();
        d.open_questions = vec!["What is the restore file limit?".into()];
        let findings = super::super::quality_findings(
            &squad_protocol::WorkKind::BassAckwardsPrdMerge,
            &serde_json::json!({}),
            &serde_json::to_value(&d).unwrap(),
        );
        assert!(findings.iter().any(|f| f.contains("risk contradicts")));
        assert!(findings.iter().any(|f| f.contains("already answered")));
        let captured: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/prd-quality/captured-task-tracker.json"
        ))
        .unwrap();
        let done: BassAckwardsPrdDone = serde_json::from_value(captured["done"].clone()).unwrap();
        let checks = super::super::checks_for_request(&d, &done, "");
        assert!(!checks.covered);
        assert!(
            checks
                .uncovered
                .iter()
                .any(|f| f.contains("already answered"))
        );
        d.milestones[0].phases[0].line_items[0].risk =
            "Corrupt restore files must leave the working copy intact.".into();
        d.open_questions = vec!["Which supported browsers?".into()];
        assert!(editorial_findings(&d).is_empty());
    }

    #[test]
    fn current_risks_do_not_reimport_historical_designs() {
        let captured: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/prd-quality/captured-task-tracker.json"
        ))
        .unwrap();
        let setup: BassAckwardsPrdSetup =
            serde_json::from_value(captured["setup"].clone()).unwrap();
        let mut d = document();
        d.milestones[0].phases[0].line_items[0].text = "Restore file limit is 16 MB.".into();
        d.milestones[0].phases[0].line_items[0].risk = "Restore file limit is 5 MB.".into();
        let original = setup.end_result.clone();
        let (view, _, risks) = reconciled_view(&setup, &d);
        assert!(!view.end_result.contains("Finding ledger ("));
        assert!(!risks.contains("5 MB"));
        assert!(risks.contains("Final mitigation requirements"));
        assert_eq!(setup.end_result, original);
        assert!(setup.end_result.contains("Finding ledger ("));
    }
    fn native_report() -> serde_json::Value {
        serde_json::from_str(include_str!(
            "../../tests/fixtures/prd-quality/reported-native-consistency.json"
        ))
        .unwrap()
    }
    #[test]
    fn reported_fixed_browser_remedies_need_explicit_native_reconciliation() {
        let f = native_report();
        let mut d = document();
        d.milestones[0].phases[0].line_items[0].text = f["finalTask"].as_str().unwrap().into();
        let mut material = String::from(
            "Original question:\nBuild an offline task tracker.\n\nCurrent best version:\nNative SQLite service.\n\nFinding ledger (fixed):",
        );
        for (i, remedy) in f["fixedRemedies"].as_array().unwrap().iter().enumerate() {
            material.push_str(&format!(
                "\nSaved evidence {i}\n{}",
                serde_json::json!({"status":"fixed", "handling":remedy})
            ));
        }
        let findings = super::super::quality_findings(
            &squad_protocol::WorkKind::BassAckwardsPrdMerge,
            &serde_json::json!({"endResult":material}),
            &serde_json::to_value(&d).unwrap(),
        );
        assert!(
            findings.iter().any(|f| f.contains("historical remedy")),
            "{findings:?}"
        );
        d.overview.push_str(f["replacement"].as_str().unwrap());
        let findings = super::super::quality_findings(
            &squad_protocol::WorkKind::BassAckwardsPrdMerge,
            &serde_json::json!({"endResult":material}),
            &serde_json::to_value(&d).unwrap(),
        );
        assert!(
            !findings.iter().any(|f| f.contains("historical remedy")),
            "{findings:?}"
        );
    }
    #[test]
    fn planned_decisions_are_not_answers_to_open_questions() {
        let f = native_report();
        for case in f["plannedQuestions"].as_array().unwrap() {
            let mut d = document();
            d.milestones[0].phases[0].line_items[0].text = case["task"].as_str().unwrap().into();
            let q = case["question"].as_str().unwrap();
            assert!(
                !answered_question(q, &d),
                "planned decision misreported as answered: {q}"
            );
        }
    }
    #[test]
    fn prerequisite_prose_cannot_leave_affected_work_parallel() {
        let f = native_report();
        let mut d = document();
        d.milestones[0].phases[0].line_items[0].text =
            f["implementationTask"].as_str().unwrap().into();
        d.milestones[0].phases[0].line_items[1].text = f["registerTask"].as_str().unwrap().into();
        assert!(
            super::super::dependency_findings(&d)
                .iter()
                .any(|f| f.contains("affected work"))
        );
    }

    #[test]
    fn named_before_and_inline_consumption_require_predecessors() {
        let mut d = document();
        let lines = &mut d.milestones[0].phases[0].line_items;
        lines[0].text = "Creates: approval register. Complete before Task 2.".into();
        lines[1].text = "Implement the task UI. Requires approval register.".into();
        lines[1].precondition = "A workspace exists.".into();
        lines[1].depends_on.clear();
        assert!(!super::super::dependency_findings(&d).is_empty());
        let producer = identity(
            &d.milestones[0].phases[0].line_items[0].key,
            &d.milestones[0].phases[0].line_items[0].local_id,
        )
        .to_owned();
        d.milestones[0].phases[0].line_items[1]
            .depends_on
            .push(producer);
        assert!(super::super::dependency_findings(&d).is_empty());
    }
}
