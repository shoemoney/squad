//! Independent headline/body checks over the committed offline runs.
#[path = "support/result_readability.rs"]
mod readability;
use regex::Regex;
use squad_core::export::result::{self, ResultMeta};
use squad_protocol::ContestKind;

fn section<'a>(body: &'a str, title: &str) -> &'a str {
    let mut offset = 0;
    for line in body.split_inclusive('\n') {
        if line.trim_start_matches('#').trim() == title {
            let level = line.chars().take_while(|c| *c == '#').count();
            let rest = &body[offset + line.len()..];
            let end = rest
                .match_indices('\n')
                .find_map(|(i, _)| {
                    let next = &rest[i + 1..];
                    let n = next.chars().take_while(|c| *c == '#').count();
                    (n > 0 && n <= level).then_some(i)
                })
                .unwrap_or(rest.len());
            return &rest[..end];
        }
        offset += line.len();
    }
    ""
}
fn rows(table: &str) -> Vec<Vec<&str>> {
    table
        .lines()
        .filter(|line| line.starts_with('|') && !line.contains("---"))
        .map(|line| {
            line.split('|')
                .map(str::trim)
                .filter(|cell| !cell.is_empty())
                .collect::<Vec<_>>()
        })
        .skip(1)
        .collect()
}
fn numbered(text: &str) -> usize {
    text.lines()
        .filter(|line| {
            line.split_once(". ")
                .is_some_and(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
        })
        .count()
}
fn check(name: &str, kind: ContestKind) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/results");
    let ranking_rounds = Regex::new(r"Accepted ranking · round (\d+)").unwrap();
    for state in ["healthy", "failed"] {
        let input = std::fs::read_to_string(root.join(format!("{name}.{state}.md"))).unwrap();
        let meta: ResultMeta = serde_json::from_str(
            &std::fs::read_to_string(root.join(format!("{name}.{state}.json"))).unwrap(),
        )
        .unwrap();
        let saved = result::render(&input, kind, &meta);
        if let Ok(dir) = std::env::var("WRITER_DUMP") {
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(
                std::path::Path::new(&dir).join(format!("{name}.{state}.md")),
                &saved,
            )
            .unwrap();
        }
        assert!(
            readability::violations(&saved).is_empty(),
            "{name}/{state}: {:?}\n{saved}",
            readability::violations(&saved)
        );
        let summary = result::outcome_summary(&saved).unwrap();
        let body = saved
            .split("\n## Run details\n")
            .next()
            .unwrap()
            .splitn(3, "\n\n")
            .nth(2)
            .unwrap();
        let (n, pattern) = match kind {
            ContestKind::Survey => (
                section(body, "Accepted claims")
                    .lines()
                    .filter(|line| line.starts_with("- "))
                    .count(),
                r"(\d+) unique claims",
            ),
            ContestKind::Debate => (
                rows(section(body, "Scores")).len(),
                r"(\d+) criterion scores? assessed",
            ),
            ContestKind::Tournament => (
                ranking_rounds
                    .captures_iter(body)
                    .map(|c| c[1].to_owned())
                    .collect::<std::collections::BTreeSet<_>>()
                    .len(),
                r"(\d+) elimination rounds?",
            ),
            ContestKind::Grill => (
                body.lines()
                    .filter(|line| line.starts_with('#') && line.contains(" · question "))
                    .count(),
                r"(\d+) attributed questions?",
            ),
            ContestKind::Census => (
                section(body, "Full result")
                    .lines()
                    .filter(|line| line.starts_with("- confirmed:"))
                    .count(),
                r"Found (\d+) (?:confirmed )?gaps?",
            ),
            ContestKind::Crosscheck => {
                let ruling = section(body, "Final coverage findings");
                let n = rows(ruling)
                    .iter()
                    .filter(|row| row.first().is_some_and(|label| label.starts_with("gap:")))
                    .filter_map(|row| row.last()?.parse::<usize>().ok())
                    .sum();
                (n, r"(\d+) gaps? found")
            }
            ContestKind::Probe => (
                body.split("Remaining possibilities:\n")
                    .skip(1)
                    .flat_map(|tail| tail.lines().take_while(|line| line.starts_with("- ")))
                    .collect::<std::collections::BTreeSet<_>>()
                    .len(),
                r"(\d+) possibilit(?:y|ies) remaining",
            ),
            ContestKind::Forge => (
                usize::from(!section(body, "Full result").trim().is_empty()),
                r"(\d+) winning drafts? selected",
            ),
            ContestKind::Forecast => (
                rows(section(body, "Full result")).len(),
                r"(\d+) member forecasts? pooled",
            ),
            ContestKind::Decide => (
                rows(section(body, "Full result").split("SCORES").next().unwrap()).len(),
                r"(\d+) options? ranked",
            ),
            ContestKind::Negotiate => (
                body.lines()
                    .filter(|line| line.trim_start().starts_with("- table:"))
                    .count(),
                r"across (\d+) tables?",
            ),
            ContestKind::BlowItUp => (
                body.lines()
                    .filter(|line| line.starts_with('#') && line.contains("risk score"))
                    .count(),
                r"(\d+) retained consolidated findings?",
            ),
            ContestKind::NegativeNancy => (
                section(body, "Risks still open")
                    .lines()
                    .filter(|line| line.starts_with("- ") && !line.contains("None recorded"))
                    .count(),
                r"(\d+) failure reasons? remain",
            ),
            ContestKind::Rank => (numbered(section(body, "Order")), r"(\d+) items? ranked"),
            ContestKind::Readback => (
                section(body, "Full result")
                    .split("### Final spec")
                    .next()
                    .unwrap()
                    .lines()
                    .filter(|line| line.starts_with("- "))
                    .count(),
                r"(\d+) open questions?",
            ),
            ContestKind::Debugging => (
                section(body, "DIFFERENTIAL")
                    .lines()
                    .filter(|line| line.starts_with("- **ID:**"))
                    .count(),
                r"(\d+) hypothes(?:is|es) assessed",
            ),
            ContestKind::Trace => (
                body.lines()
                    .filter(|line| line.starts_with('#') && line.contains("[Claim "))
                    .count(),
                r"(\d+) claims? checked",
            ),
            ContestKind::Tune => (
                rows(section(body, "Held-out scores"))
                    .iter()
                    .filter_map(|row| row.first().copied())
                    .collect::<std::collections::BTreeSet<_>>()
                    .len(),
                r"(\d+) held-out cases? scored",
            ),
            ContestKind::BassAckwardsPrd => (
                body.lines()
                    .filter(|line| line.starts_with("### Milestone "))
                    .count(),
                r"(\d+) milestones?",
            ),
        };
        let actual: usize = Regex::new(pattern)
            .unwrap()
            .captures(&summary)
            .unwrap_or_else(|| panic!("{name}/{state}: missing count {pattern}: {summary}\n{body}"))
            .get(1)
            .unwrap()
            .as_str()
            .parse()
            .unwrap();
        assert_eq!(actual, n, "{name}/{state}: {summary}\n{body}");
    }
}
macro_rules! mode {
    ($name:ident, $kind:ident) => {
        #[test]
        fn $name() {
            check(stringify!($name), ContestKind::$kind);
        }
    };
}
mode!(survey, Survey);
mode!(debate, Debate);
mode!(tournament, Tournament);
mode!(grill, Grill);
mode!(census, Census);
mode!(crosscheck, Crosscheck);
mode!(probe, Probe);
mode!(forge, Forge);
mode!(forecast, Forecast);
mode!(decide, Decide);
mode!(negotiate, Negotiate);
mode!(blow_it_up, BlowItUp);
mode!(negative_nancy, NegativeNancy);
mode!(rank, Rank);
mode!(readback, Readback);
mode!(debug, Debugging);
mode!(trace, Trace);
mode!(tune, Tune);
mode!(bass_ackwards_prd, BassAckwardsPrd);

#[test]
fn closed_checks_and_residual_notes_are_not_counted_as_crosscheck_gaps() {
    let full = "# CROSSCHECK\n\n### Ruling\n\n- Check one · gap: Missing recovery\n  Proposed fix: Add recovery\n- Check two · closed: Covered by the plan\n- Residual risk: Staffing remains uncertain\n\n### Coverage ledger\n\n- Check one · gap: Missing recovery\n  Proposed fix: Add recovery\n- Check two · covered: Covered by the plan\n\nClean audit: true\n";
    let saved = result::render(full, ContestKind::Crosscheck, &ResultMeta::default());
    assert!(
        result::outcome_summary(&saved)
            .unwrap()
            .contains("1 gap found"),
        "{saved}"
    );
}
#[test]
fn a_comma_in_a_possibility_title_does_not_create_a_second_possibility() {
    let full = "# Probe\n\n## Decision tree\n\nStart at Step 1\n\n## Node Step 1\n\nRemaining possibilities:\n- Connector, left\n\nInspect the connector.\n\n## Limitation\n\nNo bench measurement was available.\n";
    let saved = result::render(full, ContestKind::Probe, &ResultMeta::default());
    assert!(
        result::outcome_summary(&saved)
            .unwrap()
            .contains("1 possibility remaining"),
        "{saved}"
    );
}

#[test]
fn probe_counts_distinct_possibilities_across_branches() {
    let full = "# Probe\n\n## Decision tree\n\nStart at Step 3\n\n## Node Step 1\n\nRemaining possibilities:\n- Connector, left\n\nInspect.\n\n## Node Step 2\n\nRemaining possibilities:\n- Bearing\n- Connector, left\n\nInspect.\n";
    let saved = result::render(full, ContestKind::Probe, &ResultMeta::default());
    assert!(
        result::outcome_summary(&saved)
            .unwrap()
            .contains("2 possibilities remaining"),
        "{saved}"
    );
}

#[test]
fn wide_score_tables_keep_their_counts_after_conversion_to_lists() {
    let cases = [
        (
            ContestKind::Tune,
            "# TUNE\n\nTuned on held-out cases.\n\n## Winning prompt\n\nBe precise.\n\n## Held-out scores\n\n- **Case:** Held-out case 1\n- **Criterion:** A long criterion\n- **Original:** 2\n- **Winner:** 4\n\n- **Case:** Held-out case 1\n- **Criterion:** Another long criterion\n- **Original:** 1\n- **Winner:** 4\n",
            "1 held-out case scored",
        ),
        (
            ContestKind::Decide,
            "# DECIDE\n\nWinner: Build a service with a long descriptive name\nrobust\n\n- **Option:** Build a service with a long descriptive name\n- **Total points:** 8.00\n\n- **Option:** Buy an existing service with another long name\n- **Total points:** 5.00\n\nSCORES (* contested)\n",
            "2 options ranked",
        ),
        (
            ContestKind::Forecast,
            "# FORECAST\n\nWill service launch?\n\nPooled probability: **55%**\n\n- **Member:** alice\n- **First:** 40%\n- **Final:** 55%\n",
            "1 member forecast pooled",
        ),
        (
            ContestKind::Debugging,
            "# DEBUG\n\nResult: A cause remains.\n\n## DIFFERENTIAL\n\n- **ID:** Hypothesis 1\n- **Cause:** A long cause\n- **Status:** live\n",
            "1 hypothesis assessed",
        ),
    ];
    for (kind, full, expected) in cases {
        let saved = result::render(full, kind, &ResultMeta::default());
        assert!(
            result::outcome_summary(&saved).unwrap().contains(expected),
            "{saved}"
        );
    }
}

#[test]
fn an_option_named_option_is_data_rather_than_another_table_header() {
    let full = "# DECIDE\n\nWinner: Option\nrobust\n\n| Option | Total points |\n|---|---:|\n| Option | 8.00 |\n| Buy | 5.00 |\n\nSCORES\n";
    let saved = result::render(full, ContestKind::Decide, &ResultMeta::default());
    assert!(
        result::outcome_summary(&saved)
            .unwrap()
            .contains("2 options ranked"),
        "{saved}"
    );
}

#[test]
fn crosscheck_summary_audit_and_body_use_the_same_latest_ledger() {
    let full = "# CROSSCHECK\n\n## Coverage ledger\n\n- C0 · covered: Superseded old coverage\n\nClean audit: true\n\n## Ruling\n\n- C1 · gap: Sparse change\n\n## Coverage ledger\n\n- C1 · gap: Current recovery gap\n  Proposed fix: Add restore test\n- C2 · gap: Current added gap\n  Proposed fix: Copy off VM\n\nClean audit: false\n";
    let saved = result::render(full, ContestKind::Crosscheck, &ResultMeta::default());
    let summary = result::outcome_summary(&saved).unwrap();
    assert!(
        summary.contains("2 gaps found") && summary.contains("needs review"),
        "{saved}"
    );
    assert!(saved.contains("Current added gap"));
    assert!(!saved.contains("Superseded old coverage"));
}
