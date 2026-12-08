//! Terminal ownership and failure-safe restoration.
use crate::fx::{Background, TerminalCaps};
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{
        DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
        KeyboardEnhancementFlags, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
    },
    execute, queue,
    terminal::{
        self, BeginSynchronizedUpdate, EndSynchronizedUpdate, EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};
use ratatui::{
    backend::{Backend, ClearType, CrosstermBackend, WindowSize},
    buffer::Cell,
    layout::{Position, Size},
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
/// The asynchronous probe needs no DA fence; an extra DA could terminate the
/// keyboard-enhancement probe before its own reply has arrived.
pub fn request_background(writer: &mut impl Write) -> io::Result<()> {
    writer.write_all(b"\x1b]11;?\x07")?;
    writer.flush()
}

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

/// Put the terminal back now, whoever owns it: modes, screen and raw mode. Idempotent, and a
/// later `TerminalGuard` drop finds nothing left to do. For paths that end the process.
pub fn restore_now() -> io::Result<()> {
    let result = cleanup(None);
    // The caller may exit the process next. A competing cleanup must finish
    // writing every restoration command before either caller can leave.
    wait_for_restoration(&STATE);
    result
}

fn wait_for_restoration(state: &AtomicU64) {
    while state.load(Ordering::SeqCst) & RESTORING != 0 {
        std::thread::sleep(Duration::from_millis(1));
    }
}

const OWNED: u64 = 1;
const RAW: u64 = 2;
const MODES: u64 = 4;
const KEYBOARD: u64 = 8;
const RESTORING: u64 = 16;
static STATE: AtomicU64 = AtomicU64::new(0);
static NEXT_SESSION: AtomicU64 = AtomicU64::new(1);
// Signals can arrive after the first startup frame but before the application's
// runtime has installed its own receivers. Retain the first one for that handoff.
static EXIT_SIGNAL: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
pub(crate) fn pending_exit_signal() -> Option<i32> {
    match EXIT_SIGNAL.load(Ordering::SeqCst) {
        0 => None,
        number => Some(number),
    }
}
/// Wake the independent exit path even when the application cannot consume an
/// input error (for example, while a synchronous room operation is blocked).
pub(crate) fn request_exit_signal(number: i32) {
    let _ = EXIT_SIGNAL.compare_exchange(0, number, Ordering::SeqCst, Ordering::SeqCst);
}

/// Stop application drawing once an involuntary exit starts. Check while
/// holding stdout's lock, the same lock restoration holds, so a delayed frame
/// cannot hide the cursor again after the terminal has been restored.
#[derive(Debug, Default)]
pub struct TerminalOutput {
    frame: Vec<u8>,
}
impl Write for TerminalOutput {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.frame.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        let stdout = io::stdout();
        let mut output = stdout.lock();
        self.flush_to(&mut output, pending_exit_signal().is_some())
    }
}
impl TerminalOutput {
    fn flush_to(&mut self, output: &mut impl Write, exiting: bool) -> io::Result<()> {
        if exiting {
            self.frame.clear();
            return Ok(());
        }
        if crate::accessibility::Presentation::detect().color {
            output.write_all(&self.frame)?;
        } else {
            output.write_all(&crate::accessibility::without_color_sgr(&self.frame))?;
        }
        self.frame.clear();
        output.flush()
    }
}

/// Crossterm's cursor/clear methods use `execute!`, which flushes the writer
/// before Ratatui's final backend flush. Queue those commands instead so the
/// complete frame, including resize clears and cursor placement, commits once.
pub struct FrameBackend<W: Write> {
    inner: CrosstermBackend<W>,
}
impl<W: Write> FrameBackend<W> {
    pub fn new(writer: W) -> Self {
        Self {
            inner: CrosstermBackend::new(writer),
        }
    }
}
impl<W: Write> Backend for FrameBackend<W> {
    type Error = io::Error;
    fn draw<'a, I>(&mut self, content: I) -> io::Result<()>
    where
        I: Iterator<Item = (u16, u16, &'a Cell)>,
    {
        if crate::accessibility::Presentation::detect().ascii {
            let cells: Vec<_> = content
                .map(|(x, y, cell)| {
                    let mut cell = cell.clone();
                    let width = unicode_width::UnicodeWidthStr::width(cell.symbol()).max(1);
                    let mut symbol: String = crate::accessibility::ascii(cell.symbol())
                        .chars()
                        .take(width)
                        .collect();
                    while symbol.len() < width {
                        symbol.push(' ');
                    }
                    cell.set_symbol(&symbol);
                    (x, y, cell)
                })
                .collect();
            self.inner.draw(cells.iter().map(|(x, y, c)| (*x, *y, c)))
        } else {
            self.inner.draw(content)
        }
    }
    fn hide_cursor(&mut self) -> io::Result<()> {
        queue!(self.inner, Hide)
    }
    fn show_cursor(&mut self) -> io::Result<()> {
        queue!(self.inner, Show)
    }
    fn get_cursor_position(&mut self) -> io::Result<Position> {
        Backend::flush(&mut self.inner)?;
        self.inner.get_cursor_position()
    }
    fn set_cursor_position<P: Into<Position>>(&mut self, position: P) -> io::Result<()> {
        let Position { x, y } = position.into();
        queue!(self.inner, MoveTo(x, y))
    }
    fn clear(&mut self) -> io::Result<()> {
        self.clear_region(ClearType::All)
    }
    fn clear_region(&mut self, clear_type: ClearType) -> io::Result<()> {
        use crossterm::terminal::{Clear, ClearType as Kind};
        queue!(
            self.inner,
            Clear(match clear_type {
                ClearType::All => Kind::All,
                ClearType::AfterCursor => Kind::FromCursorDown,
                ClearType::BeforeCursor => Kind::FromCursorUp,
                ClearType::CurrentLine => Kind::CurrentLine,
                ClearType::UntilNewLine => Kind::UntilNewLine,
            })
        )
    }
    fn append_lines(&mut self, n: u16) -> io::Result<()> {
        self.inner.append_lines(n)
    }
    fn size(&self) -> io::Result<Size> {
        self.inner.size()
    }
    fn window_size(&mut self) -> io::Result<WindowSize> {
        self.inner.window_size()
    }
    fn flush(&mut self) -> io::Result<()> {
        Backend::flush(&mut self.inner)
    }
}

#[cfg(test)]
mod frame_output_tests {
    use super::*;
    #[derive(Default)]
    struct Sink {
        bytes: Vec<u8>,
        writes: usize,
        flushes: usize,
    }
    impl Write for Sink {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.bytes.extend_from_slice(bytes);
            self.writes += 1;
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            self.flushes += 1;
            Ok(())
        }
    }
    #[test]
    fn small_backend_writes_are_batched_into_one_frame_flush() {
        let mut output = TerminalOutput::default();
        let mut sink = Sink::default();
        for byte in b"\x1b[1;1Hhello\x1b[?25h" {
            output.write_all(&[*byte]).unwrap();
        }
        assert_eq!(sink.writes, 0);
        output.flush_to(&mut sink, false).unwrap();
        assert_eq!(sink.bytes, b"\x1b[1;1Hhello\x1b[?25h");
        assert_eq!((sink.writes, sink.flushes), (1, 1));
        assert!(output.frame.is_empty());
    }
    #[test]
    fn an_involuntary_exit_discards_the_buffered_frame() {
        let mut output = TerminalOutput::default();
        let mut sink = Sink::default();
        output.write_all(b"\x1b[?25l").unwrap();
        output.flush_to(&mut sink, true).unwrap();
        assert_eq!((sink.writes, sink.flushes), (0, 0));
        assert!(output.frame.is_empty());
    }
}

type StartupCleanup = Box<dyn FnOnce() + Send>;
static STARTUP_CLEANUP: std::sync::Mutex<Option<StartupCleanup>> = std::sync::Mutex::new(None);
/// Register conservative cleanup for an empty new session before terminal
/// ownership starts. A forced exit cannot run the CLI allocation's destructor.
pub fn set_startup_exit_cleanup(cleanup: Option<Box<dyn FnOnce() + Send>>) {
    *STARTUP_CLEANUP
        .lock()
        .unwrap_or_else(|error| error.into_inner()) = cleanup;
}
fn cleanup_startup() {
    let cleanup = STARTUP_CLEANUP
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .take();
    if let Some(cleanup) = cleanup {
        cleanup();
    }
}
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
    let stdout = io::stdout();
    let mut output = stdout.lock();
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

pub(crate) fn terminal_owned() -> bool {
    STATE.load(Ordering::SeqCst) != 0
}

/// Only terminal-loss errors request involuntary departure. Other I/O errors
/// must reach the caller and its diagnostic path.
pub(crate) fn disconnection_error(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::BrokenPipe | io::ErrorKind::NotConnected | io::ErrorKind::UnexpectedEof
    ) || vanished_terminal_io(error)
}

#[cfg(unix)]
fn vanished_terminal_io(error: &io::Error) -> bool {
    error.raw_os_error() == Some(rustix::io::Errno::IO.raw_os_error()) && input_disconnected()
}
#[cfg(not(unix))]
fn vanished_terminal_io(_: &io::Error) -> bool {
    false
}

/// Inspect hangup independently of Crossterm: its Unix reader can retry EOF
/// forever inside a single poll call. Request readability without consuming
/// input: Darwin only reports a PTY hangup when an event is requested. Ignore
/// ordinary readability so queued keystrokes never count as disconnection.
#[cfg(unix)]
pub(crate) fn input_disconnected() -> bool {
    use rustix::event::{PollFd, PollFlags, Timespec, poll};
    let stdin = io::stdin();
    let mut fds = [PollFd::new(&stdin, PollFlags::IN)];
    poll(&mut fds, Some(&Timespec::default())).is_ok()
        && fds[0]
            .revents()
            .intersects(PollFlags::HUP | PollFlags::ERR | PollFlags::NVAL)
}
#[cfg(not(unix))]
pub(crate) fn input_disconnected() -> bool {
    false
}

/// The shutdown future may block its executor, so its ultimate deadline must
/// live outside that executor. Dropping this guard disarms a completed shutdown.
pub struct ExitDeadline(std::sync::Arc<std::sync::atomic::AtomicBool>);
impl Drop for ExitDeadline {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}
pub fn exit_deadline(resume_hint: Option<String>) -> Option<ExitDeadline> {
    let exit_code = if resume_hint.is_some() { 0 } else { 1 };
    let done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let finished = done.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(3));
        if !finished.load(Ordering::SeqCst) {
            let _ = std::thread::spawn(move || {
                let _ = cleanup(None);
                if pending_exit_signal().is_none()
                    && let Some(hint) = resume_hint
                {
                    let hint = crate::markdown::sanitize(&hint);
                    eprintln!(
                        "{}",
                        if crate::accessibility::Presentation::detect().ascii {
                            crate::accessibility::ascii(&hint)
                        } else {
                            hint
                        }
                    );
                }
                std::process::exit(pending_exit_signal().map_or(exit_code, |signal| 128 + signal));
            });
            std::thread::sleep(Duration::from_millis(250));
            std::process::exit(pending_exit_signal().map_or(exit_code, |signal| 128 + signal));
        }
    });
    Some(ExitDeadline(done))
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
        guard.stand_by_for_signals();
        guard.capabilities.synchronized_output =
            receive.is_some_and(|receive| query_synchronized_output(&mut output, receive));
        if probe_keyboard {
            guard.negotiate_keyboard()?;
        }
        Ok(guard)
    }

    /// A separate OS thread owns the last-resort exit path. Neither Tokio worker
    /// starvation nor Crossterm's EOF loop may prevent process termination.
    fn stand_by_for_signals(&self) {
        let session = self.session;
        let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        else {
            return;
        };
        let signals = {
            let _entered = runtime.enter();
            crate::event_loop::ExitSignals::install()
        };
        let _ = std::thread::Builder::new()
            .name("squad-signals".into())
            .spawn(move || {
                runtime.block_on(async move {
                    let mut signals = signals;
                    let signal = signals.wait();
                    tokio::pin!(signal);
                    // Signals wake immediately through their receiver. Only
                    // the fallback hangup check needs this bounded timer.
                    let mut tick = tokio::time::interval(Duration::from_millis(250));
                    let number = loop {
                        tokio::select! {
                            biased;
                            number = &mut signal => break number,
                            _ = tick.tick() => {
                                if let Some(number) = pending_exit_signal() { break number; }
                                // A restored/replaced guard no longer needs an
                                // independent watcher (model-picker reentry
                                // must not accumulate polling threads).
                                if STATE.load(Ordering::SeqCst) >> 8 != session { return; }
                                if input_disconnected() { break 1; }
                            }
                        }
                    };
                    request_exit_signal(number);
                    // The room loop gets time to record cancellation and close
                    // the store. Startup alone has no admitted room work.
                    let grace = if crate::event_loop::LOOP_OWNS_SIGNALS.load(Ordering::SeqCst) {
                        Duration::from_secs(4)
                    } else {
                        Duration::from_millis(500)
                    };
                    tokio::time::sleep(grace).await;
                    // Restoration can itself block on terminal output. It must not
                    // hold up the independent process-exit deadline.
                    let _ = std::thread::spawn(move || {
                        // Storage cleanup may wait on a room lock or a busy
                        // disk. Restore first, before the hard exit can cut
                        // that cleanup short. Also wait for any competing
                        // restoration to finish before leaving the process.
                        let _ = restore_now();
                        cleanup_startup();
                        std::process::exit(128 + number);
                    });
                    tokio::time::sleep(Duration::from_millis(250)).await;
                    std::process::exit(128 + number);
                })
            });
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
        if request_background(&mut io::stdout()).is_ok() {
            self.replies.probed = true;
        }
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
    /// Route terminal capability replies before startup or wizard input sees them.
    pub fn filter_event(&mut self, event: crossterm::event::Event) -> Vec<crossterm::event::Event> {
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

/// How long a possible reply may sit unfinished before it is given up on.
const HOLD: Duration = Duration::from_millis(250);
/// After a reply that matched `ESC ] 11 ;` is given up on, how long its late tail is still
/// recognised and discarded instead of being typed into the composer.
pub const LATE_REPLY_WINDOW: Duration = Duration::from_secs(2);
const REPLY_PREFIX: &[u8] = b"\x1b]11;";

/// Crossterm exposes OSC bytes as keys (ESC ] becomes Alt+]). Retain only a
/// possible OSC 11 sequence, consume complete BEL/ST replies however late they
/// arrive, and replay what turns out to be the user's own keys in order. Once the
/// held bytes have matched the `ESC ] 11 ;` prefix they are a terminal reply, so
/// an abandoned or timed-out one is dropped, never replayed into the composer.
/// This state follows terminal ownership from startup into the composer; it never
/// reads stdin itself.
#[derive(Default, Debug)]
pub struct BackgroundReplies {
    pending: Vec<crossterm::event::Event>,
    bytes: Vec<u8>,
    since: Option<Instant>,
    pub background: Option<Background>,
    /// True once an OSC 11 query was actually sent (auto theme only); a reply that never comes
    /// is then worth telling the user about.
    pub probed: bool,
    /// Set when a held reply timed out: until then (or its terminator) the tail is still a reply.
    late_until: Option<Instant>,
}
impl BackgroundReplies {
    /// Give up on the held sequence: its keys are replayed unless they already
    /// matched the reply prefix, in which case they were never the user's.
    fn abandon(&mut self) -> Vec<crossterm::event::Event> {
        let reply = self.bytes.starts_with(REPLY_PREFIX);
        self.bytes.clear();
        self.since = None;
        let held = std::mem::take(&mut self.pending);
        if reply { Vec::new() } else { held }
    }
    /// When the held sequence must be resolved, if one is held.
    pub fn deadline(&self) -> Option<Instant> {
        self.since.map(|since| since + HOLD)
    }
    /// Resolve a held sequence whose terminator did not arrive in time.
    pub fn expire(&mut self) -> Vec<crossterm::event::Event> {
        self.expire_at(Instant::now())
    }
    pub fn expire_at(&mut self, now: Instant) -> Vec<crossterm::event::Event> {
        match self.deadline() {
            Some(deadline) if now >= deadline => {
                let was_reply = self.bytes.starts_with(REPLY_PREFIX);
                let held = self.abandon();
                if was_reply {
                    // A terminal that answers in two parts, further apart than the hold, must not
                    // have its tail typed into the composer.
                    self.late_until = Some(now + LATE_REPLY_WINDOW);
                }
                held
            }
            _ => Vec::new(),
        }
    }
    /// Is this key still plausibly the tail of a reply that already timed out? Consumes it if so;
    /// the terminator or any other key ends the window, and the other key is the user's.
    fn swallow_late_tail(&mut self, event: &crossterm::event::Event, now: Instant) -> bool {
        use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers as M};
        let Some(until) = self.late_until else {
            return false;
        };
        if now >= until {
            self.late_until = None;
            return false;
        }
        let Event::Key(key) = event else {
            self.late_until = None;
            return false;
        };
        if key.kind == KeyEventKind::Release {
            return false;
        }
        match (key.code, key.modifiers) {
            (KeyCode::Char('g'), M::CONTROL) | (KeyCode::Char('\\'), M::ALT) => {
                self.late_until = None;
                true
            }
            (KeyCode::Char(c), M::NONE | M::SHIFT)
                if c.is_ascii_hexdigit() || matches!(c, '/' | ':' | 'r' | 'g' | 'b') =>
            {
                true
            }
            _ => {
                self.late_until = None;
                false
            }
        }
    }
    pub fn push(&mut self, event: crossterm::event::Event) -> Vec<crossterm::event::Event> {
        self.push_at(event, Instant::now())
    }
    /// `push` with the clock supplied, so timeouts can be tested without sleeping.
    pub fn push_at(
        &mut self,
        event: crossterm::event::Event,
        now: Instant,
    ) -> Vec<crossterm::event::Event> {
        use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers as M};
        let mut out = self.expire_at(now);
        if self.swallow_late_tail(&event, now) {
            return out;
        }
        let Event::Key(key) = &event else {
            // A reply being assembled is not the user's input and can finish
            // after this event; held user keys must not be overtaken by it.
            if !self.bytes.starts_with(REPLY_PREFIX) {
                out.extend(self.abandon());
            }
            out.push(event);
            return out;
        };
        if key.kind == KeyEventKind::Release {
            out.push(event);
            return out;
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
                out.extend(self.abandon());
                out.push(event);
                return out;
            }
        }
        if self.pending.is_empty() && (bytes.first() != Some(&27) || bytes == [27]) {
            out.push(event);
            return out;
        }
        let was_reply = self.bytes.starts_with(REPLY_PREFIX);
        self.bytes.extend(bytes);
        self.pending.push(event);
        self.since.get_or_insert(now);
        if REPLY_PREFIX.starts_with(&self.bytes) {
            return out;
        }
        if self.bytes.starts_with(REPLY_PREFIX) && self.bytes.len() <= 128 {
            if self.bytes.ends_with(b"\x07") || self.bytes.ends_with(b"\x1b\\") {
                self.background = parse_background_reply(&self.bytes).or(self.background);
                self.bytes.clear();
                self.pending.clear();
                self.since = None;
                return out;
            }
            if self.bytes[REPLY_PREFIX.len()..]
                .iter()
                .all(|b| b.is_ascii_hexdigit() || b"rgb:/\x1b".contains(b))
            {
                return out;
            }
        }
        // The sequence ended without a terminator. When what came before was a
        // reply, only the event that ended it can be the user's.
        self.bytes.clear();
        self.since = None;
        let mut held = std::mem::take(&mut self.pending);
        if was_reply {
            held.drain(..held.len() - 1);
        }
        out.extend(held);
        out
    }
}

#[cfg(test)]
mod restoration_completion_tests {
    use super::*;
    use std::sync::{Arc, mpsc};

    #[test]
    fn process_exit_waits_for_the_competing_restoration_to_finish() {
        let state = Arc::new(AtomicU64::new(RESTORING));
        let (started, ready) = mpsc::channel();
        let (finished, done) = mpsc::channel();
        let waiting = state.clone();
        let thread = std::thread::spawn(move || {
            started.send(()).unwrap();
            wait_for_restoration(&waiting);
            finished.send(()).unwrap();
        });
        let budget = Duration::from_secs(1) * squad_test_support::multiplier();
        ready.recv_timeout(budget).unwrap();
        assert!(done.recv_timeout(Duration::from_millis(20)).is_err());
        state.store(0, Ordering::SeqCst);
        done.recv_timeout(budget).unwrap();
        thread.join().unwrap();
    }
}

#[cfg(test)]
mod shutdown_recheck {
    #[test]
    fn error_shutdown_deadline_survives_terminal_restoration() {
        const CHILD: &str = "SQUAD_TEST_RESTORED_SHUTDOWN";
        if std::env::var_os(CHILD).is_some() {
            let _deadline = super::exit_deadline(None);
            // The terminal has already been restored. A synchronous shutdown
            // blocks this executor, so Tokio timeout cannot rescue it.
            loop {
                std::thread::sleep(std::time::Duration::from_secs(1));
            }
        }
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "terminal::shutdown_recheck::error_shutdown_deadline_survives_terminal_restoration",
            ])
            .env(CHILD, "1")
            .spawn()
            .unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(6);
        loop {
            if let Some(status) = child.try_wait().unwrap() {
                assert_eq!(status.code(), Some(1));
                return;
            }
            if std::time::Instant::now() > deadline {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("restored-terminal shutdown has no executor-independent deadline");
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }
}
