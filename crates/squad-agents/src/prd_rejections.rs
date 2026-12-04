//! Private, bounded reply evidence independent of repair authorization.
//! Raw replies never enter events, exports, provider requests or diagnostics.
use serde_json::{Value, json};
use squad_protocol::*;
use std::{
    io,
    path::{Path, PathBuf},
    sync::Mutex,
};

pub const BODY_LIMIT: usize = 64 * 1024;
const RULE_LIMIT: usize = 64 * 1024;

fn bounded(text: &str, limit: usize) -> (String, bool) {
    let mut end = text.len().min(limit);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    (text[..end].to_owned(), end < text.len())
}

#[derive(Clone)]
struct Reply {
    body: String,
    original_bytes: usize,
    truncated: bool,
    finish: Option<FinishReason>,
}

/// One sink per granted execution; its only cached reply is bounded.
pub struct Evidence {
    root: PathBuf,
    key: config::OpenRouterApiKey,
    work: WorkId,
    attempt: u32,
    model: String,
    kind: WorkKind,
    reply: Mutex<Option<Reply>>,
    rejection: Mutex<Option<Value>>,
}

impl Evidence {
    pub fn new(root: &Path, key: config::OpenRouterApiKey, grant: &ExecutionGrant) -> Self {
        Self::for_attempt(
            root,
            key,
            grant.work.work_id,
            grant.work.attempt,
            grant.binding.model.to_string(),
            grant.work.kind.clone(),
        )
    }

    pub fn for_attempt(
        root: &Path,
        key: config::OpenRouterApiKey,
        work: WorkId,
        attempt: u32,
        model: String,
        kind: WorkKind,
    ) -> Self {
        Self {
            root: root.to_owned(),
            key,
            work,
            attempt,
            model,
            kind,
            reply: Mutex::new(None),
            rejection: Mutex::new(None),
        }
    }

    /// Sanitized local pointer and checks only; never the rejected reply body.
    pub fn latest_rejection(&self) -> Option<Value> {
        self.rejection
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    pub fn enabled(&self) -> bool {
        matches!(
            self.kind,
            WorkKind::BassAckwardsPrdMerge | WorkKind::BassAckwardsPrdFinalize
        )
    }

    /// Transport already redacts reflected credentials; repeat the resolved
    /// config's exact-byte redaction for validation text and non-stream callers.
    pub fn remember(&self, body: &str, finish: FinishReason) {
        if !self.enabled() {
            return;
        }
        let original_bytes = body.len();
        let clean = self.key.redact(body);
        let (body, truncated) = bounded(&clean, BODY_LIMIT);
        *self
            .reply
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(Reply {
            body,
            original_bytes,
            truncated,
            finish: Some(finish),
        });
    }

    /// A disconnected or timed-out stream has no trustworthy finish reason.
    pub fn remember_partial(&self, body: &str) {
        self.remember(body, FinishReason::Stop);
        if let Some(reply) = self
            .reply
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_mut()
        {
            reply.finish = None;
        }
    }

    /// The returned summary can be placed in session errors. It contains rules
    /// and a local pointer, never the reply body. Archive failures stay explicit.
    pub fn reject(&self, layer: &str, rules: &[String], fallback_body: &str) -> Value {
        let rules = rules
            .iter()
            .map(|rule| self.key.redact(rule))
            .collect::<Vec<_>>();
        let (rule_text, rules_truncated) = bounded(&rules.join("\n"), RULE_LIMIT);
        let human = explanation(rules.first().map(String::as_str).unwrap_or(""));
        let reply = self
            .reply
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
            .unwrap_or_else(|| {
                let clean = self.key.redact(fallback_body);
                let (body, truncated) = bounded(&clean, BODY_LIMIT);
                Reply {
                    body,
                    original_bytes: fallback_body.len(),
                    truncated,
                    finish: None,
                }
            });
        let record = json!({
            "version":1, "workId":self.work, "attempt":self.attempt,
            "model":self.key.redact(&self.model), "kind":self.kind,
            "layer":layer, "finishReason":reply.finish,
            "rules":rule_text, "rulesTruncated":rules_truncated,
            "body":reply.body, "originalBytes":reply.original_bytes,
            "bodyTruncated":reply.truncated,
        });
        let filename = format!("{}-{}-{}.json", self.work, self.attempt, EventId::new());
        let path = self.root.join("rejections").join("prd").join(&filename);
        let saved = serde_json::to_vec_pretty(&record)
            .map_err(io::Error::other)
            .and_then(|bytes| write_private(&self.root, &filename, &bytes));
        let summary = match saved {
            Ok(()) => {
                json!({"path":path, "rules":rule_text, "rulesTruncated":rules_truncated, "explanation":human})
            }
            Err(error) => {
                json!({"path":null,"rules":rule_text,"rulesTruncated":rules_truncated,"explanation":human,
                "archiveError":format!("Private rejection evidence could not be saved ({:?})",error.kind())})
            }
        };
        *self
            .rejection
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(summary.clone());
        summary
    }
}

/// Human-visible pointer or explicit storage failure, with no raw reply data.
pub fn disclosure(summary: &Value) -> String {
    if let Some(path) = summary["path"].as_str() {
        format!(" Full cause and reply: {path}.")
    } else if let Some(error) = summary["archiveError"].as_str() {
        format!(" {error}.")
    } else {
        String::new()
    }
}

/// Preserve the existing work-error actions while adding local evidence.
pub fn recovery(summary: Value) -> RecoveryDecision {
    RecoveryDecision {
        options: vec![
            RecoveryOption {
                key: "m".into(),
                label: "Choose another model".into(),
                selected: true,
                action: RecoveryAction::Models,
                draft: None,
                entry_tokens: None,
            },
            RecoveryOption {
                key: "q".into(),
                label: "Keep the saved work and return".into(),
                selected: false,
                action: RecoveryAction::Cancel,
                draft: None,
                entry_tokens: None,
            },
        ],
        details: json!({"prdRejectionEvidence":summary}),
    }
}

/// Short human explanation alongside the exact machine rule in local evidence.
pub fn explanation(rule: &str) -> &'static str {
    if rule.contains("reply ended before completion") {
        "The provider stream ended before the complete reply arrived"
    } else if rule.contains("complete JSON") || rule.contains("JSON object") {
        "The reply did not contain one complete structured specification"
    } else if rule.contains("decision") {
        "The reply did not clearly accept or reject every proposed change"
    } else if rule.contains("depend") || rule.contains("cycle") {
        "The proposed task prerequisites are missing, out of order, or circular"
    } else if rule.contains("source") || rule.contains("provenance") || rule.contains("DoD") {
        "The reply refers to requirements or sources that cannot be verified"
    } else if rule.contains("changed") || rule.contains("remov") || rule.contains("reorder") {
        "The reply changed saved work without authorization"
    } else if rule.contains("word") || rule.contains("size") || rule.contains("maxItems") {
        "The reply exceeded the specification's size limits"
    } else {
        "The reply is missing required structure or a required build detail"
    }
}

#[cfg(unix)]
fn write_private(root: &Path, filename: &str, bytes: &[u8]) -> io::Result<()> {
    use rustix::fs::{Mode, OFlags, fstat, fsync, mkdirat, open, openat};
    use std::{io::Write, path::Component};
    // The trusted session root may have OS-managed ancestor aliases (for
    // example /var on macOS). Resolve those once; archive descendants remain
    // anchored no-follow operations. A symlink at the session root is refused.
    if !std::fs::symlink_metadata(root)?.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Unsafe evidence directory",
        ));
    }
    let root = std::fs::canonicalize(root)?;
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let mut dir = open(
        if root.is_absolute() { "/" } else { "." },
        flags,
        Mode::empty(),
    )?;
    for component in root.components() {
        match component {
            Component::RootDir | Component::CurDir => {}
            Component::Normal(name) => dir = openat(&dir, name, flags, Mode::empty())?,
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "Unsafe evidence directory",
                ));
            }
        }
    }
    for name in ["rejections", "prd"] {
        match mkdirat(&dir, name, Mode::from_raw_mode(0o700)) {
            Ok(()) => fsync(&dir)?,
            Err(rustix::io::Errno::EXIST) => {}
            Err(error) => return Err(error.into()),
        }
        dir = openat(&dir, name, flags, Mode::empty())?;
        if fstat(&dir)?.st_mode & 0o077 != 0 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Evidence directory is not private",
            ));
        }
    }
    let fd = openat(
        &dir,
        filename,
        OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::from_raw_mode(0o600),
    )?;
    let mut file = std::fs::File::from(fd);
    file.write_all(bytes)?;
    file.sync_all()?;
    fsync(&dir)?;
    Ok(())
}

#[cfg(not(unix))]
fn write_private(_root: &Path, _filename: &str, _bytes: &[u8]) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "Private rejection evidence is unavailable on this platform",
    ))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    fn sink(root: &Path, attempt: u32, kind: WorkKind) -> Evidence {
        let config = SquadConfig::load_with_env(
            &config::LoadOptions {
                env_file: None,
                data_dir: None,
                working_dir: root.to_owned(),
                config_dir: None,
                default_data_dir: root.to_owned(),
            },
            &std::collections::BTreeMap::from([(
                "OPENROUTER_API_KEY".into(),
                "fixture-secret-key".into(),
            )]),
        )
        .unwrap();
        Evidence::for_attempt(
            root,
            config.openrouter_api_key,
            WorkId::new(),
            attempt,
            "fixture/model".into(),
            kind,
        )
    }
    fn archived(summary: &Value) -> Value {
        serde_json::from_slice(&std::fs::read(summary["path"].as_str().unwrap()).unwrap()).unwrap()
    }
    #[test]
    fn schema_semantic_and_cutoff_replies_survive_exhausted_attempts() {
        let root = tempfile::tempdir().unwrap();
        let invalid_decisions = json!({"decisions":[{"ref":"H1", "verdict":"accept", "reason":"needed", "appliedTo":[], "removes":[]}], "edits":[]});
        let schema_rule = bass_ackwards_prd::validate_artifact("merge", &json!({}))
            .unwrap_err()
            .message;
        let semantic_rule = bass_ackwards_prd::validate_artifact("finalize", &invalid_decisions)
            .unwrap_err()
            .message;
        for (kind, raw, rule, finish) in [
            (
                WorkKind::BassAckwardsPrdMerge,
                "{}".into(),
                schema_rule,
                FinishReason::Stop,
            ),
            (
                WorkKind::BassAckwardsPrdFinalize,
                invalid_decisions.to_string(),
                semantic_rule,
                FinishReason::Stop,
            ),
            (
                WorkKind::BassAckwardsPrdFinalize,
                "{\"decisions\":[".into(),
                "The reply was not one complete JSON object".into(),
                FinishReason::Length,
            ),
        ] {
            for attempt in [1, 2, 3] {
                let evidence = sink(root.path(), attempt, kind.clone());
                evidence.remember(&raw, finish.clone());
                let summary =
                    evidence.reject("protocol", std::slice::from_ref(&rule), "wrong fallback");
                let saved = archived(&summary);
                assert_eq!(evidence.latest_rejection(), Some(summary.clone()));
                assert_eq!(saved["body"], raw);
                assert_eq!(saved["rules"], rule);
                assert_eq!(saved["attempt"], attempt);
                assert_eq!(saved["model"], "fixture/model");
                assert_eq!(saved["bodyTruncated"], false);
                assert_eq!(
                    saved["finishReason"],
                    serde_json::to_value(&finish).unwrap()
                );
                assert!(summary.get("body").is_none());
            }
        }
        assert_eq!(
            std::fs::read_dir(root.path().join("rejections/prd"))
                .unwrap()
                .count(),
            9
        );
    }
    #[test]
    fn incomplete_transport_reply_keeps_bytes_without_inventing_finish_reason() {
        let root = tempfile::tempdir().unwrap();
        let evidence = sink(root.path(), 2, WorkKind::BassAckwardsPrdFinalize);
        evidence.remember_partial("{\"decisions\":[");
        let summary = evidence.reject(
            "transport",
            &["The reply ended before completion: disconnected".into()],
            "",
        );
        let saved = archived(&summary);
        assert_eq!(saved["body"], "{\"decisions\":[");
        assert_eq!(saved["finishReason"], Value::Null);
        assert_eq!(saved["layer"], "transport");
        assert_eq!(
            summary["explanation"],
            "The provider stream ended before the complete reply arrived"
        );
        assert!(!summary.to_string().contains("decisions"));
    }

    #[test]
    fn private_evidence_bounds_utf8_redacts_and_preserves_full_rule() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let evidence = sink(root.path(), 3, WorkKind::BassAckwardsPrdMerge);
        let raw = format!("fixture-secret-key {}", "é".repeat(BODY_LIMIT));
        let rule = format!(
            "missing build detail {} fixture-secret-key",
            "a".repeat(1000)
        );
        evidence.remember(&raw, FinishReason::Stop);
        let summary = evidence.reject("quality", std::slice::from_ref(&rule), "");
        let saved = archived(&summary);
        assert_eq!(saved["originalBytes"], raw.len());
        assert_eq!(saved["bodyTruncated"], true);
        assert!(saved["body"].as_str().unwrap().len() <= BODY_LIMIT);
        assert_eq!(
            saved["rules"],
            rule.replace("fixture-secret-key", "[REDACTED]")
        );
        assert!(!saved.to_string().contains("fixture-secret-key"));
        let path = Path::new(summary["path"].as_str().unwrap());
        assert_eq!(
            std::fs::metadata(path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(
            std::fs::metadata(path.parent().unwrap())
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o700
        );
        let enormous_rule = "x".repeat(RULE_LIMIT + 1);
        let summary = evidence.reject("quality", &[enormous_rule], "");
        assert_eq!(summary["rulesTruncated"], true);
        assert_eq!(
            archived(&summary)["rules"].as_str().unwrap().len(),
            RULE_LIMIT
        );
    }
    #[test]
    fn evidence_refuses_symlinked_or_public_directories() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let root = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        symlink(outside.path(), root.path().join("rejections")).unwrap();
        let evidence = sink(root.path(), 3, WorkKind::BassAckwardsPrdFinalize);
        let summary = evidence.reject("protocol", &["missing decision".into()], "{}");
        assert!(summary["path"].is_null());
        assert!(summary["archiveError"].is_string());
        assert_eq!(std::fs::read_dir(outside.path()).unwrap().count(), 0);
        let linked_root = root.path().join("linked-session");
        symlink(outside.path(), &linked_root).unwrap();
        assert!(
            sink(&linked_root, 3, WorkKind::BassAckwardsPrdMerge).reject(
                "protocol",
                &["missing decision".into()],
                "{}"
            )["path"]
                .is_null()
        );
        std::fs::create_dir(outside.path().join("session")).unwrap();
        let alias = linked_root.join("session");
        let through_os_alias = sink(&alias, 3, WorkKind::BassAckwardsPrdMerge).reject(
            "protocol",
            &["missing decision".into()],
            "{}",
        );
        assert!(
            through_os_alias["path"].is_string(),
            "existing ancestor aliases must work, like /var on macOS"
        );
        std::fs::remove_file(root.path().join("rejections")).unwrap();
        std::fs::create_dir(root.path().join("rejections")).unwrap();
        std::fs::set_permissions(
            root.path().join("rejections"),
            std::fs::Permissions::from_mode(0o755),
        )
        .unwrap();
        assert!(evidence.reject("protocol", &["missing decision".into()], "{}")["path"].is_null());
    }
}
