//! The three ways to make a plan: from an idea, from a repository's code (a review), or
//! from a repository's code plus a feature request.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// Plan My Idea: the idea alone.
    #[default]
    Plan,
    /// Code Review: the whole repository, read by every writer.
    Review,
    /// Plan a New Feature: the repository plus the user's feature text.
    Feature,
}

impl Mode {
    /// How `run.json` names it.
    pub fn key(self) -> &'static str {
        match self {
            Mode::Plan => "plan",
            Mode::Review => "review",
            Mode::Feature => "feature",
        }
    }
    pub fn from_key(key: &str) -> Self {
        match key {
            "review" => Mode::Review,
            "feature" => Mode::Feature,
            _ => Mode::Plan,
        }
    }
    /// The name shown on screen.
    pub fn label(self) -> &'static str {
        match self {
            Mode::Plan => "Plan My Idea",
            Mode::Review => "Code Review",
            Mode::Feature => "Plan a New Feature",
        }
    }
    /// A short tag for lists of saved runs.
    pub fn tag(self) -> &'static str {
        match self {
            Mode::Plan => "plan",
            Mode::Review => "code review",
            Mode::Feature => "new feature",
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
            _ => "newfeature",
        }
    }
}
