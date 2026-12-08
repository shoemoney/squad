//! Curated discovery candidates and short picker notes (2026-11-30).
pub struct Candidate {
    pub nick: &'static str,
    pub model: &'static str,
    pub note: Option<&'static str>,
}
// The default judge completed the free contest chain on v0.8.0 (2026-12-03),
// but has not passed the strict all-four catalog proof. Recommendations and
// discovery order do not grant proof flags. See the dated recheck report.
pub const DEFAULT_FREE_JUDGE: &str = "baidu/ernie-5.5-flash-preview:free";

// The three entrants retain their 2026-12-02 evidence and fallback order.
pub const FREE_MODELS: &[Candidate] = &[
    Candidate {
        nick: "super",
        model: "nvidia/nemotron-3.5-super-vl:free",
        note: Some("reads images and video"),
    },
    Candidate {
        nick: "ultra",
        model: "nvidia/nemotron-3-ultra-550b-a55b:free",
        note: Some("large open model"),
    },
    Candidate {
        nick: "nano",
        model: "nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free",
        note: Some("small open model"),
    },
    Candidate {
        nick: "ernie",
        model: DEFAULT_FREE_JUDGE,
        note: Some("chain-tested judge; full proof incomplete"),
    },
];

/// Integration seam: catalog providers can replace this list without changing the picker.
#[derive(Clone, Debug)]
pub struct PickerCandidate {
    pub id: String,
    pub nick: String,
    pub free: bool,
    pub note: Option<String>,
    pub order: u32,
    pub hidden: bool,
}
pub fn picker_candidates() -> Vec<PickerCandidate> {
    FREE_MODELS
        .iter()
        .map(|c| {
            (
                c.nick.to_owned(),
                c.model.to_owned(),
                true,
                c.note.map(str::to_owned),
            )
        })
        .chain(crate::config::DEFAULT_MODELS.iter().map(|(nick, id)| {
            (
                nick.to_lowercase(),
                (*id).to_owned(),
                false,
                picker_note(id).map(str::to_owned),
            )
        }))
        .enumerate()
        .map(|(order, (nick, id, free, note))| PickerCandidate {
            id,
            nick,
            free,
            note,
            order: order as u32,
            hidden: false,
        })
        .collect()
}

/// Built-in notes for paid defaults when discovery is unavailable.
pub fn picker_note(id: &str) -> Option<&'static str> {
    match id.trim_start_matches('~') {
        "nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free" => Some("small open model"),
        "google/gemma-4-26b-a4b-it:free" => Some("open model for chat"),
        "anthropic/claude-opus-latest" | "anthropic/claude-opus-5.5" => Some("general reasoning"),
        "anthropic/claude-fable-latest" | "anthropic/claude-fable-5.2" => Some("built for coding"),
        "openai/gpt-sol-latest" | "openai/gpt-6.2-sol" => Some("general chat and reasoning"),
        "google/gemini-4-neon" => Some("reads images and text"),
        "x-ai/grok-latest" | "x-ai/grok-4.7" => Some("general chat and reasoning"),
        "meta/muse-wonder" => Some("open model, creative writing"),
        "perplexity/sonar-pro-search" => Some("searches the web"),
        _ => None,
    }
}
