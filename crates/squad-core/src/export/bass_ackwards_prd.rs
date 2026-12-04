//! Deterministic house-style PRD and complete committed contest export.
use squad_protocol::bass_ackwards_prd::identity;
use squad_protocol::bass_ackwards_prd::*;
use squad_protocol::*;
use std::{collections::BTreeMap, fmt::Write};
/// The disclosure is about source coverage, not a partial generated document.
pub(super) const INPUT_COVERAGE_NOTICE: &str = "Input coverage: partial coverage from an extractive summary. Complete original plan and findings remain saved; verify omitted evidence before implementation.";

pub(super) fn document_summary(milestones: usize, acceptance: usize, checks: &str) -> String {
    format!(
        "A PRD with {milestones} {} and {acceptance} {}.\n{checks}",
        if milestones == 1 {
            "milestone"
        } else {
            "milestones"
        },
        if acceptance == 1 {
            "acceptance check"
        } else {
            "acceptance checks"
        }
    )
}

pub(super) fn has_input_coverage(markdown: &str) -> bool {
    if !markdown.contains(INPUT_COVERAGE_NOTICE) {
        return false;
    }
    let mut found = false;
    super::readable::map_prose(markdown, |prose| {
        found = prose
            .lines()
            .any(|line| line.trim() == INPUT_COVERAGE_NOTICE);
        prose.to_owned()
    });
    found
}

/// Historical exports can contain the notice inside the complete record.
/// Lift only the app's prose disclosure; preserve literal/source evidence.
pub(super) fn top_input_coverage(markdown: &str) -> String {
    if !markdown.contains(INPUT_COVERAGE_NOTICE) {
        return markdown.to_owned();
    }
    let mut found = false;
    let body = super::readable::map_prose(markdown, |prose| {
        prose
            .lines()
            .map(|line| {
                if line.trim() == INPUT_COVERAGE_NOTICE {
                    found = true;
                    ""
                } else {
                    line
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    });
    if !found {
        return markdown.to_owned();
    }
    let Some((title, rest)) = body.split_once("\n\n") else {
        return markdown.to_owned();
    };
    let Some((summary, rest)) = rest.split_once("\n\n") else {
        return markdown.to_owned();
    };
    format!(
        "{title}\n\n{summary}\n\n{INPUT_COVERAGE_NOTICE}\n\n{}",
        rest.trim_start()
    )
}

pub fn render_document(
    s: &BassAckwardsPrdSetup,
    done: &BassAckwardsPrdDone,
    d: &BassAckwardsPrdDocument,
    c: &BassAckwardsPrdChecks,
) -> String {
    let mut numbers = BTreeMap::new();
    for milestone in &d.milestones {
        for phase in &milestone.phases {
            for item in &phase.line_items {
                let label = format!("Task {}", numbers.len() + 1);
                numbers.insert(identity(&item.key, &item.local_id).to_owned(), label);
            }
        }
    }
    let done_labels: BTreeMap<_, _> = done
        .items
        .iter()
        .enumerate()
        .map(|(i, item)| (item.id.as_str(), format!("Done item {}", i + 1)))
        .collect();
    let done_refs = |ids: &[String]| {
        ids.iter()
            .map(|id| {
                done_labels
                    .get(id.as_str())
                    .map(String::as_str)
                    .unwrap_or("Unrecorded acceptance check")
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    let refs = |ids: &[String]| {
        ids.iter()
            .map(|id| {
                numbers
                    .get(id)
                    .cloned()
                    .unwrap_or_else(|| "Unrecorded task".into())
            })
            .collect::<Vec<_>>()
            .join(" → ")
    };
    let task_names = document_references(s, done, d, &numbers);
    let prose = |text: &str| task_prose(text, &task_names);
    let overview = super::readable::map_prose(&d.overview, |text| {
        let text = if s.today.is_none() {
            text.replace("Today state is null", "Starting state was not supplied")
        } else {
            text.to_owned()
        };
        regex::Regex::new(r"\A(\s*Merged(?: [^\n.;!?]*?)? into )(?:one|two|three|four|five|six|seven|eight|nine|ten|[0-9]+) (ordered )?milestones\b")
            .expect("constant milestone count pattern")
            .replace(&text, |c: &regex::Captures<'_>| format!("{}{} {}milestones", &c[1], d.milestones.len(), c.get(2).map_or("", |m| m.as_str())))
            .into_owned()
    });
    let checkline = if c.mapped && c.covered && c.dependencies && c.acyclic {
        "PRD structure checks passed: 4/4."
    } else {
        "Checks have findings; review the PRD structure checks below."
    };
    // The setup goal is model input, including the follow-up ledger. It is not
    // document prose. Keep that machine record in the full contest export.
    let summary = document_summary(d.milestones.len(), done.items.len(), checkline);
    let mut out = format!("# {}\n\n{summary}\n\n", d.title);
    if s.end_result.contains("[Context-sized extractive summary:") {
        let _ = write!(out, "{INPUT_COVERAGE_NOTICE}\n\n");
    }
    let _ = write!(
        out,
        "## Overview\n{}\n\n## Requirements\n",
        prose(&overview)
    );
    for item in &done.items {
        let _ = writeln!(out, "- {}", item.test);
    }
    out.push_str("\n## Definition of done\n");
    for item in &done.items {
        let _ = writeln!(
            out,
            "- {} — {} (verified by: {}; support: {} members){}",
            done_labels[item.id.as_str()],
            item.test,
            item.verified_by,
            item.support,
            if item.support < 2 {
                "; not agreed by the squad"
            } else {
                ""
            }
        );
    }
    let _ = write!(
        out,
        "\n## Dependency order\n**Critical path:** {}\n\n**Can run in parallel:**\n",
        refs(&c.critical_path)
    );
    for (i, level) in c.levels.iter().enumerate() {
        let _ = writeln!(
            out,
            "- Level {}: {}",
            i + 1,
            refs(level).replace(" → ", ", ")
        );
    }
    out.push_str("\n## Milestones\n");
    for (mi, m) in d.milestones.iter().enumerate() {
        let serves = m
            .phases
            .iter()
            .flat_map(|p| &p.line_items)
            .flat_map(|l| {
                l.serves.iter().map(|id| {
                    done_labels
                        .get(id.as_str())
                        .cloned()
                        .unwrap_or_else(|| "Unrecorded acceptance check".into())
                })
            })
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
            .join(", ");
        let _ = write!(
            out,
            "\n### Milestone {} — {}\n**Goal:** {}\n**Serves:** {}\n",
            mi + 1,
            milestone_title(&prose(&m.title), mi + 1),
            prose(&m.goal),
            serves
        );
        for (pi, p) in m.phases.iter().enumerate() {
            let _ = write!(
                out,
                "\n#### Phase {} of milestone {} — {}\n",
                pi + 1,
                mi + 1,
                p.title
            );
            for l in &p.line_items {
                let text = prose(&l.text);
                let needs = if l.precondition.trim().is_empty() {
                    "Not specified".into()
                } else {
                    prose(&l.precondition)
                };
                let after = if l.depends_on.is_empty() {
                    "No prerequisites".into()
                } else {
                    refs(&l.depends_on).replace(" → ", ", ")
                };
                let done = done_refs(&l.serves);
                let risk = prose(&l.risk);
                task_markdown(
                    &mut out,
                    TaskDisplay {
                        name: &numbers[identity(&l.key, &l.local_id)],
                        text: &text,
                        owner: l.owner_role.as_str(),
                        needs: &needs,
                        after: &after,
                        done: &done,
                        risk: &risk,
                    },
                );
            }
        }
    }
    out.push_str("\n## Open questions\n");
    if d.open_questions.is_empty() {
        out.push_str("None recorded.\n");
    }
    for q in &d.open_questions {
        let _ = writeln!(out, "- {}", prose(q));
    }
    out.push_str(&readable_risks(&s.end_result));
    out.push_str("\n## Appendix\n\n### Single-source done items\n");
    if done.single_source.is_empty() {
        out.push_str("None.\n");
    }
    for g in &done.single_source {
        let _ = writeln!(out, "- {}", g.text);
    }
    let _ = write!(
        out,
        "\n### Checks\n- Every line maps to DoD: {}\n- Every DoD item served: {}\n- No missing dependency: {}\n- No dependency cycle: {}\n- Uncovered DoD: {}\n",
        c.mapped,
        c.covered,
        c.dependencies,
        c.acyclic,
        if c.uncovered.is_empty() {
            "None".into()
        } else {
            done_refs(&c.uncovered)
        }
    );
    let mut used = std::collections::BTreeSet::new();
    let mut retain_references = |text: &str| {
        let _ = super::readable::map_prose(text, |prose| {
            for token in reference_pattern().find_iter(prose) {
                if task_names.contains_key(token.as_str()) {
                    used.insert(token.as_str().to_owned());
                }
            }
            prose.to_owned()
        });
    };
    retain_references(&d.overview);
    for m in &d.milestones {
        retain_references(&m.goal);
        for p in &m.phases {
            for l in &p.line_items {
                for text in [&l.text, &l.precondition, &l.risk] {
                    retain_references(text);
                }
            }
        }
    }
    for q in &d.open_questions {
        retain_references(q);
    }
    if !used.is_empty() {
        out.push_str("\n### Source reference map\n\nReferences below define the readable task and finding names used in this document. Ambiguous source references list candidate tasks; verify the owning source tree before using them as prerequisites.\n\n");
        for source in used {
            let _ = writeln!(
                out,
                "- {}",
                task_names[&source]
                    .iter()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
    }
    let changed_items: Vec<_> = d
        .milestones
        .iter()
        .flat_map(|m| &m.phases)
        .flat_map(|p| &p.line_items)
        .filter(|l| {
            prose(&l.text) != l.text
                || prose(&l.precondition) != l.precondition
                || prose(&l.risk) != l.risk
        })
        .collect();
    let other_changed: Vec<_> = d
        .milestones
        .iter()
        .map(|m| &m.goal)
        .chain(d.open_questions.iter())
        .filter(|text| prose(text) != **text)
        .collect();
    if prose(&overview) != d.overview || !changed_items.is_empty() || !other_changed.is_empty() {
        out.push_str("\n### Supplied PRD prose\n\nThe following evidence preserves the supplied prose before reference/count presentation changes.\n\n");
        if prose(&overview) != d.overview {
            super::readable::verbatim(&mut out, &d.overview);
        }
        for text in other_changed {
            super::readable::verbatim(&mut out, text);
        }
        for l in changed_items {
            super::readable::verbatim(
                &mut out,
                &format!("{}\nNeeds: {}\nRisk: {}", l.text, l.precondition, l.risk),
            );
        }
    }
    out
}

fn document_references(
    setup: &BassAckwardsPrdSetup,
    done: &BassAckwardsPrdDone,
    document: &BassAckwardsPrdDocument,
    numbers: &BTreeMap<String, String>,
) -> BTreeMap<String, std::collections::BTreeSet<String>> {
    let mut names = task_references(document, numbers);
    for (i, item) in done.items.iter().enumerate() {
        names.insert(item.id.clone(), [format!("Done item {}", i + 1)].into());
    }
    for (i, milestone) in document.milestones.iter().enumerate() {
        if let Some(key) = &milestone.key {
            names.insert(key.clone(), [format!("Milestone {}", i + 1)].into());
        }
        for (j, phase) in milestone.phases.iter().enumerate() {
            if let Some(key) = &phase.key {
                names.insert(
                    key.clone(),
                    [format!("phase {} of milestone {}", j + 1, i + 1)].into(),
                );
            }
        }
    }
    for chunk in setup.end_result.split("\nSaved evidence ").skip(1) {
        let Some((_, raw)) = chunk.split_once('\n') else {
            continue;
        };
        if let Some(Ok(finding)) = serde_json::Deserializer::from_str(raw)
            .into_iter::<serde_json::Value>()
            .next()
            && let (Some(id), Some(title)) =
                (finding["id"].as_str(), finding["detail"]["title"].as_str())
        {
            names.insert(id.into(), [format!("the finding “{title}”")].into());
        }
    }
    names
}

pub(crate) fn source_prose(text: &str, authors: &BTreeMap<String, String>) -> String {
    super::readable::map_prose(text, |prose| {
        regex::Regex::new(r"\bT[1-9][0-9]*\b")
            .expect("source tree reference")
            .replace_all(prose, |capture: &regex::Captures<'_>| {
                authors.get(&capture[0]).map_or_else(
                    || capture[0].to_owned(),
                    |author| format!("the tree by @{author}"),
                )
            })
            .into_owned()
    })
}

pub(crate) fn document_prose(
    setup: &BassAckwardsPrdSetup,
    done: &BassAckwardsPrdDone,
    document: &BassAckwardsPrdDocument,
    text: &str,
) -> String {
    let numbers = document
        .lines()
        .iter()
        .enumerate()
        .map(|(i, item)| {
            (
                identity(&item.key, &item.local_id).to_owned(),
                format!("Task {}", i + 1),
            )
        })
        .collect();
    task_prose(text, &document_references(setup, done, document, &numbers))
}

fn milestone_title(title: &str, number: usize) -> String {
    let prefix = format!("Milestone {number}");
    title
        .strip_prefix(&prefix)
        .and_then(|tail| tail.strip_prefix(": ").or_else(|| tail.strip_prefix(" — ")))
        .unwrap_or(title)
        .to_owned()
}

fn task_references(
    d: &BassAckwardsPrdDocument,
    numbers: &BTreeMap<String, String>,
) -> BTreeMap<String, std::collections::BTreeSet<String>> {
    let mut names = BTreeMap::<String, std::collections::BTreeSet<String>>::new();
    for m in &d.milestones {
        for p in &m.phases {
            for l in &p.line_items {
                let task = numbers[identity(&l.key, &l.local_id)].clone();
                for alias in std::iter::once(l.local_id.as_str())
                    .chain(l.key.as_deref())
                    .chain(l.sources.iter().map(String::as_str))
                {
                    names
                        .entry(alias.to_owned())
                        .or_default()
                        .insert(task.clone());
                }
            }
        }
    }
    // A bare node shared by multiple source trees gets an explicit candidate
    // legend. task_prose replaces only references with one final target.
    let mut sources = BTreeMap::<String, Vec<String>>::new();
    for key in names
        .keys()
        .filter(|s| s.starts_with('T') && s.contains(':'))
    {
        if let Some((_, node)) = key.split_once(':') {
            sources.entry(node.into()).or_default().push(key.clone());
        }
    }
    for (node, qualified) in sources {
        let candidates = qualified
            .iter()
            .filter_map(|source| names.get(source))
            .flat_map(|targets| targets.iter().cloned())
            .collect::<std::collections::BTreeSet<_>>();
        names.entry(node).or_default().extend(candidates);
    }
    names
}

fn reference_pattern() -> &'static regex::Regex {
    static PATTERN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"[A-Za-z0-9]+(?:[:.-][A-Za-z0-9]+)*")
            .expect("constant task reference pattern")
    });
    &PATTERN
}

fn task_prose(text: &str, names: &BTreeMap<String, std::collections::BTreeSet<String>>) -> String {
    super::readable::map_prose(text, |prose| {
        // Whole reference tokens only: URLs, paths, email addresses and code are
        // protected by map_prose. No document-wide identifier normalization.
        reference_pattern()
            .replace_all(prose, |c: &regex::Captures<'_>| match names.get(&c[0]) {
                Some(tasks) if tasks.len() == 1 => tasks.first().cloned().unwrap_or_default(),
                Some(tasks) if !tasks.is_empty() => format!(
                    "Ambiguous task reference ({})",
                    tasks.iter().cloned().collect::<Vec<_>>().join(" or ")
                ),
                _ => c[0].to_owned(),
            })
            .into_owned()
    })
}

pub(crate) fn review_prose(text: &str) -> String {
    super::readable::map_prose(text, |prose| {
        let prose = prose.replace(
            "existing dependsOn stays frozen",
            "existing task dependencies remain unchanged",
        );
        regex::Regex::new(r"\bdependsOn\b")
            .expect("constant field token")
            .replace_all(&prose, "task dependency list")
            .into_owned()
    })
}

pub fn render(
    snapshot: &super::ExportSnapshot,
    id: ContestId,
) -> Result<String, super::ExportError> {
    let mut records = vec![];
    let mut report = None;
    let mut saved = None;
    let mut state = None;
    for e in &snapshot.events {
        if let EnvelopePayload::BassAckwardsPrdSetup(setup) = &e.content
            && setup.contest_id == id
        {
            records.push((
                "bass_ackwards_prd.setup".into(),
                serde_json::json!({
                    "endResult":setup.settings.get("endResult"), "today":setup.settings.get("today")
                }),
            ));
        }
        if let EnvelopePayload::BassAckwardsPrdState(s) = &e.content
            && s.contest_id == id
        {
            state = Some(s.clone());
        }

        if let EnvelopePayload::ContestArtifact(a) = &e.content
            && a.contest_id == id
            && a.kind == Some(ContestKind::BassAckwardsPrd)
        {
            let body = a.body.as_ref().ok_or(super::ExportError::InvalidSnapshot)?;
            if a.artifact_kind.as_str() == "bass_ackwards_prd.report" {
                report = Some(
                    serde_json::from_value::<BassAckwardsPrdReport>(body.clone())
                        .map_err(|_| super::ExportError::InvalidSnapshot)?,
                );
            }
            if a.artifact_kind.as_str() == "bass_ackwards_prd.saved" {
                saved = Some(
                    serde_json::from_value::<BassAckwardsPrdSaved>(body.clone())
                        .map_err(|_| super::ExportError::InvalidSnapshot)?,
                );
            }
            records.push((a.artifact_kind.to_string(), body.clone()));
        }
    }
    if records.is_empty() && state.is_none() {
        return Err(super::ExportError::ContestNotFound);
    }
    let mut out = String::new();
    if report.is_none()
        && let Some(s) = state
    {
        let _ = writeln!(
            out,
            "# Bass ackwards PRD\n\nNo PRD saved. State: {}; result: {}.\n",
            squad_protocol::human::label(&s.state),
            s.terminal_reason
                .as_ref()
                .map(squad_protocol::human::label)
                .unwrap_or_else(|| "pending".into())
        );
        if let Some(reason) = &s.terminal_reason {
            super::terminal_reason_archive(&mut out, reason);
        }
    }

    if let Some(saved) = &saved {
        let _ = writeln!(out, "PRD saved to {}\n", saved.path);
    }
    if let Some(r) = report {
        if r.save_error.is_some() {
            out.push_str("The original PRD file could not be written. The accepted document is included below.\n\n");
        }
        use sha2::{Digest, Sha256};
        let published = saved.as_ref().is_some_and(|saved| {
            saved.bytes == r.markdown.len() as u64
                && saved.sha256 == format!("{:x}", Sha256::digest(r.markdown.as_bytes()))
        });
        // A successful save publishes exact final bytes as a second report.
        // Keep that receipt in the archive; format the retained accepted draft,
        // rather than repeatedly nesting an already formatted saved document.
        let draft = published
            .then(|| {
                records
                    .iter()
                    .rev()
                    .filter(|(kind, _)| kind == "bass_ackwards_prd.report")
                    .filter_map(|(_, body)| {
                        serde_json::from_value::<BassAckwardsPrdReport>(body.clone()).ok()
                    })
                    .find(|draft| draft.markdown != r.markdown)
            })
            .flatten();
        out.push_str(&saved_report_text(draft.as_ref().unwrap_or(&r)));
    }
    out.push_str("\n## Full contest record\n");
    for (kind, body) in records {
        let _ = write!(
            out,
            "\n### {kind}\n\n```json\n{}\n```\n",
            serde_json::to_string_pretty(&body).map_err(|_| super::ExportError::InvalidSnapshot)?
        );
    }
    Ok(out)
}

struct TaskDisplay<'a> {
    name: &'a str,
    text: &'a str,
    owner: &'a str,
    needs: &'a str,
    after: &'a str,
    done: &'a str,
    risk: &'a str,
}
fn task_markdown(out: &mut String, task: TaskDisplay<'_>) {
    let _ = writeln!(out, "- [ ] {}\n", task.name);
    for (label, text) in [
        ("", task.text),
        ("Owner", task.owner),
        ("Needs", task.needs),
        ("Risk", task.risk),
    ] {
        if !label.is_empty() {
            let _ = writeln!(out, "  {label}:\n");
        }
        let text = if text.trim().is_empty() {
            "None specified."
        } else {
            text
        };
        for line in text.lines() {
            let _ = writeln!(out, "  > {line}");
        }
        out.push('\n');
    }
    let _ = writeln!(out, "  (after: {}; serves: {})", task.after, task.done);
}

/// Older committed reports retained the writer's task template as Markdown.
/// Separate its authored task sentence from its generated metadata; never
/// interpret or rename tokens inside that sentence.
pub fn saved_report_text(report: &BassAckwardsPrdReport) -> String {
    let mut out = String::new();
    let labels: Vec<_> = report
        .review_log
        .iter()
        .chain(&report.must_have_log)
        .filter_map(|entry| {
            Some((
                entry.get("author")?.as_str()?,
                entry.get("entry")?.get("ref")?.as_str()?,
            ))
        })
        .collect();
    for line in report.markdown.lines() {
        if let Some(metadata) = line.strip_prefix("  (after: ")
            && let Some((after, serves)) = metadata.split_once("; done: ")
            && let Some(serves) = serves.strip_suffix(')')
        {
            let _ = writeln!(out, "  (after: {after}; serves: {serves})");
            continue;
        }
        if let Some((author, reason)) = labels.iter().find_map(|(author, reference)| {
            line.strip_prefix(&format!("- {reference} ({author}): "))
                .map(|reason| (*author, reason))
        }) {
            let _ = writeln!(out, "- Review by {author}:\n\n  > {reason}");
            continue;
        }
        if let Some(task) = line.strip_prefix("- [ ] Task ")
            && let Some((number, rest)) = task.split_once(" — ")
            && !number.is_empty()
            && number.chars().all(|c| c.is_ascii_digit())
            && let Some((sentence, metadata)) = rest.rsplit_once(" (owner: ")
        {
            if let Some((owner, rest)) = metadata.split_once("; needs: ")
                && let Some((needs, rest)) = rest.split_once("; after: ")
                && let Some((after, rest)) = rest.split_once("; done: ")
                && let Some((done, risk)) = rest.split_once("; risk: ")
                && let Some(risk) = risk.strip_suffix(')')
            {
                task_markdown(
                    &mut out,
                    TaskDisplay {
                        name: &format!("Task {number}"),
                        text: sentence,
                        owner,
                        needs,
                        after,
                        done,
                        risk,
                    },
                );
            } else {
                let _ = writeln!(
                    out,
                    "- [ ] Task {number}\n\n  > {sentence}\n\n  (owner: {metadata}"
                );
            }
        } else {
            let _ = writeln!(out, "{line}");
        }
    }
    append_review_evidence(&mut out, &report.review_log, &report.must_have_log);
    for stage in &report.decisions {
        let heading = if stage["stage"] == "Revising" {
            "Changes after review"
        } else {
            "Last must-haves"
        };
        let Some(decisions) = stage["decisions"].as_array() else {
            continue;
        };
        if decisions.is_empty() {
            continue;
        }
        let _ = writeln!(out, "\n### {heading}\n");
        for (index, decision) in decisions.iter().enumerate() {
            let verdict = if decision["verdict"] == "accept" {
                "Accepted"
            } else {
                "Not accepted"
            };
            let _ = writeln!(out, "Review decision {}: {verdict}\n", index + 1);
            super::readable::verbatim(
                &mut out,
                decision["reason"].as_str().unwrap_or("No reason recorded."),
            );
        }
    }
    out
}

/// Retain accepted review text, including invalid quotations as warnings rather
/// than silently dropping them. Transport references never become document text.
pub(crate) fn append_review_evidence(
    out: &mut String,
    reviews: &[serde_json::Value],
    must_haves: &[serde_json::Value],
) {
    let mut evidence = String::new();
    for (title, entries) in [
        ("Accepted review evidence", reviews),
        ("Accepted final requirements evidence", must_haves),
    ] {
        if entries.is_empty() {
            continue;
        }
        let _ = writeln!(evidence, "\n### {title}\n");
        for (index, log) in entries.iter().enumerate() {
            let entry = &log["entry"];
            let author = log["author"].as_str().unwrap_or("Member");
            let _ = writeln!(evidence, "\n#### Review {} by {author}\n", index + 1);
            if log["quoteValid"] == false {
                evidence.push_str("The supplied quotation did not match the reviewed document; it is not anchored evidence.\n\n");
            }
            if let Some(lens) = entry["lens"].as_str() {
                let _ = writeln!(
                    evidence,
                    "Review perspective: {}\n",
                    squad_protocol::human::humanize(lens)
                );
            }
            for (field, label) in [
                ("quote", "Supplied quotation"),
                ("comment", "Comment"),
                ("proposed", "Proposed change"),
                ("build", "Build readback"),
                ("text", "Proposed requirement"),
                ("why", "Rationale"),
                ("ownerRole", "Proposed owner"),
                ("risk", "Risk"),
            ] {
                if let Some(text) = entry[field].as_str().filter(|text| !text.trim().is_empty()) {
                    let _ = writeln!(evidence, "{label}:\n");
                    super::readable::verbatim(&mut evidence, text);
                }
            }
        }
    }
    if !evidence.is_empty() && !out.trim_end().ends_with(evidence.trim_end()) {
        out.push_str(&evidence);
    }
}

/// Summarize retained findings once, without source IDs or repeated occurrences.
pub fn readable_risks(material: &str) -> String {
    let mut finding_names = BTreeMap::<String, std::collections::BTreeSet<String>>::new();
    for chunk in material.split("\nSaved evidence ").skip(1) {
        if let Some((_, raw)) = chunk.split_once('\n')
            && let Some(Ok(finding)) = serde_json::Deserializer::from_str(raw)
                .into_iter::<serde_json::Value>()
                .next()
            && let (Some(id), Some(title)) =
                (finding["id"].as_str(), finding["detail"]["title"].as_str())
        {
            finding_names.insert(id.into(), [format!("the finding “{title}”")].into());
        }
    }
    let mut addressed = Vec::new();
    let mut open = Vec::new();
    let mut sources = String::new();
    let excerpts = material.contains("[Context-sized extractive summary:");
    for (index, chunk) in material.split("\nSaved evidence ").skip(1).enumerate() {
        let Some((_, raw)) = chunk.split_once('\n') else {
            continue;
        };
        let mut stream = serde_json::Deserializer::from_str(raw).into_iter::<serde_json::Value>();
        let Some(Ok(finding)) = stream.next() else {
            continue;
        };
        if excerpts {
            let _ = writeln!(
                sources,
                "\n### Imported finding excerpt {}\n\nExact admitted excerpt; complete originals remain in the saved plan/finding ledger.\n",
                index + 1
            );
            let detail = &finding["detail"];
            let mut prose = Vec::new();
            for key in ["title", "exploit", "text", "evidence", "mitigation"] {
                if let Some(text) = detail[key].as_str().filter(|text| !text.is_empty()) {
                    prose.push(text.to_owned());
                }
            }
            if let Some(occurrences) = detail["occurrences"].as_array() {
                for occurrence in occurrences {
                    if let Some(text) = occurrence["evidence"].as_str() {
                        prose.push(text.to_owned());
                    }
                }
            }
            if let Some(handling) = finding["handling"].as_str() {
                prose.push(handling.to_owned());
            }
            super::readable::verbatim(&mut sources, &prose.join("\n\n"));
        }
        let detail = &finding["detail"];
        let title = detail["title"].as_str().unwrap_or("Retained risk");
        let evidence = detail["exploit"]
            .as_str()
            .or_else(|| detail["occurrences"][0]["evidence"].as_str())
            .unwrap_or("Review before release.");
        let mut members = std::collections::BTreeSet::new();
        if let Some(occurrences) = detail["occurrences"].as_array() {
            for occurrence in occurrences {
                if let Some(member) = occurrence["member"].as_str() {
                    members.insert(member);
                }
            }
        }
        if let Some(member) = detail["raisedBy"].as_str() {
            members.insert(member);
        }
        let who = if members.is_empty() {
            String::new()
        } else {
            format!(
                " Raised by {}.",
                members.into_iter().collect::<Vec<_>>().join(", ")
            )
        };
        let handling = finding["handling"]
            .as_str()
            .unwrap_or("Unresolved; verify before release.");
        let caption = format!(
            "**{}:** {}",
            super::readable::inline(title),
            super::readable::inline(evidence)
        );
        let source_note = if excerpts {
            format!(
                " [Source excerpt {}](#imported-finding-excerpt-{}) (partial title/mitigation as supplied; verify the complete saved finding before implementation).",
                index + 1,
                index + 1
            )
        } else {
            String::new()
        };
        let line = format!(
            "- {caption}{who} {}{source_note}\n",
            super::readable::inline(handling)
        );
        let line = task_prose(&line, &finding_names);
        let target = if finding["status"].as_str() == Some("fixed") {
            &mut addressed
        } else {
            &mut open
        };
        if !target.contains(&line) {
            target.push(line);
        }
    }
    if addressed.is_empty() && open.is_empty() {
        return String::new();
    }
    format!(
        "\n## Risks addressed\n{}\n## Risks still open\n{}{sources}",
        if addressed.is_empty() {
            "- None recorded.\n".into()
        } else {
            addressed.concat()
        },
        if open.is_empty() {
            "- No unresolved imported findings recorded. This does not resolve other open questions or task risks.\n".into()
        } else {
            open.concat()
        }
    )
}

/// Complete accepted source plans for a deterministic, unjudged assembly.
/// IDs bind typed relationships here; authored fields remain exact quotations.
pub fn source_tree_evidence(
    trees: &serde_json::Value,
    authors: &BTreeMap<String, String>,
    done: &BassAckwardsPrdDone,
) -> Result<String, serde_json::Error> {
    #[derive(serde::Deserialize)]
    struct SourceTree {
        label: String,
        tree: BassAckwardsPrdTree,
    }
    let trees: Vec<SourceTree> = serde_json::from_value(trees.clone())?;
    let mut out = String::from(
        "\n### Assembly disclosure and complete source trees\n\nThis specification was assembled without a judge merge. No judge consensus is claimed. The complete accepted source plans below retain the original tasks, owners, preconditions, risks and relationships. These are proposed plans, not completed work.\n",
    );
    for (tree_index, source) in trees.iter().enumerate() {
        let number = tree_index + 1;
        let author = authors
            .get(&source.label)
            .map(String::as_str)
            .unwrap_or("Author not recorded");
        let _ = writeln!(out, "\n#### Source tree {number} by {author}\n");
        let names: BTreeMap<_, _> = source
            .tree
            .nodes
            .iter()
            .enumerate()
            .map(|(index, node)| {
                (
                    node.node_id.as_str(),
                    format!("Tree {number} source task {}", index + 1),
                )
            })
            .collect();
        for node in &source.tree.nodes {
            let _ = writeln!(out, "\n##### {}\n", names[node.node_id.as_str()]);
            for (label, text) in [
                ("Deliverable", &node.deliverable),
                ("Precondition", &node.precondition),
                ("Owner", &node.owner_role),
                ("Risk", &node.risk),
            ] {
                let _ = writeln!(out, "{label}:\n");
                if text.trim().is_empty() {
                    out.push_str("None specified.\n\n");
                } else {
                    super::readable::verbatim(&mut out, text);
                }
            }
            let parent = node
                .parent
                .as_deref()
                .map(|id| {
                    names
                        .get(id)
                        .map(String::as_str)
                        .unwrap_or("Unrecorded parent")
                })
                .unwrap_or("No parent");
            let serves = node
                .serves
                .iter()
                .map(|id| {
                    done.items
                        .iter()
                        .position(|item| item.id == *id)
                        .map(|index| format!("Done item {}", index + 1))
                        .unwrap_or_else(|| "Unrecorded acceptance check".into())
                })
                .collect::<Vec<_>>()
                .join(", ");
            let _ = writeln!(
                out,
                "Parent deliverable: {parent}\n\nServes: {}\n",
                if serves.is_empty() {
                    "None recorded"
                } else {
                    &serves
                }
            );
        }
        let _ = writeln!(
            out,
            "Proposed reach to the starting context: {}.\n",
            if source.tree.reaches_today {
                "yes"
            } else {
                "no"
            }
        );
        if let Some(gap) = source
            .tree
            .gap_note
            .as_deref()
            .filter(|text| !text.trim().is_empty())
        {
            out.push_str("Author's remaining gap:\n\n");
            super::readable::verbatim(&mut out, gap);
        }
        for (index, assumption) in source.tree.today_assumptions.iter().enumerate() {
            let _ = writeln!(out, "Starting-context assumption {}:\n", index + 1);
            if assumption.trim().is_empty() {
                out.push_str("None specified.\n\n");
            } else {
                super::readable::verbatim(&mut out, assumption);
            }
        }
    }
    Ok(out)
}
