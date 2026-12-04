//! Durable, session-local provenance for guided plan work. No room history is copied.
use crate::{
    app::App,
    now_what::{Action, ResultPlan},
};
use serde::{Deserialize, Serialize};
use squad_protocol::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChainFile {
    pub markdown: String,
    pub path: PathBuf,
    pub label: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChainFinding {
    pub id: String,
    pub source: PathBuf,
    pub detail: String,
    pub fixed: bool,
    pub handling: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlanChain {
    #[serde(default)]
    pub references: Option<crate::followup_sources::ChainReferences>,
    pub id: EventId,
    pub question: String,
    pub files: Vec<ChainFile>,
    pub plan: String,
    pub plan_label: String,
    pub findings: Vec<ChainFinding>,
}
impl PlanChain {
    pub fn verify_files(&self) -> Result<(), String> {
        for file in &self.files {
            let actual = std::fs::read_to_string(&file.path).map_err(|_| format!("Missing saved {}. Restore {} and retry; Esc: leave; start a new plan from a file.", file.label, crate::startup::path_line(&file.path, 32)))?;
            if actual != file.markdown {
                return Err(format!(
                    "Saved {} changed. Restore {} and retry, or Esc: leave and start a new plan from the edited file.",
                    file.label,
                    crate::startup::path_line(&file.path, 32)
                ));
            }
        }
        Ok(())
    }
    pub fn surviving(&self) -> usize {
        self.findings.iter().filter(|f| !f.fixed).count()
    }
    pub fn fixed(&self) -> usize {
        self.findings.iter().filter(|f| f.fixed).count()
    }
    pub fn finding_summary(&self) -> String {
        format!(
            "{} surviving {}, {} fixed",
            self.surviving(),
            if self.surviving() == 1 {
                "finding"
            } else {
                "findings"
            },
            self.fixed()
        )
    }
    pub fn nancy_finding_summary(&self, source: &std::path::Path) -> String {
        let current = self
            .findings
            .iter()
            .filter(|finding| finding.source == source && !finding.fixed)
            .count();
        let earlier = self.surviving().saturating_sub(current);
        format!(
            "{} in the plan chain. This Nancy stage: {current} open reasons; {earlier} earlier {} retained.",
            self.finding_summary(),
            if earlier == 1 {
                "finding is"
            } else {
                "findings are"
            }
        )
    }
    pub fn using(&self) -> String {
        format!("Using: {}, {}", self.plan_label, self.finding_summary())
    }
    pub fn summary(&self) -> String {
        let mut labels = Vec::new();
        for f in &self.files {
            if !labels.contains(&f.label) {
                labels.push(f.label.clone());
            }
        }
        let findings = self.findings.len();
        if findings > 0 {
            labels.push(format!(
                "{findings} finding{}",
                if findings == 1 { "" } else { "s" }
            ));
        }
        if labels.is_empty() {
            "Saved so far: nothing yet".into()
        } else {
            format!("Saved so far: {}", labels.join(", "))
        }
    }
    pub fn material(&self) -> String {
        let mut out = format!(
            "Original question:\n{}\n\nCurrent best version ({}):\n{}\n\nFinding ledger (fixed, surviving and deliberately accepted):\n",
            self.question, self.plan_label, self.plan
        );
        for f in &self.findings {
            out.push_str(&format!(
                "\n[{}] {}\nStatus: {}\nHandling: {}\nSaved evidence: {}\n",
                f.id,
                f.detail,
                if f.fixed {
                    "fixed"
                } else {
                    "surviving or accepted; retain in the specification"
                },
                f.handling,
                f.source.display()
            ));
        }
        out.push_str("\nFiles in this plan chain:\n");
        for f in &self.files {
            out.push_str(&format!("- {}: {}\n", f.label, f.path.display()));
        }
        out.push_str("Preserve accepted risks and their rationale. Do not silently drop unresolved findings; list unknown handling as an open requirement with a verification step.\n");
        out
    }
    fn add_finding(
        &mut self,
        path: &std::path::Path,
        detail: String,
        fixed: bool,
        handling: String,
    ) {
        // Re-saving a result is idempotent; separately raised findings retain their source.
        if self
            .findings
            .iter()
            .any(|f| f.source == path && f.detail == detail)
        {
            return;
        }
        self.findings.push(ChainFinding {
            id: format!("F{}", self.findings.len() + 1),
            source: path.into(),
            detail,
            fixed,
            handling,
        });
    }
}
/// Record facts from typed reports; never infer that generating a patch fixed a risk.
pub fn record(
    result: &mut ResultPlan,
    blow: Option<blow_it_up::BlowItUpReport>,
    nancy: Option<negative_nancy::NegativeNancyReport>,
) {
    let Some(saved) = &result.saved else {
        return;
    };
    let fallback_findings = (blow.is_none() && nancy.is_none())
        .then(|| result.findings.clone())
        .flatten();
    let chain = result.chain.get_or_insert_with(|| PlanChain {
        references: None,
        id: EventId::new(),
        question: result.question.clone(),
        files: vec![],
        plan: result
            .plan
            .clone()
            .unwrap_or_else(|| saved.markdown.clone()),
        plan_label: "plan".into(),
        findings: vec![],
    });
    let label = match result.action {
        Some(Action::Patch) => "patched plan",
        Some(Action::Prd) => "PRD",
        Some(Action::Nancy) => "nancy",
        Some(Action::BlowUp) => "attack",
        Some(Action::Forge) => "forged plan",
        Some(Action::Ask) => "champion reply",
        _ if result.kind == ContestKind::BassAckwardsPrd => "PRD",
        _ if result.kind == ContestKind::NegativeNancy => "nancy",
        _ if result.kind == ContestKind::BlowItUp => "attack",
        _ => "plan",
    };
    if !chain.files.iter().any(|f| f.path == saved.path) {
        chain.files.push(ChainFile {
            markdown: saved.markdown.clone(),
            path: saved.path.clone(),
            label: label.into(),
        });
    }
    if chain.findings.is_empty()
        && let Some(detail) = fallback_findings
    {
        chain.add_finding(
            &saved.path,
            detail,
            false,
            "Survived the attack; not yet resolved.".into(),
        );
    }
    if let Some(report) = blow {
        for f in report.findings {
            let mut detail = serde_json::to_value(&f.finding).expect("serializable finding");
            let names = report
                .provenance
                .iter()
                .filter(|p| f.finding.source_vector_ids.contains(&p.vector_id))
                .map(|p| p.attacker.to_string())
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>()
                .join(", ");
            if !names.is_empty() {
                detail["raisedBy"] = names.into();
            }
            chain.add_finding(
                &saved.path,
                serde_json::to_string_pretty(&detail).expect("serializable finding"),
                false,
                "Survived the attack; not yet resolved by a revision.".into(),
            );
        }
    }
    if let Some(report) = nancy {
        chain.plan = report.finished.revised_plan;
        chain.plan_label = "revised plan".into();
        for reason in report.reasons {
            let handling = report
                .revision
                .dispositions
                .iter()
                .find(|d| d.reason_id == reason.reason_id)
                .map(|d| d.why.to_string())
                .unwrap_or_else(|| "Raised after revision; not yet handled.".into());
            chain.add_finding(
                &saved.path,
                serde_json::to_string_pretty(&reason).expect("serializable reason"),
                reason.status == negative_nancy::ReasonStatus::FixedByRevision,
                handling,
            );
        }
    } else if !matches!(label, "attack" | "nancy" | "champion reply") {
        chain.plan = result
            .plan
            .clone()
            .unwrap_or_else(|| saved.markdown.clone());
        chain.plan_label = match label {
            "PRD" => "PRD",
            "patched plan" => "patched plan",
            "forged plan" => "forged plan",
            _ => "plan",
        }
        .into();
    } else if label == "nancy"
        && let Some(plan) = &result.plan
    {
        chain.plan.clone_from(plan);
        chain.plan_label = "revised plan".into();
    }
    if label == "patched plan" {
        for f in &mut chain.findings {
            if f.fixed {
                continue;
            }
            let prefix = format!("[{}]", f.id);
            if let Some(line) = result
                .plan
                .as_deref()
                .unwrap_or(&saved.markdown)
                .lines()
                .find(|l| l.trim_start().starts_with(&prefix))
            {
                let disposition = line.trim_start()[prefix.len()..].trim();
                if disposition.to_ascii_lowercase().starts_with("fixed:") {
                    f.fixed = true;
                    f.handling = disposition.into();
                } else if disposition.to_ascii_lowercase().starts_with("accepted:") {
                    f.handling = format!(
                        "accepted: {}",
                        disposition
                            .split_once(':')
                            .map_or("", |(_, why)| why)
                            .trim()
                    );
                }
            }
            if !f.fixed
                && !f.handling.starts_with("accepted:")
                && !f.handling.contains(&format!(
                    "Review the revision in {}",
                    crate::startup::path_line(&saved.path, 32)
                ))
            {
                f.handling = format!(
                    "Review the revision in {}; no explicit fixed/accepted disposition was supplied. Previous evidence: {}",
                    crate::startup::path_line(&saved.path, 32),
                    f.handling
                );
            }
        }
    }
    // Keep the same current plan and risk ledger for subsequent attacks and patches.
    result.plan = Some(chain.plan.clone());
    result.findings = (chain.surviving() > 0).then(|| chain.material());
}
#[derive(Serialize, Deserialize)]
struct Manifest {
    version: u32,
    session: Option<String>,
    result: Option<ResultPlan>,
    lineage: Option<(ResultPlan, Action)>,
    pending_reply: Option<(MessageId, EventId)>,
    #[serde(default)]
    pending_request: Option<Request>,
    #[serde(default)]
    prd_recovery: crate::followup_recovery::PrdRecoveryState,
    #[serde(default)]
    failure_progress: crate::stage_failure_progress::FailureProgress,
    #[serde(default)]
    retry_save: Option<(ContestId, crate::save::SaveJob)>,
    seen: BTreeSet<(ContestId, u64)>,
    saved: BTreeMap<ContestId, crate::save::SavedResult>,
    chains: BTreeMap<EventId, PlanChain>,
}
impl App {
    pub fn configure_plan_chains(&mut self, data_dir: &std::path::Path) {
        let path = data_dir.join("plan-chains.json");
        self.now_what.chain_path = Some(path.clone());
        let load = || -> Result<Option<Manifest>, String> {
            let bytes = match std::fs::read(&path) {
                Ok(b) => b,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
                Err(_) => return Err("Cannot read the plan-chain manifest".into()),
            };
            let m: Manifest = serde_json::from_slice(&bytes)
                .map_err(|_| "Cannot parse the plan-chain manifest")?;
            if m.version != 1 || m.session != self.session_id {
                return Err("Plan-chain version or session does not match".into());
            }
            Ok(Some(m))
        };
        match load() {
            Ok(Some(m)) => {
                self.now_what.result = m.result;
                self.now_what.lineage = m.lineage;
                self.now_what.pending_reply = m.pending_reply;
                self.now_what.pending_request = m.pending_request;
                self.now_what.prd_recovery = m.prd_recovery;
                self.now_what.failure_progress = m.failure_progress;
                self.now_what.retry_save = m.retry_save;
                self.now_what.retry_save_requested = self.now_what.retry_save.is_some();
                self.now_what.seen = m.seen;
                self.now_what.saved = m.saved;
                self.now_what.chains = m.chains;
            }
            Ok(None) => (),
            Err(e) => {
                self.now_what.chain_error = Some(format!(
                    "{e}. Choose a fresh chain, inspect the folder, or leave."
                ));
                self.show_chain_recovery();
            }
        }
    }
    pub(crate) fn show_chain_recovery(&mut self) {
        use crate::widgets::menu::{Menu, OptionRow};
        let option = |key, label: &str, description: &str, action| OptionRow {
            key,
            label: label.into(),
            compact_label: Some(label.into()),
            description: description.into(),
            price: Some("free".into()),
            action,
        };
        self.now_what.menu = Some(Menu::new(
            vec![
                "Saved plan chain could not be loaded".into(),
                self.now_what.chain_error.clone().unwrap_or_default(),
            ],
            vec![
                option(
                    'f',
                    "Start a fresh chain from this result",
                    "Preserve the bad file and enable follow-ups again.",
                    Action::FreshChain,
                ),
                option(
                    'o',
                    "Open the file's folder path",
                    "Show the folder path to inspect the saved file.",
                    Action::ChainFolder,
                ),
                option(
                    'q',
                    "Leave",
                    "Return to the room without changing the file.",
                    Action::Leave,
                ),
            ],
            2,
        ));
        let menu = self.now_what.menu.as_mut().unwrap();
        menu.folded_primary = Some(menu.selected);
        menu.hint = "↓ Enter · q/Esc room · Ctrl+C quit · F1 help".into();
        self.dirty = true;
    }
    pub(crate) fn recover_plan_chain(&mut self, action: Action) {
        match action {
            Action::FreshChain => {
                let Some(path) = self.now_what.chain_path.clone() else {
                    return;
                };
                let stamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos();
                let bad = path.with_file_name(format!("plan-chains.json.bad-{stamp}"));
                if let Err(error) = std::fs::rename(&path, &bad) {
                    self.now_what.chain_error = Some(format!(
                        "Cannot preserve the file: {error}. Choose retry, folder, or leave."
                    ));
                    self.show_chain_recovery();
                    return;
                }
                self.now_what.chain_error = None;
                self.now_what.chains.clear();
                if let Some(result) = &mut self.now_what.result {
                    // The visible result's committed references remain valid even
                    // when the unrelated on-disk chain manifest is unreadable.
                    let references = result.chain.as_ref().and_then(|c| c.references.clone());
                    result.chain = None;
                    record(result, None, None);
                    if let Some(chain) = &mut result.chain {
                        chain.references = references;
                    }
                }
                self.notice = Some(format!(
                    "Previous chain preserved at {}. Choose a follow-up or leave.",
                    crate::startup::path_line(&bad, 36)
                ));
                if let Err(error) = self.persist_plan_chains() {
                    self.notice = Some(error);
                }
                self.now_what.menu = None;
                self.refresh_chain_references();
                self.rebuild_now_what();
            }
            Action::ChainFolder => {
                self.notice = Some(format!(
                    "Folder: {} · [f] fresh chain · [q]/Esc leave",
                    self.now_what
                        .chain_path
                        .as_ref()
                        .and_then(|p| p.parent())
                        .unwrap_or_else(|| std::path::Path::new("."))
                        .display()
                ));
                if let Some(menu) = &mut self.now_what.menu {
                    menu.title.truncate(2);
                    menu.title.push(self.notice.clone().expect("folder notice"));
                }
            }
            Action::Leave => {
                self.now_what.menu = None;
                self.focus_input = true;
            }
            _ => self.show_chain_recovery(),
        }
        self.dirty = true;
    }
    pub fn persist_plan_chains(&mut self) -> Result<(), String> {
        let Some(path) = &self.now_what.chain_path else {
            return Ok(());
        };
        if let Some(error) = &self.now_what.chain_error {
            return Err(error.clone());
        }
        if let Some(chain) = self.now_what.result.as_ref().and_then(|r| r.chain.clone()) {
            self.now_what.chains.insert(chain.id, chain);
        }
        let manifest = Manifest {
            version: 1,
            session: self.session_id.clone(),
            result: self.now_what.result.clone(),
            lineage: self.now_what.lineage.clone(),
            pending_reply: self.now_what.pending_reply,
            pending_request: self.now_what.pending_request.clone(),
            prd_recovery: self.now_what.prd_recovery.clone(),
            failure_progress: self.now_what.failure_progress.clone(),
            retry_save: self.now_what.retry_save.clone(),
            seen: self.now_what.seen.clone(),
            saved: self.now_what.saved.clone(),
            chains: self.now_what.chains.clone(),
        };
        let save = || -> std::io::Result<()> {
            use std::io::Write;
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let temp = path.with_extension(format!("{}.tmp", EventId::new()));
            let result = (|| {
                let mut options = std::fs::OpenOptions::new();
                options.write(true).create_new(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    options.mode(0o600);
                }
                let mut file = options.open(&temp)?;
                file.write_all(&serde_json::to_vec_pretty(&manifest)?)?;
                file.sync_all()?;
                std::fs::rename(&temp, path)?;
                Ok(())
            })();
            if result.is_err() {
                let _ = std::fs::remove_file(temp);
            }
            result
        };
        save().map_err(|_| "Chain not saved. [s] retry saving · Esc: prompt · Ctrl+C: exit".into())
    }
    /// Restore admission intent without automatically submitting it again.
    pub fn restore_plan_chain_intent(&mut self) {
        let message_id = match self.now_what.pending_request.as_ref() {
            Some(Request::FreshMessage { input, .. }) => input.message_id,
            Some(
                Request::FollowupStart { request_id, .. }
                | Request::FollowupApprove { request_id, .. },
            ) => request_id.to_string().parse().expect("same UUID"),
            _ => return,
        };
        let request_id: EventId = message_id.to_string().parse().expect("same UUID");
        if self
            .session
            .snapshot
            .preflights
            .iter()
            .any(|plan| self.restored_followup_review_matches(plan))
        {
            self.recovery_review = true;
            return;
        }
        if self.session.snapshot.events.iter().any(|e| {
            matches!(&e.content, EnvelopePayload::UserMessage(m) if m.input.message_id == message_id)
                || e.base.correlation_id == request_id && matches!(&e.content,
                    EnvelopePayload::BassAckwardsPrdSetup(_) | EnvelopePayload::BassAckwardsPrdState(_) |
                    EnvelopePayload::ContestPreflight(ContestPreflight {kind: ContestKind::BassAckwardsPrd, ..}))
        }) { return; }
        self.now_what.pending_request = None;
        self.now_what.lineage = None;
        self.now_what.pending_reply = None;
        if let Some(result) = &mut self.now_what.result {
            result.error =
                Some("That follow-up was not started. Choose it again, or [q] leave.".into());
        }
        if let Err(error) = self.persist_plan_chains() {
            self.notice = Some(error);
        }
    }
    pub fn begin_plan_chain(&mut self) -> bool {
        if let Err(error) = self.persist_plan_chains() {
            self.notice = Some(error.replace("[s] retry saving", "[Enter] retry"));
            return false;
        }
        let prior = (
            self.now_what.result.take(),
            self.now_what.lineage.take(),
            self.now_what.pending_reply.take(),
            self.now_what.menu.take(),
            self.now_what.pending_request.take(),
            self.now_what.retry_save.take(),
        );
        if let Err(error) = self.persist_plan_chains() {
            self.now_what.result = prior.0;
            self.now_what.lineage = prior.1;
            self.now_what.pending_reply = prior.2;
            self.now_what.menu = prior.3;
            self.now_what.pending_request = prior.4;
            self.now_what.retry_save = prior.5;
            self.notice = Some(error.replace("[s] retry saving", "[Enter] retry"));
            return false;
        }
        self.now_what.retry_save_requested = false;
        self.now_what.overrides = None;
        self.now_what.blocked_action = None;
        self.now_what.unavailable_actions.clear();
        true
    }
}

/// The model's disposition tags remain in the room evidence; the saved patch
/// presents each risk once by title instead of exposing its internal ledger ID.
pub fn patch_document(text: &str, chain: Option<&PlanChain>) -> String {
    patch_document_with_metadata(text, chain, &Default::default())
}

pub fn patch_document_with_metadata(
    text: &str,
    chain: Option<&PlanChain>,
    meta: &squad_core::export::result::ResultMeta,
) -> String {
    let mut body = Vec::new();
    let mut ledger = String::new();
    let mut dispositions = BTreeMap::new();
    let eligible: std::collections::BTreeSet<_> = squad_protocol::disposition_lines(text)
        .map(|line| line.as_ptr() as usize)
        .collect();
    for line in text.split_inclusive('\n') {
        if eligible.contains(&(line.as_ptr() as usize))
            && let Some((id, handling)) = line
                .trim()
                .strip_prefix('[')
                .and_then(|l| l.split_once(']'))
            && id
                .strip_prefix('F')
                .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
            && chain.is_none_or(|chain| chain.findings.iter().any(|finding| finding.id == id))
            && (handling.trim().starts_with("fixed:") || handling.trim().starts_with("accepted:"))
        {
            dispositions.insert(id.to_owned(), handling.trim().to_owned());
        } else {
            body.push(line);
        }
    }
    if let Some(chain) = chain {
        for (index, finding) in chain.findings.iter().enumerate() {
            let detail = serde_json::from_str::<serde_json::Value>(&finding.detail)
                .unwrap_or_else(|_| serde_json::json!({"title":finding.detail}));
            let handling = dispositions.get(&finding.id).unwrap_or(&finding.handling);
            let record = serde_json::json!({"detail":detail,"status":if finding.fixed || handling.starts_with("fixed:") {"fixed"} else {"surviving"},"handling":handling});
            ledger.push_str(&format!("\nSaved evidence {index}:\n{record}\n"));
        }
    } else {
        for (index, handling) in dispositions.values().enumerate() {
            let record = serde_json::json!({"detail":{"title":"Retained risk"},"status":if handling.starts_with("fixed:") {"fixed"} else {"surviving"},"handling":handling});
            ledger.push_str(&format!("\nSaved evidence {index}:\n{record}\n"));
        }
    }
    let body = body.concat();
    let answer = if body.is_empty() {
        "No revised plan text was supplied.\n".into()
    } else {
        squad_core::export::result::literal_answer(&body)
    };
    let mut frozen = String::new();
    if let Some(inputs) = &meta.frozen_inputs {
        frozen.push_str("\n## Frozen inputs\n\n");
        frozen.push_str(inputs);
    } else if let Some(chain) = chain {
        frozen.push_str("\n## Frozen inputs\n\n");
        for (label, source) in [
            ("Original question", &chain.question),
            ("Original plan", &chain.plan),
        ] {
            frozen.push_str(&format!("### {label}\n\n"));
            if source.is_empty() {
                frozen.push_str("Unavailable in the saved record.\n\n");
            } else {
                frozen.push_str(&squad_core::export::result::literal_answer(source));
            }
        }
        for (index, finding) in chain.findings.iter().enumerate() {
            let detail = serde_json::from_str::<serde_json::Value>(&finding.detail).ok();
            let evidence = detail
                .as_ref()
                .and_then(|detail| detail["occurrences"].as_array());
            if let Some(evidence) = evidence {
                for (occurrence, entry) in evidence.iter().enumerate() {
                    if let Some(text) = entry["evidence"].as_str() {
                        frozen.push_str(&format!(
                            "Finding {} recorded observation {}\n\n",
                            index + 1,
                            occurrence + 1
                        ));
                        frozen.push_str(&squad_core::export::result::literal_answer(text));
                    }
                }
            }
        }
    }
    format!(
        "# Patched plan\n{}\n\nAccepted revision of the source plan.\nThe complete revision and retained risks follow.\n\n## Full result\n\n{}\n{}{frozen}",
        meta.provenance.line(),
        answer,
        squad_core::export::bass_ackwards_prd::readable_risks(&ledger)
    )
}
