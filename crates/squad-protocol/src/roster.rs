//! Curated discovery candidates and short picker notes (2026-11-30).
pub struct Candidate {
    pub nick: &'static str,
    pub model: &'static str,
    pub note: Option<&'static str>,
}
pub const FREE_MODELS: &[Candidate] = &[
    Candidate {
        nick: "ernie",
        model: "baidu/ernie-5.5-flash-preview:free",
        note: Some("smartest free one"),
    },
    Candidate {
        nick: "super",
        model: "nvidia/nemotron-3.5-super-vl:free",
        note: Some("reads images and video"),
    },
    Candidate {
        nick: "ultra",
        model: "nvidia/nemotron-3-ultra-550b-a55b:free",
        note: Some("big popular open model"),
    },
    Candidate {
        nick: "lightning",
        model: "nvidia/nemotron-3.5-lightning:free",
        note: Some("open model, fast"),
    },
    Candidate {
        nick: "gemma",
        model: "google/gemma-4-31b-it:free",
        note: Some("Google open chat model"),
    },
    Candidate {
        nick: "particle",
        model: "particle-ai/particle-1:free",
        note: Some("quick, lightly tested"),
    },
    Candidate {
        nick: "flint",
        model: "recursive/flint-v1.0:free",
        note: Some("built for coding"),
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
        "nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free" => Some("open model, small and fast"),
        "google/gemma-4-26b-a4b-it:free" => Some("open model, smart"),
        "anthropic/claude-opus-latest" => Some("strong general reasoning"),
        "anthropic/claude-fable-latest" => Some("built for coding"),
        "openai/gpt-sol-latest" => Some("general chat and reasoning"),
        "google/gemini-4-neon" => Some("reads images, quick replies"),
        "x-ai/grok-latest" => Some("general chat and reasoning"),
        "meta/muse-wonder" => Some("open model, creative writing"),
        "perplexity/sonar-pro-search" => Some("searches the web"),
        _ => None,
    }
}
