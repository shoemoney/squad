//! Explicit clipboard requests. The caller writes the returned bytes to its terminal, or hands the
//! text to the local clipboard tool [`select_local_tool`] picked.
use crate::markdown::{MarkdownRenderer, sanitize};
use std::{
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyTarget {
    Message,
    CodeBlock(usize),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopyRequest {
    pub sequence: String,
    pub feedback: &'static str,
    /// What is being copied, for a local clipboard tool.
    pub text: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyError {
    Unavailable,
    MissingCodeBlock,
}
impl CopyError {
    pub fn feedback(self) -> &'static str {
        match self {
            Self::Unavailable => "Copy not confirmed. Use /export to save the content.",
            Self::MissingCodeBlock => "No code block at this position.",
        }
    }
}
/// Call only from a user copy action. OSC 52 has no portable acknowledgement;
/// generating a request must never be presented as confirmed clipboard delivery.
pub fn request_copy(
    source: &str,
    target: CopyTarget,
    available: bool,
) -> Result<CopyRequest, CopyError> {
    if !available {
        return Err(CopyError::Unavailable);
    }
    let text = match target {
        CopyTarget::Message => sanitize(source),
        CopyTarget::CodeBlock(index) => {
            let mut markdown = MarkdownRenderer::new();
            markdown.update("copy", source, true, 80);
            markdown
                .blocks()
                .iter()
                .filter_map(|block| block.code())
                .nth(index)
                .ok_or(CopyError::MissingCodeBlock)?
                .to_owned()
        }
    };
    Ok(CopyRequest {
        sequence: format!("\x1b]52;c;{}\x07", base64(text.as_bytes())),
        feedback: "Copy requested; delivery not confirmed. Use /export if blocked.",
        text,
    })
}

/// A clipboard program on this machine that takes the text on stdin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalTool {
    pub name: &'static str,
    pub program: PathBuf,
    pub args: &'static [&'static str],
}

/// How long a local tool may take before it is given up on. The UI never waits on it.
pub const TOOL_TIMEOUT: Duration = Duration::from_millis(1500);

fn find_on_path(name: &str, path: &str) -> Option<PathBuf> {
    std::env::split_paths(path)
        .map(|dir| dir.join(name))
        .find(|candidate| is_executable(candidate))
}
#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}
#[cfg(not(unix))]
fn is_executable(path: &Path) -> bool {
    path.is_file()
}

/// The local clipboard tool to use, chosen from the environment alone, or `None` to use OSC 52.
///
/// Over SSH the clipboard that matters is on the other machine, so the terminal's OSC 52 is the
/// only path. On macOS `pbcopy`; on Linux `wl-copy` under Wayland, then `xclip` or `xsel` under X11.
pub fn select_local_tool(env: &dyn Fn(&str) -> Option<String>, os: &str) -> Option<LocalTool> {
    let set = |name: &str| env(name).is_some_and(|value| !value.is_empty());
    if set("SSH_TTY") || set("SSH_CONNECTION") {
        return None;
    }
    let path = env("PATH")?;
    let tool = |name: &'static str, args: &'static [&'static str]| {
        find_on_path(name, &path).map(|program| LocalTool {
            name,
            program,
            args,
        })
    };
    match os {
        "macos" => tool("pbcopy", &[]),
        "linux" | "freebsd" | "openbsd" | "netbsd" => {
            if set("WAYLAND_DISPLAY")
                && let Some(found) = tool("wl-copy", &[])
            {
                return Some(found);
            }
            if set("DISPLAY") {
                return tool("xclip", &["-selection", "clipboard"])
                    .or_else(|| tool("xsel", &["--clipboard", "--input"]));
            }
            None
        }
        _ => None,
    }
}

/// Pipe `text` to the tool and wait for it, up to `timeout`. `Ok` only when it exited 0.
pub fn copy_with(tool: &LocalTool, text: &str, timeout: Duration) -> Result<(), String> {
    let deadline = Instant::now() + timeout;
    let mut command = Command::new(&tool.program);
    command
        .args(tool.args)
        .env_remove("OPENROUTER_API_KEY")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // A concurrent fork can briefly inherit a writer to a just-installed tool.
    // Retry only ETXTBSY, charging launch time to the existing copy deadline.
    let mut child = loop {
        match command.spawn() {
            Ok(child) => break child,
            Err(error)
                if error.kind() == std::io::ErrorKind::ExecutableFileBusy
                    && Instant::now() < deadline =>
            {
                std::thread::sleep(
                    Duration::from_millis(5)
                        .min(deadline.saturating_duration_since(Instant::now())),
                );
            }
            Err(error) => return Err(format!("{} did not start: {error}", tool.name)),
        }
    };
    let mut stdin = child.stdin.take().expect("piped stdin");
    let payload = text.as_bytes().to_vec();
    // A tool that never reads must not block the writer past the deadline.
    std::thread::spawn(move || {
        let _ = stdin.write_all(&payload);
    });
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(status)) => {
                return Err(format!(
                    "{} exited with {}",
                    tool.name,
                    status.code().map_or("a signal".into(), |c| c.to_string())
                ));
            }
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(5)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("{} timed out", tool.name));
            }
            Err(e) => return Err(format!("{} failed: {e}", tool.name)),
        }
    }
}
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let a = chunk[0] as usize;
        let b = chunk.get(1).copied().unwrap_or(0) as usize;
        let c = chunk.get(2).copied().unwrap_or(0) as usize;
        out.push(ALPHABET[a >> 2] as char);
        out.push(ALPHABET[(a & 3) << 4 | b >> 4] as char);
        out.push(if chunk.len() > 1 {
            ALPHABET[(b & 15) << 2 | c >> 6] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            ALPHABET[c & 63] as char
        } else {
            '='
        });
    }
    out
}
