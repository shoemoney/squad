//! Deterministic Nancy contracts, served only by the development loopback fixture.
use super::*;
pub struct Answers;
impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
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
        let output = if prompt.contains("Rewrite the WHOLE") {
            json!({"plan":"Require authenticated requests, staged rollout, capacity checks and a named operator before release.","dispositions":d["reasons"].as_array().unwrap().iter().map(|r|json!({"reasonId":r["reasonId"],"addressed":true,"why":"The full revision now requires an explicit release check."})).collect::<Vec<_>>()})
        } else {
            let title = if d["afterRevision"] == true {
                "Capacity can still fail under bursts"
            } else {
                "Unauthenticated requests expose records"
            };
            json!({"reasons":[{"title":title,"evidence":"The supplied plan does not bound demand or prove its release checks under load.","severity":"high","duplicateOf":null}],"offTask":null})
        };
        streaming(&output.to_string(), "stop")
    }
}
