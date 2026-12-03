//! Deterministic checks for explicit user constraints, never a semantic verdict.
use squad_protocol::{Text, forecast::ForecastFrame};

/// Recognize explicit prose ceilings; an "under" ceiling is exclusive.
pub fn word_ceiling(source: &str) -> Option<usize> {
    let pattern = regex::Regex::new(
        r"(?i)\b(under|at most|no more than|within|maximum(?: of)?)\s+(\d+)\s+words\b",
    )
    .expect("constant word ceiling");
    pattern
        .captures_iter(source)
        .filter_map(|caps| {
            let n = caps[2].parse::<usize>().ok()?;
            Some(if caps[1].eq_ignore_ascii_case("under") {
                n.saturating_sub(1)
            } else {
                n
            })
        })
        .min()
}

/// A supplied as-of date takes precedence over the invocation clock.
pub fn supplied_as_of(source: &str) -> Option<String> {
    regex::Regex::new(r"(?i)\b(?:as of|today(?: is|:)?)\s+(\d{4}-\d{2}-\d{2})\b")
        .expect("constant as-of pattern")
        .captures_iter(source)
        .map(|caps| caps[1].to_owned())
        .find(|date| chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").is_ok())
}

pub fn plan_warnings(source: &str, plan: &str) -> Vec<String> {
    let mut warnings = Vec::new();
    if let Some(limit) = word_ceiling(source) {
        let actual = plan.split_whitespace().count();
        if actual > limit {
            warnings.push(format!("Constraint mismatch: the supplied maximum is {limit} words; the generated plan has {actual}."));
        }
    }
    for date in dates(source) {
        if !plan.contains(&date) {
            warnings.push(format!("Constraint requires review: the supplied deadline {date} is absent from the generated plan."));
        }
    }
    warnings
}
fn dates(source: &str) -> Vec<String> {
    regex::Regex::new(r"\b\d{4}-\d{2}-\d{2}\b")
        .expect("constant date pattern")
        .find_iter(source)
        .map(|m| m.as_str().to_owned())
        .collect()
}

/// Explicit binary resolution conditions outrank a model's proposed framing.
/// Preserve the original packet as the criterion rather than paraphrasing it.
pub fn freeze_forecast(source: &str, frame: &mut ForecastFrame) -> Vec<String> {
    let mut warnings = Vec::new();
    let lower = source.to_lowercase();
    if regex::Regex::new(r"\botherwise\s+no\b")
        .expect("constant binary rule")
        .is_match(&lower)
    {
        if frame.resolution_criteria.as_str() != source {
            warnings.push("Generated framing differed from the supplied binary resolution conditions; the original conditions were retained before estimating.".into());
        }
        frame.resolution_criteria = Text::new(source).expect("nonempty original conditions");
        frame.resolution_source =
            Text::new("Use the source specified in the original resolution conditions above.")
                .expect("literal");
        frame.void_rule =
            Text::new("No separate VOID outcome: otherwise NO, as supplied by the user.")
                .expect("literal");
    }
    let explicit = regex::Regex::new(
        r"(?i)\b(?:by|before|deadline(?: is|:)?|no later than)\s+(\d{4}-\d{2}-\d{2})\b",
    )
    .expect("constant deadline pattern")
    .captures_iter(source)
    .map(|caps| caps[1].to_owned())
    .collect::<std::collections::BTreeSet<_>>();
    let supplied_dates = dates(source)
        .into_iter()
        .collect::<std::collections::BTreeSet<_>>();
    let deadline = if explicit.len() == 1 {
        explicit.first()
    } else if supplied_dates.len() == 1 {
        supplied_dates.first()
    } else {
        None
    };
    if deadline.is_none() && !supplied_dates.is_empty() {
        warnings.push("Multiple supplied dates need resolution review; no deadline was inferred from their order.".into());
    }
    if let Some(date) = deadline {
        if &frame.resolution_date != date {
            warnings.push(format!("Generated resolution date {} differed from the supplied deadline {date}; the supplied date was retained.", frame.resolution_date));
        }
        frame.resolution_date.clone_from(date);
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn supplied_word_ceiling_and_deadline_are_checked_without_claiming_semantic_validation() {
        assert_eq!(word_ceiling("Keep the plan under 150 words."), Some(149));
        assert_eq!(word_ceiling("At most 150 words"), Some(150));
        assert_eq!(
            supplied_as_of("As of 2026-12-03, will we ship by 2027-01-31?"),
            Some("2026-12-03".into())
        );
        let warnings = plan_warnings("Under 3 words. Ship by 2027-01-31.", "one two three");
        assert_eq!(warnings.len(), 2);
        assert!(
            plan_warnings("At most 3 words. Ship by 2027-01-31.", "ship 2027-01-31").is_empty()
        );
    }
}

#[cfg(test)]
mod deadline_regressions {
    use super::*;
    fn frame() -> ForecastFrame {
        ForecastFrame {
            question: Text::new("Will it ship?").unwrap(),
            resolution_criteria: Text::new("Installable beta.").unwrap(),
            resolution_date: "2027-02-01".into(),
            resolution_source: Text::new("Release page").unwrap(),
            void_rule: Text::new("Void if absent").unwrap(),
            forecastable: true,
            reason: Text::new("Observable").unwrap(),
        }
    }
    #[test]
    fn observation_date_is_not_a_deadline_and_notify_is_not_no() {
        let mut frame = frame();
        freeze_forecast(
            "Today is 2026-12-03. Will it ship by 2027-01-31? Otherwise notify the team.",
            &mut frame,
        );
        assert_eq!(frame.resolution_date, "2027-01-31");
        assert_eq!(frame.void_rule.as_str(), "Void if absent");
        assert_eq!(frame.resolution_criteria.as_str(), "Installable beta.");
    }
    #[test]
    fn ambiguous_dates_are_flagged_instead_of_chosen_by_position() {
        let mut frame = frame();
        let warnings = freeze_forecast("Discuss 2026-12-03 and 2027-01-31", &mut frame);
        assert_eq!(frame.resolution_date, "2027-02-01");
        assert!(
            warnings
                .iter()
                .any(|warning| warning.contains("Multiple supplied dates"))
        );
    }
}
