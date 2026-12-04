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
fn names_replacement(text: &str) -> bool {
    ["supersed", "replac", "instead", "retir", "no longer"]
        .iter()
        .any(|v| text.contains(v))
}
fn different_quantities(a: &BTreeSet<String>, b: &BTreeSet<String>) -> bool {
    let is_slot = |v: &String| v.ends_with("slot") || v.ends_with("slots");
    [true, false].into_iter().any(|slots| {
        let left = a
            .iter()
            .filter(|v| is_slot(v) == slots)
            .collect::<BTreeSet<_>>();
        let right = b
            .iter()
            .filter(|v| is_slot(v) == slots)
            .collect::<BTreeSet<_>>();
        !left.is_empty() && !right.is_empty() && left.is_disjoint(&right)
    })
}
fn numeric_conflict(
    claim: &str,
    task: &str,
    old: &BTreeSet<String>,
    new: &BTreeSet<String>,
) -> bool {
    if !different_quantities(old, new) {
        return false;
    }
    let left = words(claim);
    let right = words(task);
    // Export and restore may deliberately have different bounds.
    let separate = (left.contains("export")
        && !left.contains("restore")
        && right.contains("restore")
        && !right.contains("export"))
        || (left.contains("restore")
            && !left.contains("export")
            && right.contains("export")
            && !right.contains("restore"));
    let metadata = "file files limit limits size sizes maximum minimum max min cap caps budget budgets value values byte bytes slot slots old new previous prior legacy per has have number count set use uses keep kept replace replaced superseded require requires task tasks";
    !separate
        && left.intersection(&right).count() >= 2
        && left
            .intersection(&right)
            .any(|w| !metadata.split_whitespace().any(|m| m == w))
}

fn consumed_snapshot(text: &str) -> bool {
    text.contains("snapshot")
        && (text.contains("one-step") || text.contains("one step") || text.contains("after use"))
        && ["clear", "discard", "consume"]
            .iter()
            .any(|v| text.contains(v))
}
fn ring_conflict(claim: &str, task: &str) -> bool {
    let ring = claim.contains("snapshot")
        && (claim.contains("two-slot")
            || claim.contains("two slot")
            || claim.contains("last/prev")
            || claim
                .split(|c: char| !c.is_alphanumeric())
                .any(|w| w == "ring"));
    ring && consumed_snapshot(task) && !(names_replacement(claim) && consumed_snapshot(claim))
}
pub fn conflicting_claim(claim: &str, task: &str) -> bool {
    let q = quantities(claim);
    let c = claim.to_lowercase();
    if q.is_empty() && !c.contains("snapshot") {
        return false;
    }
    let numeric = numeric_conflict(claim, task, &q, &quantities(task));
    numeric || ring_conflict(&c, &task.to_lowercase())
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
                            | "verify"
                            | "test"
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
/// Reconcile fixed imported quantities, snapshot designs and explicit browser/native
/// alternatives. This bounded lexical guard does not prove semantic equivalence.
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
    let fixed_claims = claims.clone();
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
    for claim in &fixed_claims {
        for line in d.lines() {
            if !conflicting_claim(claim, &line.text) {
                continue;
            }
            let old = quantities(claim);
            let new = quantities(&line.text);
            let numeric = numeric_conflict(claim, &line.text, &old, &new);
            let ring = ring_conflict(claim, &line.text.to_lowercase());
            let numeric_reconciled = !numeric
                || statements.iter().any(|s| {
                    let q = quantities(s);
                    names_replacement(s) && !old.is_disjoint(&q) && !new.is_disjoint(&q)
                });
            let ring_reconciled = !ring
                || statements
                    .iter()
                    .any(|s| names_replacement(s) && consumed_snapshot(s) && s.contains("ring"));
            if !numeric_reconciled || !ring_reconciled {
                let feature = if numeric {
                    format!(
                        "{} -> {}",
                        old.iter().cloned().collect::<Vec<_>>().join("/"),
                        new.iter().cloned().collect::<Vec<_>>().join("/")
                    )
                } else {
                    "snapshot ring -> one-step cleared snapshot".into()
                };
                out.push(format!("Fixed review remedy conflicts with {} ({feature}). Explicitly reconcile old and final safeguards in the overview or task risks; keep final requirements.",identity(&line.key,&line.local_id)));
            }
        }
    }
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

fn unfinished(text: &str) -> bool {
    [
        "stub",
        "not implemented",
        "not yet implemented",
        "unimplemented",
        "not handled",
        "unhandled",
        "unbounded",
        "to implement",
        "awaits implementation",
        "planned implementation",
        "not complete",
        "not done",
    ]
    .iter()
    .any(|p| text.contains(p))
}
fn completed(text: &str) -> bool {
    if [
        "not implemented",
        "not yet implemented",
        "unimplemented",
        "not complete",
        "not done",
        "will be",
        "must be",
        "should be",
        "to be implemented",
        "in the plan",
        "in plan",
    ]
    .iter()
    .any(|p| text.contains(p))
    {
        return false;
    }
    text.split(|c: char| !c.is_alphanumeric())
        .any(|w| matches!(w, "implemented" | "completed" | "done"))
        || [
            "is complete",
            "are complete",
            "is fixed",
            "now streams",
            "is bounded",
        ]
        .iter()
        .any(|p| text.contains(p))
}
fn subject(text: &str) -> BTreeSet<String> {
    let generic = "implemented completed done complete fixed already now mandatory acquire acquisition release function functions hook hooks stub stubs unimplemented handled unhandled bounded unbounded whole file stream streams streaming currently remaining yet prior proposed planned fallback awaits verification verified test tests testing passes passed evidence contract spec not";
    words(text)
        .into_iter()
        .map(|w| match w.as_str() {
            "locks" | "locking" => "lock".into(),
            _ => w,
        })
        .filter(|w| {
            w.chars().next().is_some_and(char::is_alphabetic)
                && !generic.split_whitespace().any(|g| g == w)
        })
        .collect()
}
fn same_subject(feature: &BTreeSet<String>, text: &str) -> bool {
    !feature.is_empty() && feature.intersection(&subject(text)).count() >= feature.len().min(2)
}
/// An imported unresolved disposition is evidence, not proof that a mitigation
/// is implemented. Reconcile an affirmative completion claim with stubbed or
/// still-to-build work before presenting current risk state.
pub fn state_findings(d: &BassAckwardsPrdDocument, material: &str) -> Vec<String> {
    let normalize = |s: &str| s.to_lowercase().replace('-', " ");
    let current = std::iter::once(d.overview.as_str())
        .chain(d.lines().into_iter().map(|l| l.risk.as_str()))
        .map(normalize)
        .collect::<Vec<_>>();
    let mut claims = current.clone();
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
        if finding.get("status").and_then(serde_json::Value::as_str) != Some("fixed")
            && let Some(handling) = finding.get("handling").and_then(serde_json::Value::as_str)
        {
            claims.push(normalize(handling));
        }
    }
    let mut out = BTreeSet::new();
    for claim in claims
        .iter()
        .flat_map(|s| s.split(['.', ';', '\n']))
        .filter(|s| completed(s))
    {
        let feature = subject(claim);
        if feature.is_empty() {
            continue;
        }
        let contradictory = claims
            .iter()
            .any(|s| unfinished(s) && same_subject(&feature, s));
        let still_planned = d.lines().iter().any(|l| {
            let text = normalize(&l.text);
            (text.starts_with("implement ")
                || text.starts_with("build ")
                || text.contains(" implement "))
                && same_subject(&feature, &text)
        });
        let reconciled = current
            .iter()
            .any(|s| unfinished(s) && same_subject(&feature, s))
            && !current
                .iter()
                .flat_map(|s| s.split(['.', ';', '\n']))
                .any(|s| completed(s) && same_subject(&feature, s));
        let verification_only_scope = !still_planned
            && current
                .iter()
                .any(|s| names_replacement(s) && completed(s) && same_subject(&feature, s));
        if (contradictory || still_planned) && !reconciled && !verification_only_scope {
            out.insert(format!("Open risk state claims completion for {}, but other statements or final tasks leave it unfinished. Reconcile it as planned/unverified; it cannot be both implemented and stubbed.",feature.into_iter().collect::<Vec<_>>().join(" ")));
        }
    }
    out.into_iter().collect()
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
        assert!(!conflicting_claim(
            "Export backup file limit is 5 MB.",
            "Restore backup file limit is 16 MB."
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
    fn stale_risks_and_answered_questions_are_advisory_without_coverage_failure() {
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
        assert_eq!(
            checks,
            super::super::checks(&d, &done),
            "only declared mapping/coverage affects structural checks"
        );
        assert!(
            !checks
                .uncovered
                .iter()
                .any(|f| f.contains("already answered")),
            "prose notes cannot become structural coverage failures"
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
    #[test]
    fn collective_fixes_claim_requires_named_prerequisites() {
        let f: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/prd-quality/reported-aggregate-prerequisites.json"
        ))
        .unwrap();
        let mut d = document();
        d.milestones[0].phases[0].line_items[0].text = f["badGate"].as_str().unwrap().into();
        assert!(
            super::super::dependency_findings(&d)
                .iter()
                .any(|f| f.contains("aggregate prerequisite"))
        );
        d.milestones[0].phases[0].line_items[0].text = f["narrowGate"].as_str().unwrap().into();
        assert!(
            !super::super::dependency_findings(&d)
                .iter()
                .any(|f| f.contains("aggregate prerequisite"))
        );
    }
    #[test]
    fn open_risk_cannot_claim_a_planned_stubbed_lock_is_done() {
        let f: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/prd-quality/reported-open-risk-state.json"
        ))
        .unwrap();
        let mut material = String::from(
            "Original question:\nBuild an offline tracker.\n\nCurrent best version:\nImplement a mandatory lock.\n\nFinding ledger (open):",
        );
        for (i, entry) in f["history"].as_array().unwrap().iter().enumerate() {
            material.push_str(&format!("\nSaved evidence {i}\n{entry}"));
        }
        let mut d = document();
        d.milestones[0].phases[0].line_items[0].text = f["task"].as_str().unwrap().into();
        d.milestones[0].phases[0].line_items[0].risk = f["badRisk"].as_str().unwrap().into();
        let data = serde_json::json!({"endResult":material});
        let findings = super::super::quality_findings(
            &squad_protocol::WorkKind::BassAckwardsPrdMerge,
            &data,
            &serde_json::to_value(&d).unwrap(),
        );
        assert!(
            findings.iter().any(|f| f.contains("risk state")),
            "{findings:?}"
        );
        d.milestones[0].phases[0].line_items[0].risk = f["pendingRisk"].as_str().unwrap().into();
        let findings = super::super::quality_findings(
            &squad_protocol::WorkKind::BassAckwardsPrdMerge,
            &data,
            &serde_json::to_value(&d).unwrap(),
        );
        assert!(
            !findings.iter().any(|f| f.contains("risk state")),
            "{findings:?}"
        );
        assert!(
            data["endResult"]
                .as_str()
                .unwrap()
                .contains("The mandatory lock is implemented.")
        );
    }
    #[test]
    fn imported_fixed_limits_and_snapshot_design_require_current_reconciliation() {
        let f: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/prd-quality/reported-fixed-remedy-reconciliation.json"
        ))
        .unwrap();
        let mut d = document();
        d.milestones[0].phases[0].line_items[0].text = f["finalTask"].as_str().unwrap().into();
        let mut material = String::new();
        for (i, remedy) in f["remedies"].as_array().unwrap().iter().enumerate() {
            material.push_str(&format!(
                "\nSaved evidence {i}\n{}",
                serde_json::json!({"status":"fixed","handling":remedy})
            ));
        }
        let findings = review_findings(&d, &material);
        assert!(
            findings
                .iter()
                .any(|s| s.contains("5mb") && s.contains("16mb")),
            "{findings:?}"
        );
        assert!(
            findings.iter().any(|s| s.contains("snapshot ring")),
            "{findings:?}"
        );
        let overview = d.overview.clone();
        d.overview.push_str(f["reconciliation"].as_str().unwrap());
        assert!(review_findings(&d, &material).is_empty());
        d.overview = overview;
        d.milestones[0].phases[0].line_items[0].risk = f["reconciliation"].as_str().unwrap().into();
        assert!(review_findings(&d, &material).is_empty());
        assert!(
            !editorial_findings(&d)
                .iter()
                .any(|f| f.contains("risk contradicts"))
        );
    }
    #[test]
    fn implemented_mitigation_can_leave_only_verification_open() {
        let f: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/prd-quality/reported-open-risk-state.json"
        ))
        .unwrap();
        let mut d = document();
        for milestone in &mut d.milestones {
            for phase in &mut milestone.phases {
                for line in &mut phase.line_items {
                    line.text = "Verify the existing implementation.".into();
                    line.risk = "Verification remains.".into();
                }
            }
        }
        d.milestones[0].phases[0].line_items[0].text =
            f["verificationOnlyTask"].as_str().unwrap().into();
        d.milestones[0].phases[0].line_items[0].risk =
            f["completedButUnverifiedRisk"].as_str().unwrap().into();
        let mut material = String::new();
        for (i, entry) in f["history"].as_array().unwrap().iter().enumerate() {
            material.push_str(&format!("\nSaved evidence {i}\n{entry}"));
        }
        assert!(state_findings(&d, &material).is_empty());
    }
    #[test]
    fn open_import_cannot_be_streaming_and_unhandled_at_once() {
        let f: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/prd-quality/reported-open-risk-state.json"
        ))
        .unwrap();
        let mut d = document();
        d.milestones[0].phases[0].line_items[0].text = f["importTask"].as_str().unwrap().into();
        let mut material = String::new();
        for (i, entry) in f["importHistory"].as_array().unwrap().iter().enumerate() {
            material.push_str(&format!("\nSaved evidence {i}\n{entry}"));
        }
        let data = serde_json::json!({"endResult":material});
        let findings = super::super::quality_findings(
            &squad_protocol::WorkKind::BassAckwardsPrdMerge,
            &data,
            &serde_json::to_value(&d).unwrap(),
        );
        assert!(
            findings.iter().any(|s| s.contains("risk state")),
            "{findings:?}"
        );
        d.milestones[0].phases[0].line_items[0].risk =
            f["importPendingRisk"].as_str().unwrap().into();
        let findings = super::super::quality_findings(
            &squad_protocol::WorkKind::BassAckwardsPrdMerge,
            &data,
            &serde_json::to_value(&d).unwrap(),
        );
        assert!(
            !findings.iter().any(|s| s.contains("risk state")),
            "{findings:?}"
        );
    }
}
