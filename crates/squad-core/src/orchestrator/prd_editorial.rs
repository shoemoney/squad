//! Conservative editorial checks over the final specification, not historical claims.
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
    let shared = words(claim).intersection(&words(task)).count();
    let q = quantities(claim);
    let t = quantities(task);
    let numeric = shared >= 2 && !q.is_empty() && !t.is_empty() && q.is_disjoint(&t);
    let c = claim.to_lowercase();
    let task = task.to_lowercase();
    let ring = c.contains("snapshot")
        && (c.contains("two-slot") || c.contains("last/prev") || c.contains("ring"))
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
                && !conflicting_claim(question, &line.text)
        })
}
pub fn editorial_findings(d: &BassAckwardsPrdDocument) -> Vec<String> {
    let mut out = Vec::new();
    for (i, line) in d.lines().iter().enumerate() {
        if d.lines()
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
}
