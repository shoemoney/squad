//! Compute execution closure once per request. Source references are excluded.
//! Mirrors the room adapter projection while reusing its graph for all events.
use squad_protocol::*;
use std::collections::BTreeSet;
fn identities(event: &CommittedEnvelope) -> BTreeSet<String> {
    fn visit(value: &serde_json::Value, output: &mut BTreeSet<String>) {
        if let serde_json::Value::Object(map) = value {
            for (key, value) in map {
                if matches!(
                    key.as_str(),
                    "workId"
                        | "replacementWorkId"
                        | "triggerEventId"
                        | "contestId"
                        | "debateId"
                        | "caseId"
                        | "relatedEventId"
                ) {
                    if let Some(id) = value.as_str() {
                        output.insert(id.to_owned());
                    }
                } else if value.is_object() {
                    visit(value, output);
                }
            }
        }
    }
    let mut result = BTreeSet::new();
    visit(
        &serde_json::to_value(&event.content).expect("protocol serializes"),
        &mut result,
    );
    result
}
pub fn related(events_input: &[CommittedEnvelope], request: EventId) -> BTreeSet<EventId> {
    let mut ids = BTreeSet::from([request.to_string()]);
    let mut events = BTreeSet::new();
    let indexed = events_input
        .iter()
        .map(|event| (event, identities(event)))
        .collect::<Vec<_>>();
    loop {
        let old = events.len();
        for (event, links) in &indexed {
            if ids.contains(&event.base.id.to_string())
                || event
                    .base
                    .causation_id
                    .is_some_and(|id| ids.contains(&id.to_string()))
                || !links.is_disjoint(&ids)
            {
                events.insert(event.base.id);
                ids.insert(event.base.id.to_string());
                ids.extend(links.iter().cloned());
            }
        }
        if events.len() == old {
            return events;
        }
    }
}
