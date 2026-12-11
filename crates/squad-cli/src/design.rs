//! Design Review's evidence: the page address, the headless-Chrome screenshots, and the text index
//! the models get with them. Chrome is driven by shelling out (`--headless=new --screenshot=`), so
//! the evidence is stills: desktop and narrow first screens and a tall desktop shot. Squad says so
//! in the pack, and anything a still cannot show is NOT IN EVIDENCE.
use crate::codepack::Pack;
use sha2::{Digest, Sha256};
use std::{
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

/// The folder in a run folder that holds the screenshots.
pub const EVIDENCE_DIR: &str = "design-evidence";
/// How long one Chrome run may take before it is stopped.
const CAPTURE_TIMEOUT: Duration = Duration::from_secs(60);
/// One screenshot bigger than this is retaken at half size (Anthropic refuses an image over 5 MB).
const MAX_SHOT_BYTES: usize = 3_500_000;
/// All screenshots together stay under this, far below a request's size limit once base64'd.
const MAX_TOTAL_BYTES: usize = 9_000_000;
/// The file in `design-evidence/` that holds each screenshot's SHA-256.
const HASH_FILE: &str = "shots.sha256";
/// Console lines kept in the index.
const MAX_CONSOLE: usize = 20;
const PNG_MAGIC: &[u8] = b"\x89PNG\r\n\x1a\n";
const MOBILE_AGENT: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 17_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.5 Mobile/15E148 Safari/604.1";

/// One screenshot to take.
pub struct ShotSpec {
    pub file: &'static str,
    pub width: u32,
    pub height: u32,
    pub mobile: bool,
    /// What the index tells the models it is.
    pub caption: &'static str,
}

/// The shots, in the order the models see them (S1, S2, S3).
pub const SHOTS: [ShotSpec; 3] = [
    ShotSpec {
        file: "desktop-first-screen.png",
        width: 1440,
        height: 900,
        mobile: false,
        caption: "desktop 1440x900, the first screen as it loads",
    },
    ShotSpec {
        file: "mobile-first-screen.png",
        width: 390,
        height: 844,
        mobile: true,
        caption: "narrow 390x844 with a phone user agent, the first screen as it loads",
    },
    ShotSpec {
        file: "desktop-tall.png",
        width: 1440,
        height: 3200,
        mobile: false,
        caption: "desktop 1440 wide, a tall window showing the first 3200 px of the page (the page below the first screen)",
    },
];

pub const NO_STILLS_NOTE: &str = "LIMITS OF THIS EVIDENCE: these are stills taken once, after the page loaded. They show no hover, focus, scroll, click, menu, video or animation frames, no reduced-motion version, and do not probe WebGPU (adapter or backend). Anything they cannot show is NOT IN EVIDENCE.";

/// A page address checked and normalised: http or https, a host, no credentials. A bare
/// `localhost:3000` or an IP gets `http://`, any other bare host `https://`.
pub fn validate_url(raw: &str) -> Result<String, String> {
    let text = raw.trim();
    if text.is_empty() {
        return Err(
            "Type the address of the page first, for example https://example.com or localhost:3000."
                .into(),
        );
    }
    if text.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(
            "The address has a space in it. Type one address, such as https://example.com/pricing."
                .into(),
        );
    }
    let full = if text.contains("://") {
        text.to_owned()
    } else if text.starts_with(':') || text.starts_with("//") {
        return Err(format!(
            "`{text}` is not a page address. Try https://example.com or localhost:3000."
        ));
    } else {
        let local = text.starts_with("localhost")
            || text.starts_with("127.")
            || text.starts_with("0.0.0.0")
            || text.starts_with('[');
        format!("{}://{text}", if local { "http" } else { "https" })
    };
    let (scheme, rest) = full.split_once("://").unwrap_or(("", ""));
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return Err(format!(
            "Only http and https addresses can be captured, not `{scheme}:`. Try https://example.com or localhost:3000."
        ));
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.contains('@') {
        return Err("Leave the user name and password out of the address; Squad opens pages without signing in.".into());
    }
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) if !authority.ends_with(']') && !p.is_empty() => (h, Some(p)),
        _ => (authority, None),
    };
    if host.is_empty()
        || !host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '[' | ']' | ':'))
    {
        return Err(format!(
            "`{authority}` is not a host name. Try https://example.com or localhost:3000."
        ));
    }
    if let Some(p) = port
        && (!p.bytes().all(|b| b.is_ascii_digit())
            || p.parse::<u32>().is_ok_and(|n| n == 0 || n > 65535))
    {
        return Err(format!("`{p}` is not a port number (1 to 65535)."));
    }
    Ok(format!("{scheme}://{rest}"))
}

/// For the MCP server: refuse link-local (169.254.0.0/16) and cloud-metadata hosts. localhost and
/// LAN addresses stay allowed. `url` is already checked by `validate_url`.
pub fn refuse_metadata_host(url: &str) -> Result<(), String> {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = match authority.strip_prefix('[') {
        Some(v6) => v6.split(']').next().unwrap_or("").to_owned(),
        None => authority
            .rsplit_once(':')
            .map_or(authority, |(h, _)| h)
            .to_owned(),
    }
    .to_ascii_lowercase();
    let metadata = host.starts_with("169.254.")
        || host == "fd00:ec2::254"
        || host.contains("fe80:")
        || host == "metadata.google.internal"
        || host == "metadata";
    if metadata {
        return Err(format!(
            "`{host}` is a link-local or cloud-metadata address, which the MCP server will not capture. Use localhost, a LAN address or a public site."
        ));
    }
    Ok(())
}

/// The page's host (and port) as a short folder-name word: `example-com`, `localhost-3000`.
pub fn site_name(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    let mut out = String::new();
    for c in authority.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_matches('-').trim_start_matches("www-").to_owned();
    if out.is_empty() { "page".into() } else { out }
}

/// What the Design Review box holds: the page address, and optionally on a second line the
/// repository folder, so findings can cite `path:line`.
pub fn parse_input(text: &str) -> Result<(String, Option<PathBuf>), String> {
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    let url = validate_url(lines.next().unwrap_or(""))?;
    let repo = lines.next().map(|raw| {
        let expanded = match (raw.strip_prefix('~'), std::env::var("HOME")) {
            (Some(rest), Ok(home)) if rest.is_empty() || rest.starts_with('/') => {
                format!("{home}{rest}")
            }
            _ => raw.to_owned(),
        };
        PathBuf::from(expanded)
    });
    if lines.next().is_some() {
        return Err("Line 1 is the page address and an optional line 2 is the repository folder; there is more than that.".into());
    }
    if let Some(repo) = &repo
        && !repo.is_dir()
    {
        return Err(format!(
            "The repository folder {} does not exist. Fix line 2 or delete it to review the page alone.",
            repo.display()
        ));
    }
    Ok((url, repo))
}

/// The message when no browser is found: what happened and the way out, with the best way first.
pub fn no_browser_message() -> String {
    "Squad found no Chrome or Chromium to take the screenshots with, so nothing was sent. Options: (1) install Google Chrome or Chromium, then run this again (recommended); (2) set SQUAD_CHROME to the browser's full path in your shell, with --env-file, or in the config folder's .env (a .env in the folder you launch from is never read for it); (3) cancel.".into()
}

/// The browser to drive: `SQUAD_CHROME` if set, else Chrome or Chromium in the usual places.
/// `lookup` reads an environment variable and `exists` tests for a file, so tests need neither.
pub fn find_chrome(
    lookup: &dyn Fn(&str) -> Option<String>,
    exists: &dyn Fn(&Path) -> bool,
) -> Result<PathBuf, String> {
    if let Some(custom) = lookup("SQUAD_CHROME").filter(|v| !v.trim().is_empty()) {
        let path = PathBuf::from(custom.trim());
        return if exists(&path) {
            Ok(path)
        } else {
            Err(format!(
                "SQUAD_CHROME points to {}, which does not exist, so nothing was sent. Options: (1) fix the path; (2) unset SQUAD_CHROME to let Squad look for Chrome; (3) cancel.",
                path.display()
            ))
        };
    }
    for fixed in [
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        "/Applications/Chromium.app/Contents/MacOS/Chromium",
    ] {
        if exists(Path::new(fixed)) {
            return Ok(PathBuf::from(fixed));
        }
    }
    let path_var = lookup("PATH").unwrap_or_default();
    for name in [
        "google-chrome",
        "google-chrome-stable",
        "chromium",
        "chromium-browser",
        "chrome",
    ] {
        for dir in path_var.split(':').filter(|d| !d.is_empty()) {
            let candidate = Path::new(dir).join(name);
            if exists(&candidate) {
                return Ok(candidate);
            }
        }
    }
    Err(no_browser_message())
}

/// One screenshot taken.
#[derive(Clone, Debug)]
pub struct Shot {
    pub file: String,
    pub caption: String,
    pub bytes: Vec<u8>,
    /// Retaken at half size to fit the image size limit.
    pub scaled: bool,
}

const SCALED_NOTE: &str = " (retaken at half scale to fit the image size limit)";

fn sha_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Everything captured about a page.
#[derive(Clone, Debug, Default)]
pub struct Evidence {
    pub url: String,
    pub shots: Vec<Shot>,
    /// Console lines Chrome logged while the first shot loaded.
    pub console: Vec<String>,
}

impl Evidence {
    /// Input tokens the images can cost on any model (the bound every price and fit check uses).
    pub fn tokens(&self) -> u64 {
        self.shots.len() as u64 * crate::money::IMAGE_TOKENS_WORST
    }

    /// The screenshots as base64 data URLs, in order, ready for `image_url` parts.
    pub fn data_urls(&self) -> Vec<String> {
        self.shots
            .iter()
            .map(|s| format!("data:image/png;base64,{}", base64(&s.bytes)))
            .collect()
    }

    /// The text the models read about the screenshots: which is which, the console, the limits.
    pub fn index_text(&self) -> String {
        let mut out = format!(
            "=== DESIGN EVIDENCE for {} ===\nSquad took these screenshots with headless Chrome. They are attached to the user message as images, in this order:\n",
            self.url
        );
        for (i, shot) in self.shots.iter().enumerate() {
            out.push_str(&format!("S{}  {}: {}\n", i + 1, shot.file, shot.caption));
        }
        if self.console.is_empty() {
            out.push_str("Console messages while the page loaded: none were logged (this does not prove the page has no errors later).\n");
        } else {
            out.push_str(&format!(
                "Console messages while the page loaded ({}):\n",
                self.console.len()
            ));
            for line in &self.console {
                out.push_str(&format!("  - {line}\n"));
            }
        }
        out.push_str(NO_STILLS_NOTE);
        out.push_str("\n=== END DESIGN EVIDENCE ===");
        out
    }

    /// Save the screenshots and the index into `folder/design-evidence/`.
    pub fn save(&self, folder: &Path) -> std::io::Result<()> {
        let dir = folder.join(EVIDENCE_DIR);
        std::fs::create_dir_all(&dir)?;
        let mut hashes = String::new();
        for shot in &self.shots {
            std::fs::write(dir.join(&shot.file), &shot.bytes)?;
            hashes.push_str(&format!(
                "{}  {}  {}\n",
                sha_hex(&shot.bytes),
                shot.file,
                if shot.scaled { "scaled" } else { "full" }
            ));
        }
        std::fs::write(dir.join(HASH_FILE), hashes)?;
        std::fs::write(dir.join("index.md"), format!("{}\n", self.index_text()))
    }

    /// The screenshots a saved run kept (a reopened run reads the same pictures it did). All three
    /// must be there and match the SHA-256 saved with them, else a plain error.
    pub fn load(folder: &Path) -> Option<Self> {
        Self::load_checked(folder).ok()
    }

    /// `load`, with the plain reason it failed.
    pub fn load_checked(folder: &Path) -> Result<Self, String> {
        let dir = folder.join(EVIDENCE_DIR);
        let hashes = std::fs::read_to_string(dir.join(HASH_FILE)).map_err(|_| {
            format!(
                "This saved run's screenshots cannot be checked: {EVIDENCE_DIR}/{HASH_FILE} is missing. Take the review again."
            )
        })?;
        let mut shots = Vec::new();
        for spec in &SHOTS {
            let bytes = std::fs::read(dir.join(spec.file)).map_err(|_| {
                format!(
                    "The saved screenshot {} is missing. Take the review again.",
                    spec.file
                )
            })?;
            let line = hashes
                .lines()
                .find(|l| l.split("  ").nth(1) == Some(spec.file))
                .ok_or_else(|| {
                    format!(
                        "No checksum was saved for {}. Take the review again.",
                        spec.file
                    )
                })?;
            let mut parts = line.split("  ");
            if parts.next() != Some(sha_hex(&bytes).as_str()) {
                return Err(format!(
                    "The saved screenshot {} has changed since the review. Take the review again.",
                    spec.file
                ));
            }
            let scaled = parts.nth(1) == Some("scaled");
            shots.push(Shot {
                file: spec.file.to_owned(),
                caption: if scaled {
                    format!("{}{SCALED_NOTE}", spec.caption)
                } else {
                    spec.caption.to_owned()
                },
                bytes,
                scaled,
            });
        }
        Ok(Self {
            shots,
            ..Self::default()
        })
    }
}

/// The text of the cached first block: the evidence index, then the repository's code when given.
pub fn pack_text(evidence: &Evidence, repo: Option<&Pack>) -> String {
    match repo {
        Some(pack) => format!(
            "{}\n\n=== REPOSITORY CODE (line numbers are printed; cite `path:line`) ===\n{}",
            evidence.index_text(),
            pack.text
        ),
        None => evidence.index_text(),
    }
}

/// Take the screenshots of `url` with the browser at `chrome`.
pub fn capture(chrome: &Path, url: &str) -> Result<Evidence, String> {
    let base = std::env::temp_dir();
    let mut scratch = None;
    for n in 0..20u32 {
        let candidate = base.join(format!(
            "squad-design-{}-{}-{n}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        match std::fs::create_dir(&candidate) {
            Ok(()) => {
                scratch = Some(candidate);
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => {
                return Err(format!(
                    "Squad cannot make a scratch folder for the screenshots ({e}). Nothing was sent."
                ));
            }
        }
    }
    let scratch = scratch.ok_or_else(|| {
        "Squad cannot make a scratch folder for the screenshots. Nothing was sent.".to_owned()
    })?;
    let result = take_all(chrome, url, &scratch);
    let _ = std::fs::remove_dir_all(&scratch);
    result
}

fn take_all(chrome: &Path, url: &str, scratch: &Path) -> Result<Evidence, String> {
    let mut evidence = Evidence {
        url: url.to_owned(),
        ..Evidence::default()
    };
    for (i, spec) in SHOTS.iter().enumerate() {
        let (mut bytes, mut console) = shoot(chrome, url, spec, scratch, false)?;
        let scaled = bytes.len() > MAX_SHOT_BYTES;
        if scaled {
            (bytes, console) = shoot(chrome, url, spec, scratch, true)?;
        }
        if bytes.len() > MAX_SHOT_BYTES {
            return Err(format!(
                "The {} screenshot of {url} is {:.1} MB even at half size; the limit is {:.1} MB. Options: (1) try a lighter page or section (recommended); (2) cancel. Nothing was sent.",
                spec.file.trim_end_matches(".png"),
                bytes.len() as f64 / 1e6,
                MAX_SHOT_BYTES as f64 / 1e6
            ));
        }
        if i == 0 {
            evidence.console = console;
        }
        evidence.shots.push(Shot {
            file: spec.file.to_owned(),
            caption: if scaled {
                format!("{}{SCALED_NOTE}", spec.caption)
            } else {
                spec.caption.to_owned()
            },
            bytes,
            scaled,
        });
    }
    let total: usize = evidence.shots.iter().map(|s| s.bytes.len()).sum();
    if total > MAX_TOTAL_BYTES {
        return Err(format!(
            "The three screenshots of {url} add up to {:.1} MB; the limit is {:.1} MB. Options: (1) try a lighter page (recommended); (2) cancel. Nothing was sent.",
            total as f64 / 1e6,
            MAX_TOTAL_BYTES as f64 / 1e6
        ));
    }
    Ok(evidence)
}

/// The error code on Chrome's own "Page load failed:" line, which is the only sign that the page
/// itself (not a sub-resource such as an API or a CDN) did not load. Console lines are ignored.
fn load_failure(log: &str) -> Option<String> {
    log.lines()
        .filter(|l| !l.contains("CONSOLE"))
        .find_map(|l| {
            l.split_once("Page load failed:")
                .map(|(_, rest)| rest.trim())
        })
        .map(|code| {
            code.split_whitespace()
                .next()
                .unwrap_or("a network error")
                .to_owned()
        })
}

/// At most about 1 MB of Chrome's log, as lossy UTF-8.
fn read_log(path: &Path) -> String {
    let mut buf = Vec::new();
    if let Ok(file) = std::fs::File::open(path) {
        let _ = file.take(1_000_000).read_to_end(&mut buf);
    }
    String::from_utf8_lossy(&buf).into_owned()
}

/// Stop Chrome and everything it started (its own process group on unix).
fn kill_chrome(child: &mut std::process::Child) {
    #[cfg(unix)]
    let _ = Command::new("kill")
        .args(["-KILL", "--", &format!("-{}", child.id())])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let _ = child.kill();
    let _ = child.wait();
}

fn shoot(
    chrome: &Path,
    url: &str,
    spec: &ShotSpec,
    scratch: &Path,
    half: bool,
) -> Result<(Vec<u8>, Vec<String>), String> {
    let out = scratch.join(spec.file);
    let log_path = scratch.join(format!("{}.log", spec.file));
    let log = std::fs::File::create(&log_path)
        .map_err(|e| format!("Squad cannot write its scratch log ({e}). Nothing was sent."))?;
    let mut command = Command::new(chrome);
    command
        .arg("--headless=new")
        .arg("--disable-gpu")
        .arg("--hide-scrollbars")
        .arg("--no-first-run")
        .arg("--no-default-browser-check")
        .arg("--disable-extensions")
        .arg("--run-all-compositor-stages-before-draw")
        .arg("--virtual-time-budget=6000")
        .arg("--enable-logging=stderr")
        .arg("--v=0")
        .arg(format!(
            "--user-data-dir={}",
            scratch.join(format!("profile-{}", spec.file)).display()
        ))
        .arg(format!("--window-size={},{}", spec.width, spec.height))
        .arg(format!("--screenshot={}", out.display()));
    if half {
        command.arg("--force-device-scale-factor=0.5");
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    if spec.mobile {
        command.arg(format!("--user-agent={MOBILE_AGENT}"));
    }
    if std::env::var_os("SQUAD_CHROME_NO_SANDBOX").is_some() {
        command.arg("--no-sandbox");
    }
    command
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(log));
    let mut child = command.spawn().map_err(|e| {
        format!(
            "Squad could not start the browser {} ({e}). Options: (1) fix SQUAD_CHROME or install Chrome; (2) cancel. Nothing was sent.",
            chrome.display()
        )
    })?;
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if started.elapsed() > CAPTURE_TIMEOUT => {
                kill_chrome(&mut child);
                break None;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(80)),
            Err(_) => {
                kill_chrome(&mut child);
                break None;
            }
        }
    };
    let log_text = read_log(&log_path);
    if let Some(code) = load_failure(&log_text) {
        return Err(format!(
            "Chrome could not load {url} ({code}). Options: (1) check the address, and that the site or your dev server is running (recommended); (2) try a different address; (3) cancel. Nothing was sent."
        ));
    }
    let bytes = std::fs::read(&out).unwrap_or_default();
    if bytes.len() < 32 || !bytes.starts_with(PNG_MAGIC) {
        let tail: Vec<&str> = log_text.lines().rev().take(2).collect();
        let why = match status {
            None => format!(
                "it did not finish within {} seconds",
                CAPTURE_TIMEOUT.as_secs()
            ),
            Some(s) => format!("it exited with {s} and wrote no screenshot"),
        };
        return Err(format!(
            "Chrome did not take the {} screenshot of {url}: {why}{}. Options: (1) check the address and that the page loads in a normal browser (recommended); (2) on a server or in a container set SQUAD_CHROME_NO_SANDBOX=1; (3) cancel. Nothing was sent.",
            spec.file.trim_end_matches(".png"),
            if tail.is_empty() {
                String::new()
            } else {
                format!(
                    " ({})",
                    tail.into_iter()
                        .rev()
                        .collect::<Vec<_>>()
                        .join(" / ")
                        .trim()
                )
            }
        ));
    }
    Ok((bytes, console_lines(&log_text)))
}

/// The page's console messages in Chrome's log, trimmed and without repeats.
fn console_lines(log: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in log.lines() {
        let Some(at) = line.find("CONSOLE") else {
            continue;
        };
        let text: String = line[at..].chars().take(300).collect();
        if !out.contains(&text) {
            out.push(text);
        }
        if out.len() >= MAX_CONSOLE {
            break;
        }
    }
    out
}

/// Screenshots of `url`, with the browser `configured` (the `SQUAD_CHROME` setting) names, else
/// the one found in the usual places.
pub fn evidence_for(url: &str, configured: Option<&str>) -> Result<Evidence, String> {
    let chrome = find_chrome(
        &|key| {
            let found = (key == "SQUAD_CHROME")
                .then(|| configured.map(str::to_owned))
                .flatten();
            found.or_else(|| std::env::var(key).ok())
        },
        &|path| path.is_file(),
    )?;
    capture(&chrome, url)
}

/// Standard base64 (RFC 4648, padded).
pub fn base64(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |acc, (i, b)| acc | (u32::from(*b) << (16 - 8 * i)));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(A[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls_are_checked_and_normalised() {
        for (given, want) in [
            ("https://example.com", "https://example.com"),
            (
                "  http://localhost:3000/app?x=1  ",
                "http://localhost:3000/app?x=1",
            ),
            ("localhost:5173", "http://localhost:5173"),
            ("127.0.0.1:8080/x", "http://127.0.0.1:8080/x"),
            ("example.com/pricing", "https://example.com/pricing"),
            ("HTTPS://Example.com", "https://Example.com"),
        ] {
            assert_eq!(validate_url(given).as_deref(), Ok(want), "{given}");
        }
        for bad in [
            "",
            "   ",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "ftp://example.com",
            "https://user:pw@example.com",
            "https://exa mple.com",
            "http://",
            "http://example.com:99999",
            "http://example.com:abc",
            "://x",
        ] {
            assert!(validate_url(bad).is_err(), "{bad:?} must be refused");
        }
        assert!(
            validate_url("file:///x")
                .unwrap_err()
                .contains("http and https")
        );
    }

    #[test]
    fn the_site_name_is_a_folder_word() {
        assert_eq!(site_name("https://www.example.com/pricing"), "example-com");
        assert_eq!(site_name("http://localhost:3000/"), "localhost-3000");
    }

    #[test]
    fn the_box_takes_a_url_and_an_optional_repo_folder() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().display().to_string();
        let (url, found) = parse_input(&format!("localhost:3000\n{repo}\n")).unwrap();
        assert_eq!(url, "http://localhost:3000");
        assert_eq!(found.as_deref(), Some(dir.path()));
        assert_eq!(parse_input("https://a.dev").unwrap().1, None);
        assert!(parse_input(&format!("https://a.dev\n{repo}\nextra")).is_err());
        assert!(
            parse_input("https://a.dev\n/no/such/folder/anywhere")
                .unwrap_err()
                .contains("does not exist")
        );
        assert!(parse_input("").is_err());
    }

    fn none(_: &str) -> Option<String> {
        None
    }

    #[test]
    fn no_browser_gives_a_plain_error_with_three_options() {
        let err = find_chrome(&|k| (k == "PATH").then(|| "/usr/bin:/bin".into()), &|_| {
            false
        })
        .unwrap_err();
        assert!(err.contains("no Chrome or Chromium"), "{err}");
        assert!(
            err.contains("(1)") && err.contains("(2)") && err.contains("(3)"),
            "{err}"
        );
        assert!(
            err.contains("SQUAD_CHROME") && err.contains("recommended"),
            "{err}"
        );
        assert!(find_chrome(&none, &|_| false).is_err());
    }

    #[test]
    fn the_browser_is_found_in_the_usual_places_and_by_override() {
        let mac = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
        assert_eq!(
            find_chrome(&none, &|p| p == Path::new(mac)).unwrap(),
            PathBuf::from(mac)
        );
        let path = |k: &str| (k == "PATH").then(|| "/opt/bin:/usr/bin".to_owned());
        assert_eq!(
            find_chrome(&path, &|p| p == Path::new("/usr/bin/chromium")).unwrap(),
            PathBuf::from("/usr/bin/chromium")
        );
        // The override wins, and a bad override is an error, not a silent fallback.
        let custom = |k: &str| (k == "SQUAD_CHROME").then(|| "/x/my-chrome".to_owned());
        assert_eq!(
            find_chrome(&custom, &|p| p == Path::new("/x/my-chrome")).unwrap(),
            PathBuf::from("/x/my-chrome")
        );
        let err = find_chrome(&custom, &|p| p == Path::new("/usr/bin/chromium")).unwrap_err();
        assert!(
            err.contains("/x/my-chrome") && err.contains("does not exist"),
            "{err}"
        );
    }

    #[test]
    fn base64_matches_the_standard_vectors() {
        for (raw, want) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(raw.as_bytes()), want);
        }
    }

    /// A fake browser in its own file under `dir` (a new name each call, so two scripts never share a path).
    #[cfg(unix)]
    fn fake_chrome(dir: &Path, body: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = dir.join(format!("fake-chrome-{n}"));
        std::fs::write(&path, format!("#!/bin/bash\n{body}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    /// `capture`, retried while another test thread's fork still holds this script's write handle
    /// (Linux answers "Text file busy" to the exec; it clears in microseconds).
    #[cfg(unix)]
    fn capture(chrome: &Path, url: &str) -> Result<Evidence, String> {
        let mut last = super::capture(chrome, url);
        for _ in 0..50 {
            match &last {
                Err(e) if e.contains("Text file busy") => {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                    last = super::capture(chrome, url);
                }
                _ => break,
            }
        }
        last
    }

    /// A browser that writes a PNG-looking file where `--screenshot=` says.
    #[cfg(unix)]
    const WRITES_PNG: &str = r#"for a in "$@"; do case "$a" in --screenshot=*) f="${a#--screenshot=}";; esac; done
printf '\x89PNG\r\n\x1a\n' > "$f"; head -c 300 /dev/zero >> "$f"
echo "[1:2:INFO:CONSOLE(7)] \"Uncaught TypeError: x\", source: $0" >&2"#;

    #[cfg(unix)]
    #[test]
    fn a_capture_takes_three_shots_and_reads_the_console() {
        let dir = tempfile::tempdir().unwrap();
        let chrome = fake_chrome(dir.path(), WRITES_PNG);
        let evidence = capture(&chrome, "http://localhost:3000/").unwrap();
        let names: Vec<&str> = evidence.shots.iter().map(|s| s.file.as_str()).collect();
        assert_eq!(
            names,
            [
                "desktop-first-screen.png",
                "mobile-first-screen.png",
                "desktop-tall.png"
            ]
        );
        assert!(
            evidence
                .shots
                .iter()
                .all(|s| s.bytes.starts_with(PNG_MAGIC))
        );
        assert_eq!(evidence.console.len(), 1, "{:?}", evidence.console);
        let urls = evidence.data_urls();
        assert!(
            urls[0].starts_with("data:image/png;base64,iVBORw0KGgo"),
            "{}",
            urls[0]
        );
        let index = evidence.index_text();
        assert!(
            index.contains("S1  desktop-first-screen.png")
                && index.contains("S3  desktop-tall.png")
        );
        assert!(index.contains("Uncaught TypeError") && index.contains("NOT IN EVIDENCE"));
        // Saved next to the run, and a reopened run reads the same pictures.
        let run = tempfile::tempdir().unwrap();
        evidence.save(run.path()).unwrap();
        assert!(run.path().join("design-evidence/index.md").is_file());
        let back = Evidence::load(run.path()).unwrap();
        assert_eq!(back.shots.len(), 3);
        assert_eq!(back.shots[2].bytes, evidence.shots[2].bytes);
    }

    #[cfg(unix)]
    #[test]
    fn saved_evidence_needs_all_three_shots_and_matching_hashes() {
        let dir = tempfile::tempdir().unwrap();
        let chrome = fake_chrome(dir.path(), WRITES_PNG);
        let evidence = capture(&chrome, "http://localhost:3000/").unwrap();
        let run = tempfile::tempdir().unwrap();
        evidence.save(run.path()).unwrap();
        let shots = run.path().join(EVIDENCE_DIR);
        std::fs::write(shots.join("desktop-tall.png"), b"changed").unwrap();
        let err = Evidence::load_checked(run.path()).unwrap_err();
        assert!(err.contains("changed"), "{err}");
        std::fs::remove_file(shots.join("desktop-tall.png")).unwrap();
        let err = Evidence::load_checked(run.path()).unwrap_err();
        assert!(err.contains("missing"), "{err}");
        assert!(Evidence::load(run.path()).is_none());
    }

    #[cfg(unix)]
    #[test]
    fn an_oversize_shot_is_retaken_at_half_scale_and_a_huge_one_refused() {
        let dir = tempfile::tempdir().unwrap();
        // Big unless Chrome is told to scale down.
        let big = fake_chrome(
            dir.path(),
            r#"for a in "$@"; do case "$a" in --screenshot=*) f="${a#--screenshot=}";; --force-device-scale-factor=0.5) half=1;; esac; done
printf '\x89PNG\r\n\x1a\n' > "$f"
if [ -n "$half" ]; then head -c 1000 /dev/zero >> "$f"; else head -c 4000000 /dev/zero >> "$f"; fi"#,
        );
        let evidence = capture(&big, "http://localhost:3000/").unwrap();
        assert!(
            evidence
                .shots
                .iter()
                .all(|s| s.scaled && s.bytes.len() < MAX_SHOT_BYTES)
        );
        assert!(evidence.index_text().contains("half scale"));
        let huge = fake_chrome(
            dir.path(),
            r#"for a in "$@"; do case "$a" in --screenshot=*) f="${a#--screenshot=}";; esac; done
printf '\x89PNG\r\n\x1a\n' > "$f"; head -c 4000000 /dev/zero >> "$f""#,
        );
        let err = capture(&huge, "http://localhost:3000/").unwrap_err();
        assert!(
            err.contains("even at half size") && err.contains("Nothing was sent"),
            "{err}"
        );
    }

    #[test]
    fn only_the_page_load_line_fails_a_capture() {
        let sub = "[1:2:INFO:CONSOLE(1)] \"Failed to load https://localhost:3000/api net::ERR_CONNECTION_REFUSED\"\n[1:2:ERROR:net] ERR_CERT_AUTHORITY_INVALID cdn localhost";
        assert_eq!(load_failure(sub), None);
        let main = "[1:2:ERROR:headless_command_handler.cc:403] Page load failed: net::ERR_CONNECTION_REFUSED";
        assert_eq!(
            load_failure(main).as_deref(),
            Some("net::ERR_CONNECTION_REFUSED")
        );
        assert_eq!(load_failure("[CONSOLE] Page load failed: x"), None);
    }

    #[test]
    fn mcp_refuses_metadata_hosts_but_allows_localhost_and_lan() {
        for bad in [
            "http://169.254.169.254/latest",
            "http://[fd00:ec2::254]/",
            "http://metadata.google.internal/",
        ] {
            assert!(refuse_metadata_host(bad).is_err(), "{bad}");
        }
        for ok in [
            "http://localhost:3000",
            "http://192.168.1.5/",
            "https://example.com",
        ] {
            assert!(refuse_metadata_host(ok).is_ok(), "{ok}");
        }
    }

    #[test]
    fn ports_above_65535_are_refused() {
        assert!(validate_url("localhost:70000").is_err());
        assert!(validate_url("localhost:8080").is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn a_page_that_fails_to_load_is_a_clear_error() {
        let dir = tempfile::tempdir().unwrap();
        let down = fake_chrome(
            dir.path(),
            &format!(
                "{WRITES_PNG}\necho '[1:2:ERROR:headless_command_handler.cc:403] Page load failed: net::ERR_CONNECTION_REFUSED' >&2"
            ),
        );
        let err = capture(&down, "http://localhost:3000/").unwrap_err();
        assert!(
            err.contains("could not load") && err.contains("ERR_CONNECTION_REFUSED"),
            "{err}"
        );
        assert!(
            err.contains("(1)") && err.contains("Nothing was sent"),
            "{err}"
        );
        // Real headless Chrome: no screenshot, and a "Page load failed" line.
        let refused = fake_chrome(
            dir.path(),
            "echo '[1:2:ERROR:headless_command_handler.cc:403] Page load failed: net::ERR_NAME_NOT_RESOLVED' >&2",
        );
        let err = capture(&refused, "https://nowhere.invalid").unwrap_err();
        assert!(
            err.contains("could not load") && err.contains("ERR_NAME_NOT_RESOLVED"),
            "{err}"
        );
        // A browser that dies without a picture.
        let dead = fake_chrome(dir.path(), "exit 3");
        let err = capture(&dead, "https://example.com").unwrap_err();
        assert!(
            err.contains("did not take") && err.contains("SQUAD_CHROME_NO_SANDBOX"),
            "{err}"
        );
        // A browser that cannot be started.
        let err = capture(Path::new("/no/such/chrome"), "https://example.com").unwrap_err();
        assert!(err.contains("could not start"), "{err}");
    }
}
