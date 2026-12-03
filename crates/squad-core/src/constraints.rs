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
    if lower.contains("otherwise no") {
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
    if let Some(date) = dates(source).first() {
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
        let warnings = plan_warnings("Under 3 words. Ship by 2027-01-31.", "one two three");
        assert_eq!(warnings.len(), 2);
        assert!(
            plan_warnings("At most 3 words. Ship by 2027-01-31.", "ship 2027-01-31").is_empty()
        );
    }
}
