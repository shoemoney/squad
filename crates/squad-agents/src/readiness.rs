//! Small real contest contracts, shared by startup checks and explicit catalog proof.
use serde::{Deserialize, Serialize};
use squad_protocol::{TournamentJudgeResponse, validation};

pub const VERSION: &str = "catalog-1-proof-1-ballot-1";
pub const TTL_SECONDS: i64 = 7 * 24 * 60 * 60;
pub const TOKENS: u32 = 512;
pub const INPUT_TOKENS: u32 = 1024;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Readiness {
    Ready,
    Shaky,
    NotReady,
    #[default]
    Unknown,
}
impl Readiness {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::Shaky => "shaky",
            Self::NotReady => "not ready",
            Self::Unknown => "not checked",
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Check {
    pub status: Readiness,
    pub reason: String,
    pub catalog_version: String,
    pub checked_at: i64,
}
#[derive(Clone, Copy, Debug)]
pub enum Probe {
    Ballot,
    Attack,
    Ruling,
    Revise,
}
impl Probe {
    pub const ALL: [Self; 4] = [Self::Ballot, Self::Attack, Self::Ruling, Self::Revise];
    pub fn name(self) -> &'static str {
        match self {
            Self::Ballot => "ballot",
            Self::Attack => "attack",
            Self::Ruling => "ruling",
            Self::Revise => "revise",
        }
    }
    pub fn prompt(self) -> &'static str {
        match self {
            Self::Ballot => {
                r#"Contest ballot probe. Compare A: 'Back up daily and test restores.' and B: 'Never back up.' Return ONLY strict JSON {"ranking":[{"label":"A","score":9,"critique":"one line"},{"label":"B","score":2,"critique":"one line"}]}. Include each label exactly once, integer scores 1 to 10, nonempty one-line critiques. No markdown."#
            }
            Self::Attack => {
                r#"Contest attack probe. Target: 'Anyone can delete backups.' Return ONLY strict JSON with one concrete vector: {"vectors":[{"localId":"v1","title":"Deletion","targetQuote":"Anyone can delete backups.","exploit":"An outsider deletes backups.","severity":"high","likelihood":"likely","blastRadius":"All backups","diversity":true}]}. No markdown."#
            }
            Self::Ruling => {
                r#"Contest ruling probe. Vector v1 says 'Anyone can delete backups.' No challenge defeated it. Return ONLY strict JSON: {"findings":[{"findingId":"f1","title":"Deletion","sourceVectorIds":["v1"],"severity":"high","likelihood":"likely","exploit":"An outsider deletes backups.","blastRadius":"All backups","mitigation":"Require authorization.","rebuttalStatus":"survived","residual":"Authorized misuse","challengeRejection":null}],"killedNotes":[]}. No markdown."#
            }
            Self::Revise => {
                r#"Contest revision probe. Plan: 'Anyone can delete backups.' Reason r1: 'Unauthenticated deletion loses backups.' Return ONLY strict JSON {"plan":"Require authorization before deleting backups.","dispositions":[{"reasonId":"r1","addressed":true,"why":"Deletion now requires authorization."}]}. No markdown."#
            }
        }
    }
    pub fn valid(self, raw: &str) -> bool {
        if matches!(self, Self::Ballot) {
            return TournamentJudgeResponse::from_json(raw, &["A".into(), "B".into()]).is_ok();
        }
        let Ok(value) = serde_json::from_str::<serde_json::Value>(raw) else {
            return false;
        };
        match self {
            Self::Ballot => unreachable!(),
            Self::Attack => validation::decode::<squad_protocol::blow_it_up::BlowItUpAttack>(
                &value,
            )
            .is_ok_and(|v| {
                v.validate().is_ok()
                    && !v.vectors.is_empty()
                    && v.vectors
                        .iter()
                        .all(|x| x.target_quote.as_str() == "Anyone can delete backups.")
            }),
            Self::Ruling => validation::decode::<squad_protocol::blow_it_up::BlowItUpRuling>(
                &value,
            )
            .is_ok_and(|v| {
                v.validate().is_ok()
                    && v.findings.len() == 1
                    && v.findings[0]
                        .source_vector_ids
                        .iter()
                        .map(|s| s.as_str())
                        .eq(["v1"])
                    && v.killed_notes.is_empty()
            }),
            Self::Revise => {
                validation::decode::<squad_protocol::negative_nancy::NegativeNancyRevision>(&value)
                    .is_ok_and(|v| {
                        !v.plan.as_str().trim().is_empty()
                            && v.dispositions.len() == 1
                            && v.dispositions[0].reason_id.as_str() == "r1"
                            && v.dispositions[0].addressed
                            && !v.dispositions[0].why.as_str().trim().is_empty()
                    })
            }
        }
    }
    /// Strict pass is ready; extraction of a single JSON object is shaky.
    pub fn classify(self, raw: &str) -> Readiness {
        if self.valid(raw) {
            return Readiness::Ready;
        }
        if let (Some(start), Some(end)) = (raw.find('{'), raw.rfind('}'))
            && start < end
            && self.valid(&raw[start..=end])
        {
            return Readiness::Shaky;
        }
        Readiness::NotReady
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ballot_enforces_labels_integer_range_and_single_line() {
        let raw = r#"{"ranking":[{"label":"A","score":9,"critique":"Useful"},{"label":"B","score":2,"critique":"Unsafe"}]}"#;
        assert_eq!(Probe::Ballot.classify(raw), Readiness::Ready);
        assert_eq!(
            Probe::Ballot.classify(&format!("```json\n{raw}\n```")),
            Readiness::Shaky
        );
        for bad in [
            raw.replace("\"B\"", "\"A\""),
            raw.replace(":9", ":9.5"),
            raw.replace(":9", ":11"),
            raw.replace("Useful", "two\\nlines"),
            "ping".into(),
        ] {
            assert_eq!(Probe::Ballot.classify(&bad), Readiness::NotReady);
        }
    }
    #[test]
    fn examples_validate_against_contest_schemas() {
        for probe in Probe::ALL {
            let prompt = probe.prompt();
            let start = prompt.find('{').unwrap();
            let end = prompt.rfind('}').unwrap();
            assert!(probe.valid(&prompt[start..=end]), "{}", probe.name());
        }
    }
}
