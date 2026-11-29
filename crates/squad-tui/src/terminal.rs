//! Terminal ownership and failure-safe restoration.
use crate::fx::{Background, TerminalCaps};
use crossterm::{
    cursor::{Hide, Show},
    event::{
        DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
        KeyboardEnhancementFlags, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
    },
    execute,
    terminal::{
        self, BeginSynchronizedUpdate, EndSynchronizedUpdate, EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};
use std::{
    io::{self, IsTerminal, Write},
    sync::{
        Once,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

pub const SUSPEND_NOTICE: &str = "Suspend is unavailable · use Ctrl+C to quit";
pub fn mouse_capture_enabled(value: Option<&str>) -> bool {
    value != Some("off")
}

pub const CAPABILITY_TIMEOUT: Duration = Duration::from_millis(100);
pub const SYNC_QUERY: &[u8] = b"\x1b[?2026$p";
/// Ask for the background colour (OSC 11), then for device attributes (DA1). Every
/// terminal answers DA1, so its reply marks "nothing more is coming" and lets a terminal
/// that ignores OSC 11 finish at once; a terminal that answers neither costs the timeout.
pub const BACKGROUND_QUERY: &[u8] = b"\x1b]11;?\x07\x1b[c";
/// The asynchronous probe needs no DA fence; an extra DA could terminate the
/// keyboard-enhancement probe before its own reply has arrived.
pub fn request_background(writer: &mut impl Write) -> io::Result<()> {
    writer.write_all(b"\x1b]11;?\x07")?;
    writer.flush()
}
pub const BACKGROUND_TIMEOUT: Duration = Duration::from_millis(200);
/// Over SSH the reply has a network round trip to make.
pub const BACKGROUND_TIMEOUT_REMOTE: Duration = Duration::from_millis(500);

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TerminalCapabilities {
    pub keyboard_enhancement: bool,
    pub synchronized_output: bool,
    /// `None`: the terminal did not say (or the probe was skipped).
    pub background: Option<Background>,
}

/// Parse an OSC 11 reply (`ESC ] 11 ; rgb:RRRR/GGGG/BBBB` ending in BEL or ST) out of raw input.
pub fn parse_background_reply(input: &[u8]) -> Option<Background> {
    let start = input.windows(5).position(|w| w == b"\x1b]11;")? + 5;
    let rest = &input[start..];
    let end = rest
        .iter()
        .position(|b| *b == 0x07 || *b == 0x1b)
        .unwrap_or(rest.len());
    let body = std::str::from_utf8(&rest[..end]).ok()?;
    let channels = body
        .strip_prefix("rgb:")
        .or_else(|| body.strip_prefix("rgba:"))?;
    let mut values = channels.split('/').map(|digits| {
        let digits = digits.get(..digits.len().min(4))?;
        let value = u32::from_str_radix(digits, 16).ok()?;
        let max = 16u32.checked_pow(digits.len() as u32)? - 1;
        Some((value * 255 / max.max(1)) as u8)
    });
    Some(Background::from_rgb((
        values.next()??,
        values.next()??,
        values.next()??,
    )))
}

fn device_attributes_reply(input: &[u8]) -> bool {
    input
        .windows(3)
        .enumerate()
        .any(|(i, w)| w[..2] == *b"\x1b[" && w[2] == b'?' && input[i + 3..].contains(&b'c'))
}

/// Ask the terminal for its background colour without ever blocking past `timeout`.
/// `receive` must honour the timeout it is given. Run it in raw mode before crossterm's
/// event reader exists. The caller must retain unrelated input and filter late replies
/// after this returns. Production uses `BackgroundReplies` asynchronously instead.
pub fn query_background<W: Write>(
    writer: &mut W,
    mut receive: impl FnMut(Duration) -> io::Result<Option<Vec<u8>>>,
    timeout: Duration,
) -> Option<Background> {
    if writer
        .write_all(BACKGROUND_QUERY)
        .and_then(|()| writer.flush())
        .is_err()
    {
        return None;
    }
    let deadline = Instant::now() + timeout;
    let mut reply = Vec::new();
    while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
        match receive(remaining) {
            Ok(Some(bytes)) if !bytes.is_empty() => {
                reply.extend(bytes);
                if device_attributes_reply(&reply) || reply.len() > 1024 {
                    break;
                }
            }
            Ok(Some(_)) => continue,
            _ => break,
        }
    }
    parse_background_reply(&reply)
}

/// Query DEC mode 2026 through an input owner that can return raw control
/// replies. `receive` must honor the supplied timeout and retain unrelated
/// input for the event loop. This must run before crossterm's event reader:
/// its parser does not expose DECRPM replies. Unknown/unsupported replies,
/// transport failures and silence all select ordinary diffed drawing.
pub fn query_synchronized_output<W: Write>(
    writer: &mut W,
    mut receive: impl FnMut(Duration) -> io::Result<Option<Vec<u8>>>,
) -> bool {
    if writer
        .write_all(SYNC_QUERY)
        .and_then(|()| writer.flush())
        .is_err()
    {
        return false;
    }
    let deadline = Instant::now() + CAPABILITY_TIMEOUT;
    let mut reply = Vec::new();
    while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
        match receive(remaining) {
            Ok(Some(bytes)) if !bytes.is_empty() => {
                reply.extend(bytes);
                if reply
                    .windows(11)
                    .any(|w| w == b"\x1b[?2026;1$y" || w == b"\x1b[?2026;2$y")
                {
                    return true;
                }
                if reply.len() > 1024 {
                    return false;
                }
            }
            _ => return false,
        }
    }
    false
}

const OWNED: u64 = 1;
const RAW: u64 = 2;
const MODES: u64 = 4;
const KEYBOARD: u64 = 8;
const RESTORING: u64 = 16;
static STATE: AtomicU64 = AtomicU64::new(0);
static NEXT_SESSION: AtomicU64 = AtomicU64::new(1);
static PANIC_HOOK: Once = Once::new();

fn cleanup(owner: Option<u64>) -> io::Result<()> {
    let state = match STATE.try_update(Ordering::SeqCst, Ordering::SeqCst, |state| {
        if state == 0 || state & RESTORING != 0 || owner.is_some_and(|id| state >> 8 != id) {
            None
        } else {
            Some((state & !255) | RESTORING)
        }
    }) {
        Ok(state) => state,
        Err(_) => return Ok(()),
    };
    let mut output = io::stdout();
    let mut error = None;
    // Each restoration is attempted even when an earlier command fails.
    macro_rules! restore {
        ($command:expr) => {
            if let Err(e) = execute!(output, $command) {
                error.get_or_insert(e);
            }
        };
    }
    if state & MODES != 0 {
        restore!(EndSynchronizedUpdate);
        if state & KEYBOARD != 0 {
            restore!(PopKeyboardEnhancementFlags);
        }
        restore!(DisableMouseCapture);
        restore!(DisableBracketedPaste);
        restore!(Show);
        restore!(LeaveAlternateScreen);
    }
    if state & RAW != 0
        && let Err(e) = terminal::disable_raw_mode()
    {
        error.get_or_insert(e);
    }
    STATE.store(0, Ordering::SeqCst);
    error.map_or(Ok(()), Err)
}

/// One terminal session per process. Drop restores modes on all return paths;
/// the chained panic hook restores them before the panic diagnostic is printed.
#[derive(Debug)]
pub struct TerminalGuard {
    session: u64,
    capabilities: TerminalCapabilities,
    keyboard_probed: bool,
    background_probed: bool,
    replies: BackgroundReplies,
}

impl TerminalGuard {
    /// Conservative startup when no raw-response transport is available.
    pub fn enter() -> io::Result<Self> {
        Self::enter_inner(None::<fn(Duration) -> io::Result<Option<Vec<u8>>>>, true)
    }

    pub fn enter_with_probe(
        receive: impl FnMut(Duration) -> io::Result<Option<Vec<u8>>>,
    ) -> io::Result<Self> {
        Self::enter_inner(Some(receive), true)
    }

    /// Immediate conservative setup: no blocking capability queries. The
    /// startup screen must be visible before any potentially slow work.
    pub fn enter_startup() -> io::Result<Self> {
        Self::enter_inner(None::<fn(Duration) -> io::Result<Option<Vec<u8>>>>, false)
    }

    fn enter_inner(
        receive: Option<impl FnMut(Duration) -> io::Result<Option<Vec<u8>>>>,
        probe_keyboard: bool,
    ) -> io::Result<Self> {
        if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
            return Err(io::Error::new(
                io::ErrorKind::NotConnected,
                "Squad requires a terminal",
            ));
        }
        let session = NEXT_SESSION.fetch_add(1, Ordering::SeqCst);
        STATE
            .compare_exchange(
                0,
                (session << 8) | OWNED,
                Ordering::SeqCst,
                Ordering::SeqCst,
            )
            .map_err(|_| {
                io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "terminal session already active",
                )
            })?;
        PANIC_HOOK.call_once(|| {
            let previous = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |info| {
                let _ = cleanup(None);
                previous(info);
            }));
        });
        let mut guard = Self {
            session,
            capabilities: TerminalCapabilities::default(),
            keyboard_probed: false,
            background_probed: false,
            replies: BackgroundReplies::default(),
        };
        terminal::enable_raw_mode()?;
        STATE.fetch_or(RAW | MODES, Ordering::SeqCst);
        let mut output = io::stdout();
        execute!(output, EnterAlternateScreen, EnableBracketedPaste, Hide)?;
        if mouse_capture_enabled(std::env::var("SQUAD_MOUSE").ok().as_deref()) {
            execute!(output, EnableMouseCapture)?;
        }
        guard.capabilities.synchronized_output =
            receive.is_some_and(|receive| query_synchronized_output(&mut output, receive));
        if probe_keyboard {
            guard.negotiate_keyboard()?;
        }
        Ok(guard)
    }

    /// Ask once when auto theme can use the answer. The event reader filters
    /// replies asynchronously, so silence and delayed replies never block startup.
    pub fn detect_background(&mut self) {
        if self.background_probed {
            return;
        }
        self.background_probed = true;
        let Ok(caps) = TerminalCaps::detect(false) else {
            return;
        };
        if !caps.wants_background_query() {
            return;
        }
        // The normal event reader owns all input, including delayed replies. Never
        // race it with a raw stdin read or discard keystrokes during startup.
        let _ = request_background(&mut io::stdout());
    }

    /// Deferred until a frame is visible; run before the event reader starts.
    pub fn negotiate_keyboard(&mut self) -> io::Result<()> {
        if self.keyboard_probed {
            return Ok(());
        }
        self.keyboard_probed = true;
        self.capabilities.keyboard_enhancement =
            terminal::supports_keyboard_enhancement().unwrap_or(false);
        if self.capabilities.keyboard_enhancement {
            STATE.fetch_or(KEYBOARD, Ordering::SeqCst);
            execute!(
                io::stdout(),
                PushKeyboardEnhancementFlags(
                    KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
                        | KeyboardEnhancementFlags::REPORT_EVENT_TYPES
                )
            )?;
        }
        Ok(())
    }

    pub fn capabilities(&self) -> TerminalCapabilities {
        TerminalCapabilities {
            background: self.replies.background,
            ..self.capabilities
        }
    }
    pub(crate) fn filter_event(
        &mut self,
        event: crossterm::event::Event,
    ) -> Vec<crossterm::event::Event> {
        self.replies.push(event)
    }
    pub(crate) fn take_replies(&mut self) -> BackgroundReplies {
        std::mem::take(&mut self.replies)
    }

    /// Report cleanup failures when explicitly leaving; Drop remains a fallback.
    pub fn restore(self) -> io::Result<()> {
        cleanup(Some(self.session))
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = cleanup(Some(self.session));
    }
}

struct SynchronizedOutput<'a, W: Write> {
    writer: &'a mut W,
    enabled: bool,
}
impl<W: Write> SynchronizedOutput<'_, W> {
    fn finish(&mut self) -> io::Result<()> {
        if self.enabled {
            execute!(self.writer, EndSynchronizedUpdate)?;
            self.enabled = false;
        }
        Ok(())
    }
}
impl<W: Write> Drop for SynchronizedOutput<'_, W> {
    fn drop(&mut self) {
        let _ = self.finish();
    }
}

/// Bound a complete draw (including flush) with DEC 2026. End is attempted
/// even if begin/draw fails or the drawing closure unwinds.
pub fn synchronized_output<W: Write, T>(
    writer: &mut W,
    supported: bool,
    draw: impl FnOnce(&mut W) -> io::Result<T>,
) -> io::Result<T> {
    let mut frame = SynchronizedOutput {
        writer,
        enabled: supported,
    };
    if supported {
        execute!(frame.writer, BeginSynchronizedUpdate)?;
    }
    let result = draw(frame.writer);
    let end = frame.finish();
    match result {
        Err(error) => Err(error),
        Ok(value) => end.map(|()| value),
    }
}

/// Crossterm exposes OSC bytes as keys (ESC ] becomes Alt+]). Retain only a
/// possible OSC 11 sequence, replay mismatches unchanged, and consume complete
/// BEL/ST replies however late they arrive. This state follows terminal ownership
/// from startup into the composer; it never reads stdin itself.
#[derive(Default, Debug)]
pub struct BackgroundReplies {
    pending: Vec<crossterm::event::Event>,
    bytes: Vec<u8>,
    pub background: Option<Background>,
}
impl BackgroundReplies {
    pub fn push(&mut self, event: crossterm::event::Event) -> Vec<crossterm::event::Event> {
        use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers as M};
        let Event::Key(key) = &event else {
            return vec![event];
        };
        if key.kind == KeyEventKind::Release {
            return vec![event];
        }
        let mut bytes = Vec::new();
        match (key.code, key.modifiers) {
            (KeyCode::Esc, M::NONE) => bytes.push(27),
            (KeyCode::Char('g'), M::CONTROL) => bytes.push(7),
            (KeyCode::Char(c), mods)
                if c.is_ascii() && (mods.is_empty() || mods == M::ALT || mods == M::SHIFT) =>
            {
                if mods == M::ALT {
                    bytes.push(27);
                }
                bytes.push(c as u8);
            }
            _ => {
                let mut events = std::mem::take(&mut self.pending);
                self.bytes.clear();
                events.push(event);
                return events;
            }
        }
        if self.pending.is_empty() && (bytes.first() != Some(&27) || bytes == [27]) {
            return vec![event];
        }
        self.bytes.extend(bytes);
        self.pending.push(event);
        let prefix = b"\x1b]11;";
        if prefix.starts_with(&self.bytes) {
            return Vec::new();
        }
        if self.bytes.starts_with(prefix) && self.bytes.len() <= 128 {
            if self.bytes.ends_with(b"\x07") || self.bytes.ends_with(b"\x1b\\") {
                self.background = parse_background_reply(&self.bytes).or(self.background);
                self.bytes.clear();
                self.pending.clear();
                return Vec::new();
            }
            if self.bytes[prefix.len()..]
                .iter()
                .all(|b| b.is_ascii_hexdigit() || b"rgb:/\x1b".contains(b))
            {
                return Vec::new();
            }
        }
        self.bytes.clear();
        std::mem::take(&mut self.pending)
    }
}
