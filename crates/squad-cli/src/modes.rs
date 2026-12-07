//! The ways to make a plan: from an idea, from a repository's code (a review), from a
//! repository's code plus a feature request, or from screenshots of a page (a design review).

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// Plan My Idea: the idea alone.
    #[default]
    Plan,
    /// Code Review: the whole repository, read by every writer.
    Review,
    /// Plan a New Feature: the repository plus the user's feature text.
    Feature,
    /// Design Review: screenshots of a page (and optionally the repository), read by vision models.
    Design,
}

impl Mode {
    /// How `run.json` names it.
    pub fn key(self) -> &'static str {
        match self {
            Mode::Plan => "plan",
            Mode::Review => "review",
            Mode::Feature => "feature",
            Mode::Design => "design",
        }
    }
    pub fn from_key(key: &str) -> Self {
        match key {
            "review" => Mode::Review,
            "feature" => Mode::Feature,
            "design" => Mode::Design,
            _ => Mode::Plan,
        }
    }
    /// The name shown on screen.
    pub fn label(self) -> &'static str {
        match self {
            Mode::Plan => "Plan My Idea",
            Mode::Review => "Code Review",
            Mode::Feature => "Plan a New Feature",
            Mode::Design => "Design Review",
        }
    }
    /// A short tag for lists of saved runs.
    pub fn tag(self) -> &'static str {
        match self {
            Mode::Plan => "plan",
            Mode::Review => "review",
            Mode::Feature => "feature",
            Mode::Design => "design",
        }
    }
    /// The modes that read a repository.
    pub fn is_code(self) -> bool {
        self != Mode::Plan
    }
    /// What the final file of a run is called after the run's folder name (code modes).
    pub fn final_suffix(self) -> &'static str {
        match self {
            Mode::Review => "code-review",
            Mode::Design => "design-review",
            _ => "newfeature",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn design_review_is_a_code_mode_with_its_own_key_label_and_file_name() {
        assert_eq!(Mode::from_key(Mode::Design.key()), Mode::Design);
        assert_eq!(Mode::Design.label(), "Design Review");
        assert_eq!(Mode::Design.final_suffix(), "design-review");
        assert!(Mode::Design.is_code());
        for mode in [Mode::Plan, Mode::Review, Mode::Feature, Mode::Design] {
            assert_eq!(Mode::from_key(mode.key()), mode);
        }
    }
}
