//! Human-visible ranking, gap markers and comparison progress.
use squad_protocol::*;
pub fn lines(state: &RankState) -> Vec<String> {
    vec![
        "RANK".into(),
        squad_protocol::human::label(&state.state),
        state
            .terminal_reason
            .as_ref()
            .map(|reason| squad_protocol::human::humanize(reason.as_str()))
            .unwrap_or_default(),
    ]
}

#[derive(Debug, Clone, Default)]
pub struct View {
    pub state: Option<RankState>,
    pub artifacts: std::collections::BTreeMap<EventId, ContestArtifact>,
    pub planned_judgments: usize,
    pub report_lines: Option<Vec<String>>,
}
impl View {
    pub fn apply(&mut self, event: EventId, payload: &EnvelopePayload) {
        match payload {
            EnvelopePayload::RankSetup(s) => {
                self.planned_judgments = s.settings["judgments"].as_u64().unwrap_or(0) as usize;
            }
            EnvelopePayload::RankState(s)
            | EnvelopePayload::ContestState(ContestState::Rank(s)) => {
                if self
                    .state
                    .as_ref()
                    .map(|old| old.contest_id)
                    .or_else(|| self.artifacts.values().next().map(|a| a.contest_id))
                    .is_some_and(|old| old != s.contest_id)
                {
                    self.artifacts.clear();
                    self.planned_judgments = 0;
                    self.report_lines = None;
                }
                self.state = Some(s.clone());
            }
            EnvelopePayload::ContestArtifact(a)
                if a.kind == Some(ContestKind::Rank)
                    && a.audience == Some(ArtifactAudience::Human)
                    && self
                        .state
                        .as_ref()
                        .is_none_or(|s| s.contest_id == a.contest_id) =>
            {
                if a.artifact_kind.as_str() == "rank.report"
                    && let Some(body) = &a.body
                    && let Ok(r) = validation::decode::<squad_protocol::rank::RankReport>(body)
                {
                    self.report_lines = Some(report_lines(&r));
                }
                self.artifacts.insert(event, a.clone());
            }
            _ => {}
        }
    }
}
pub fn render(view: &View) -> Vec<String> {
    if let Some(lines) = &view.report_lines {
        return lines.clone();
    }
    let mut out = view
        .state
        .as_ref()
        .map(lines)
        .unwrap_or_else(|| vec!["RANK".into()]);
    let mut returned = 0;
    for a in view.artifacts.values() {
        if a.artifact_kind.as_str() == "rank.compare" {
            returned += a
                .body
                .as_ref()
                .and_then(|b| b["choices"].as_array())
                .map_or(0, Vec::len);
        }
    }
    out.push(if view.planned_judgments > 0 {
        format!(
            "COMPARING {returned}/{} judgments returned",
            view.planned_judgments
        )
    } else {
        format!("COMPARING {returned} judgments returned")
    });
    out
}

fn report_lines(r: &squad_protocol::rank::RankReport) -> Vec<String> {
    let mut lines = vec![format!(
        "COMPARING {}/{} judgments returned",
        r.batches.values().map(|b| b.choices.len()).sum::<usize>(),
        r.setup.pairs.len() * r.setup.votes_per_pair
    )];
    lines.extend(
        squad_core::export::rank::report_text(r, false)
            .lines()
            .map(display_report_line),
    );

    lines
}

fn display_report_line(line: &str) -> String {
    if line.trim_start().starts_with("clear gap") {
        format!("──────── {line}")
    } else if line.trim_start().starts_with("close gap") {
        format!("········ {line}")
    } else {
        ["### ", "## ", "# "]
            .iter()
            .find_map(|prefix| line.strip_prefix(prefix))
            .unwrap_or(line)
            .to_owned()
    }
}

/// Only the committed fitted order can identify a top choice.
pub fn summary(r: &squad_protocol::rank::RankReport) -> String {
    let Some(tally) = &r.tally else {
        return "No ranking produced".into();
    };
    let Some(&first) = tally.order.first() else {
        return "No ranking produced".into();
    };
    let Some(&score) = tally.scores.get(first) else {
        return "No ranking produced".into();
    };
    let top: Vec<_> = tally
        .order
        .iter()
        .take_while(|&&i| {
            tally
                .scores
                .get(i)
                .is_some_and(|s| (*s - score).abs() < 1e-9)
        })
        .filter_map(|&i| r.setup.items.get(i).map(|item| item.text.as_str()))
        .collect();
    match top.as_slice() {
        [] => "No ranking produced".into(),
        [winner] => format!("Top choice: {winner}"),
        _ => format!("Tied top choices: {}", top.join(", ")),
    }
}

#[cfg(test)]
mod review_tests {
    use super::*;
    #[test]
    fn report_headings_are_plain_but_rank_and_gap_information_is_kept() {
        assert_eq!(display_report_line("# RANK"), "RANK");
        assert_eq!(display_report_line("## ORDER"), "ORDER");
        assert_eq!(
            display_report_line("### Why the top items"),
            "Why the top items"
        );
        assert_eq!(display_report_line("1. Fix data loss"), "1. Fix data loss");
        assert_eq!(display_report_line("#hashtag"), "#hashtag");
        assert!(display_report_line("   close gap (60%)").contains("60%"));
    }
    #[test]
    fn terminal_reason_is_explained_in_plain_language() {
        let state = RankState {
            contest_id: ContestId::new(),
            state_version: 1,
            state: squad_protocol::rank::RankStatus::Failed,
            step_id: None,
            artifact_event_ids: vec![],
            round: 0,
            terminal_reason: Some("judge_failed".parse().unwrap()),
        };
        let text = lines(&state).join("\n");
        assert!(text.contains("The judge could not finish this step."));
        assert!(!text.contains("judge_failed"));
    }
}
