//! Ask me first: before the combine, the Squad Leader names the few disagreements between the
//! writers that only the person with the idea can settle. Their answers outrank every draft.
use serde::{Deserialize, Serialize};

/// Most questions shown, whatever the model returns.
pub const MAX_QUESTIONS: usize = 5;
const MAX_OPTIONS: usize = 4;
const QUESTION_CHARS: usize = 300;
const LABEL_CHARS: usize = 80;
const MEANS_CHARS: usize = 300;
/// Most characters of a typed answer.
pub const CUSTOM_CHARS: usize = 300;
/// Output allowance of the question call.
pub const MAX_OUTPUT_TOKENS: u64 = 16_000;
/// Upper bound of [`decisions_block`], priced into the combine before the answers exist.
pub const BLOCK_CAP_CHARS: usize = 12_000;

/// The price line of the question call. Front ends know by it that a price covers the questions.
pub const QUOTE_LABEL: &str = "Your questions";

pub const SYSTEM: &str = "You read several independent plans for the same idea and find the few disagreements between them that only the person who had the idea can settle.";

/// Follows the plans and the idea; `{N}` and `{list}` are filled in.
const INTRO: &str = r####"Above are {N} plans written independently for the idea above, as the files {list}. They will be merged into one plan. Where they disagree, the person who had the idea should decide the few things that matter most to them.

Pick the 3 to 5 most important disagreements. A good question:
- is a real disagreement: at least two plans chose clearly different answers;
- changes what gets built, what it costs, who it is for, or how it feels to use;
- is hard to change later;
- is about what the person wants, not a technical detail an engineer should settle (ports, libraries, field names, timeouts, exact limits);
- is not already answered by the idea in the person's own words.

If fewer than 3 qualify, return fewer. If none do, return an empty list.

Write for someone who is not an engineer: short, plain words, no jargon, no file names. Each question is one sentence. Give 2 to 4 options that plans actually chose. Each option has a short label (at most 8 words) and one sentence on what choosing it means in practice, including its downside. Put the option you recommend first and say why in one sentence. Order the questions by importance.

Output only this JSON, with no code fence:
{"questions":[{"question":"...","options":[{"label":"...","means":"...","plans":["plan-a.prd"]}],"why_first":"..."}]}"####;

const DECISIONS_HEAD: &str = "USER DECISIONS (final):\nThe person who had the idea read the points where the source plans disagreed and decided them. These decisions outrank every source file. Follow each one everywhere in the PRD, including what it rules out. Record each in the decisions section, tagged USER DECISION. Do not reopen, soften or hedge them.";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AskOption {
    pub label: String,
    /// One sentence: what choosing it means, downside included.
    #[serde(default)]
    pub means: String,
    /// How many of the writers chose it.
    #[serde(default)]
    pub votes: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    pub question: String,
    /// The recommended option is first.
    pub options: Vec<AskOption>,
    /// Why the first option is recommended.
    #[serde(default)]
    pub why_first: String,
}

/// One answer, in question order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "pick", rename_all = "snake_case")]
pub enum Answer {
    /// Index into [`Question::options`].
    Option { index: usize },
    /// The user's own words.
    Custom { text: String },
    /// The Squad Leader settles this one, as it always did.
    Leader,
}

/// Model or user text on one line, without control characters (it is drawn on a terminal and
/// sent inside a prompt), cut at `max` characters.
fn clean(text: &str, max: usize) -> String {
    let line = text
        .split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if line.chars().count() <= max {
        return line;
    }
    let cut: String = line.chars().take(max.saturating_sub(1)).collect();
    format!("{}…", cut.trim_end())
}

/// The question call's user message: the plans, the idea, then the instructions.
pub fn user_message(idea: &str, plans: &[&str]) -> String {
    let names: Vec<String> = (0..plans.len()).map(crate::prompts::plan_label).collect();
    let mut text = String::new();
    for (name, plan) in names.iter().zip(plans) {
        text.push_str(&format!("=== {name} ===\n{}\n\n", plan.trim_end()));
    }
    let intro = INTRO
        .replace("{N}", &plans.len().to_string())
        .replace("{list}", &names.join(", "));
    format!("{text}USER IDEA:\n{idea}\n\n{intro}")
}

/// The questions in the leader's answer. A question that is unusable is dropped; an answer that
/// is not the JSON asked for is an error, and the combine goes on without questions.
pub fn parse(text: &str) -> Result<Vec<Question>, String> {
    #[derive(Deserialize)]
    struct Raw {
        questions: Vec<serde_json::Value>,
    }
    #[derive(Deserialize)]
    struct RawQuestion {
        question: String,
        options: Vec<RawOption>,
        #[serde(default)]
        why_first: String,
    }
    #[derive(Deserialize)]
    struct RawOption {
        label: String,
        #[serde(default)]
        means: String,
        #[serde(default)]
        plans: Vec<serde_json::Value>,
    }
    let json = text
        .find('{')
        .zip(text.rfind('}'))
        .filter(|(a, b)| a < b)
        .map(|(a, b)| &text[a..=b])
        .ok_or("the answer held no questions")?;
    let raw: Raw = serde_json::from_str(json).map_err(|e| format!("unreadable questions: {e}"))?;
    let mut out = Vec::new();
    for value in raw.questions {
        let Ok(q) = serde_json::from_value::<RawQuestion>(value) else {
            continue;
        };
        let mut options: Vec<AskOption> = Vec::new();
        for o in q.options {
            let label = clean(&o.label, LABEL_CHARS);
            if label.is_empty() || options.iter().any(|x| x.label == label) {
                continue;
            }
            options.push(AskOption {
                label,
                means: clean(&o.means, MEANS_CHARS),
                votes: o.plans.len(),
            });
        }
        options.truncate(MAX_OPTIONS);
        let question = clean(&q.question, QUESTION_CHARS);
        if question.is_empty() || options.len() < 2 {
            continue;
        }
        out.push(Question {
            question,
            options,
            why_first: clean(&q.why_first, MEANS_CHARS),
        });
        if out.len() == MAX_QUESTIONS {
            break;
        }
    }
    Ok(out)
}

/// What every later prompt is told, or `None` when the leader settles everything (the prompts
/// are then byte for byte what they are without this feature). An index that does not exist and
/// an empty typed answer count as [`Answer::Leader`].
pub fn decisions_block(questions: &[Question], answers: &[Answer]) -> Option<String> {
    let mut rows = Vec::new();
    for (q, answer) in questions.iter().zip(answers) {
        let (decided, picked) = match answer {
            Answer::Leader => continue,
            Answer::Option { index } => {
                let Some(o) = q.options.get(*index) else {
                    continue;
                };
                (
                    format!("{}. {}", o.label.trim_end_matches('.'), o.means),
                    Some(*index),
                )
            }
            Answer::Custom { text } => {
                let text = clean(text, CUSTOM_CHARS);
                if text.is_empty() {
                    continue;
                }
                (format!("{text} (in the user's own words)"), None)
            }
        };
        let others: Vec<&str> = q
            .options
            .iter()
            .enumerate()
            .filter(|(i, _)| Some(*i) != picked)
            .map(|(_, o)| o.label.as_str())
            .collect();
        rows.push(format!(
            "{}. {}\n   Decided: {}\n   Not chosen: {}.",
            rows.len() + 1,
            q.question,
            decided.trim_end(),
            others.join("; ")
        ));
    }
    (!rows.is_empty()).then(|| format!("{DECISIONS_HEAD}\n\n{}", rows.join("\n\n")))
}

/// The idea as later prompts carry it: with the decisions after it when there are any.
pub fn idea_with(idea: &str, decisions: Option<&str>) -> String {
    match decisions.map(str::trim).filter(|d| !d.is_empty()) {
        Some(d) => format!("{idea}\n\n{d}"),
        None => idea.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn question(n: usize) -> String {
        format!(
            r#"{{"question":"Q{n}?","options":[{{"label":"One","means":"First.","plans":["plan-a.prd","plan-b.prd"]}},{{"label":"Two","means":"Second."}}],"why_first":"Because."}}"#
        )
    }
    fn answer(questions: &[String]) -> String {
        format!(r#"{{"questions":[{}]}}"#, questions.join(","))
    }

    #[test]
    fn plans_come_first_and_instructions_last() {
        let m = user_message("a bee game", &["one\n", "two"]);
        assert!(m.starts_with("=== plan-a.prd ===\none\n\n=== plan-b.prd ===\ntwo\n\nUSER IDEA:\na bee game\n\nAbove are 2 plans"));
        assert!(m.contains("as the files plan-a.prd, plan-b.prd."));
        assert!(m.ends_with(r#""why_first":"..."}]}"#));
    }

    #[test]
    fn answers_parse_fenced_chatty_and_oversized() {
        let one = parse(&format!("Sure:\n```json\n{}\n```", answer(&[question(1)]))).unwrap();
        assert_eq!(one[0].options[0].votes, 2);
        assert_eq!(one[0].options[1].votes, 0);
        let many = parse(&answer(&(1..9).map(question).collect::<Vec<_>>())).unwrap();
        assert_eq!(many.len(), MAX_QUESTIONS);
        assert_eq!(parse(r#"{"questions":[]}"#).unwrap(), vec![]);
        assert!(parse("I could not decide").is_err());
        assert!(parse(r#"{"questions":[{"question":"#).is_err());
    }

    #[test]
    fn unusable_questions_are_dropped_and_text_is_one_safe_line() {
        let bad = r#"{"question":"Only one?","options":[{"label":"A"}]}"#.to_owned();
        let same = r#"{"question":"Same?","options":[{"label":"A"},{"label":"A"}]}"#.to_owned();
        let odd = r#"{"question":"Red\u001b[31m\nline?","options":[{"label":"A"},{"label":"B"}]}"#;
        let got = parse(&answer(&[bad, "3".into(), same, odd.into()])).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].question, "Red [31m line?");
        assert!(clean(&"é".repeat(400), 10).chars().count() == 10);
    }

    #[test]
    fn the_block_holds_only_what_the_user_decided() {
        let qs = parse(&answer(&[question(1), question(2), question(3)])).unwrap();
        let block = decisions_block(
            &qs,
            &[
                Answer::Option { index: 1 },
                Answer::Leader,
                Answer::Custom {
                    text: "Both,\nlater".into(),
                },
            ],
        )
        .unwrap();
        assert!(block.starts_with("USER DECISIONS (final):"));
        assert!(block.contains("1. Q1?\n   Decided: Two. Second.\n   Not chosen: One."));
        assert!(block.contains(
            "2. Q3?\n   Decided: Both, later (in the user's own words)\n   Not chosen: One; Two."
        ));
        assert!(!block.contains("Q2?"));
        assert_eq!(decisions_block(&qs, &vec![Answer::Leader; 3]), None);
        assert_eq!(decisions_block(&qs, &[Answer::Option { index: 9 }]), None);
        assert_eq!(idea_with("x", None), "x");
        assert_eq!(idea_with("x", Some(" ")), "x");
        assert_eq!(idea_with("x", Some("D")), "x\n\nD");
    }

    #[test]
    fn the_longest_block_fits_its_priced_cap() {
        let long = |n| "w".repeat(n);
        let options = (0..MAX_OPTIONS)
            .map(|i| AskOption {
                label: format!("{i}{}", long(LABEL_CHARS - 1)),
                means: long(MEANS_CHARS),
                votes: 1,
            })
            .collect();
        let q = Question {
            question: long(QUESTION_CHARS),
            options,
            why_first: String::new(),
        };
        let block = decisions_block(
            &vec![q; MAX_QUESTIONS],
            &vec![Answer::Option { index: 0 }; 5],
        )
        .unwrap();
        assert!(block.chars().count() <= BLOCK_CAP_CHARS);
    }
}
