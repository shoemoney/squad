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
            let actual = std::fs::read_to_string(&file.path).map_err(|_| format!("Missing saved {}. Restore {} and retry; Esc: leave; start a new plan from a file.", file.label, file.path.display()))?;
            if actual != file.markdown {
                return Err(format!(
                    "Saved {} changed. Restore {} and retry, or Esc: leave and start a new plan from the edited file.",
                    file.label,
                    file.path.display()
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
    pub fn using(&self) -> String {
        format!(
            "Using: {}, {} surviving findings, {} fixed",
            self.plan_label,
            self.surviving(),
            self.fixed()
        )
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
            labels.push(format!("{findings} findings"));
        }
        format!("Saved so far: {}", labels.join(", "))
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
            chain.add_finding(
                &saved.path,
                serde_json::to_string_pretty(&f.finding).expect("serializable finding"),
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
            if let Some(line) = saved
                .markdown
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
                && !f
                    .handling
                    .contains(&format!("Review the revision in {}", saved.path.display()))
            {
                f.handling = format!(
                    "Review the revision in {}; no explicit fixed/accepted disposition was supplied. Previous evidence: {}",
                    saved.path.display(),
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
                self.now_what.seen = m.seen;
                self.now_what.saved = m.saved;
                self.now_what.chains = m.chains;
            }
            Ok(None) => (),
            Err(e) => {
                self.now_what.chain_error = Some(format!(
                    "{e}. Preserve this file; repair it or start a new session. Esc: prompt · Ctrl+C: exit"
                ));
                self.notice.clone_from(&self.now_what.chain_error);
            }
        }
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
    pub fn begin_plan_chain(&mut self) -> bool {
        if let Err(error) = self.persist_plan_chains() {
            self.notice = Some(error);
            return false;
        }
        self.now_what.result = None;
        self.now_what.lineage = None;
        self.now_what.pending_reply = None;
        self.now_what.menu = None;
        if let Err(error) = self.persist_plan_chains() {
            self.notice = Some(error);
            return false;
        }
        true
    }
}
