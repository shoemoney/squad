//! Human report plus a reusable, complete tune archive from committed records.
use serde_json::{Value, json};
use squad_protocol::tune::*;
use squad_protocol::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
};

fn case_label(label: &str) -> String {
    for (prefix, name) in [("H", "Held-out case"), ("T", "Training case")] {
        if let Some(number) = label
            .strip_prefix(prefix)
            .and_then(|number| number.parse::<u32>().ok())
        {
            return format!("{name} {}", number.max(1));
        }
    }
    squad_protocol::human::humanize(label)
}
pub fn unified_diff(original: &str, winner: &str) -> String {
    if original == winner {
        return String::new();
    }
    // A single complete hunk is a valid unified line diff and preserves every
    // byte of each line; common prefix/suffix lines are context within the hunk.
    let a: Vec<_> = original.split_inclusive('\n').collect();
    let b: Vec<_> = winner.split_inclusive('\n').collect();
    let mut out = format!(
        "--- original\n+++ winner\n@@ -1,{} +1,{} @@\n",
        a.len(),
        b.len()
    );
    for (prefix, lines) in [('-', a), ('+', b)] {
        for line in lines {
            out.push(prefix);
            out.push_str(line);
            if !line.ends_with('\n') {
                out.push_str("\n\\ No newline at end of file\n");
            }
        }
    }
    out
}
pub fn report(run: &squad_store::tune::TuneRun) -> String {
    let Some(report) = &run.report else {
        let mut out = String::from(
            "# TUNE\n\nNo final prompt has been selected.\nRetained candidates have not received a final evaluation.\n",
        );
        for (index, candidate) in run.candidates.iter().enumerate() {
            let author = candidate
                .author
                .as_ref()
                .map_or_else(|| "original prompt".into(), |nick| format!("@{nick}"));
            let _ = write!(
                out,
                "\n## Candidate {} · {} · {author}\n\n{}\n",
                index + 1,
                if candidate.generation == 0 {
                    "original prompt".into()
                } else {
                    format!("generation {}", candidate.generation)
                },
                candidate.prompt
            );
            if candidate.incomplete {
                out.push_str("\nEvaluation was incomplete; no verified score is available.\n");
            }
        }
        return out;
    };
    let mut out = format!(
        "# TUNE\n\n{}\n\nReason: {}\n\n## Winning prompt\n\n{}\n\n## Diff\n\n```diff\n{}\n```\n",
        report.result_line,
        squad_protocol::human::humanize(&report.reason),
        report.prompt,
        report.diff.trim_end_matches('\n')
    );
    let lineage = match candidate_lineage(&run.candidates, &report.winner) {
        Some(lineage) => lineage,
        None => {
            return "Saved Tune lineage is damaged; this report cannot be reconstructed. Accepted candidate evidence remains in the retained record. A known-good backup or a new evaluation is required.\n"
                .into();
        }
    };
    out.push_str("\n## Lineage\n");
    for c in lineage.into_iter().rev() {
        let _ = writeln!(
            out,
            "\n{} · {}",
            if c.generation == 0 {
                "Original prompt".into()
            } else {
                format!("Generation {}", c.generation)
            },
            c.author
                .as_ref()
                .map_or("original".into(), ToString::to_string)
        );
        for change in &c.changes {
            let _ = writeln!(
                out,
                "- {} — {} ({})",
                change.what,
                change.why,
                change
                    .targets
                    .iter()
                    .map(|label| case_label(label))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
    }
    for holdout in [true, false] {
        let Some(record) = run.sheets.iter().rev().find(|s| s.holdout == holdout) else {
            continue;
        };
        let _ = writeln!(
            out,
            "\n## {}\n\n| Case | Criterion | Original | Winner |\n|---|---|---:|---:|",
            if holdout {
                "Held-out scores"
            } else {
                "Train scores (last sheet)"
            }
        );
        for case in &record.sheet.cases {
            let find = |candidate: &str| {
                case.outputs.iter().find(|o| {
                    record
                        .maps
                        .get(&case.case_label)
                        .and_then(|map| map.get(&o.label))
                        .is_some_and(|id| id == candidate)
                })
            };
            let original = run.candidates.first().and_then(|c| find(&c.id));
            let winner = find(&report.winner);
            if let (Some(a), Some(b)) = (original, winner) {
                for score in &a.scores {
                    if let Some(other) = b.scores.iter().find(|s| s.criterion == score.criterion) {
                        let _ = writeln!(
                            out,
                            "| {} | {} | {} | {} |",
                            case_label(&case.case_label),
                            score.criterion,
                            score.score,
                            other.score
                        );
                    }
                }
                let q = |o: &TuneOutputScore| {
                    o.scores.iter().map(|s| f64::from(s.score)).sum::<f64>()
                        / (4.0 * o.scores.len() as f64)
                };
                if q(a) - q(b) >= 0.25 - 1e-12 {
                    let _ = writeln!(
                        out,
                        "\nRegression: {} ({:.2} → {:.2}).\n",
                        case.case_label,
                        q(a),
                        q(b)
                    );
                }
                if holdout && b.scores.iter().any(|s| s.score <= 2) && !b.note.is_empty() {
                    let _ = writeln!(
                        out,
                        "\nRemaining failures · {}: {}\n",
                        case.case_label, b.note
                    );
                }
            }
        }
    }
    out.push_str("\n## Generations\n\n| Generation | Champion | Best variant | Promoted |\n|---|---|---|---|\n");
    for g in &run.generations {
        let score = |id: Option<&String>| {
            id.and_then(|id| g.scores.get(id))
                .map_or("empty".into(), |s| format!("{s:.2}"))
        };
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} |",
            g.generation,
            score(
                g.best
                    .as_ref()
                    .and_then(|id| run.candidates.iter().find(|c| &c.id == id))
                    .and_then(|c| c.parent.as_ref())
                    .or(Some(&g.champion))
            ),
            score(g.best.as_ref()),
            g.promoted
        );
    }
    if let Some(suite) = &run.suite {
        for d in &suite.dropped {
            let _ = writeln!(out, "\nDropped case {}: {}", d.case_ref, d.why);
        }
    }
    if report.reason == "holdout_unavailable"
        && let Some(suite) = &run.suite
    {
        for c in &suite.holdout {
            let _ = writeln!(
                out,
                "\nDropped held-out case {}: missing finalist execution",
                c.label
            );
        }
    }
    if let Some(h) = &run.holdout {
        for d in &h.dropped {
            let _ = writeln!(
                out,
                "\nDropped held-out case {d}: missing finalist execution"
            );
        }
    }
    for c in &run.candidates {
        if c.incomplete {
            let _ = writeln!(out, "\nIncomplete candidate {}", c.id);
        }
    }
    for n in &run.skipped_members {
        let steps: Vec<_> = run
            .skipped_steps
            .values()
            .filter(|(nick, _)| nick == n)
            .map(|(_, step)| step.as_str())
            .collect();
        let _ = writeln!(
            out,
            "\nSkipped member @{n}{}",
            if steps.is_empty() {
                String::new()
            } else {
                format!(" at {}", steps.join(", "))
            }
        );
    }
    for w in &run.skipped {
        let _ = writeln!(out, "\nSkipped work {w}");
    }
    out
}
fn saved_archive(snapshot: &super::ExportSnapshot, id: ContestId) -> Option<&Value> {
    snapshot.events.iter().rev().find_map(|e| match &e.content {
        EnvelopePayload::ContestReport(r)
            if r.contest_id == id && r.data.get("tuneArchive").is_some() =>
        {
            Some(&r.data)
        }
        _ => None,
    })
}

pub fn render(
    snapshot: &super::ExportSnapshot,
    id: ContestId,
) -> Result<String, super::ExportError> {
    let archive = saved_archive(snapshot, id);
    let Some(archive) = archive else {
        return Ok("# TUNE\n\nIn progress or stopped; no final prompt is available.\n".into());
    };
    let retained = Retained::new(archive, snapshot, Some(id));
    let mut projected = project_run(&archive["tuneArchive"], &retained);
    // The human report uses the retained run internally. Restore the typed
    // binding only for that deserialization, with no retained runtime jobs.
    projected["setup"] = project(
        &archive["tuneArchive"]["setup"],
        validation::schema::<TuneSetup>(),
        &retained,
    );
    projected["jobs"] = json!([]);
    projected["redaction"] = json!([]);
    let run: squad_store::tune::TuneRun =
        serde_json::from_value(projected).map_err(|_| super::ExportError::InvalidSnapshot)?;
    Ok(report(&run))
}

pub(super) fn reusable_archive(
    snapshot: &super::ExportSnapshot,
    id: ContestId,
    scrub: &impl Fn(&str) -> String,
) -> Result<Option<String>, super::ExportError> {
    let mut archive = if let Some(archive) = saved_archive(snapshot, id) {
        public_archive(archive, snapshot, Some(id))
    } else {
        let events: Vec<_> = snapshot
            .events
            .iter()
            .filter_map(|event| match &event.content {
                EnvelopePayload::ContestArtifact(artifact) if artifact.contest_id == id => {
                    Some(serde_json::json!({
                        "artifactKind": artifact.artifact_kind,
                        "body": artifact.body.as_ref().unwrap_or(&artifact.data),
                    }))
                }
                _ => None,
            })
            .collect();
        if events.is_empty() {
            return Ok(None);
        }
        public_archive(&events.into(), snapshot, Some(id))
    };
    fn redact(value: &mut Value, scrub: &impl Fn(&str) -> String) {
        match value {
            Value::String(text) => *text = scrub(text),
            Value::Array(items) => items.iter_mut().for_each(|item| redact(item, scrub)),
            Value::Object(fields) => fields.values_mut().for_each(|item| redact(item, scrub)),
            _ => {}
        }
    }
    redact(&mut archive, scrub);
    let archive =
        serde_json::to_string_pretty(&archive).map_err(|_| super::ExportError::InvalidSnapshot)?;
    Ok(Some(format!(
        "\n### Reusable suite and full archive\n\nThis archive includes proposals, the frozen split, candidates, executions, label maps, and lineage.\n\n{fence}json\n{archive}\n{fence}\n",
        fence = char::from(96).to_string().repeat(3)
    )))
}

struct Retained<'a> {
    candidates: BTreeSet<&'a str>,
    cases: BTreeSet<&'a str>,
    members: BTreeSet<&'a str>,
    work: BTreeMap<String, &'a Target>,
    skipped: BTreeSet<&'a str>,
}

impl<'a> Retained<'a> {
    fn new(archive: &'a Value, snapshot: &'a super::ExportSnapshot, id: Option<ContestId>) -> Self {
        let run = &archive["tuneArchive"];
        let mut retained = Self {
            candidates: run["candidates"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|candidate| candidate["id"].as_str())
                .collect(),
            cases: ["train", "holdout"]
                .into_iter()
                .filter_map(|split| run["suite"][split].as_array())
                .flatten()
                .filter_map(|case| case["label"].as_str())
                .collect(),
            members: run["setup"]["participants"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect(),
            work: BTreeMap::new(),
            skipped: run["skipped"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect(),
        };
        for item in archive.as_array().into_iter().flatten() {
            match item["artifactKind"].as_str() {
                Some("tune.candidate") => {
                    retained.candidates.extend(item["body"]["id"].as_str());
                }
                // The original candidate is first recorded by its executions.
                Some("tune.execute") => {
                    retained
                        .candidates
                        .extend(item["body"]["candidateId"].as_str());
                }
                Some("tune.setup") => {
                    retained.members.extend(
                        item["body"]["participants"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(Value::as_str),
                    );
                }
                Some("tune.suite") => {
                    retained.cases.extend(
                        ["train", "holdout"]
                            .into_iter()
                            .filter_map(|split| item["body"][split].as_array())
                            .flatten()
                            .filter_map(|case| case["label"].as_str()),
                    );
                }
                _ => {}
            }
        }
        for event in &snapshot.events {
            if let EnvelopePayload::ContestStep(step) = &event.content
                && Some(step.contest_id) == id
            {
                retained
                    .work
                    .extend(step.assignments.iter().filter_map(|assignment| {
                        Some((assignment.work_id?.to_string(), &assignment.target))
                    }));
            }
        }
        retained
    }

    fn allows(&self, field: &str, key: Option<&str>, value: &Value) -> bool {
        match (field, key) {
            ("scores", Some(candidate)) => self.candidates.contains(candidate),
            ("proposals", Some(member)) => self.members.contains(member),
            ("skippedSteps", Some(id)) => {
                self.skipped.contains(id)
                    && matches!(self.work.get(id), Some(Target::Member(member))
                        if value[0].as_str() == Some(member.as_str()))
                    && [
                        WorkKind::TuneCases,
                        WorkKind::TuneFreeze,
                        WorkKind::TuneScore,
                        WorkKind::TuneMutate,
                        WorkKind::TuneExecute,
                    ]
                    .iter()
                    .any(|kind| {
                        try_work_name(kind).ok() == value[1].as_str() && value[1].is_string()
                    })
            }
            ("skipped", None) => value.as_str().is_some_and(|id| self.work.contains_key(id)),
            ("skippedMembers" | "rotation", None) => value
                .as_str()
                .is_some_and(|member| self.members.contains(member)),
            (
                "finalists" | "champions" | "candidateId" | "champion" | "winner" | "best"
                | "parent",
                None,
            ) => {
                value.is_null()
                    || value
                        .as_str()
                        .is_some_and(|candidate| self.candidates.contains(candidate))
            }
            ("caseBinding" | "caseLabel", None) => {
                value.as_str().is_some_and(|case| self.cases.contains(case))
            }
            (_, Some(_)) => false,
            _ => true,
        }
    }
}

/// Retain only declared fields and scalar types from the public evidence schema.
fn project(value: &Value, schema: Value, retained: &Retained) -> Value {
    project_named(value, schema, "", retained)
}

fn project_named(value: &Value, schema: Value, name: &str, retained: &Retained) -> Value {
    fn retain(
        value: &Value,
        schema: &Value,
        root: &Value,
        name: &str,
        retained: &Retained,
    ) -> Value {
        let schema = super::owned::resolve(schema, root);
        match value {
            Value::Object(fields) => Value::Object(
                fields
                    .iter()
                    .filter_map(|(key, value)| {
                        let field = schema["properties"].get(key).or_else(|| {
                            let field = &schema["additionalProperties"];
                            (field.is_object() && retained.allows(name, Some(key), value))
                                .then_some(field)
                        })?;
                        let projected = retain(value, field, root, key, retained);
                        (!projected.is_null() || value.is_null()).then(|| (key.clone(), projected))
                    })
                    .collect(),
            ),
            Value::Array(items) if schema["prefixItems"].is_array() => {
                let fields = schema["prefixItems"].as_array().expect("tuple schema");
                if items.len() != fields.len() {
                    return Value::Null;
                }
                let projected: Vec<_> = items
                    .iter()
                    .zip(fields)
                    .map(|(value, field)| retain(value, field, root, "", retained))
                    .collect();
                if projected.iter().any(Value::is_null) {
                    return Value::Null;
                }
                Value::Array(projected)
            }
            Value::Array(items) if schema["items"].is_object() => Value::Array(
                items
                    .iter()
                    .filter(|value| retained.allows(name, None, value))
                    .map(|value| retain(value, &schema["items"], root, "", retained))
                    .collect(),
            ),
            _ => {
                let ty = match value {
                    Value::String(_) => "string",
                    Value::Bool(_) => "boolean",
                    Value::Number(n) if n.is_i64() || n.is_u64() => "integer",
                    Value::Number(_) => "number",
                    _ => return Value::Null,
                };
                let accepts = |kind: &Value| kind == ty || (ty == "integer" && kind == "number");
                if accepts(&schema["type"])
                    || schema["type"]
                        .as_array()
                        .is_some_and(|types| types.iter().any(accepts))
                    || schema["enum"]
                        .as_array()
                        .is_some_and(|items| items.contains(value))
                {
                    if retained.allows(name, None, value) {
                        value.clone()
                    } else {
                        Value::Null
                    }
                } else {
                    Value::Null
                }
            }
        }
    }
    retain(value, &schema, &schema, name, retained)
}

fn public_setup(value: &Value, retained: &Retained) -> Value {
    let mut schema = validation::schema::<TuneSetup>();
    let fields = schema["properties"]
        .as_object_mut()
        .expect("Tune setup object schema");
    fields.retain(|key, _| {
        matches!(
            key.as_str(),
            "prompt" | "task" | "participants" | "generations" | "lengthBudget" | "rotation"
        )
    });
    project(value, schema, retained)
}

fn sheet_maps(record: &Value, retained: &Retained) -> Value {
    let cases: serde_json::Map<_, _> = record["sheet"]["cases"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|case| {
            let label = case["caseLabel"]
                .as_str()
                .filter(|_| retained.allows("caseBinding", None, &case["caseLabel"]))?;
            let mapped = record["maps"].get(label)?;
            let outputs: serde_json::Map<_, _> = case["outputs"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|output| {
                    let label = output["label"].as_str()?;
                    let candidate = mapped.get(label)?.as_str()?;
                    retained
                        .allows("candidateId", None, &mapped[label])
                        .then(|| (label.to_owned(), json!(candidate)))
                })
                .collect();
            (!outputs.is_empty()).then(|| (label.to_owned(), Value::Object(outputs)))
        })
        .collect();
    Value::Object(cases)
}

fn project_run(run: &Value, retained: &Retained) -> Value {
    let sheets: Vec<_> = run["sheets"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|record| {
            let sheet = project(
                &record["sheet"],
                validation::schema::<TuneScoreSheet>(),
                retained,
            );
            json!({
                "maps": sheet_maps(record, retained),
                "sheet": sheet,
                "holdout": record["holdout"].as_bool(),
                "generation": record["generation"].as_u64(),
            })
        })
        .collect();
    // A run-level binding must agree with a retained sheet binding.
    let mut maps = serde_json::Map::new();
    for sheet in &sheets {
        for (case, labels) in sheet["maps"].as_object().into_iter().flatten() {
            for (label, candidate) in labels.as_object().into_iter().flatten() {
                if run["maps"][case][label] == *candidate {
                    let outputs = maps.entry(case.clone()).or_insert_with(|| json!({}));
                    outputs[label] = candidate.clone();
                }
            }
        }
    }
    let mut public =
        json!({"setup": public_setup(&run["setup"], retained), "sheets": sheets, "maps": maps});
    let proposals: serde_json::Map<_, _> = run["setup"]["participants"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter_map(|member| {
            let proposal = run["proposals"]
                .get(member)
                .filter(|value| retained.allows("proposals", Some(member), value))?;
            Some((
                member.to_owned(),
                project(proposal, validation::schema::<TuneCaseProposal>(), retained),
            ))
        })
        .collect();
    public["proposals"] = Value::Object(proposals);
    for (key, schema) in [
        ("suite", validation::schema::<TuneSuite>()),
        ("candidates", validation::schema::<Vec<TuneCandidate>>()),
        ("champion", validation::schema::<String>()),
        ("champions", validation::schema::<Vec<String>>()),
        ("generation", validation::schema::<u32>()),
        ("generations", validation::schema::<Vec<TuneGeneration>>()),
        ("digests", validation::schema::<Vec<TuneDigest>>()),
        ("holdout", validation::schema::<TuneHoldout>()),
        ("report", validation::schema::<TuneReport>()),
        ("finalists", validation::schema::<Vec<String>>()),
        ("skipped", validation::schema::<Vec<WorkId>>()),
        ("skippedMembers", validation::schema::<Vec<MemberNick>>()),
        (
            "skippedSteps",
            validation::schema::<BTreeMap<WorkId, (MemberNick, String)>>(),
        ),
    ] {
        if let Some(value) = run.get(key) {
            public[key] = project_named(value, schema, key, retained);
        }
    }
    public
}

fn public_artifact(kind: &str, body: &Value, retained: &Retained) -> Option<Value> {
    let schema = match kind {
        "tune.setup" => return Some(public_setup(body, retained)),
        "tune.cases" => validation::schema::<TuneCaseProposal>(),
        "tune.freeze" => validation::schema::<TuneFreeze>(),
        "tune.mutate" => validation::schema::<TuneMutation>(),
        "tune.score" => validation::schema::<TuneScoreSheet>(),
        "tune.suite" => validation::schema::<TuneSuite>(),
        "tune.candidate" => validation::schema::<TuneCandidate>(),
        "tune.execute" => validation::schema::<TuneExecution>(),
        "tune.holdout" => validation::schema::<TuneHoldout>(),
        "tune.generation" => validation::schema::<TuneGeneration>(),
        "tune.digest" => validation::schema::<TuneDigest>(),
        "tune.report" => validation::schema::<TuneReport>(),
        _ => return None,
    };
    Some(project(body, schema, retained))
}

pub(super) fn public_archive(
    archive: &Value,
    snapshot: &super::ExportSnapshot,
    id: Option<ContestId>,
) -> Value {
    let retained = Retained::new(archive, snapshot, id);
    let mut archive = if let Some(items) = archive.as_array() {
        Value::Array(items.iter().filter_map(|item| {
            let kind = item["artifactKind"].as_str()?;
            Some(json!({"artifactKind": kind, "body": public_artifact(kind, &item["body"], &retained)?}))
        }).collect())
    } else {
        json!({
            "tuneArchive": project_run(&archive["tuneArchive"], &retained),
            "executions": project(&archive["executions"], validation::schema::<Vec<TuneExecution>>(), &retained),
        })
    };
    squad_protocol::public_failure::sanitize_value(&mut archive);
    archive
}

pub(super) fn retained_identities(
    snapshot: &super::ExportSnapshot,
    id: Option<ContestId>,
) -> BTreeSet<String> {
    fn collect(value: &Value, identities: &mut BTreeSet<String>) {
        if let Some(fields) = value.as_object() {
            for (key, value) in fields {
                if (key == "id" || key.ends_with("Id") || key.ends_with("_id"))
                    && let Some(id) = value.as_str().and_then(|id| uuid::Uuid::parse_str(id).ok())
                {
                    identities.insert(id.to_string());
                }
                collect(value, identities);
            }
        } else if let Some(items) = value.as_array() {
            for item in items {
                collect(item, identities);
            }
        }
    }
    // Collect IDs from record fields, so unrelated UUIDs authored as evidence
    // survive the final document pass.
    let mut identities: BTreeSet<_> = id.into_iter().map(|id| id.to_string()).collect();
    if let Some(id) = &snapshot.session_id {
        identities.insert(id.to_ascii_lowercase());
    }
    for event in &snapshot.events {
        if let Ok(value) = serde_json::to_value(event) {
            collect(&value, &mut identities);
        }
    }
    identities
}

pub(super) fn anonymous_references(markdown: &str, identities: &BTreeSet<String>) -> String {
    static UUID: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"(?i)[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}").expect("UUID pattern")
    });
    let mut references = BTreeMap::new();
    UUID.replace_all(markdown, |matched: &regex::Captures<'_>| {
        let id = matched[0].to_ascii_lowercase();
        if !identities.contains(&id) {
            return matched[0].to_owned();
        }
        let next = references.len() + 1;
        let index = references.entry(id).or_insert(next);
        format!("retained-record-{index}")
    })
    .into_owned()
}

/// Explain an existing terminal code; this formatter does not assign terminal state.
pub fn failure_result_line(terminal_code: &str) -> String {
    let explanation = squad_protocol::human::humanize(terminal_code);
    format!(
        "Tune failed: {}. The train champion was not verified; committed work remains exportable.",
        explanation.trim_end_matches('.')
    )
}

#[cfg(test)]
mod human_result_tests {
    use super::*;

    #[test]
    fn archive_projection_keeps_score_sheets_and_artifacts_private() {
        let id = ContestId::new();
        let private = json!({
            "contestId": id,
            "executor-settings": "raw-executor-settings",
            "password": "private-password",
            "apiKey": "private-api-key",
            "unexpectedField": "sk-opaque-fixture1234",
            "task": format!("Review {id}"),
        });
        let candidate = uuid::Uuid::new_v4().to_string();
        let work_id = WorkId::new();
        let forged_step_work = WorkId::new();
        let forged_work = WorkId::new().to_string();
        let work = work_id.to_string();
        let forged_candidate = uuid::Uuid::new_v4().to_string();
        let scores = json!({candidate.clone(): 1.0, forged_candidate.clone(): 0.99});
        let carrier = crate::router::envelope(
            EventId::new(),
            Actor::System,
            vec![],
            EnvelopePayload::ContestStep(ContestStep {
                contest_id: id,
                step_id: StepId::new(),
                ordinal: 1,
                script_version: Text::new("tune-v1").unwrap(),
                move_name: ContestMove::Fanout,
                inputs: vec![],
                assignments: [work_id, forged_step_work]
                    .into_iter()
                    .map(|work_id| ContestAssignment {
                        target: Target::Member("member0".parse().unwrap()),
                        context_id: ContextId("tune".into()),
                        payload_refs: vec![],
                        work_id: Some(work_id),
                    })
                    .collect(),
            }),
        );
        let snapshot = super::super::ExportSnapshot {
            events: vec![CommittedEnvelope {
                commit: CommitFields {
                    seq: Cursor::new(1).unwrap(),
                    accepted_at: carrier.base.created_at,
                    commit_index: 0,
                    commit_size: 1,
                },
                base: carrier.base,
                content: carrier.content,
            }],
            ..Default::default()
        };
        let maps = json!({
            "T1": {"A": candidate, "B": candidate, "C": "forged-candidate"},
            "T999": {"A": "forged-case"}
        });
        let completed = json!({
            "tuneArchive": {
                "setup": private,
                "candidates": [{"id": candidate}],
                "suite": {"train": [{"label": "T1"}]},
                "maps": maps,
                "skipped": [work, forged_work, forged_step_work],
                "skippedSteps": {
                    work.clone(): ["member0", "tune.cases"],
                    forged_work.clone(): ["member0", "tune.score"],
                    forged_step_work.to_string(): ["member0", "opaque-forged-step"]
                },
                "generations": [{"scores": scores}],
                "holdout": {"scores": scores, "finalists": [candidate, forged_candidate, "opaque-forged-finalist"]},
                "sheets": [{
                    "maps": maps,
                    "sheet": {"cases": [{"caseLabel": "T1", "outputs": [
                        {"label": "A", "scores": [{"score": 4, "password": "private-password"}]},
                        {"label": "C", "scores": []}
                    ]}]}
                }]
            }
        });
        let incomplete = json!([
            {"artifactKind": "tune.setup", "body": private},
            {"artifactKind": "tune.candidate", "body": {"id": candidate}},
            {"artifactKind": "tune.generation", "body": {"scores": scores}},
            {"artifactKind": "tune.holdout", "body": {"scores": scores, "finalists": [candidate, "opaque-forged-finalist"]}}
        ]);
        let scrub = |archive| {
            let markdown = anonymous_references(
                &public_archive(&archive, &snapshot, Some(id)).to_string(),
                &BTreeSet::from([id.to_string()]),
            );
            for forbidden in [
                "contestId",
                "executor-settings",
                "password",
                "apiKey",
                "unexpectedField",
                "sk-opaque-fixture1234",
                "T999",
                "forged-case",
                "forged-candidate",
                "opaque-forged-step",
                "opaque-forged-finalist",
                &forged_work,
                &forged_candidate,
                &id.to_string(),
            ] {
                assert!(!markdown.contains(forbidden), "{markdown}");
            }
            assert!(markdown.contains("Review retained-record-1"));
            serde_json::from_str::<Value>(&markdown).unwrap()
        };
        let completed = scrub(completed);
        let incomplete = scrub(incomplete);
        assert_eq!(
            completed["tuneArchive"]["sheets"][0]["sheet"]["cases"][0]["outputs"][0]["scores"][0]["score"],
            4
        );
        assert_eq!(
            completed["tuneArchive"]["maps"],
            json!({"T1": {"A": candidate}})
        );
        assert_eq!(
            completed["tuneArchive"]["sheets"][0]["maps"],
            completed["tuneArchive"]["maps"]
        );
        assert_eq!(
            completed["tuneArchive"]["skippedSteps"][work],
            json!(["member0", "tune.cases"])
        );
        let retained_scores = json!({candidate: 1.0});
        assert_eq!(
            completed["tuneArchive"]["generations"][0]["scores"],
            retained_scores
        );
        assert_eq!(
            completed["tuneArchive"]["holdout"]["scores"],
            retained_scores
        );
        assert_eq!(incomplete[2]["body"]["scores"], retained_scores);
        assert_eq!(incomplete[3]["body"]["scores"], retained_scores);
        assert_eq!(incomplete[0]["artifactKind"], "tune.setup");
    }

    #[test]
    fn failure_explains_the_stop_without_claiming_verified_scores() {
        for reason in ["judge_failed", "holdout_unavailable", "insufficient_cases"] {
            let line = failure_result_line(reason);
            assert!(!line.contains(reason));
            assert!(!line.contains(".."));
            assert!(line.contains("The train champion was not verified"));
            assert!(line.contains("committed work remains exportable"));
        }
        assert!(
            failure_result_line("judge_failed").contains("The judge could not finish this step.")
        );
    }
}

// Saved parent identities are untrusted; a cycle must not hang result/export rendering.
fn candidate_lineage<'a>(
    candidates: &'a [TuneCandidate],
    winner: &str,
) -> Option<Vec<&'a TuneCandidate>> {
    let mut lineage = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    let mut id = Some(winner);
    while let Some(current) = id {
        if !seen.insert(current) {
            return None;
        }
        let candidate = candidates
            .iter()
            .find(|candidate| candidate.id == current)?;
        lineage.push(candidate);
        id = candidate.parent.as_deref();
    }
    Some(lineage)
}

#[cfg(test)]
mod lineage_tests {
    use super::*;
    #[test]
    fn saved_tune_lineage_rejects_cycles_and_missing_parents() {
        let mut candidates = vec![TuneCandidate {
            id: "original".into(),
            parent: None,
            generation: 0,
            author: None,
            prompt: "original prompt".into(),
            changes: vec![],
            incomplete: false,
        }];
        assert_eq!(candidate_lineage(&candidates, "original").unwrap().len(), 1);
        candidates[0].parent = Some("original".into());
        assert!(candidate_lineage(&candidates, "original").is_none());
        candidates[0].parent = Some("missing".into());
        assert!(candidate_lineage(&candidates, "original").is_none());
        let mut child = candidates[0].clone();
        child.id = "child".into();
        child.parent = Some("original".into());
        candidates[0].parent = Some("child".into());
        candidates.push(child);
        assert!(candidate_lineage(&candidates, "child").is_none());
        candidates[0].parent = None;
        assert_eq!(candidate_lineage(&candidates, "child").unwrap().len(), 2);
    }
}
