use squad_core::export::result::{self, ResultMeta};
use squad_protocol::ContestKind;

const ID: &str = "01900000-0000-7000-8000-000000000009";
fn meta(scope: &str) -> ResultMeta {
    ResultMeta {
        label: scope.into(),
        scope: scope.into(),
        topic: "Owning topic".into(),
        contest_id: Some(ID.into()),
        session_id: Some("01900000-0000-7000-8000-000000000099".into()),
        rounds: Some(1),
        ..Default::default()
    }
}

#[test]
fn appendix_export_targets_this_contest_even_after_another_run() {
    for (kind, scope) in [
        (ContestKind::Debate, "debate"),
        (ContestKind::Tournament, "tournament"),
        (ContestKind::Survey, "survey"),
        (ContestKind::Debugging, "debug"),
        (ContestKind::Forecast, "forecast"),
    ] {
        let saved = result::render("# Report\n\nAccepted evidence\n", kind, &meta(scope));
        assert!(
            saved
                .trim_end()
                .ends_with("Reference: `squad -r 01900000-0000-7000-8000-000000000099`"),
            "{saved}"
        );
        assert!(
            !saved
                .split(result::APPENDIX_HEADING)
                .next()
                .unwrap()
                .contains(ID)
        );
        assert!(!saved.contains(ID), "{saved}");
    }
}

#[test]
fn empty_sections_disappear_but_parent_headings_and_limits_survive() {
    let export = "# DEBUG\n\nResult: isolated\n\n## Brief\n\nDNS fails\n\nLimits:   \n\n## DIFFERENTIAL\n\n## Report\n\nCheck the resolver.\n\n### Empty child\n\n## Suggested patch\n\n";
    let saved = result::render(export, ContestKind::Debugging, &meta("debug"));
    assert!(!saved.contains("Limits:"), "{saved}");
    assert!(!saved.contains("### DIFFERENTIAL"), "{saved}");
    assert!(!saved.contains("### Suggested patch"), "{saved}");
    let saved = result::render(
        &export.replace("Limits:   ", "Limits: Read only"),
        ContestKind::Debugging,
        &meta("debug"),
    );
    assert!(saved.contains("Limits: Read only"));
    let saved = result::render(
        "# Unknown\n\n## Parent\n\n### Empty\n\n### Evidence\n\nRetained\n",
        ContestKind::Forecast,
        &meta("forecast"),
    );
    assert!(saved.contains("Parent") && saved.contains("Evidence") && saved.contains("Retained"));
    assert!(!saved.contains("### Empty"));
}

#[test]
fn debate_explains_opening_turns_and_score_tally() {
    let export = "# DEBATE\n\n## Verdict · debate abc · judge @judge\n\nWinner: @a\n\n### Decision\n\nBetter evidence.\n\nroundTally · a: 7\nroundTally · b: 7\n";
    let saved = result::render(export, ContestKind::Debate, &meta("debate"));
    assert!(saved.contains("1 scored round"), "{saved}");
    assert!(
        saved.contains("round 0") && saved.contains("opening"),
        "{saved}"
    );
    assert!(saved.contains("points, not rounds won"), "{saved}");
}

#[test]
fn tournament_distinguishes_planned_rounds_from_accepted_rankings() {
    let export = "# TOURNAMENT\n\n## Accepted ranking · round 1 · replay 0\n\na\n\n## Accepted ranking · round 1 · replay 1\n\na\n\n## Champion: a · trophies 1\n\n1. a\n";
    let saved = result::render(export, ContestKind::Tournament, &meta("tournament"));
    assert!(saved.contains("1 elimination round"), "{saved}");
    assert!(
        saved
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .contains("2 accepted rankings, including replays"),
        "{saved}"
    );
    assert!(saved.contains("Planned elimination rounds"), "{saved}");
}

#[test]
fn stopped_forecast_keeps_its_topic_and_partial_evidence() {
    let mut m = meta("forecast");
    m.partial = true;
    m.status = Some("stopped".into());
    let saved = result::render(
        "# FORECAST\n\nOutcome: cancelled\n\n## Frame\n\nResolution: public launch\n\n## Empty\n",
        ContestKind::Forecast,
        &m,
    );
    assert!(saved.starts_with("# Stopped — forecast: `\"Owning topic\"`"));
    assert!(saved.contains("> **Stopped** Accepted work is retained; no final result is claimed."));
    assert!(saved.contains("Resolution: public launch"));
    assert!(!saved.contains("## Empty"), "{saved}");
    assert!(!saved.contains("won the debate"));
}
