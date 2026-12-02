use squad_core::export::result::{self, ResultMeta};
use squad_protocol::ContestKind;

const CLAIM: &str = "01900000-0000-7000-8000-000000000001";
fn source(status: &str) -> String {
    format!(
        "# SURVEY\n\nA review question.\n\n## Source @alpha\n\nTest the change.\n\n## Source @beta\n\nTest the change before release.\n\n## {CLAIM} · Testing catches regressions.\n\nOrigins: first answer.\n\n## Survey claim map\n\n{status}\n\n## Consensus\n\n- {CLAIM}: Retained ballots support this claim.\n\n## Contested\n\nNone\n"
    )
}
fn meta() -> ResultMeta {
    ResultMeta {
        label: "Survey".into(),
        scope: "survey".into(),
        topic: "Review changes".into(),
        members: vec!["alpha".into(), "beta".into()],
        ..Default::default()
    }
}
#[test]
fn degraded_survey_does_not_claim_every_roster_member_answered_and_voted() {
    let saved = result::render(
        &source("DEGRADED · missing first votes: beta"),
        ContestKind::Survey,
        &meta(),
    );
    let summary = saved.split("## Full result").next().unwrap();
    assert!(summary.contains("2 members on the survey roster."));
    assert!(summary.contains("DEGRADED · missing first votes: beta"));
    assert!(!summary.contains("answered and voted"));
    assert!(summary.contains("Strongest consensus: “Testing catches regressions.”"));
    assert!(!summary.contains(".”."));
    assert!(!summary.contains(CLAIM));
}
#[test]
fn source_count_fallback_is_labelled_as_retained_answers_not_participation() {
    let mut meta = meta();
    meta.members.clear();
    let saved = result::render(
        &source("COMPLETE · all required survey participation accepted"),
        ContestKind::Survey,
        &meta,
    );
    let summary = saved.split("## Full result").next().unwrap();
    assert!(summary.contains("2 source answers retained."));
    assert!(summary.contains("COMPLETE · all required survey participation accepted"));
    assert!(!summary.contains("answered and voted"));
}
