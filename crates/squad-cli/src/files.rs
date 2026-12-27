//! Saved PRDs: `./squad-prds/<idea>/<idea>-<member>.prd.md`, never overwriting an earlier run.
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct OutputDir {
    pub path: PathBuf,
    /// Folder name, also the prefix of every file in it (`<idea>`, `<idea>-2`, ...).
    pub name: String,
}

impl OutputDir {
    /// Claim a fresh folder under `base/squad-prds`: the slug, else `slug-2`, `slug-3`, ...
    pub fn create(base: &Path, slug: &str) -> std::io::Result<Self> {
        let root = base.join("squad-prds");
        std::fs::create_dir_all(&root)?;
        let mut n = 1u32;
        loop {
            let name = if n == 1 {
                slug.to_owned()
            } else {
                format!("{slug}-{n}")
            };
            let path = root.join(&name);
            match std::fs::create_dir(&path) {
                Ok(()) => return Ok(Self { path, name }),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
                Err(e) => return Err(e),
            }
        }
    }
    /// `<idea>-<member>.prd.md`, or `<idea>-<member>-via-<fallback>.prd.md` when a fallback model wrote it.
    pub fn member_file(&self, nick: &str, via: Option<&str>) -> PathBuf {
        match via {
            Some(via) => self
                .path
                .join(format!("{}-{nick}-via-{via}.prd.md", self.name)),
            None => self.path.join(format!("{}-{nick}.prd.md", self.name)),
        }
    }
    pub fn ultimate_file(&self) -> PathBuf {
        self.path.join(format!("{}-ultimate.prd.md", self.name))
    }
    /// The leader's analysis of the sources, written before the master PRD.
    pub fn combine_analysis_file(&self) -> PathBuf {
        self.path.join(format!("{}-combine-analysis.md", self.name))
    }
    /// The leader's self-audit of the master PRD.
    pub fn combine_audit_file(&self) -> PathBuf {
        self.path.join(format!("{}-combine-audit.md", self.name))
    }
    pub fn ultimate_v2_file(&self) -> PathBuf {
        self.path.join(format!("{}-ultimate-v2.prd.md", self.name))
    }
    /// What the user decided before the combine, exactly as the later prompts carry it.
    pub fn decisions_file(&self) -> PathBuf {
        self.path.join(format!("{}-decisions.md", self.name))
    }
    /// The saved decisions, cut at the size [`crate::ask::decisions_block`] can reach.
    pub fn read_decisions(&self) -> Option<String> {
        use std::io::Read;
        let path = self.decisions_file();
        let cap = crate::ask::BLOCK_CAP_CHARS;
        let mut bytes = Vec::new();
        std::fs::File::open(path.is_file().then_some(path)?)
            .ok()?
            .take(cap as u64 * 4)
            .read_to_end(&mut bytes)
            .ok()?;
        let text: String = String::from_utf8_lossy(&bytes).chars().take(cap).collect();
        let text = text.trim_end();
        (!text.is_empty()).then(|| text.to_owned())
    }
    /// The idea exactly as typed, written when the run starts.
    pub fn idea_file(&self) -> PathBuf {
        self.path.join("idea.txt")
    }
    /// The code pack every call of a code run read, line numbers and all.
    pub fn pack_file(&self) -> PathBuf {
        self.path.join("code-pack.md")
    }
    /// `<sha-256>  code-pack.md`, in the format `sha256sum -c` reads.
    pub fn pack_hash_file(&self) -> PathBuf {
        self.path.join("code-pack.sha256")
    }
    /// Every file left out of the pack, with why.
    pub fn pack_skipped_file(&self) -> PathBuf {
        self.path.join("code-pack-skipped.md")
    }
    /// The final PRD of a code run, `<folder>.prd.md`: the newest accepted version (Ultimate,
    /// or v2 once Blow it up kept it).
    pub fn final_file(&self) -> PathBuf {
        self.path.join(format!("{}.prd.md", self.name))
    }
    pub fn blow_file(&self) -> PathBuf {
        self.path.join(format!("{}-blow-it-up.md", self.name))
    }
    pub fn save(&self, path: &Path, text: &str) -> std::io::Result<()> {
        let mut body = text.trim_end().to_owned();
        body.push('\n');
        std::fs::write(path, body)
    }
}

/// A file read back from a folder: its text and where it is.
#[derive(Clone, Debug)]
pub struct SavedFile {
    pub text: String,
    pub path: PathBuf,
}

/// What one stage of a run cost, as saved in `run.json`.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct StageCost {
    /// `writer:<nick>`, `attack:<nick>`, `ask`, `combine` or `blow`.
    pub stage: String,
    pub micros: u64,
    pub unknown: bool,
    /// How long the stage took, from its approval to its end. Old folders have none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secs: Option<u64>,
}

/// What Blow it up found and did, saved so a reopened plan can say it again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BlowTally {
    pub found: usize,
    pub accepted: usize,
    pub rejected: usize,
    pub merged: usize,
    pub other: usize,
    /// Sections of v2 that differ from v1.
    pub patched: usize,
}

/// What `run.json` records about a code run: the mode, the repository and the pack's hash.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CodeInfo {
    /// `review` or `feature`.
    pub mode: String,
    /// The repository folder, absolute.
    pub repo: String,
    /// The repository folder's name.
    pub name: String,
    /// SHA-256 of `code-pack.md`.
    pub pack_sha256: String,
    pub files: usize,
    pub skipped: usize,
    pub tokens: u64,
}

/// The costs of a run, per stage plus the total, so a reopened run shows real money.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RunCosts {
    #[serde(default, skip_serializing_if = "Option::is_none", flatten)]
    pub cli: Option<crate::cli_seats::record::RunRecord>,
    pub stages: Vec<StageCost>,
    pub total_micros: u64,
    /// The Blow it up tally; absent until a ruling landed, and in old folders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blow: Option<BlowTally>,
    /// Set for Code Review and Plan a New Feature runs; absent for Plan My Idea and old folders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<CodeInfo>,
}
impl RunCosts {
    /// How long the whole run took, when every stage's time was recorded: the writers run
    /// side by side, then the combine, then Blow it up (its attackers run inside that window).
    pub fn total_secs(&self) -> Option<u64> {
        let secs = |name: &str| self.stage(name).and_then(|s| s.secs);
        let writers = self
            .stages
            .iter()
            .filter(|s| s.stage.starts_with("writer:"))
            .map(|s| s.secs)
            .collect::<Option<Vec<_>>>()?
            .into_iter()
            .max()?;
        let combine = secs("combine");
        let blow = self
            .stages
            .iter()
            .filter(|s| s.stage == "blow" || s.stage.starts_with("attack:"))
            .filter_map(|s| s.secs)
            .max();
        let has_blow = self.stage("blow").is_some();
        if (has_blow && blow.is_none()) || (self.stage("combine").is_some() && combine.is_none()) {
            return None;
        }
        Some(writers + combine.unwrap_or(0) + blow.unwrap_or(0))
    }
    pub fn stage(&self, name: &str) -> Option<&StageCost> {
        self.stages.iter().find(|s| s.stage == name)
    }
}
impl OutputDir {
    pub fn costs_file(&self) -> PathBuf {
        self.path.join("run.json")
    }
}
/// Write `run.json` into an existing run folder. Errors are ignored: the cost file is a
/// convenience and must never stop a run.
static COST_WRITES: std::sync::Mutex<()> = std::sync::Mutex::new(());
pub fn write_costs(folder: &Path, costs: &RunCosts) {
    let _guard = COST_WRITES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut costs = costs.clone();
    if costs.cli.is_none() {
        costs.cli = read_costs(folder).cli;
    }
    write_costs_locked(folder, &costs);
}
fn read_costs(folder: &Path) -> RunCosts {
    std::fs::read(folder.join("run.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}
pub(crate) fn update_cli_record(
    folder: &Path,
    update: impl FnOnce(&mut crate::cli_seats::record::RunRecord),
) {
    let _guard = COST_WRITES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut costs = read_costs(folder);
    let record = costs.cli.get_or_insert_with(Default::default);
    update(record);
    record.openrouter_micros = costs.total_micros;
    if !record.seats.is_empty()
        && let Ok(text) = serde_json::to_string_pretty(&record.seats)
    {
        let _ = crate::config::write_private(&folder.join("cli-seats.json"), &text);
    }
    write_costs_locked(folder, &costs);
}
fn write_costs_locked(folder: &Path, costs: &RunCosts) {
    let mut costs = costs.clone();
    if let Some(record) = &mut costs.cli {
        record.openrouter_micros = costs.total_micros;
    }
    if folder.is_dir()
        && let Ok(text) = serde_json::to_string_pretty(&costs)
    {
        let tmp = folder.join(".run.json.tmp");
        if std::fs::write(&tmp, text + "\n").is_ok()
            && std::fs::rename(&tmp, folder.join("run.json")).is_err()
        {
            let _ = std::fs::remove_file(&tmp);
        }
    }
}

/// The code info a run folder's `run.json` holds, if it is a code run.
pub fn read_code_info(folder: &Path) -> Option<CodeInfo> {
    let text = std::fs::read_to_string(folder.join("run.json")).ok()?;
    serde_json::from_str::<RunCosts>(&text).ok()?.code
}

/// What an earlier run left in a folder, found without any model call.
#[derive(Clone, Debug)]
pub struct SavedRun {
    pub dir: OutputDir,
    pub idea: String,
    /// One slot per configured member, in order.
    pub plans: Vec<Option<SavedFile>>,
    pub ultimate: Option<SavedFile>,
    pub v2: Option<SavedFile>,
    pub findings: Option<SavedFile>,
    /// The idea was rebuilt from the folder name because `--idea` was not given.
    pub idea_guessed: bool,
    /// The costs `run.json` recorded; old folders have none.
    pub costs: Option<RunCosts>,
}

/// The headings `findings_text` puts over the leader's words.
pub(crate) const LEADER_RULINGS: &str = "\n## The leader's rulings\n";
pub(crate) const LEADER_UNREAD: &str =
    "\n## The leader's answer (could not be read as rulings plus changed sections)\n";

/// Squad's own record of who sat the round out, beside the findings file. The findings file
/// quotes reviewers and the leader, so its headings can be imitated; no model writes this one.
pub fn sat_out_record(findings: &Path) -> PathBuf {
    findings.with_extension("sat-out.json")
}

/// Why `nick` sat the last Blow it up round out.
pub fn sat_out(findings: &str, path: Option<&Path>, nick: &str) -> Option<String> {
    let record = path
        .and_then(|path| std::fs::read_to_string(sat_out_record(path)).ok())
        .and_then(|text| {
            serde_json::from_str::<std::collections::BTreeMap<String, String>>(&text).ok()
        });
    if let Some(record) = record {
        return record.get(nick).cloned();
    }
    // A folder saved before the record existed: read the findings file. Squad's list ends where
    // the leader's words begin, and those may quote any heading.
    const DROPPED: &str = "\n## Dropped: quote not found in the PRD\n";
    let from = findings.find(DROPPED)?;
    // Only Squad's exact headings: a reviewer may write one that merely starts the same way.
    let end = [LEADER_RULINGS, LEADER_UNREAD]
        .iter()
        .filter_map(|heading| findings[from..].find(heading))
        .min()
        .map_or(findings.len(), |at| from + at);
    let head = &findings[..end];
    // Reviewers come first and may quote the heading too: Squad's own is the last one.
    let tail = &head[head.rfind(DROPPED)?..];
    let heading = format!("\n### {nick}: sat out\n\n");
    let after = &tail[tail.find(&heading)? + heading.len()..];
    let end = ["\n## ", "\n### "]
        .iter()
        .filter_map(|next| after.find(next))
        .min()
        .unwrap_or(after.len());
    Some(after[..end].trim().to_owned()).filter(|reason| !reason.is_empty())
}

/// `<name>-<nick>.prd.md`, or the PRD a fallback model wrote for that member.
fn read_member(dir: &OutputDir, nick: &str) -> Option<SavedFile> {
    read(dir.member_file(nick, None)).or_else(|| {
        let prefix = format!("{}-{nick}-via-", dir.name);
        let mut names: Vec<PathBuf> = std::fs::read_dir(&dir.path)
            .ok()?
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with(&prefix) && n.ends_with(".prd.md"))
            })
            .collect();
        // Newest attempt first; equal times fall back to the name, latest last-sorted first.
        names.sort_by_key(|p| {
            let modified = std::fs::metadata(p).and_then(|m| m.modified()).ok();
            std::cmp::Reverse((modified, p.clone()))
        });
        names.into_iter().find_map(read)
    })
}

fn read(path: PathBuf) -> Option<SavedFile> {
    let text = std::fs::read_to_string(&path).ok()?;
    (!text.trim().is_empty()).then_some(SavedFile { text, path })
}

/// Load a step 1 result folder (`squad-prds/<idea>`). `nicks` are the configured members.
pub fn load_run(folder: &Path, nicks: &[String], idea: Option<&str>) -> Result<SavedRun, String> {
    let folder = folder
        .canonicalize()
        .map_err(|_| format!("{} is not a folder Squad can open.", folder.display()))?;
    let name = folder
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("That folder has no name Squad can use.")?
        .to_owned();
    let dir = OutputDir {
        path: folder,
        name: name.clone(),
    };
    let plans: Vec<Option<SavedFile>> = nicks.iter().map(|n| read_member(&dir, n)).collect();
    let ultimate = read(dir.ultimate_file());
    if ultimate.is_none() && plans.iter().flatten().count() < 2 {
        let mode = read_code_info(&dir.path).map_or(crate::modes::Mode::Plan, |c| {
            crate::modes::Mode::from_key(&c.mode)
        });
        let missing =
            crate::price_words::words(mode, "has no Ultimate PRD and fewer than two member PRDs");
        return Err(format!(
            "{} {missing} (looked for {name}-<member>.prd.md and {name}-ultimate.prd.md).",
            dir.path.display()
        ));
    }
    // An explicit idea wins, then the idea.txt a run saved, then the folder name.
    let stored = std::fs::read_to_string(dir.idea_file()).ok();
    let given = idea
        .or(stored.as_deref())
        .map(str::trim)
        .filter(|i| !i.is_empty());
    let costs = std::fs::read_to_string(dir.costs_file())
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok());
    Ok(SavedRun {
        costs,
        idea: given.map_or_else(|| name.replace('-', " "), str::to_owned),
        idea_guessed: given.is_none(),
        v2: read(dir.ultimate_v2_file()),
        findings: read(dir.blow_file()),
        plans,
        ultimate,
        dir,
    })
}

#[cfg(test)]
mod fix_tests {
    use super::*;
    use std::time::{Duration, SystemTime};

    #[test]
    fn a_reopened_run_prefers_the_newest_fallback_prd() {
        let dir = std::env::temp_dir().join(format!("squad-via-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let older = dir.join("idea-grok-via-aaa.prd.md");
        let newer = dir.join("idea-grok-via-zzz.prd.md");
        // The alphabetically-first file is the newer one.
        std::fs::write(&older, "old attempt").unwrap();
        std::fs::write(&newer, "new attempt").unwrap();
        let now = SystemTime::now();
        std::fs::File::options()
            .write(true)
            .open(&older)
            .unwrap()
            .set_modified(now - Duration::from_secs(600))
            .unwrap();
        std::fs::File::options()
            .write(true)
            .open(&newer)
            .unwrap()
            .set_modified(now)
            .unwrap();
        std::fs::rename(&newer, dir.join("idea-grok-via-0first.prd.md")).unwrap();
        let out = OutputDir {
            path: dir.clone(),
            name: "idea".into(),
        };
        let got = read_member(&out, "grok").unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(got.text, "new attempt");
    }
}

#[cfg(test)]
mod sat_out_tests {
    #[test]
    fn an_older_findings_file_ignores_headings_the_leader_quotes() {
        let squad = "# Blow it up\n\n## Findings\n\n## Dropped: quote not found in the PRD\n\n### b: sat out\n\ntoo large\n";
        let quoted = "## Dropped: quote not found in the PRD\n\n### a: sat out\n\nmade up\n\n### b: sat out\n\nmade up\n";
        for heading in [super::LEADER_RULINGS, super::LEADER_UNREAD] {
            let findings = format!("{squad}{heading}\n{quoted}");
            assert_eq!(super::sat_out(&findings, None, "a"), None, "{heading}");
            assert_eq!(
                super::sat_out(&findings, None, "b").as_deref(),
                Some("too large"),
                "{heading}"
            );
        }
    }

    #[test]
    fn an_older_findings_file_ignores_a_reviewers_look_alike_leader_heading() {
        let findings = "# Blow it up\n\n## Findings\n\n## Dropped: quote not found in the PRD\n\n### b: sat out\n\nmade up\n\n## The leader's role\n\n## Dropped: quote not found in the PRD\n\n### b: sat out\n\ntoo large\n\n## The leader's rulings\n\nok\n";
        assert_eq!(
            super::sat_out(findings, None, "b").as_deref(),
            Some("too large")
        );
    }

    #[test]
    fn an_older_findings_file_gives_the_whole_reason() {
        let findings = "# Blow it up\n\n## Dropped: quote not found in the PRD\n\n### a: sat out\n\nfirst line\nsecond line\n\n### b: sat out\n\nother\n\n## The leader's rulings\n";
        assert_eq!(
            super::sat_out(findings, None, "a").as_deref(),
            Some("first line\nsecond line")
        );
        assert_eq!(
            super::sat_out(findings, None, "b").as_deref(),
            Some("other")
        );
    }
}
