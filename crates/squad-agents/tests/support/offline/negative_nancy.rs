//! Deterministic Nancy contracts, served only by the development loopback fixture.
use super::*;
pub struct Answers;
impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        self.respond_variant(r, false, false)
    }
}
impl Answers {
    pub(super) fn respond_paid(&self, r: &HttpRequest) -> ResponseTemplate {
        self.respond_variant(r, true, false)
    }
    pub(super) fn respond_terminal_controls(&self, r: &HttpRequest) -> ResponseTemplate {
        self.respond_variant(r, false, true)
    }
    fn respond_variant(
        &self,
        r: &HttpRequest,
        large: bool,
        terminal_controls: bool,
    ) -> ResponseTemplate {
        let body: Value = serde_json::from_slice(&r.body).unwrap();
        let prompt = body["messages"][1]["content"].as_str().unwrap();
        let start = prompt.find("Authorized input: ").unwrap() + "Authorized input: ".len();
        let d = serde_json::Deserializer::from_str(&prompt[start..])
            .into_iter::<Value>()
            .next()
            .unwrap()
            .unwrap();
        if prompt.contains("Rewrite the WHOLE")
            && d.to_string().contains("NO_CONSENSUS")
            && body["model"] == "fixture/member0"
        {
            return streaming("Not a usable revision", "stop");
        }
        let mut output = if prompt.contains("Rewrite the WHOLE") {
            json!({"plan":if large { format!("Require authenticated requests, staged rollout, capacity checks and a named operator before release.\n\n{}", "bounded ".repeat(3600)) } else { "Require authenticated requests, staged rollout, capacity checks and a named operator before release.".to_owned() },"dispositions":d["reasons"].as_array().unwrap().iter().map(|r|json!({"reasonId":r["reasonId"],"addressed":true,"why":"The full revision now requires an explicit release check."})).collect::<Vec<_>>()})
        } else {
            let title = if d["afterRevision"] == true {
                "Capacity can still fail under bursts"
            } else {
                "Unauthenticated requests expose records"
            };
            let reasons = if large {
                (0..6).map(|i| json!({
                    "title":format!("{title} {i} {}", body["model"].as_str().unwrap()),
                    "evidence":"The supplied plan does not bound demand or prove its release checks under load. Capacity tests must include a named operator and explicit rollback verification.",
                    "severity":"high", "duplicateOf":null
                })).collect::<Vec<_>>()
            } else {
                vec![
                    json!({"title":title,"evidence":"The supplied plan does not bound demand or prove its release checks under load.","severity":"high","duplicateOf":null}),
                ]
            };
            json!({"reasons":reasons,"offTask":null})
        };
        if terminal_controls && let Some(plan) = output["plan"].as_str() {
            output["plan"] = json!(format!(
                "{plan}\n\nSaved\u{1b}]52;c;Zml4dHVyZQ==\u{7}\u{1b}[31m red\n\tnext\u{9b}0m\u{1b}"
            ));
        }
        streaming(&output.to_string(), "stop")
    }
}
