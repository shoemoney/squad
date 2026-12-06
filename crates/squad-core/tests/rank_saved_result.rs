use squad_core::export::result::{self, ResultMeta};
use squad_protocol::ContestKind;

#[test]
fn product_names_before_a_dash_are_not_internal_item_addresses() {
    let source = "# RANK\n\nCriterion: storage\n\nResult: ranked\n\n## ORDER\n\n1. S3 — object storage (score 1.0)\n2. R2 — object storage (score 0.0)\n";
    let saved = result::render(source, ContestKind::Rank, &ResultMeta::default());
    assert!(saved.contains("1. S3 — object storage (score 1.0)"));
    assert!(saved.contains("2. R2 — object storage (score 0.0)"));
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
