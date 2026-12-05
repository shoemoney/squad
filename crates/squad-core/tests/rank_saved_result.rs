use squad_core::export::result::{self, ResultMeta};
use squad_protocol::ContestKind;

#[test]
fn rank_document_names_items_and_retains_comparison_audit_in_appendix() {
    let source = "# RANK\n\nCriterion: impact\n\nResult: ranked\n\n## ORDER\n\n1. I1 — Fix data loss (score 1.0; 3–0)\n   clear gap (90% implied win chance)\n2. I2 — Search (score 0.0; 0–3)\n\n### Why the top items\n\n- I1: Prevents lost work\n- I2: Saves time\n\nCaveats: No usability test\n\n## CYCLES\n\nC1: I1 → I2\n\nJudgments returned: 1/3\n\n## Win matrix and fitted strengths\n\nI1: 0, 3\n\nSkipped at rank.compare: @b\n\n## All judgments\n\n- @a P1: A=I1 B=I2; winner=A; More impact\n";
    let saved = result::render(
        source,
        ContestKind::Rank,
        &ResultMeta {
            label: "Rank".into(),
            scope: "rank".into(),
            topic: "Impact".into(),
            ..Default::default()
        },
    );
    let (main, appendix) = saved.split_once(result::APPENDIX_HEADING).unwrap();
    assert!(
        main.replace('\n', " ")
            .contains("2 items ranked; the top item is Fix data loss.")
    );
    assert!(main.contains("1. Fix data loss (score 1.0; 3–0)"));
    assert!(main.contains("- Fix data loss: Prevents lost work"));
    assert!(main.contains("No usability test"));
    assert!(main.contains("Judgments returned: 1/3"));
    assert!(
        main.replace('\n', " ")
            .contains("b did not provide a usable reply for a required step")
            && main.replace('\n', " ").contains("did not contribute")
    );
    assert!(!main.contains("rank.compare"));
    for id in ["I1", "I2", "P1", "C1"] {
        assert!(!main.contains(id));
        assert!(!appendix.contains(id));
    }
    assert!(main.contains("winner=A; More impact"));
}

#[test]
fn insufficient_comparisons_summary_explains_the_outcome_instead_of_repeating_the_criterion() {
    let saved = result::render(
        "# RANK\n\nCriterion: impact\n\nResult: Too few usable comparisons to produce an order.\n\nNo fitted order: insufficient accepted comparisons.\n",
        ContestKind::Rank,
        &ResultMeta {
            label: "Rank".into(),
            scope: "rank".into(),
            ..Default::default()
        },
    );
    let summary = saved.split("\n\n").nth(1).unwrap().replace('\n', " ");
    assert!(summary.contains("Too few usable comparisons to produce an order."));
    assert!(!summary.contains("Criterion:"));
}

#[test]
fn product_names_before_a_dash_are_not_internal_item_addresses() {
    let source = "# RANK\n\nCriterion: storage\n\nResult: ranked\n\n## ORDER\n\n1. S3 — object storage (score 1.0)\n2. R2 — object storage (score 0.0)\n";
    let saved = result::render(source, ContestKind::Rank, &ResultMeta::default());
    assert!(saved.contains("1. S3 — object storage (score 1.0)"));
    assert!(saved.contains("2. R2 — object storage (score 0.0)"));
}

#[test]
fn rank_supporting_evidence_preserves_cycle_and_comparison_preamble() {
    let raw = "# RANK\n\nCriterion: impact\n\nResult: ranked\n\n## ORDER\n\n1. I1 — Resilient queue (score 1.0)\n2. I2 — Search index (score 0.0)\n3. I3 — Offline cache (score -1.0)\n\n## CYCLES\n\nC1: I1 → I2 → I3 → I1\n\n## All judgments\n\n- @alpha P1: A=I1 B=I2; winner=A; Reliability first\n- @beta P2: A=I2 B=I3; winner=A; Faster search\n- @gamma P3: A=I3 B=I1; winner=A; Offline use\n";
    let saved = result::render(raw, ContestKind::Rank, &result::ResultMeta::default());
    let evidence = saved
        .split_once("## Supporting evidence\n")
        .expect("supporting evidence")
        .1;
    assert!(evidence.contains("3 pairwise judgments."), "{saved}");
    assert!(
        evidence.contains("Resilient queue → Search index → Offline cache → Resilient queue"),
        "{saved}"
    );
    assert!(evidence.contains("### All judgments"), "{saved}");
    assert!(
        !evidence.contains("C1:") && !evidence.contains("I1"),
        "{saved}"
    );
}

#[test]
fn rank_retains_cycle_readings_split_pairs_counts_and_disconnection_warning() {
    let raw = "# RANK\n\nResult: ranked\n\n## ORDER\n\n1. I1 — Queue (score 1)\n2. I2 — Search (score 0)\n3. I3 — Cache (score -1)\n\n## CYCLES\n\n4 total; 1 displayed, smallest combined majority margin first.\n- C1: I1 → I2 → I3 → I1\n  Criterion conflict or noise: INTERPRETATION_SENTINEL\nSplit pairs: Queue vs Search (2–2)\nWarning: order between components rests on no comparison.\n- Component: Queue, Search\n\n## All judgments\n\n- @alpha P1: A=I1 B=I2; winner=A; Rationale\n";
    let saved = result::render(raw, ContestKind::Rank, &Default::default());
    for text in [
        "4 total; 1 displayed",
        "Criterion conflict or noise: INTERPRETATION_SENTINEL",
        "Split pairs: Queue vs Search (2–2)",
        "Warning: order between components rests on no comparison.",
        "Component: Queue, Search",
    ] {
        assert!(saved.contains(text), "{text}: {saved}");
    }
}
