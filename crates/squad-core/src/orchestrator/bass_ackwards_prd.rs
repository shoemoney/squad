#![cfg_attr(not(test), deny(clippy::expect_used, clippy::indexing_slicing))]
//! Backward planning: deterministic freeze, lens deal and dependency arithmetic.
use squad_protocol::bass_ackwards_prd::identity;
use squad_protocol::bass_ackwards_prd::*;
use squad_protocol::*;
use std::collections::{BTreeMap, BTreeSet};
#[path = "prd_editorial.rs"]
mod editorial;
pub use editorial::{editorial_findings, reconciled_view, review_findings, state_findings};
pub fn prepare(_parsed: &ParsedInput) -> Result<(), crate::prompts::PromptError> {
    Ok(())
}
pub fn calls(m: u32, human: bool) -> (u32, u32) {
    let (m, h) = (u128::from(m), u128::from(human));
    super::bounded_calls(4 * m + 4 + h, 8 * m + 12 + 3 * h)
}
#[allow(clippy::indexing_slicing)] // These are read-only serde_json::Value properties; missing/wrong shapes return null.
pub fn freeze(
    grouping: &BassAckwardsPrdGrouping,
    items: &serde_json::Value,
) -> squad_store::Result<BassAckwardsPrdDone> {
    let items = items
        .as_array()
        .ok_or_else(squad_store::bass_ackwards_prd::invalid)?;
    let mut qualified = vec![];
    let mut single_source = vec![];
    for (i, g) in grouping.groups.iter().enumerate() {
        let sources = items
            .iter()
            .filter(|x| g.source_refs.iter().any(|r| x["ref"] == *r))
            .collect::<Vec<_>>();
        let support = sources
            .iter()
            .filter_map(|x| x["label"].as_str())
            .collect::<BTreeSet<_>>()
            .len();
        if support >= 2 {
            qualified.push((
                i,
                support,
                g.clone(),
                sources
                    .iter()
                    .find(|x| x["test"] == g.text)
                    .map(|x| x["verifiedBy"].as_str().unwrap_or("").to_owned())
                    .unwrap_or_default(),
            ));
        } else {
            single_source.push(g.clone());
        }
    }
    qualified.sort_by_key(|(i, s, _, _)| (std::cmp::Reverse(*s), *i));
    qualified.truncate(12);
    // Lack of consensus must not discard the judge's usable merged criteria.
    // Preserve actual support; exports explicitly distinguish these assumptions.
    if qualified.len() < 2 {
        for (i, g) in grouping.groups.iter().enumerate() {
            if qualified.iter().any(|(index, _, _, _)| *index == i) {
                continue;
            }
            let sources = items
                .iter()
                .filter(|x| g.source_refs.iter().any(|r| x["ref"] == *r))
                .collect::<Vec<_>>();
            let support = sources
                .iter()
                .filter_map(|x| x["label"].as_str())
                .collect::<BTreeSet<_>>()
                .len();
            let verified_by = sources
                .first()
                .and_then(|x| x["verifiedBy"].as_str())
                .unwrap_or("")
                .to_owned();
            qualified.push((i, support, g.clone(), verified_by));
            if qualified.len() == 12 {
                break;
            }
        }
    }
    Ok(BassAckwardsPrdDone {
        items: qualified
            .into_iter()
            .enumerate()
            .map(
                |(i, (_, support, g, verified_by))| BassAckwardsPrdDoneEntry {
                    id: format!("D{}", i + 1),
                    test: g.text,
                    verified_by,
                    support,
                    source_refs: g.source_refs,
                },
            )
            .collect(),
        single_source,
    })
}
// A generic shared noun is not authority to make a planner's extra feature
// mandatory. Require the candidate's discriminating words in one requested
// clause and preserve its negation. Uncertain matches remain single-source;
// this lexical link does not establish semantic completeness or verification.
fn requested_capability(request: &str, candidate: &str) -> bool {
    let significant = terms(candidate)
        .into_iter()
        .filter(|word| {
            !matches!(
                word.as_str(),
                "a" | "an"
                    | "the"
                    | "user"
                    | "users"
                    | "can"
                    | "must"
                    | "should"
                    | "may"
                    | "will"
                    | "be"
                    | "is"
                    | "are"
                    | "and"
                    | "or"
                    | "to"
                    | "of"
                    | "for"
                    | "with"
                    | "when"
                    | "that"
                    | "it"
                    | "its"
                    | "in"
                    | "on"
                    | "as"
                    | "by"
                    | "do"
                    | "does"
                    | "test"
            )
        })
        .collect::<BTreeSet<_>>();
    if significant.len() < 2 {
        return false;
    }
    let negated = |text: &str| {
        let normalized = text.to_lowercase().replace('\u{2019}', "'");
        let words = terms(&normalized);
        [
            "no", "not", "never", "cannot", "without", "neither", "nor", "non", "prevent",
            "prohibit", "disallow", "forbid", "avoid", "exclude", "deny",
        ]
        .iter()
        .any(|word| words.contains(*word))
            || ["can't", "mustn't", "don't", "doesn't", "won't", "isn't"]
                .iter()
                .any(|word| normalized.contains(word))
    };
    request.split(['\n', '.', ';']).any(|clause| {
        negated(clause) == negated(candidate) && significant.is_subset(&terms(clause))
    })
}

/// A requested capability does not become optional merely because only one
/// planner supplied its acceptance test. Preserve its recorded support honestly.
#[allow(clippy::indexing_slicing)] // Read-only JSON properties; absent fields are null.
pub fn freeze_for_request(
    grouping: &BassAckwardsPrdGrouping,
    items: &serde_json::Value,
    material: &str,
) -> squad_store::Result<BassAckwardsPrdDone> {
    let mut done = freeze(grouping, items)?;
    let requested = original_request(material);
    let sources = items
        .as_array()
        .ok_or_else(squad_store::bass_ackwards_prd::invalid)?;
    let candidates = done.single_source.clone();
    for group in candidates {
        if done.items.len() >= MAX_FROZEN_DONE {
            break;
        }
        if !requested_capability(requested, &group.text) {
            continue;
        }
        if done.items.iter().any(|i| i.test == group.text) {
            continue;
        }
        let matches = sources
            .iter()
            .filter(|v| group.source_refs.iter().any(|r| v["ref"] == *r))
            .collect::<Vec<_>>();
        done.items.push(BassAckwardsPrdDoneEntry {
            id: format!("D{}", done.items.len() + 1),
            test: group.text.clone(),
            verified_by: matches
                .first()
                .and_then(|v| v["verifiedBy"].as_str())
                .unwrap_or("")
                .into(),
            support: matches
                .iter()
                .filter_map(|v| v["label"].as_str())
                .collect::<BTreeSet<_>>()
                .len(),
            source_refs: group.source_refs.clone(),
        });
        done.single_source
            .retain(|g| g.source_refs != group.source_refs);
    }
    Ok(done)
}
pub fn lens(rotation: &[MemberNick], nick: &MemberNick) -> squad_store::Result<&'static str> {
    let index = rotation
        .iter()
        .position(|n| n == nick)
        .ok_or_else(squad_store::bass_ackwards_prd::invalid)?;
    Ok(match index % 3 {
        0 => "GAPS",
        1 => "ATTACK",
        _ => "READBACK",
    })
}
pub fn readback(
    rotation: &[MemberNick],
    nick: &MemberNick,
    milestones: usize,
) -> squad_store::Result<usize> {
    let index = rotation
        .iter()
        .position(|n| n == nick)
        .ok_or_else(squad_store::bass_ackwards_prd::invalid)?;
    (index / 3)
        .checked_rem(milestones)
        .ok_or_else(squad_store::bass_ackwards_prd::invalid)
}
pub fn mint_keys(d: &mut BassAckwardsPrdDocument) -> squad_store::Result<()> {
    let mut counter = d
        .order()
        .iter()
        .filter_map(|k| k.strip_prefix('K').and_then(|k| k.parse::<u64>().ok()))
        .max()
        .unwrap_or(0);
    mint_keys_after(d, &mut counter)
}
/// The counter is persisted with every version, including after removals. Keys
/// are stable identities, independent of positional M/P/L display numbers.
pub fn mint_keys_after(
    d: &mut BassAckwardsPrdDocument,
    counter: &mut u64,
) -> squad_store::Result<()> {
    let mut used = d.order().into_iter().collect::<BTreeSet<_>>();
    let mut next_key = || loop {
        *counter = counter
            .checked_add(1)
            .ok_or_else(squad_store::bass_ackwards_prd::invalid)?;
        let key = format!("K{counter}");
        if used.insert(key.clone()) {
            break Ok::<_, squad_store::StoreError>(key);
        }
    };
    let mut refs = BTreeMap::new();
    for m in &mut d.milestones {
        if m.key.is_none() {
            let k = next_key()?;
            refs.insert(m.local_id.clone(), k.clone());
            m.key = Some(k);
        }
        for p in &mut m.phases {
            if p.key.is_none() {
                let k = next_key()?;
                refs.insert(p.local_id.clone(), k.clone());
                p.key = Some(k);
            }
            for l in &mut p.line_items {
                if l.key.is_none() {
                    let k = next_key()?;
                    refs.insert(l.local_id.clone(), k.clone());
                    l.key = Some(k);
                }
            }
        }
    }
    for m in &mut d.milestones {
        for p in &mut m.phases {
            for l in &mut p.line_items {
                for dep in &mut l.depends_on {
                    if let Some(k) = refs.get(dep) {
                        *dep = k.clone();
                    }
                }
            }
        }
    }
    Ok(())
}
pub fn checks(d: &BassAckwardsPrdDocument, done: &BassAckwardsPrdDone) -> BassAckwardsPrdChecks {
    let lines = d.lines();
    let ids = lines
        .iter()
        .map(|l| identity(&l.key, &l.local_id).to_owned())
        .collect::<Vec<_>>();
    let served = lines
        .iter()
        .flat_map(|l| l.serves.iter())
        .collect::<BTreeSet<_>>();
    let uncovered = done
        .items
        .iter()
        .filter(|i| !served.contains(&i.id))
        .map(|i| i.id.clone())
        .collect::<Vec<_>>();
    let dependencies = lines
        .iter()
        .all(|l| l.depends_on.iter().all(|d| ids.contains(d)));
    let mut paths: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for _ in 0..lines.len() {
        for l in &lines {
            let id = identity(&l.key, &l.local_id);
            if paths.contains_key(id) || !l.depends_on.iter().all(|d| paths.contains_key(d)) {
                continue;
            }
            let mut best = vec![];
            for candidate in &ids {
                if l.depends_on.contains(candidate) {
                    let Some(p) = paths.get(candidate) else {
                        continue;
                    };
                    if p.len() > best.len()
                        || (p.len() == best.len() && path_order(p, &ids) < path_order(&best, &ids))
                    {
                        best = p.clone();
                    }
                }
            }
            best.push(id.into());
            paths.insert(id.into(), best);
        }
    }
    let acyclic = paths.len() == lines.len();
    let mut critical = vec![];
    let mut levels: Vec<Vec<String>> = vec![];
    for id in &ids {
        if let Some(p) = paths.get(id) {
            while levels.len() < p.len() {
                levels.push(vec![]);
            }
            if let Some(level) = levels.get_mut(p.len().saturating_sub(1)) {
                level.push(id.clone());
            }
            if p.len() > critical.len()
                || (p.len() == critical.len() && path_order(p, &ids) < path_order(&critical, &ids))
            {
                critical = p.clone();
            }
        }
    }
    BassAckwardsPrdChecks {
        mapped: lines.iter().all(|l| {
            !l.serves.is_empty()
                && l.serves
                    .iter()
                    .all(|id| done.items.iter().any(|d| &d.id == id))
        }),
        covered: uncovered.is_empty(),
        dependencies,
        acyclic,
        uncovered,
        levels,
        critical_path: critical,
    }
}
/// The saved chain carries the original question before the current plan and ledger.
/// Keep this extraction independent of model-selected acceptance-test consensus.
pub fn original_request(material: &str) -> &str {
    material
        .split_once("Original question:\n")
        .map(|(_, tail)| {
            tail.split("\n\nCurrent best version:")
                .next()
                .unwrap_or(tail)
                .split("\n\nNo final plan")
                .next()
                .unwrap_or(tail)
                .trim()
        })
        .unwrap_or(material)
}
fn terms(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(|s| {
            let s = s.to_lowercase();
            match s.as_str() {
                "editing" | "edited" | "edits" => "edit".into(),
                "adding" | "added" | "adds" => "add".into(),
                "completed" | "completion" | "completing" => "complete".into(),
                "exports" | "exporting" | "exported" => "export".into(),
                "restores" | "restoring" | "restored" => "restore".into(),
                "searching" | "searches" => "search".into(),
                "tests" | "testing" => "test".into(),
                "tasks" => "task".into(),
                "backups" => "backup".into(),
                _ => s,
            }
        })
        .collect()
}
/// A conservative lexical check of explicitly requested capabilities. This is
/// evidence of named-term coverage, never a claim of semantic completeness.
pub fn request_gaps(
    d: &BassAckwardsPrdDocument,
    done: &BassAckwardsPrdDone,
    material: &str,
) -> Vec<String> {
    let request = original_request(material);
    // Goal nouns alone are not a machine-checkable acceptance contract. Check
    // explicit must/include clauses, including their subsequent list sentences.
    let lower = request.to_lowercase();
    let start = ["must ", "should ", "include ", "support ", "let users "]
        .iter()
        .filter_map(|marker| lower.find(marker))
        .min();
    let Some(start) = start else {
        return vec![];
    };
    let required = terms(request.get(start..).unwrap_or(request));
    let mut covered = BTreeSet::new();
    for item in &done.items {
        covered.extend(terms(&item.test));
    }
    // Preconditions, risks, questions and appendices cannot stand in for work.
    for line in d.lines() {
        covered.extend(terms(&line.text));
    }
    let mut scaffolding = terms(
        "must should include support let users user work works and the this that with for from they their them can are be it its a an to of on in or as at by not no keep first version small concrete acceptance implementation plan design one person after before into through when then also allow allows able use using make provide ensure",
    );
    // The DoD schema already supplies acceptance tests. Its test strings need
    // not echo the output-format noun “test” to count as acceptance criteria.
    if lower.contains("acceptance test") {
        scaffolding.insert("test".into());
    }
    required
        .difference(&covered)
        .filter(|term| term.len() > 2 && !scaffolding.contains(*term))
        .cloned()
        .collect()
}
/// Derive producer/consumer edges from declared deliverables and preconditions.
/// Exact normalized phrases avoid inventing semantic links between unrelated work.
#[allow(clippy::expect_used)] // Fixed regex literal.
pub fn dependency_findings(d: &BassAckwardsPrdDocument) -> Vec<String> {
    fn edge(
        consumer: &BassAckwardsPrdLineItem,
        producer: &BassAckwardsPrdLineItem,
        artifact: &str,
        location: Option<(&str, &str)>,
        reported: &mut BTreeSet<(String, String)>,
        findings: &mut Vec<String>,
    ) {
        let p = identity(&producer.key, &producer.local_id);
        let c = identity(&consumer.key, &consumer.local_id);
        if p != c
            && !consumer.depends_on.iter().any(|id| id == p)
            && reported.insert((c.to_owned(), p.to_owned()))
        {
            findings.push(if let Some((at, reference)) = location {
                format!("Dependency review required: {at} names {reference}, but {c}.dependsOn lacks {p}. Add {p}, inspect the retained plan, or stop; levels are provisional.")
            } else {
                format!("{c} consumes {artifact} created by {p}; list {p} in dependsOn so the consumer is at a later level.")
            });
        }
    }
    let pattern = regex::Regex::new(
        r"(?i)^(?:create|build|implement|add) (?:the |a |an )?(.+?)(?:[.;]| that | before |$)",
    )
    .expect("constant producer pattern");
    let before = regex::Regex::new(r"(?i)\bbefore (?:the )?task\s*(\d+)\b")
        .expect("constant before pattern");
    let after = regex::Regex::new(
        r"(?i)\b(?:after|requires?|needs?|depends on|blocked by) (?:the )?task\s*(\d+)\b",
    )
    .expect("constant after pattern");
    let consumes = regex::Regex::new(r"(?i)\b(?:consumes|requires?|needs?)\b")
        .expect("constant consumption pattern");
    let normalize = |s: &str| {
        s.split(|c: char| !c.is_alphanumeric())
            .filter(|s| !s.is_empty())
            .map(str::to_lowercase)
            .collect::<Vec<_>>()
            .join(" ")
    };
    let lines = d.lines();
    let mut findings = vec![];
    let mut reported_edges = BTreeSet::new();
    let identifier = r"[\p{L}\p{N}_][\p{L}\p{N}_:-]*(?:\.[\p{L}\p{N}_:-]+)*";
    let list = format!(r"{identifier}(?:(?:`|\]|\s)*(?i:and|,)\s*[`\[]?{identifier})*");
    // Closed declarations only. A mention in free prose is not proof of an edge.
    let references = regex::Regex::new(&format!(r"(?i)^\s*(?:(?P<before>(?:complete|finish|deliver)(?:\s+(?:this\s+)?(?:task|step|section))?\s+before)|(?:after|requires?|needs?|depends\s+on|blocked\s+by))\s+(?:(?:the\s+)?(?P<named>task|key|section)\s+)?[`\[]?(?P<ids>{list})(?:`|\])?\s*\.?\s*$")).expect("constant prerequisite declaration");
    let ready = regex::Regex::new(&format!(r"(?i)^\s*[`\[]?(?P<ids>{list})(?:`|\])?\s+(?:is|are)\s+(?:ready|complete|completed|present|available|done)\s*\.?\s*$")).expect("constant readiness declaration");
    let uncertain = regex::Regex::new(r"(?i)\b(?:not|no|never|without|optional|optionally|may|might|could|unless|if|either|or|except|example|hypothetical)\b|n['’]t\b").expect("constant abstention markers");
    fn tokens(text: &str) -> impl Iterator<Item = &str> {
        text.split(|c: char| !c.is_alphanumeric() && !"_.:-".contains(c))
    }
    let stable_key = |id: &str| {
        id.strip_prefix('K')
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()))
    };
    let mut sections = BTreeSet::new();
    for m in &d.milestones {
        sections.extend([identity(&m.key, &m.local_id), m.local_id.as_str()]);
        for p in &m.phases {
            sections.extend([identity(&p.key, &p.local_id), p.local_id.as_str()]);
            for l in &p.line_items {
                sections.extend([identity(&l.key, &l.local_id), l.local_id.as_str()]);
            }
        }
    }
    for line in &lines {
        for (field, prose) in [
            ("text", line.text.as_str()),
            ("precondition", line.precondition.as_str()),
        ] {
            let at = format!("{}.{field}", identity(&line.key, &line.local_id));
            let refs = prose
                .split([';', '\n'])
                .filter(|clause| !uncertain.is_match(clause))
                .filter_map(|clause| {
                    if let Some(c) = references.captures(clause) {
                        Some((
                            c.name("ids").expect("references").as_str(),
                            c.name("before").is_some(),
                            c.name("named").is_some(),
                        ))
                    } else if field == "precondition" {
                        ready
                            .captures(clause)
                            .and_then(|c| c.name("ids"))
                            .map(|m| (m.as_str(), false, false))
                    } else {
                        None
                    }
                })
                .flat_map(|(ids, before, named)| {
                    tokens(ids)
                        .filter(|t| !t.is_empty() && !t.eq_ignore_ascii_case("and"))
                        .map(move |id| (id, before, named))
                });
            for (reference, before, named) in refs {
                let explicit_alias = named
                    || prose.contains(&format!("`{reference}`"))
                    || prose.contains(&format!("[{reference}]"));
                if !stable_key(reference) && !explicit_alias {
                    continue;
                }
                let targets = lines
                    .iter()
                    .filter(|l| l.key.as_deref() == Some(reference) || l.local_id == reference)
                    .collect::<Vec<_>>();
                // Section presence never implies edges to all tasks in a milestone/phase.
                match targets.as_slice() {
                    [target] => {
                        let (consumer, producer) = if before { (**target, *line) } else { (*line, **target) };
                        edge(consumer, producer, "an explicit prerequisite", Some((&at, reference)), &mut reported_edges, &mut findings);
                    }
                    [] if !sections.contains(reference) && (stable_key(reference) || named && !reference.bytes().all(|c| c.is_ascii_digit())) => findings.push(format!("Dependency review required: {at} names missing key {reference}. Add the referenced section or correct the key; inspect the retained plan or stop.")),
                    [_, _, ..] => findings.push(format!("Dependency review required: {at} names ambiguous key {reference}. Use a unique permanent task key; inspect the retained plan or stop.")),
                    _ => {}
                }
            }
        }
    }
    for line in &lines {
        let prose = format!("{} {}", line.text, line.precondition);
        let normalized = normalize(&prose);
        if [
            "and fixes",
            "all fixes",
            "including fixes",
            "all safety fixes",
        ]
        .iter()
        .any(|phrase| normalized.contains(phrase))
        {
            findings.push(format!("{} makes an aggregate prerequisite claim about fixes without naming their producers. Name the included results and predecessor edges, or narrow the test claim to its actual scope.", identity(&line.key, &line.local_id)));
        }
        if normalized.contains("before affected work")
            || normalized.contains("before any affected work")
        {
            findings.push(format!("{} requires a prerequisite before affected work, but does not name the affected tasks. Name consumers and require explicit predecessor edges; parallel work cannot bypass this gate.",identity(&line.key,&line.local_id)));
        }
        for (pattern, producer_first) in [(&before, true), (&after, false)] {
            for capture in pattern.captures_iter(&prose) {
                let number = capture
                    .get(1)
                    .and_then(|m| m.as_str().parse::<usize>().ok());
                let other = number
                    .and_then(|n| n.checked_sub(1))
                    .and_then(|n| lines.get(n));
                if let Some(other) = other {
                    let (consumer, producer) = if producer_first {
                        (*other, *line)
                    } else {
                        (*line, *other)
                    };
                    edge(
                        consumer,
                        producer,
                        "a prose-declared prerequisite",
                        None,
                        &mut reported_edges,
                        &mut findings,
                    );
                } else {
                    findings.push(format!("{} names an unknown prerequisite task; reconcile prose with the declared tasks.",identity(&line.key,&line.local_id)));
                }
            }
        }
    }
    for producer in &lines {
        let captured = pattern.captures(&producer.text);
        let deliverable = producer
            .text
            .split_once("Creates:")
            .map(|(_, tail)| tail.split([';', '.', '\n']).next().unwrap_or(tail))
            .or_else(|| captured.as_ref().and_then(|c| c.get(1).map(|m| m.as_str())));
        let Some(deliverable) = deliverable else {
            continue;
        };
        for artifact in deliverable.split(" and ").flat_map(|s| s.split(',')) {
            let artifact = normalize(artifact.trim_start_matches("the "));
            if artifact.len() < 4 {
                continue;
            }
            for consumer in &lines {
                let text = if consumes.is_match(&consumer.text) {
                    format!("{} {}", consumer.precondition, consumer.text)
                } else {
                    consumer.precondition.clone()
                };
                if format!(" {} ", normalize(&text)).contains(&format!(" {artifact} ")) {
                    edge(
                        consumer,
                        producer,
                        &artifact,
                        None,
                        &mut reported_edges,
                        &mut findings,
                    );
                }
            }
        }
    }
    findings
}

pub fn checks_for_request(
    d: &BassAckwardsPrdDocument,
    done: &BassAckwardsPrdDone,
    material: &str,
) -> BassAckwardsPrdChecks {
    // Request vocabulary and prose interpretation are advisory only.
    let _ = material;
    checks(d, done)
}
/// Advisory prose review only. These notes never reject output or request repair.
/// Sparse updates are reviewed after expansion; structural validation lives in protocol.
#[allow(clippy::indexing_slicing)] // Read-only JSON properties; absent fields are null.
pub fn quality_findings(
    kind: &WorkKind,
    data: &serde_json::Value,
    output: &serde_json::Value,
) -> Vec<String> {
    let candidate = if *kind == WorkKind::BassAckwardsPrdMerge {
        serde_json::from_value::<BassAckwardsPrdDocument>(output.clone()).ok()
    } else if matches!(
        kind,
        WorkKind::BassAckwardsPrdRevise
            | WorkKind::BassAckwardsPrdFinalize
            | WorkKind::BassAckwardsPrdApply
    ) {
        let prior = serde_json::from_value::<BassAckwardsPrdDocument>(data["document"].clone());
        let edits = serde_json::from_value::<Vec<BassAckwardsPrdEdit>>(output["edits"].clone());
        match (prior, edits) {
            (Ok(prior), Ok(edits)) => apply_edits(&prior, &edits).ok(),
            _ => None,
        }
    } else {
        None
    };
    let Some(candidate) = candidate else {
        return vec![];
    };
    let done = serde_json::from_value::<BassAckwardsPrdDone>(data["done"].clone()).ok();
    prose_notes(
        &candidate,
        done.as_ref(),
        data["endResult"].as_str().unwrap_or(""),
    )
}
fn prose_notes(
    d: &BassAckwardsPrdDocument,
    done: Option<&BassAckwardsPrdDone>,
    material: &str,
) -> Vec<String> {
    let mut notes = dependency_findings(d);
    notes.extend(editorial_findings(d));
    notes.extend(review_findings(d, material));
    notes.extend(state_findings(d, material));
    if let Some(done) = done {
        let gaps = request_gaps(d, done, material);
        if !gaps.is_empty() {
            notes.insert(0, format!("Lexical review: original request words not repeated in requirements/tasks: {}. Check whether synonyms already cover them or requirements need clarification; wording alone does not prove missing work.", gaps.join(", ")));
        }
    }
    notes
}
/// Human-facing heuristic notes, kept separate from declared structure checks.
pub fn advisory_notes(
    d: &BassAckwardsPrdDocument,
    done: &BassAckwardsPrdDone,
    material: &str,
) -> Vec<String> {
    prose_notes(d, Some(done), material)
}

fn path_order(path: &[String], ids: &[String]) -> Vec<usize> {
    path.iter()
        .map(|p| ids.iter().position(|i| i == p).unwrap_or(usize::MAX))
        .collect()
}
pub fn slug(title: &str) -> String {
    let mut s = String::new();
    for c in title.chars() {
        if c.is_ascii_alphanumeric() {
            s.push(c.to_ascii_lowercase());
        } else if !s.ends_with('-') && !s.is_empty() {
            s.push('-');
        }
    }
    s = s.trim_matches('-').chars().take(48).collect();
    if s.is_empty() { "prd".into() } else { s }
}
pub fn blind(value: &mut serde_json::Value, setup: &BassAckwardsPrdSetup) {
    let mut tokens = setup.redaction_tokens.clone();
    tokens.extend(setup.participants.iter().map(ToString::to_string));
    let slugs = tokens
        .iter()
        .filter(|t| t.contains('/'))
        .cloned()
        .collect::<Vec<_>>();
    for slug in slugs {
        tokens.extend(
            slug.split(['/', '-', '_', '.', '~'])
                .filter(|p| p.chars().any(char::is_alphabetic))
                .map(str::to_owned),
        );
    }
    tokens.sort_by_key(|s| std::cmp::Reverse(s.len()));
    // Preserve sequential replacement semantics, but compile once for the tree.
    let patterns = tokens
        .into_iter()
        .filter(|t| !t.trim().is_empty())
        .map(|t| {
            let pattern = format!(r"(?i)\b{}\b", regex::escape(t.trim_start_matches('~')));
            crate::orchestrator::blind::identity_pattern(&pattern)
        })
        .collect::<Vec<_>>();
    blind_with(value, &patterns);
}
fn blind_with(value: &mut serde_json::Value, patterns: &[regex::Regex]) {
    match value {
        serde_json::Value::String(s) => {
            for pattern in patterns {
                *s = pattern.replace_all(s, "[redacted]").into_owned();
            }
        }
        serde_json::Value::Array(a) => {
            for v in a {
                blind_with(v, patterns)
            }
        }
        serde_json::Value::Object(o) => {
            for (k, v) in o {
                if ![
                    "key",
                    "localId",
                    "nodeId",
                    "ref",
                    "sourceRefs",
                    "sourceLabels",
                    "sources",
                    "serves",
                    "dependsOn",
                    "under",
                    "parent",
                    "id",
                    "label",
                    "lens",
                ]
                .contains(&k.as_str())
                {
                    blind_with(v, patterns);
                }
            }
        }
        _ => {}
    }
}
pub fn drive(
    router: &mut crate::router::Router,
) -> squad_store::Result<Vec<squad_store::commit::CommitOutcome>> {
    let ids = router.store.call(|db| {
        let mut q = db.prepare(
            "SELECT contest_id FROM contests WHERE active=1 AND kind='bass_ackwards_prd'",
        )?;
        Ok(q.query_map([], |r| r.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?)
    })?;
    let mut outcomes = vec![];
    for raw in ids {
        let contest = raw
            .parse()
            .map_err(|_| squad_store::bass_ackwards_prd::invalid())?;
        if router
            .engine_scope
            .as_ref()
            .is_some_and(|s| !s.contains(&contest))
        {
            continue;
        }
        for _ in 0..64 {
            let state = router
                .store
                .call(move |db| squad_store::bass_ackwards_prd::state(db, contest))?;
            if state.state.is_terminal() || state.state == BassAckwardsPrdStatus::AwaitingHuman {
                break;
            }
            let id = EventId::new();
            let saving = state.state == BassAckwardsPrdStatus::Saving;
            let outcome = if saving {
                crate::runtime::bass_ackwards_prd::save_file(router, contest)?
            } else {
                router.store.commit(
                    id,
                    "contest-engine".into(),
                    squad_store::commit::digest(&state)?,
                    move |tx, g| crate::router::bass_ackwards_prd::drive_move(tx, g, id, state),
                )?
            };
            let empty = outcome.events.is_empty();
            outcomes.push(outcome);
            if empty {
                break;
            }
        }
    }
    Ok(outcomes)
}

/// Blind projections can redact prose. Restore the original bytes of every
/// unaddressed entity before committing a judge's next version.
pub fn restore_unaddressed(
    previous: &BassAckwardsPrdDocument,
    projected: &BassAckwardsPrdDocument,
    next: &mut BassAckwardsPrdDocument,
    touched: &[String],
    add_only: bool,
) {
    if next.title == projected.title {
        next.title = previous.title.clone();
    }
    if next.overview == projected.overview {
        next.overview = previous.overview.clone();
    }
    if next.overview_provenance == projected.overview_provenance {
        next.overview_provenance = previous.overview_provenance.clone();
    }
    if next.open_questions == projected.open_questions {
        next.open_questions = previous.open_questions.clone();
    }
    for m in &mut next.milestones {
        if let Some(old) = previous
            .milestones
            .iter()
            .find(|old| old.key == m.key && m.key.is_some())
            && (add_only || !touched.iter().any(|k| Some(k) == m.key.as_ref()))
        {
            m.local_id = old.local_id.clone();
            m.title = old.title.clone();
            m.goal = old.goal.clone();
            m.provenance = old.provenance.clone();
        }
        for p in &mut m.phases {
            if let Some(old) = previous
                .milestones
                .iter()
                .flat_map(|m| &m.phases)
                .find(|old| old.key == p.key && p.key.is_some())
                && (add_only || !touched.iter().any(|k| Some(k) == p.key.as_ref()))
            {
                p.local_id = old.local_id.clone();
                p.title = old.title.clone();
            }
            for l in &mut p.line_items {
                if let Some(old) = previous
                    .lines()
                    .into_iter()
                    .find(|old| old.key == l.key && l.key.is_some())
                    && (add_only || !touched.iter().any(|k| Some(k) == l.key.as_ref()))
                {
                    let dependencies = l.depends_on.clone();
                    *l = old.clone();
                    if add_only {
                        l.depends_on = dependencies;
                    }
                }
            }
        }
    }
}

/// Deterministically preserve accepted tree tasks when no admissible judge can merge them.
/// The document contains only saved node fields, source IDs and recorded tree dependencies.
#[allow(clippy::indexing_slicing)]
pub fn assemble_trees(
    trees: &serde_json::Value,
    done: &BassAckwardsPrdDone,
) -> squad_store::Result<BassAckwardsPrdDocument> {
    #[derive(serde::Deserialize)]
    struct LabelledTree {
        label: String,
        tree: BassAckwardsPrdTree,
    }
    let invalid = squad_store::bass_ackwards_prd::invalid;
    let trees: Vec<LabelledTree> = serde_json::from_value(trees.clone())?;
    if trees.len() < 2 {
        return Err(invalid());
    }
    let mut nodes = BTreeMap::new();
    let mut labels = BTreeSet::new();
    let mut questions = Vec::new();
    for tree in &trees {
        tree.tree.validate().map_err(|_| invalid())?;
        labels.insert(tree.label.clone());
        if let Some(note) = &tree.tree.gap_note {
            questions.push(note.clone());
        }
        for node in &tree.tree.nodes {
            if nodes
                .insert(node.node_id.clone(), (tree.label.clone(), node.clone()))
                .is_some()
            {
                return Err(invalid());
            }
        }
    }
    let all_sources = nodes.keys().cloned().collect::<Vec<_>>();
    let mut ordered = Vec::new();
    let mut finished = BTreeSet::new();
    while ordered.len() < nodes.len() {
        let next = nodes.iter().find(|(id, _)| {
            !finished.contains(*id)
                && nodes
                    .values()
                    .filter(|(_, child)| child.parent.as_ref() == Some(*id))
                    .all(|(_, child)| finished.contains(&child.node_id))
        });
        let Some((id, value)) = next else {
            return Err(invalid());
        };
        finished.insert(id.clone());
        ordered.push(value.clone());
    }
    let group_size = ordered.len().div_ceil(60).max(1);
    let group_for: BTreeMap<_, _> = ordered
        .iter()
        .enumerate()
        .map(|(i, (_, node))| (node.node_id.clone(), i / group_size))
        .collect();
    let mut lines = Vec::new();
    for (index, group) in ordered.chunks(group_size).enumerate() {
        let join = |field: fn(&BassAckwardsPrdNode) -> &str| {
            group
                .iter()
                .map(|(_, node)| {
                    if group.len() == 1 {
                        field(node).to_owned()
                    } else {
                        format!("[{}] {}", node.node_id, field(node))
                    }
                })
                .collect::<Vec<_>>()
                .join("; ")
        };
        let serves = group
            .iter()
            .flat_map(|(_, node)| node.serves.iter().cloned())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let mut dependencies = BTreeSet::new();
        for (_, node) in group {
            for (_, child) in nodes
                .values()
                .filter(|(_, child)| child.parent.as_ref() == Some(&node.node_id))
            {
                let child_group = *group_for.get(&child.node_id).ok_or_else(invalid)?;
                if child_group != index {
                    dependencies.insert(format!("assembled-line-{}", child_group + 1));
                }
            }
        }
        lines.push(BassAckwardsPrdLineItem {
            key: None,
            local_id: format!("assembled-line-{}", index + 1),
            text: join(|node| &node.deliverable),
            owner_role: join(|node| &node.owner_role),
            precondition: join(|node| &node.precondition),
            risk: join(|node| &node.risk),
            serves,
            depends_on: dependencies.into_iter().collect(),
            sources: group.iter().map(|(_, node)| node.node_id.clone()).collect(),
        });
    }
    if lines.len() < 2 {
        return Err(invalid());
    }
    let split = lines.len().div_ceil(2);
    let mut milestones = Vec::new();
    for (mi, group) in lines.chunks(split).enumerate() {
        let source_labels = group
            .iter()
            .flat_map(|line| line.sources.iter())
            .filter_map(|id| nodes.get(id).map(|(label, _)| label.clone()))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let phases = group
            .chunks(8)
            .enumerate()
            .map(|(pi, rows)| BassAckwardsPrdPhase {
                key: None,
                local_id: format!("assembled-phase-{}-{}", mi + 1, pi + 1),
                title: format!("Source-backed work {}.{}", mi + 1, pi + 1),
                line_items: rows.to_vec(),
            })
            .collect();
        milestones.push(BassAckwardsPrdMilestone {
            key: None,
            local_id: format!("assembled-milestone-{}", mi + 1),
            title: format!("Retained source tasks {}", mi + 1),
            goal: "Complete the recorded tasks and their source dependencies.".into(),
            phases,
            provenance: BassAckwardsPrdProvenance {
                source_labels,
                note: "Deterministically assembled from accepted saved tree nodes.".into(),
            },
        });
    }
    questions.truncate(8);
    let mut document=BassAckwardsPrdDocument {title:"Specification assembled from retained planning trees".into(),overview:"This specification was assembled without a judge merge from accepted saved trees. Recorded source tasks and dependencies are retained; no judge consensus is claimed. Full accepted trees are reproduced in the source appendix.".into(),milestones,overview_provenance:BassAckwardsPrdProvenance {source_labels:labels.into_iter().collect(),note:"Accepted saved trees; no judge merge or consensus.".into()},open_questions:questions};
    if prose_words(&serde_json::to_value(&document)?) > PRD_WORD_LIMIT {
        // Bound only the rendered index, never discard the full retained source trees.
        let excerpt = |text: &str, words: usize| {
            text.split_whitespace()
                .take(words)
                .collect::<Vec<_>>()
                .join(" ")
        };
        for milestone in &mut document.milestones {
            for phase in &mut milestone.phases {
                for line in &mut phase.line_items {
                    line.text = excerpt(&line.text, 10);
                    line.owner_role = excerpt(&line.owner_role, 3);
                    line.precondition = excerpt(&line.precondition, 6);
                    line.risk = excerpt(&line.risk, 5);
                }
            }
        }
        for question in &mut document.open_questions {
            *question = excerpt(question, 12);
        }
        document.overview.push_str(
            " Index fields are excerpts; the appendix preserves every complete source field.",
        );
    }
    let data = serde_json::json!({"done":done,"sourceIds":all_sources,"sourceLabels":document.overview_provenance.source_labels});
    validate_output(
        &WorkKind::BassAckwardsPrdMerge,
        &data,
        &serde_json::to_value(&document)?,
    )
    .map_err(|_| invalid())?;
    Ok(document)
}

#[cfg(test)]
mod redaction_tests {
    use super::*;
    #[test]
    fn blinding_preserves_structural_ids_and_scrubs_nested_unicode_prose() {
        let setup = BassAckwardsPrdSetup {
            contest_id: ContestId::new(),
            end_result: String::new(),
            today: None,
            participants: vec!["alice".parse().unwrap()],
            human_review: false,
            rotation: vec![],
            models: Default::default(),
            prompt_refs: Default::default(),
            room_words: 100,
            plan_words: 100,
            prd_words: 100,
            data_dir: String::new(),
            redaction_tokens: vec!["Vendor/Model-One".into(), "élise".into(), "a+b".into()],
        };
        let mut value = serde_json::json!({
            "key":"alice", "lens":"ALICE", "sources":["Vendor/Model-One"],
            "text":"Alice ALICE malice élise ÉLISE a+b aa+b Vendor/Model-One Model one",
            "nested":[{"ref":"alice", "text":"vendor and alice"}, 17, null]
        });
        blind(&mut value, &setup);
        assert_eq!(
            value,
            serde_json::json!({
                "key":"alice", "lens":"ALICE", "sources":["Vendor/Model-One"],
                "text":"[redacted] [redacted] malice [redacted] [redacted] [redacted] aa+b [redacted] [redacted] [redacted]",
                "nested":[{"ref":"alice", "text":"[redacted] and [redacted]"}, 17, null]
            })
        );
    }
}

#[cfg(test)]
mod quality_regressions {
    use super::*;
    fn captured() -> serde_json::Value {
        serde_json::from_str(include_str!(
            "../../tests/fixtures/prd-quality/captured-task-tracker.json"
        ))
        .unwrap()
    }
    fn dependency_valid_capture() -> BassAckwardsPrdDocument {
        let mut d: BassAckwardsPrdDocument =
            serde_json::from_value(captured()["document"].clone()).unwrap();
        for l in d
            .milestones
            .iter_mut()
            .flat_map(|m| &mut m.phases)
            .flat_map(|p| &mut p.line_items)
        {
            let needed: &[&str] = match l.key.as_deref().unwrap() {
                "K3" => &["K15"],
                "K11" | "K18" => &["K17"],
                "K14" => &["K18"],
                "K19" => &["K18", "K17"],
                _ => &[],
            };
            l.depends_on.extend(needed.iter().map(|s| s.to_string()));
        }
        d
    }
    fn keyed_line<'a>(
        d: &'a mut BassAckwardsPrdDocument,
        key: &str,
    ) -> &'a mut BassAckwardsPrdLineItem {
        d.milestones
            .iter_mut()
            .flat_map(|m| &mut m.phases)
            .flat_map(|p| &mut p.line_items)
            .find(|l| l.key.as_deref() == Some(key))
            .unwrap()
    }
    #[test]
    fn advisory_render_preserves_canonical_key_and_referring_field() {
        let mut d = dependency_valid_capture();
        keyed_line(&mut d, "K3").text = "Write the operator guide".into();
        keyed_line(&mut d, "K19").precondition = "Requires K3; K4 is optional".into();
        let setup = serde_json::from_value(captured()["setup"].clone()).unwrap();
        let done = serde_json::from_value(captured()["done"].clone()).unwrap();
        let notes = advisory_notes(&d, &done, "");
        let exact = notes
            .iter()
            .find(|n| n.contains("K19.precondition") && n.contains("K3"))
            .unwrap();
        let rendered = crate::export::bass_ackwards_prd::render_document(
            &setup,
            &done,
            &d,
            &checks(&d, &done),
        );
        assert!(
            rendered.contains(exact),
            "advisory diagnostics must retain canonical keys and field names: {rendered}"
        );
    }

    #[test]
    fn prose_notes_do_not_change_structural_checks_and_mixed_clause_names_dependency() {
        let mut d = dependency_valid_capture();
        keyed_line(&mut d, "K3").text = "Write the operator guide".into();
        keyed_line(&mut d, "K19").precondition = "Requires K3; K4 is optional".into();
        let done = serde_json::from_value(captured()["done"].clone()).unwrap();
        let notes = quality_findings(
            &WorkKind::BassAckwardsPrdMerge,
            &serde_json::json!({}),
            &serde_json::to_value(&d).unwrap(),
        );
        assert!(
            notes
                .iter()
                .any(|note| note.contains("K19.precondition") && note.contains("K3")),
            "{notes:?}"
        );
        assert!(checks_for_request(&d, &done, "Must support deletion").covered);
        assert!(checks_for_request(&d, &done, "Must support deletion").dependencies);
        keyed_line(&mut d, "K19").depends_on.push("K999".into());
        assert!(
            !checks(&d, &done).dependencies,
            "declared missing dependencies remain structural failures"
        );
    }

    #[test]
    fn valid_captured_variants_abstain_on_optional_negated_and_incidental_keys() {
        for (field, prose, needs_k3) in [
            (
                "precondition",
                "K3 is optional; this task can start without it",
                false,
            ),
            ("text", "Do not implement K999", false),
            ("precondition", "Do not start before K3", true),
            ("precondition", "Does not require K3", false),
            ("precondition", "Requires K3 or K11", false),
            (
                "precondition",
                "Requires K3 only if offline sync is enabled",
                false,
            ),
            ("text", "Example: requires key K999", false),
        ] {
            let mut d = dependency_valid_capture();
            assert!(dependency_findings(&d).is_empty());
            let line = keyed_line(&mut d, "K19");
            if field == "text" {
                line.text = prose.into();
            } else {
                line.precondition = prose.into();
            }
            if needs_k3 {
                line.depends_on.push("K3".into());
            }
            let findings = dependency_findings(&d);
            assert!(findings.is_empty(), "valid {field}: {prose}: {findings:?}");
            let done = serde_json::from_value(captured()["done"].clone()).unwrap();
            assert!(checks(&d, &done).dependencies);
            assert!(checks(&d, &done).acyclic);
        }
    }
    #[test]
    fn valid_unmarked_alias_words_are_not_inferred_as_task_references() {
        let mut d = dependency_valid_capture();
        keyed_line(&mut d, "K3").local_id = "authentication".into();
        keyed_line(&mut d, "K19").precondition = "Requires authentication".into();
        assert!(dependency_findings(&d).is_empty());
        keyed_line(&mut d, "K19").precondition = "Requires key authentication".into();
        assert!(
            dependency_findings(&d)
                .iter()
                .any(|f| f.contains("K19.dependsOn lacks K3"))
        );
        keyed_line(&mut d, "K19").depends_on.push("K3".into());
        assert!(dependency_findings(&d).is_empty());
    }
    #[test]
    fn valid_negated_before_wait_preserves_the_existing_dependency_direction() {
        let mut d = dependency_valid_capture();
        keyed_line(&mut d, "K19").precondition = "Do not start before K3".into();
        keyed_line(&mut d, "K19").depends_on.push("K3".into());
        let findings = dependency_findings(&d);
        assert!(findings.is_empty(), "{findings:?}");
    }
    #[test]
    fn affirmative_before_key_has_the_opposite_relation_to_a_negated_wait() {
        let mut d = dependency_valid_capture();
        keyed_line(&mut d, "K19").precondition = "Complete before K3".into();
        assert!(
            dependency_findings(&d)
                .iter()
                .any(|f| f.contains("K3.dependsOn lacks K19"))
        );
        keyed_line(&mut d, "K3").depends_on.push("K19".into());
        assert!(dependency_findings(&d).is_empty());
    }
    #[test]
    fn captured_variant_explicit_prerequisite_keys_reach_advisory_notes() {
        // Synthetic key-reference variants of the capture, not the unavailable Q08 paid output.
        let f = captured();
        for (target, field, prose) in [
            ("K19", "precondition", "Requires key `K3`."),
            ("K19", "precondition", "Requires key M1L1."),
            ("K19", "precondition", "K3 and M1L1 are ready."),
            ("K19", "text", "Requires K3 and M1L1."),
            ("K3", "text", "Complete before key M2L4."),
        ] {
            let mut d: BassAckwardsPrdDocument =
                serde_json::from_value(f["document"].clone()).unwrap();
            let line = d
                .milestones
                .iter_mut()
                .flat_map(|m| &mut m.phases)
                .flat_map(|p| &mut p.line_items)
                .find(|l| l.key.as_deref() == Some(target))
                .unwrap();
            if field == "text" {
                line.text = prose.into();
            } else {
                line.precondition = prose.into();
            }
            let at = format!("{target}.{field}");
            let findings = quality_findings(
                &WorkKind::BassAckwardsPrdMerge,
                &serde_json::json!({}),
                &serde_json::to_value(&d).unwrap(),
            );
            assert!(
                findings.first().is_some_and(|f| f.contains(&at)
                    && f.contains("K3")
                    && f.contains("dependsOn")
                    && f.contains("Add K3")
                    && f.contains("stop")),
                "{findings:?}"
            );
            d.milestones
                .iter_mut()
                .flat_map(|m| &mut m.phases)
                .flat_map(|p| &mut p.line_items)
                .find(|l| l.key.as_deref() == Some("K19"))
                .unwrap()
                .depends_on
                .push("K3".into());
            assert!(!dependency_findings(&d).iter().any(|f| f.contains(&at)));
        }
    }
    #[test]
    fn captured_variant_unknown_keys_are_located_without_guessing_dependencies() {
        let f = captured();
        for (prose, missing) in [
            ("Requires key K999.", true),
            ("Requires authentication.", false),
            ("Requires key K1.", false),
            ("Requires XK3.", false),
            ("Requires K3_extra.", false),
            ("Requires x-K3.", false),
            ("Requires K3.json.", false),
        ] {
            let mut d: BassAckwardsPrdDocument =
                serde_json::from_value(f["document"].clone()).unwrap();
            d.milestones
                .iter_mut()
                .flat_map(|m| &mut m.phases)
                .flat_map(|p| &mut p.line_items)
                .find(|l| l.key.as_deref() == Some("K19"))
                .unwrap()
                .precondition = prose.into();
            let findings = dependency_findings(&d);
            assert_eq!(
                findings.iter().any(|f| f.contains("K19.precondition")),
                missing,
                "{prose}: {findings:?}"
            );
            if missing {
                assert!(
                    findings
                        .iter()
                        .any(|f| f.contains("K999") && f.contains("correct") && f.contains("stop"))
                );
            }
        }
    }
    #[test]
    fn captured_prd_declared_dependencies_pass_despite_inferred_missing_edges() {
        let f = captured();
        let d = serde_json::from_value(f["document"].clone()).unwrap();
        let done = serde_json::from_value(f["done"].clone()).unwrap();
        assert!(
            checks(&d, &done).dependencies,
            "inferred producer edges are advisory, not declared structure"
        );
    }
    #[test]
    fn captured_prd_structural_coverage_ignores_literal_request_vocabulary() {
        let f = captured();
        let d = serde_json::from_value(f["document"].clone()).unwrap();
        let done = serde_json::from_value(f["done"].clone()).unwrap();
        assert!(checks_for_request(&d, &done, f["setup"]["endResult"].as_str().unwrap()).covered);
    }
    #[test]
    fn captured_producer_edges_put_consumers_at_later_levels() {
        let f = captured();
        let mut d: BassAckwardsPrdDocument = serde_json::from_value(f["document"].clone()).unwrap();
        for m in &mut d.milestones {
            for p in &mut m.phases {
                for l in &mut p.line_items {
                    let needed: &[&str] = match l.key.as_deref().unwrap() {
                        "K3" => &["K15"],
                        "K11" | "K18" => &["K17"],
                        "K14" => &["K18"],
                        "K19" => &["K18", "K17"],
                        _ => &[],
                    };
                    l.depends_on.extend(needed.iter().map(|s| s.to_string()));
                }
            }
        }
        let done = serde_json::from_value(f["done"].clone()).unwrap();
        let checked = checks(&d, &done);
        assert!(checked.dependencies, "{:?}", dependency_findings(&d));
        assert!(checked.acyclic);
        for l in d.lines() {
            let level = checked
                .levels
                .iter()
                .position(|v| v.contains(l.key.as_ref().unwrap()))
                .unwrap();
            for dep in &l.depends_on {
                let producer = checked.levels.iter().position(|v| v.contains(dep)).unwrap();
                assert!(level > producer);
            }
        }
    }
    #[test]
    fn request_capability_with_single_support_stays_in_main_requirements() {
        let items = serde_json::json!([
            {"ref":"a","label":"A","test":"Tasks work offline after restart","verifiedBy":"Offline restart"},
            {"ref":"b","label":"B","test":"Tasks work offline after restart","verifiedBy":"Offline restart"},
            {"ref":"c","label":"A","test":"Users can search tasks","verifiedBy":"Search test"},
            {"ref":"d","label":"B","test":"Users can add tasks","verifiedBy":"Add test"},
            {"ref":"e","label":"A","test":"Users can add tasks","verifiedBy":"Add test"}
        ]);
        let grouping = BassAckwardsPrdGrouping {
            groups: vec![
                BassAckwardsPrdGroup {
                    text: "Tasks work offline after restart".into(),
                    source_refs: vec!["a".into(), "b".into()],
                },
                BassAckwardsPrdGroup {
                    text: "Users can add tasks".into(),
                    source_refs: vec!["d".into(), "e".into()],
                },
                BassAckwardsPrdGroup {
                    text: "Users can search tasks".into(),
                    source_refs: vec!["c".into()],
                },
            ],
        };
        let done = freeze_for_request(
            &grouping,
            &items,
            "A task tracker must add and search tasks offline",
        )
        .unwrap();
        assert_eq!(done.items.len(), 3);
        assert_eq!(
            done.items
                .iter()
                .find(|i| i.test.contains("search"))
                .unwrap()
                .support,
            1
        );
        assert!(done.single_source.is_empty());
    }
    #[test]
    fn shared_generic_words_never_authorize_contrary_single_source_scope() {
        let items = serde_json::json!([
            {"ref":"a","label":"A","test":"Tasks persist after restart","verifiedBy":"Restart"},
            {"ref":"b","label":"B","test":"Tasks persist after restart","verifiedBy":"Restart"},
            {"ref":"c","label":"A","test":"Users can add tasks","verifiedBy":"Add"},
            {"ref":"d","label":"B","test":"Users can add tasks","verifiedBy":"Add"},
            {"ref":"e","label":"A","test":"Users can share tasks publicly","verifiedBy":"Share"}
        ]);
        let grouping = BassAckwardsPrdGrouping {
            groups: vec![
                BassAckwardsPrdGroup {
                    text: "Tasks persist after restart".into(),
                    source_refs: vec!["a".into(), "b".into()],
                },
                BassAckwardsPrdGroup {
                    text: "Users can add tasks".into(),
                    source_refs: vec!["c".into(), "d".into()],
                },
                BassAckwardsPrdGroup {
                    text: "Users can share tasks publicly".into(),
                    source_refs: vec!["e".into()],
                },
            ],
        };
        for request in [
            "Users must keep tasks private.",
            "Users must not share tasks publicly.",
            "Users cannot share tasks publicly.",
            "Users can't share tasks publicly.",
            "Users mustn’t share tasks publicly.",
            "Users don’t share tasks publicly.",
        ] {
            let frozen = freeze_for_request(&grouping, &items, request).unwrap();
            assert_eq!(frozen.items.len(), 2, "{request}");
            assert_eq!(frozen.single_source.len(), 1, "{request}");
            assert_eq!(
                frozen.single_source[0].text,
                "Users can share tasks publicly"
            );
        }
        let frozen =
            freeze_for_request(&grouping, &items, "Users can share tasks publicly.").unwrap();
        assert_eq!(frozen.items.len(), 3);
        assert_eq!(frozen.items[2].support, 1);
    }

    #[test]
    fn captured_producer_diagnostics_cover_each_missing_edge_once() {
        let f = captured();
        let d = serde_json::from_value(f["document"].clone()).unwrap();
        // The same ladder/store producer must not consume two diagnostic slots.
        assert_eq!(dependency_findings(&d).len(), 6);
    }
    #[test]
    fn structured_acceptance_tests_do_not_need_to_echo_the_word_test() {
        let f = captured();
        let mut d: BassAckwardsPrdDocument = serde_json::from_value(f["document"].clone()).unwrap();
        for m in &mut d.milestones {
            for p in &mut m.phases {
                for line in &mut p.line_items {
                    line.text = "Deliver the documented behavior.".into();
                }
            }
        }
        let mut done: BassAckwardsPrdDone = serde_json::from_value(f["done"].clone()).unwrap();
        for (i, item) in done.items.iter_mut().enumerate() {
            item.test = format!("Observable outcome {i} persists after restart.");
        }
        assert!(
            request_gaps(
                &d,
                &done,
                "Include concrete acceptance tests and an implementation plan."
            )
            .is_empty()
        );
    }
}
