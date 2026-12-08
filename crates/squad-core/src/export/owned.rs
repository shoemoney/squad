//! Typed source ownership for saved documents. Model strings never enter the
//! structural Markdown parser: it receives writer-owned slots, which are filled
//! only after composition. Unselected accepted fields remain quoted evidence.
use super::ExportSnapshot;
use serde_json::Value;
use sha2::Digest;
use squad_protocol::*;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Source {
    pub token: String,
    pub text: String,
    pub contexts: Vec<String>,
}
#[derive(Default)]
pub struct Registry {
    pub sources: Vec<Source>,
    by_text: BTreeMap<String, usize>,
    authored_tokens: BTreeSet<String>,
}
impl Registry {
    fn reserve_authored_tokens(&mut self, text: &str) {
        const PREFIX: &str = "squadsourcefield";
        for (start, _) in text.match_indices(PREFIX) {
            if let Some(token) = text.get(start..start + PREFIX.len() + 64 + 3)
                && token.ends_with("end")
                && token[PREFIX.len()..PREFIX.len() + 64]
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit())
            {
                self.authored_tokens.insert(token.to_owned());
            }
        }
    }

    fn allocate_token(&self, context: &str, text: &str) -> String {
        for suffix in 0.. {
            let key = if suffix == 0 {
                format!("{context}\0{text}")
            } else {
                format!("{context}\0{text}\0{suffix}")
            };
            let token = format!("squadsourcefield{:x}end", sha2::Sha256::digest(key));
            if !self.authored_tokens.contains(&token)
                && !self.sources.iter().any(|source| source.token == token)
            {
                return token;
            }
        }
        unreachable!("the finite source record cannot reserve every token")
    }

    fn field(&mut self, text: &mut String, context: &str) {
        if text.is_empty() || self.sources.iter().any(|source| source.token == *text) {
            return;
        }
        let index = if let Some(index) = self.by_text.get(text) {
            *index
        } else {
            let index = self.sources.len();
            self.by_text.insert(text.clone(), index);
            self.sources.push(Source {
                token: self.allocate_token(context, text),
                text: text.clone(),
                contexts: Vec::new(),
            });
            index
        };
        let source = &mut self.sources[index];
        if !source.contexts.iter().any(|label| label == context) {
            source.contexts.push(context.to_owned());
        }
        text.clone_from(&source.token);
    }
}
pub(super) fn identity(key: &str) -> bool {
    key == "id"
        || key.ends_with("Id")
        || key.ends_with("Ids")
        || key.ends_with("Ref")
        || key.ends_with("Refs")
        || key.ends_with("Label")
        || key.ends_with("Labels")
        || matches!(
            key,
            "label"
                | "labels"
                | "ref"
                | "refs"
                | "model"
                | "responseModel"
                | "judgeModel"
                | "requestedSlug"
                | "resolvedSlug"
                | "winner"
                | "parent"
                | "champion"
                | "bestOriginal"
                | "finalists"
                | "actor"
                | "member"
                | "nick"
                | "author"
                | "reviewer"
                | "speaker"
                | "leader"
                | "griller"
                | "attacker"
                | "voter"
                | "memberLabel"
                | "sourceLabels"
                | "citedLabels"
                | "higherLabels"
                | "lowerLabels"
                | "targets"
                | "under"
                | "dependsOn"
                | "serves"
                | "appliedTo"
                | "removes"
                | "key"
                | "redactionTokens"
                | "redaction"
                | "packVersion"
                | "scriptVersion"
                | "version"
                | "tieKey"
                | "best"
                | "seed"
                | "skipped"
                | "skippedWorkIds"
                | "step"
                | "markdown"
                | "dataDir"
                | "models"
                | "lenses"
                | "promptRefs"
                | "filename"
                | "sha256"
                | "rubricVersion"
                | "uncovered"
                | "criticalPath"
                | "levels"
                | "dependencies"
        )
}
pub(super) fn resolve<'a>(schema: &'a Value, root: &'a Value) -> &'a Value {
    let mut current = schema;
    for _ in 0..32 {
        let Some(reference) = current["$ref"].as_str().and_then(|s| s.strip_prefix('#')) else {
            break;
        };
        let Some(next) = root.pointer(reference) else {
            break;
        };
        current = next;
    }
    current
}
fn matches(schema: &Value, value: &Value, root: &Value) -> bool {
    let schema = resolve(schema, root);
    if let Some(constant) = schema.get("const") {
        return value == constant;
    }
    if let Some(values) = schema["enum"].as_array() {
        return values.contains(value);
    }
    if let Some(kind) = schema["type"].as_str()
        && !match kind {
            "object" => value.is_object(),
            "array" => value.is_array(),
            "string" => value.is_string(),
            "null" => value.is_null(),
            "boolean" => value.is_boolean(),
            "number" | "integer" => value.is_number(),
            _ => true,
        }
    {
        return false;
    }
    if let (Some(properties), Some(object)) = (schema["properties"].as_object(), value.as_object())
    {
        for (key, field) in properties {
            let field = resolve(field, root);
            if (field.get("const").is_some() || field.get("enum").is_some())
                && object.get(key).is_some_and(|v| !matches(field, v, root))
            {
                return false;
            }
        }
    }
    true
}
fn branches<'a>(schema: &'a Value, value: &Value, root: &'a Value, out: &mut Vec<&'a Value>) {
    let schema = resolve(schema, root);
    if !matches(schema, value, root) {
        return;
    }
    out.push(schema);
    if let (Some(condition), Some(consequence)) = (schema.get("if"), schema.get("then"))
        && matches(condition, value, root)
    {
        branches(consequence, value, root, out);
    }
    for key in ["oneOf", "anyOf", "allOf"] {
        if let Some(options) = schema[key].as_array() {
            for option in options {
                branches(option, value, root, out);
            }
        }
    }
}
fn walk(
    value: &mut Value,
    schemas: &[&Value],
    root: &Value,
    key: &str,
    context: &str,
    registry: &mut Registry,
) {
    let mut options = Vec::new();
    for schema in schemas {
        branches(schema, value, root, &mut options);
    }
    match value {
        Value::String(text) => {
            if key == "sources"
                || identity(key)
                || matches!(
                    key,
                    "terminalReason" | "finishReason" | "day" | "savedResultPath" | "path"
                )
            {
                return;
            }
            let text_schema = options.iter().any(|s| {
                (s["type"] == "string"
                    || s["type"]
                        .as_array()
                        .is_some_and(|types| types.iter().any(|t| t == "string")))
                    && s.get("enum").is_none()
                    && s.get("const").is_none()
                    && s.get("format").is_none()
                    && s.get("pattern").is_none()
            });
            if text_schema {
                registry.field(text, context);
            }
        }
        Value::Array(values) => {
            for (index, value) in values.iter_mut().enumerate() {
                let items = options
                    .iter()
                    .filter_map(|s| s.get("items"))
                    .collect::<Vec<_>>();
                walk(
                    value,
                    &items,
                    root,
                    key,
                    &format!("{context}, item {}", index + 1),
                    registry,
                );
            }
        }
        Value::Object(fields) => {
            if key == "provenance" && fields.values().all(Value::is_string) {
                return;
            }
            for (index, (field, value)) in fields.iter_mut().enumerate() {
                if identity(field) || field == "providerMetadata" || field == "generation" {
                    continue;
                }
                let mut children = Vec::new();
                let mut declared = false;
                for schema in &options {
                    if let Some(child) = schema["properties"].get(field) {
                        children.push(child);
                        declared = true;
                    } else if schema["additionalProperties"].is_object() {
                        children.push(&schema["additionalProperties"]);
                    }
                    if let Some(patterns) = schema["patternProperties"].as_object() {
                        for (pattern, child) in patterns {
                            if regex::Regex::new(pattern)
                                .is_ok_and(|pattern| pattern.is_match(field))
                            {
                                children.push(child);
                            }
                        }
                    }
                }
                let label = if declared {
                    squad_protocol::human::humanize(
                        &field
                            .chars()
                            .enumerate()
                            .flat_map(|(i, c)| {
                                if i > 0 && c.is_uppercase() {
                                    vec![' ', c.to_ascii_lowercase()]
                                } else {
                                    vec![c]
                                }
                            })
                            .collect::<String>(),
                    )
                } else {
                    format!("entry {}", index + 1)
                };
                walk(
                    value,
                    &children,
                    root,
                    field,
                    &format!("{context} · {label}"),
                    registry,
                );
            }
        }
        _ => {}
    }
}
fn visible_event(kind: &str) -> bool {
    !kind.ends_with(".state")
        && !kind.ends_with(".preflight")
        && !matches!(
            kind,
            "usage.record"
                | "work.state"
                | "case.opened"
                | "case.followup"
                | "census.case_material"
                | "contest.pick_requested"
                | "contest.step"
                | "contest.transition"
                | "contest.human_requested"
                | "presence"
                | "delta"
                | "error"
                | "system.notice"
        )
}
pub fn protect(snapshot: &ExportSnapshot, id: ContestId) -> (ExportSnapshot, Vec<Source>) {
    let mut protected = snapshot.clone();
    let mut registry = Registry::default();
    for event in &snapshot.events {
        if super::contest_id(&event.content) == Some(id)
            && let Ok(json) = serde_json::to_string(event)
        {
            registry.reserve_authored_tokens(&json);
        }
    }
    for artifact in snapshot.artifacts.values() {
        match artifact {
            super::PublicArtifact::Tournament {
                entries, rankings, ..
            } => {
                for (_, body) in entries {
                    registry.reserve_authored_tokens(body);
                }
                for ranking in rankings {
                    registry.reserve_authored_tokens(&ranking.critique);
                }
            }
            super::PublicArtifact::Grill { plans, questions } => {
                for plan in plans {
                    registry.reserve_authored_tokens(&plan.content);
                }
                for question in questions {
                    for text in [&question.question, &question.answer, &question.plan_changes] {
                        registry.reserve_authored_tokens(text);
                    }
                }
            }
        }
    }
    let schema = validation::schema::<EnvelopePayload>();
    for (index, event) in protected.events.iter_mut().enumerate() {
        if super::contest_id(&event.content) != Some(id) {
            continue;
        }
        let Ok(mut value) = serde_json::to_value(&*event) else {
            continue;
        };
        let kind = value["kind"].as_str().unwrap_or_default().to_owned();
        if let EnvelopePayload::UserMessage(message) = &event.content
            && squad_protocol::saved_followup_source(message.input.text.as_str()).is_some()
        {
            continue;
        }
        if !visible_event(&kind) {
            continue;
        }
        let context = format!(
            "Accepted record {} · {} · {}",
            index + 1,
            kind.replace('.', " — ").replace('_', " "),
            match &event.content {
                EnvelopePayload::ContestArtifact(a) => a
                    .actor
                    .as_ref()
                    .map(squad_protocol::human::label)
                    .unwrap_or_else(|| "attribution unavailable".into()),
                _ => squad_protocol::human::label(&event.base.sender),
            }
        );
        if let EnvelopePayload::ContestArtifact(artifact) = &event.content {
            if artifact
                .audience
                .as_ref()
                .is_some_and(|audience| *audience != ArtifactAudience::Human)
            {
                continue;
            }
            if let Some(body_schema) = artifact_schema(artifact.artifact_kind.as_str()) {
                for body in ["body", "data"] {
                    if !value["payload"][body].is_object() {
                        continue;
                    }
                    if artifact.artifact_kind.as_str() == "negotiate.turn" {
                        let turn_schema = if value["payload"][body]["counterpart"] == true {
                            validation::schema::<squad_protocol::negotiate::NegotiateCounter>()
                        } else {
                            validation::schema::<squad_protocol::negotiate::NegotiateMove>()
                        };
                        walk(
                            &mut value["payload"][body]["body"],
                            &[&turn_schema],
                            &turn_schema,
                            "",
                            &context,
                            &mut registry,
                        );
                    }
                    if artifact.artifact_kind.as_str() == "negotiate.report"
                        && let Some(tables) = value["payload"][body]["tables"].as_array_mut()
                    {
                        for table in tables {
                            if let Some(turns) = table["turns"].as_array_mut() {
                                for turn in turns {
                                    let schema = if turn["counterpart"] == true {
                                        validation::schema::<
                                            squad_protocol::negotiate::NegotiateCounter,
                                        >()
                                    } else {
                                        validation::schema::<squad_protocol::negotiate::NegotiateMove>(
                                        )
                                    };
                                    walk(
                                        &mut turn["body"],
                                        &[&schema],
                                        &schema,
                                        "",
                                        &context,
                                        &mut registry,
                                    );
                                }
                            }
                        }
                    }
                    if artifact.artifact_kind.as_str() == "debug.report" {
                        let summary_schema =
                            validation::schema::<squad_protocol::debugging::DebuggingSummary>();
                        let summary = if value["payload"][body].get("brief").is_some() {
                            &mut value["payload"][body]["narrative"]
                        } else {
                            &mut value["payload"][body]
                        };
                        walk(
                            summary,
                            &[&summary_schema],
                            &summary_schema,
                            "",
                            &context,
                            &mut registry,
                        );
                    }
                    if artifact.artifact_kind.as_str() == "bass_ackwards_prd.report" {
                        protect_prd_logs(&mut value["payload"][body], &context, &mut registry);
                    }
                    walk(
                        &mut value["payload"][body],
                        &[&body_schema],
                        &body_schema,
                        "",
                        &context,
                        &mut registry,
                    );
                }
            }
        } else if let EnvelopePayload::ContestReport(report) = &event.content {
            if report.data.get("tuneArchive").is_some() {
                protect_tune(&mut value["payload"]["data"], &context, &mut registry);
            }
            if report.entry_checkpoint().is_some()
                && let Some(Value::String(text)) =
                    value["payload"]["data"]["tournamentEntryChunk"].get_mut("text")
            {
                registry.field(text, &context);
            }
        } else {
            if kind.ends_with(".setup")
                && !value["payload"]["sourceEventIds"]
                    .as_array()
                    .is_some_and(|ids| !ids.is_empty())
                && let Some(settings_schema) = artifact_schema(&kind)
            {
                walk(
                    &mut value["payload"],
                    &[&settings_schema],
                    &settings_schema,
                    "",
                    &context,
                    &mut registry,
                );
                if let Some(settings) = value["payload"].get_mut("settings") {
                    walk(
                        settings,
                        &[&settings_schema],
                        &settings_schema,
                        "",
                        &context,
                        &mut registry,
                    );
                }
            }
            // The document quotes the committed original input separately.
            let input = matches!(event.content, EnvelopePayload::UserMessage(_))
                .then(|| value["payload"]["text"].take());
            walk(&mut value, &[&schema], &schema, "", &context, &mut registry);
            if let Some(input) = input {
                value["payload"]["text"] = input;
            }
        }
        if let Ok(replacement) = serde_json::from_value(value) {
            *event = replacement;
        }
    }
    for (event_id, artifact) in &mut protected.artifacts {
        if !snapshot.events.iter().any(|event| {
            event.base.id == *event_id && super::contest_id(&event.content) == Some(id)
        }) {
            continue;
        }
        match artifact {
            super::PublicArtifact::Tournament {
                entries, rankings, ..
            } => {
                for (member, body) in entries {
                    registry.field(body, &format!("Tournament answer by {member}"));
                }
                for ranking in rankings {
                    registry.field(
                        &mut ranking.critique,
                        &format!("Tournament critique for {}", ranking.nick),
                    );
                }
            }
            super::PublicArtifact::Grill { plans, questions } => {
                for plan in plans {
                    registry.field(
                        &mut plan.content,
                        &format!("Grill plan version {} by {}", plan.version, plan.author),
                    );
                }
                for question in questions {
                    for (label, text) in [
                        ("Question", &mut question.question),
                        ("Answer", &mut question.answer),
                        ("Plan changes", &mut question.plan_changes),
                    ] {
                        registry.field(text, &format!("Grill {label}, round {}", question.round));
                    }
                }
            }
        }
    }
    (protected, registry.sources)
}
fn protect_prd_logs(body: &mut Value, context: &str, registry: &mut Registry) {
    let schema = validation::schema::<squad_protocol::bass_ackwards_prd::BassAckwardsPrdReport>();
    walk(body, &[&schema], &schema, "", context, registry);
    let notes_schema = serde_json::json!({"type":"array","items":{"type":"object","properties":{"text":{"type":"string"},"note":{"type":"string"}}}});
    walk(
        &mut body["humanNotes"],
        &[&notes_schema],
        &notes_schema,
        "",
        context,
        registry,
    );

    let decision_schema =
        validation::schema::<Vec<squad_protocol::bass_ackwards_prd::BassAckwardsPrdDecision>>();
    if let Some(stages) = body["decisions"].as_array_mut() {
        for stage in stages {
            walk(
                &mut stage["decisions"],
                &[&decision_schema],
                &decision_schema,
                "",
                context,
                registry,
            );
        }
    }

    for (key, schema) in [
        (
            "reviewLog",
            serde_json::json!({"type":"object","properties":{"quote":{"type":"string"},"comment":{"type":"string"},"proposed":{"type":["string","null"]},"build":{"type":["string","null"]}}}),
        ),
        (
            "mustHaveLog",
            validation::schema::<squad_protocol::bass_ackwards_prd::BassAckwardsPrdAddition>(),
        ),
    ] {
        if let Some(log) = body[key].as_array_mut() {
            for entry in log {
                walk(
                    &mut entry["entry"],
                    &[&schema],
                    &schema,
                    "",
                    context,
                    registry,
                );
            }
        }
    }
}
fn protect_tune(data: &mut Value, context: &str, registry: &mut Registry) {
    for (key, schema) in [
        (
            "setup",
            validation::schema::<squad_protocol::tune::TuneSetup>(),
        ),
        (
            "proposals",
            validation::schema::<BTreeMap<MemberNick, squad_protocol::tune::TuneCaseProposal>>(),
        ),
        (
            "suite",
            validation::schema::<squad_protocol::tune::TuneSuite>(),
        ),
        (
            "sheets",
            serde_json::json!({"type":"array","items":{"type":"object","properties":{"sheet":validation::schema::<squad_protocol::tune::TuneScoreSheet>()}}}),
        ),
        (
            "candidates",
            validation::schema::<Vec<squad_protocol::tune::TuneCandidate>>(),
        ),
        (
            "report",
            validation::schema::<squad_protocol::tune::TuneReport>(),
        ),
        (
            "digests",
            validation::schema::<Vec<squad_protocol::tune::TuneDigest>>(),
        ),
    ] {
        if let Some(value) = data["tuneArchive"].get_mut(key) {
            walk(value, &[&schema], &schema, "", context, registry);
        }
    }
    let sheet_schema = validation::schema::<squad_protocol::tune::TuneScoreSheet>();
    if let Some(sheets) = data["tuneArchive"]["sheets"].as_array_mut() {
        for sheet in sheets {
            walk(
                &mut sheet["sheet"],
                &[&sheet_schema],
                &sheet_schema,
                "",
                context,
                registry,
            );
        }
    }
    let schema = validation::schema::<Vec<squad_protocol::tune::TuneExecution>>();
    if let Some(value) = data.get_mut("executions") {
        walk(value, &[&schema], &schema, "", context, registry);
    }
}

fn artifact_schema(kind: &str) -> Option<Value> {
    match kind {
        "tune.setup" => Some(validation::schema::<squad_protocol::tune::TuneSetup>()),
        "trace.setup" => Some(validation::schema::<squad_protocol::trace::TraceSetup>()),
        "crosscheck.normalize.normalize_inventory" => Some(validation::schema::<
            squad_protocol::crosscheck::CrosscheckNormalization,
        >()),
        "census.setup" => Some(validation::schema::<CensusSetup>()),
        "crosscheck.setup" => Some(validation::schema::<crosscheck::CrosscheckSetup>()),
        "survey.setup" => Some(validation::schema::<survey::SurveySetup>()),
        "probe.setup" => Some(validation::schema::<probe::ProbeSetup>()),
        "forge.setup" => Some(validation::schema::<forge::ForgeSetup>()),
        "decide.setup" => Some(validation::schema::<decide::DecideSetup>()),
        "negotiate.setup" => Some(validation::schema::<negotiate::NegotiateSetup>()),
        "blow_it_up.setup" => Some(validation::schema::<blow_it_up::BlowItUpSetup>()),
        "negative_nancy.setup" => Some(validation::schema::<negative_nancy::NegativeNancySetup>()),
        "readback.setup" => Some(validation::schema::<readback::ReadbackSetup>()),
        "debug.setup" => Some(validation::schema::<debugging::DebuggingSetup>()),
        "rank.setup" => Some(validation::schema::<rank::RankSetup>()),
        "census.hunt" => Some(validation::schema::<CensusHuntOutput>()),
        "census.merge" => Some(validation::schema::<CensusMergeOutput>()),
        "census.rate" => Some(validation::schema::<CensusRatingOutput>()),
        "census.final" => Some(validation::schema::<CensusFinalOutput>()),
        "crosscheck.cell" => Some(validation::schema::<CrosscheckReviewResponse>()),
        "crosscheck.audit" => Some(validation::schema::<CrosscheckAuditResponse>()),
        "crosscheck.rule" => Some(validation::schema::<CrosscheckRuling>()),
        "crosscheck.inventory" | "crosscheck.inventory.inventory" => Some(validation::schema::<
            squad_protocol::CrosscheckInventoryResponse,
        >()),
        "trace.quote_checks" => {
            let child = validation::schema::<Vec<squad_protocol::trace::TraceQuoteCheck>>();
            Some(
                serde_json::json!({"$defs":child["$defs"],"type":"object","properties":{"checks":child}}),
            )
        }
        "debug.hypothesize" => Some(validation::schema::<
            squad_protocol::debugging::DebuggingHypotheses,
        >()),
        "debug.merge" => Some(validation::schema::<
            squad_protocol::debugging::DebuggingDifferential,
        >()),
        "debug.test" => Some(validation::schema::<
            squad_protocol::debugging::DebuggingTestProposal,
        >()),
        "debug.select" => Some(validation::schema::<
            squad_protocol::debugging::DebuggingSelection,
        >()),
        "debug.result" => Some(validation::schema::<
            squad_protocol::debugging::DebuggingResult,
        >()),
        "debug.elimination" => Some(validation::schema::<
            squad_protocol::debugging::DebuggingElimination,
        >()),
        "debug.report" => Some(validation::schema::<
            squad_protocol::debugging::DebuggingReport,
        >()),
        "negative_nancy.attack" => Some(validation::schema::<
            squad_protocol::negative_nancy::NegativeNancyAttack,
        >()),
        "negative_nancy.revision" => Some(validation::schema::<
            squad_protocol::negative_nancy::NegativeNancyRevision,
        >()),
        "negative_nancy.report" => Some(validation::schema::<
            squad_protocol::negative_nancy::NegativeNancyReport,
        >()),
        "forecast.setup" => Some(validation::schema::<squad_protocol::forecast::ForecastSetup>()),
        "forecast.frame" => Some(validation::schema::<squad_protocol::forecast::ForecastFrame>()),
        "forecast.estimate" => Some(validation::schema::<
            squad_protocol::forecast::ForecastEstimate,
        >()),
        "forecast.revise" => Some(validation::schema::<
            squad_protocol::forecast::ForecastRevision,
        >()),
        "forecast.cruxes" => Some(validation::schema::<squad_protocol::forecast::ForecastCruxes>()),
        "forecast.bundle" => Some(validation::schema::<squad_protocol::forecast::ForecastBundle>()),
        "forecast.aggregate" => Some(validation::schema::<
            squad_protocol::forecast::ForecastAggregate,
        >()),
        "forecast.report" => Some(validation::schema::<squad_protocol::forecast::ForecastReport>()),
        "forge.draft" => Some(validation::schema::<squad_protocol::forge::ForgeDraft>()),
        "forge.rank" => Some(validation::schema::<squad_protocol::forge::ForgeBallot>()),
        "forge.fuse" => Some(validation::schema::<squad_protocol::forge::ForgeFusion>()),
        "forge.judge" => Some(validation::schema::<squad_protocol::forge::ForgeVerdict>()),
        "forge.labels" => Some(validation::schema::<squad_protocol::forge::ForgeLabelMap>()),
        "forge.tally" => Some(validation::schema::<squad_protocol::forge::ForgeTally>()),
        "forge.report" => Some(validation::schema::<squad_protocol::forge::ForgeReport>()),
        "trace.extract" => Some(validation::schema::<squad_protocol::trace::TraceExtraction>()),
        "trace.merge" => Some(validation::schema::<squad_protocol::trace::TraceClaims>()),
        "trace.verify" => Some(validation::schema::<squad_protocol::trace::TraceVerification>()),
        "trace.assemble" => Some(validation::schema::<squad_protocol::trace::TraceBrief>()),
        "trace.ledger" => Some(validation::schema::<squad_protocol::trace::TraceLedger>()),
        "trace.report" => Some(validation::schema::<squad_protocol::trace::TraceReport>()),
        "bass_ackwards_prd.done" => Some(validation::schema::<
            squad_protocol::bass_ackwards_prd::BassAckwardsPrdDoneList,
        >()),
        "bass_ackwards_prd.freeze" => Some(validation::schema::<
            squad_protocol::bass_ackwards_prd::BassAckwardsPrdGrouping,
        >()),
        "bass_ackwards_prd.tree" => Some(validation::schema::<
            squad_protocol::bass_ackwards_prd::BassAckwardsPrdTree,
        >()),
        "bass_ackwards_prd.merge" => Some(validation::schema::<
            squad_protocol::bass_ackwards_prd::BassAckwardsPrdDocument,
        >()),
        "bass_ackwards_prd.version" => Some(validation::schema::<
            squad_protocol::bass_ackwards_prd::BassAckwardsPrdDocument,
        >()),
        "bass_ackwards_prd.review" => Some(validation::schema::<
            squad_protocol::bass_ackwards_prd::BassAckwardsPrdReview,
        >()),
        "bass_ackwards_prd.must_have" => Some(validation::schema::<
            squad_protocol::bass_ackwards_prd::BassAckwardsPrdMustHaves,
        >()),
        "bass_ackwards_prd.revise" => Some(validation::schema::<
            squad_protocol::bass_ackwards_prd::BassAckwardsPrdPatchDecisions,
        >()),
        "bass_ackwards_prd.finalize" => Some(validation::schema::<
            squad_protocol::bass_ackwards_prd::BassAckwardsPrdPatchDecisions,
        >()),
        "bass_ackwards_prd.apply" => Some(validation::schema::<
            squad_protocol::bass_ackwards_prd::BassAckwardsPrdPatchApplication,
        >()),
        "bass_ackwards_prd.checks" => Some(validation::schema::<
            squad_protocol::bass_ackwards_prd::BassAckwardsPrdChecks,
        >()),
        "bass_ackwards_prd.saved" => Some(validation::schema::<
            squad_protocol::bass_ackwards_prd::BassAckwardsPrdSaved,
        >()),
        "bass_ackwards_prd.report" => Some(validation::schema::<
            squad_protocol::bass_ackwards_prd::BassAckwardsPrdReport,
        >()),
        "bass_ackwards_prd.definition" => Some(validation::schema::<
            squad_protocol::bass_ackwards_prd::BassAckwardsPrdDone,
        >()),
        "bass_ackwards_prd.setup" => Some(validation::schema::<
            squad_protocol::bass_ackwards_prd::BassAckwardsPrdSetup,
        >()),
        "rank.compare" => Some(validation::schema::<squad_protocol::rank::RankBatch>()),
        "rank.explain" => Some(validation::schema::<squad_protocol::rank::RankExplanation>()),
        "rank.tally" => Some(validation::schema::<squad_protocol::rank::RankTally>()),
        "rank.report" => Some(validation::schema::<squad_protocol::rank::RankReport>()),
        "blow_it_up.attack" => Some(validation::schema::<
            squad_protocol::blow_it_up::BlowItUpAttack,
        >()),
        "blow_it_up.challenge" => Some(validation::schema::<
            squad_protocol::blow_it_up::BlowItUpChallenge,
        >()),
        "blow_it_up.rule" => Some(validation::schema::<
            squad_protocol::blow_it_up::BlowItUpRuling,
        >()),
        "blow_it_up.report" => Some(validation::schema::<
            squad_protocol::blow_it_up::BlowItUpReport,
        >()),
        "blow_it_up.pool" => Some(validation::schema::<squad_protocol::blow_it_up::BlowItUpPool>()),
        "blow_it_up.tally" => Some(validation::schema::<
            squad_protocol::blow_it_up::BlowItUpTally,
        >()),
        "blow_it_up.case" => Some(validation::schema::<
            squad_protocol::blow_it_up::BlowItUpCaseMaterial,
        >()),
        "negotiate.map" => Some(validation::schema::<squad_protocol::negotiate::NegotiateMap>()),
        "negotiate.brief" => Some(validation::schema::<
            squad_protocol::negotiate::NegotiateBrief,
        >()),
        "negotiate.package" => Some(validation::schema::<
            squad_protocol::negotiate::NegotiatePackage,
        >()),
        "negotiate.move" => Some(validation::schema::<squad_protocol::negotiate::NegotiateMove>()),
        "negotiate.counter" => Some(validation::schema::<
            squad_protocol::negotiate::NegotiateCounter,
        >()),
        "negotiate.playbook" => Some(validation::schema::<
            squad_protocol::negotiate::NegotiatePlaybook,
        >()),
        "negotiate.turn" => Some(validation::schema::<squad_protocol::negotiate::NegotiateTurn>()),
        "negotiate.roles" => Some(validation::schema::<
            squad_protocol::negotiate::NegotiateSetup,
        >()),
        "negotiate.report" => Some(validation::schema::<
            squad_protocol::negotiate::NegotiateReport,
        >()),
        "readback.interpret" => Some(validation::schema::<
            squad_protocol::readback::ReadbackInterpretation,
        >()),
        "readback.diff" => Some(validation::schema::<squad_protocol::readback::ReadbackLedger>()),
        "readback.rewrite" => Some(validation::schema::<
            squad_protocol::readback::ReadbackRewrite,
        >()),
        "readback.report" => Some(validation::schema::<squad_protocol::readback::ReadbackReport>()),
        "tune.cases" => Some(validation::schema::<squad_protocol::tune::TuneCaseProposal>()),
        "tune.freeze" => Some(validation::schema::<squad_protocol::tune::TuneFreeze>()),
        "tune.mutate" => Some(validation::schema::<squad_protocol::tune::TuneMutation>()),
        "tune.score" => Some(validation::schema::<squad_protocol::tune::TuneScoreSheet>()),
        "tune.execute" => Some(validation::schema::<squad_protocol::tune::TuneExecution>()),
        "tune.suite" => Some(validation::schema::<squad_protocol::tune::TuneSuite>()),
        "tune.candidate" => Some(validation::schema::<squad_protocol::tune::TuneCandidate>()),
        "tune.digest" => Some(validation::schema::<squad_protocol::tune::TuneDigest>()),
        "tune.generation" => Some(validation::schema::<squad_protocol::tune::TuneGeneration>()),
        "tune.holdout" => Some(validation::schema::<squad_protocol::tune::TuneHoldout>()),
        "tune.report" => Some(validation::schema::<squad_protocol::tune::TuneReport>()),
        "decide.options" => Some(validation::schema::<
            squad_protocol::decide::DecideOptionProposal,
        >()),
        "decide.shortlist" => Some(validation::schema::<squad_protocol::decide::DecideShortlist>()),
        "decide.criteria" => Some(validation::schema::<squad_protocol::decide::DecideCriteria>()),
        "decide.freeze" => Some(validation::schema::<squad_protocol::decide::DecideFreeze>()),
        "decide.score" => Some(validation::schema::<squad_protocol::decide::DecideScores>()),
        "decide.explain" => Some(validation::schema::<
            squad_protocol::decide::DecideExplanation,
        >()),
        "decide.matrix" => Some(validation::schema::<squad_protocol::decide::DecideMatrix>()),
        "decide.rubric" => Some(validation::schema::<squad_protocol::decide::DecideRubric>()),
        "decide.report" => Some(validation::schema::<squad_protocol::decide::DecideReport>()),
        _ => None,
    }
}

// Explicit machine archives remain valid JSON. Their string leaves are data,
// not inline Markdown, and only registered slots may be filled.
fn archive_replacements(
    markdown: &str,
    sources: &[Source],
) -> Vec<(std::ops::Range<usize>, String)> {
    fn leaves(value: &mut Value, sources: &[Source]) {
        match value {
            Value::String(text) => {
                if let Some(source) = sources.iter().find(|source| source.token == *text) {
                    *text = super::readable::visible_controls(&source.text);
                }
            }
            Value::Array(values) => values.iter_mut().for_each(|value| leaves(value, sources)),
            Value::Object(values) => values.values_mut().for_each(|value| leaves(value, sources)),
            _ => {}
        }
    }
    let mut archives = Vec::new();
    let mut archive = None;
    let mut contents = String::new();
    for (event, range) in pulldown_cmark::Parser::new(markdown).into_offset_iter() {
        match event {
            pulldown_cmark::Event::Start(pulldown_cmark::Tag::CodeBlock(
                pulldown_cmark::CodeBlockKind::Fenced(language),
            )) if language.as_ref() == "json" => {
                archive = Some(range);
                contents.clear();
            }
            pulldown_cmark::Event::Text(text) if archive.is_some() => contents.push_str(&text),
            pulldown_cmark::Event::End(pulldown_cmark::TagEnd::CodeBlock) => {
                if let Some(range) = archive.take()
                    && let Ok(mut value) = serde_json::from_str::<Value>(&contents)
                {
                    leaves(&mut value, sources);
                    archives.push((
                        range,
                        format!(
                            "```json\n{}\n```\n",
                            serde_json::to_string_pretty(&value).expect("JSON value serialization")
                        ),
                    ));
                }
            }
            _ => {}
        }
    }
    archives
}

/// Fill registered writer slots only after all structural transformations.
pub fn restore(markdown: &str, sources: &[Source]) -> String {
    restore_with(markdown, sources, false)
}

/// Like `restore`, but long source text appears in the body as readable prose
/// (never code-quoted, never numbered as an excerpt). Used for the PRD body.
pub fn restore_readable(markdown: &str, sources: &[Source]) -> String {
    restore_with(markdown, sources, true)
}

fn restore_with(markdown: &str, sources: &[Source], readable: bool) -> String {
    use pulldown_cmark::{Event, Options, Parser, Tag};
    let archives = archive_replacements(markdown, sources);
    let cells = Parser::new_ext(markdown, Options::ENABLE_TABLES)
        .into_offset_iter()
        .filter_map(|(event, range)| matches!(event, Event::Start(Tag::TableCell)).then_some(range))
        .collect::<Vec<_>>();
    let mut replacements = Vec::new();
    let mut missing = String::new();
    for (index, source) in sources.iter().enumerate() {
        let visible = super::readable::visible_controls(&source.text);
        // JSON string spelling preserves newlines and fence bytes even inside a
        // pre-existing source fence or table cell. Backticks cannot close it.
        let encoded = serde_json::to_string(&visible)
            .unwrap_or_default()
            .replace('`', "\\u0060");
        let replacement = format!("`{encoded}`");
        let table_replacement = replacement.replace('|', "\\|");
        if markdown.contains(&source.token) {
            let short = !source.text.contains('\n') && source.text.chars().count() <= 100;
            let mut excerpt_shown = false;
            for (start, token) in markdown.match_indices(&source.token) {
                if archives.iter().any(|(range, _)| range.contains(&start)) {
                    continue;
                }
                let line_start = markdown[..start].rfind('\n').map_or(0, |last| last + 1);
                let replacement = if cells.iter().any(|cell| cell.contains(&start)) {
                    &table_replacement
                } else {
                    &replacement
                };
                let replacement = if readable {
                    // Readable prose: the first mention carries the whole text, later
                    // mentions of a long text carry its opening sentence.
                    if !short && excerpt_shown {
                        super::readable::prose_reference(&source.text)
                    } else {
                        excerpt_shown = true;
                        super::readable::prose(&source.text)
                    }
                } else if short || markdown[line_start..start].starts_with("# ") {
                    replacement.clone()
                } else if excerpt_shown {
                    format!("Source excerpt {}", index + 1)
                } else {
                    excerpt_shown = true;
                    format!("Source excerpt {}: {replacement}", index + 1)
                };
                replacements.push((start..start + token.len(), replacement));
            }
        } else {
            let _ = writeln!(
                missing,
                "### Source excerpt {}\n\n{}\n",
                index + 1,
                source.contexts.join("; ")
            );
            super::readable::verbatim(&mut missing, &source.text);
        }
    }
    let mut out = markdown.to_owned();
    replacements.extend(archives);
    replacements.sort_unstable_by_key(|(range, _)| range.start);
    for (range, replacement) in replacements.into_iter().rev() {
        out.replace_range(range, &replacement);
    }
    if !missing.is_empty() {
        let evidence = format!("## Additional accepted evidence\n\n{missing}\n");
        let mut heading = None;
        let mut insertion = None;
        for (event, range) in pulldown_cmark::Parser::new(&out).into_offset_iter() {
            match event {
                pulldown_cmark::Event::Start(pulldown_cmark::Tag::Heading {
                    level: pulldown_cmark::HeadingLevel::H2,
                    ..
                }) => heading = Some(range.start),
                pulldown_cmark::Event::Text(text)
                    if heading.is_some() && text.as_ref() == "Run details" =>
                {
                    insertion = heading
                }
                pulldown_cmark::Event::End(pulldown_cmark::TagEnd::Heading(_)) => heading = None,
                _ => {}
            }
        }
        if let Some(at) = insertion {
            out.insert_str(at, &format!("\n{evidence}"));
        } else {
            out.push_str(&evidence);
        }
    }
    super::readable::visible_controls(&out)
}

pub(crate) fn protect_typed<T: serde::Serialize + serde::de::DeserializeOwned>(
    value: &T,
    schema: Value,
    context: &str,
) -> Result<(T, Vec<Source>), super::ExportError> {
    let mut value = serde_json::to_value(value).map_err(|_| super::ExportError::InvalidSnapshot)?;
    let mut registry = Registry::default();
    registry.reserve_authored_tokens(&value.to_string());
    walk(&mut value, &[&schema], &schema, "", context, &mut registry);
    let protected =
        serde_json::from_value(value).map_err(|_| super::ExportError::InvalidSnapshot)?;
    Ok((protected, registry.sources))
}

pub(crate) fn protect_prd_report(
    report: &squad_protocol::bass_ackwards_prd::BassAckwardsPrdReport,
) -> Result<
    (
        squad_protocol::bass_ackwards_prd::BassAckwardsPrdReport,
        Vec<Source>,
    ),
    super::ExportError,
> {
    let mut value =
        serde_json::to_value(report).map_err(|_| super::ExportError::InvalidSnapshot)?;
    let mut registry = Registry::default();
    registry.reserve_authored_tokens(&value.to_string());
    protect_prd_logs(
        &mut value,
        "Accepted PRD reviews and final requirements",
        &mut registry,
    );
    Ok((
        serde_json::from_value(value).map_err(|_| super::ExportError::InvalidSnapshot)?,
        registry.sources,
    ))
}

#[cfg(test)]
mod tests {
    #[test]
    fn narrative_schema_selects_the_typed_event_branch() {
        let schema = squad_protocol::validation::schema::<squad_protocol::EnvelopePayload>();
        let value = serde_json::json!({"kind":"grill.plan","payload":{"contestId":"ignored","text":"literal"}});
        let mut registry = super::Registry::default();
        let mut value = value;
        super::walk(
            &mut value,
            &[&schema],
            &schema,
            "",
            "Grill plan",
            &mut registry,
        );
        assert_eq!(registry.sources.len(), 1);
        assert_eq!(registry.sources[0].text, "literal");
        assert_eq!(value["payload"]["text"], registry.sources[0].token);
    }
}

#[cfg(test)]
mod restoration_tests {
    #[test]
    fn registered_pipe_stays_in_one_gfm_cell() {
        use pulldown_cmark::{Event, Options, Parser};
        let source = super::Source {
            token: "element-slot".into(),
            text: "A|B".into(),
            contexts: vec!["Accepted Forge provenance".into()],
        };
        let saved = super::restore(
            "| Element | Draft | Author |\n|---|---|---|\n| element-slot | Original | Alice |\n",
            &[source],
        );
        let cells = Parser::new_ext(&saved, Options::ENABLE_TABLES)
            .filter_map(|event| match event {
                Event::Text(text) | Event::Code(text) => Some(text.into_string()),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(
            cells,
            ["Element", "Draft", "Author", "\"A|B\"", "Original", "Alice"]
        );
    }

    #[test]
    fn identical_unowned_quote_does_not_hide_attributed_evidence() {
        let source = super::Source {
            token: "absent-slot".into(),
            text: "Same words".into(),
            contexts: vec!["Accepted answer by Alice".into()],
        };
        let saved = super::restore(
            "## Bob's answer\n\n````markdown\nSame words\n````\n",
            &[source],
        );
        assert!(saved.contains("Accepted answer by Alice"), "{saved}");
        assert_eq!(saved.matches("Same words").count(), 2, "{saved}");
    }

    #[test]
    fn registry_does_not_claim_a_token_spelled_by_an_author() {
        let context = "Accepted answer";
        let original = "source";
        let mut registry = super::Registry::default();
        let authored = registry.allocate_token(context, original);
        registry.reserve_authored_tokens(&authored);
        registry.field(&mut original.to_owned(), context);
        registry.field(&mut authored.clone(), context);
        assert_eq!(registry.sources.len(), 2);
        assert_ne!(registry.sources[0].token, authored);
        assert_eq!(registry.sources[1].text, authored);
    }

    #[test]
    fn restored_text_is_never_interpreted_as_another_slot() {
        let sources = [
            super::Source {
                token: "first-slot".into(),
                text: "second-slot".into(),
                contexts: vec!["First accepted answer".into()],
            },
            super::Source {
                token: "second-slot".into(),
                text: "literal second answer".into(),
                contexts: vec!["Second accepted answer".into()],
            },
        ];
        let saved = super::restore(
            "# Result\n\nfirst-slot\n\n```json\n[\"first-slot\"]\n```\n\nsecond-slot\n",
            &sources,
        );
        assert!(saved.contains("`\"second-slot\"`"), "{saved}");
        assert!(saved.contains("\n  \"second-slot\"\n"), "{saved}");
        assert!(saved.contains("`\"literal second answer\"`"), "{saved}");
    }

    #[test]
    fn generated_label_does_not_substitute_for_attributed_source() {
        let source = super::Source {
            token: "unused source slot".into(),
            text: "Run details".into(),
            contexts: vec!["Accepted member evidence".into()],
        };
        let saved = super::restore("# Result\n\n## Run details\n\nCharge: none.\n", &[source]);
        assert!(saved.contains("Accepted member evidence"), "{saved}");
        assert!(saved.contains("````markdown\nRun details\n````"), "{saved}");
    }
}

#[cfg(test)]
mod readable_prd_tests {
    fn src(token: &str, text: &str) -> super::Source {
        super::Source {
            token: token.into(),
            text: text.into(),
            contexts: vec!["Accepted PRD document".into()],
        }
    }

    #[test]
    fn prd_body_has_clean_title_and_no_source_excerpt_fragments() {
        let long = "Seller confirms delivery with TEE attestation and output-hash verification, then the contract releases the escrowed SHOE to the seller; a mismatch reverts and the buyer keeps the funds until the dispute window closes.";
        let saved = super::restore_readable(
            "# title-slot\n\n## Requirements\n- req-slot\n\n## Definition of done\n- Done item 1 — req-slot\n\n### Milestone 1 — ms-slot\n",
            &[
                src("title-slot", "Shoemoney Marketplace Backward PRD"),
                src("req-slot", long),
                src("ms-slot", "Testnet core"),
            ],
        );
        assert!(
            saved.starts_with("# Shoemoney Marketplace Backward PRD\n"),
            "{saved}"
        );
        assert!(!saved.contains("Source excerpt"), "{saved}");
        assert!(!saved.contains('`'), "{saved}");
        assert!(
            saved.contains(&format!("- {long}\n")),
            "full text appears once in the body"
        );
        assert!(saved.contains("Done item 1 — Seller confirms delivery"));
        assert!(saved.contains("### Milestone 1 — Testnet core"));
    }

    #[test]
    fn readable_prose_cannot_start_structure() {
        let saved = super::restore_readable(
            "x slot-a\n",
            &[src("slot-a", "## Heading\n```\n[l](http://e) <b>|")],
        );
        assert!(
            !saved.contains("```") && !saved.contains("<b>") && !saved.contains("[l]"),
            "{saved}"
        );
        assert_eq!(saved.lines().count(), 1, "{saved}");
    }
}
