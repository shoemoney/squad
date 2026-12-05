//! Line-oriented frontend using the shared engine and result controllers.
#[path = "plain_document.rs"]
mod reading;
use crate::room_api::{Progress, RoomApi, RoomError};
use squad_core::{admission, room::RoomHandle};
use squad_protocol::{config::*, *};
use squad_tui::{app::App, now_what::Action};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, Write},
    time::Duration,
};

const ACTION_LIMITS: &str = "Help topic search and the command palette are unavailable here. Type ? for plain help; use squad --help or squad modes for command syntax.
Full-screen history search and copy selection are unavailable here. The headless reader is squad export room; use /export room for its exact saved-session command, then search and copy in your text editor.
A quoted reply or focused reply action is unavailable here. Include the source text and recipient in a new addressed message; use the full terminal interface to bind an action to the original reply.
The grid, trace overlay and diagnostic overlay are unavailable here. Read saved results with the document choices or /export; run squad doctor for setup diagnostics. The Trace contest remains available in mode choices.
To use these full-screen actions, type quit, unset SQUAD_PLAIN, and run squad without --plain in a capable terminal. In a saved room, /sessions gives exact resume commands.";

const PRICE_REVIEW_CANCELLED: &str =
    "Price review cancelled. No work was approved and no new charge was made.";
const SESSION_BUDGET_SCOPE: &str = "This limit applies to this saved session only and resets each local calendar day. Other sessions have separate ledgers.";

pub const HELP: &str = "Plain mode uses numbered choices and one line of input at a time.
Press Enter for the option marked default and recommended.
Type a number or the option name, then Enter.
Type back to return, or follow the cancellation route stated for this question.
Type quit to leave. Committed session work is kept.
Setup credentials are saved only by a labelled save choice.
Type ? or help at any prompt to read these commands.
Press Ctrl+C or Ctrl+D to leave. Unfinished input is discarded.
Resume command:
squad --plain -r
Choice prompts accept option numbers.
Text questions first offer numbered default, custom input, Back and Quit choices.
Custom text entry accepts numeric answers literally.
At text prompts prefix a literal command word with a backslash.
For example, \\back enters the word back.
Task entry accepts backslash n for a line break.
Use file: followed by a regular UTF-8 file path for literal multiline text.
The input limit is 65536 bytes per line or one mebibyte per file.
Every prompt discards type-ahead and requires a fresh answer.
Choose Just chat for ordinary addressed room messages.
Type stop during model work to stop the current work.
Choose Preferences to switch between guided choices and expert room input.
Follow-up action numbers remain the same across result menus.
Document prompts offer more, skip to section, and done.
Pipes keep the non-interactive command behavior.
Headless commands: squad send, squad run plan, squad sessions, squad modes.
In room input, /save and /export give exact saved-transcript export commands; /sessions gives rename, delete and resume commands; /theme explains the full-screen theme route.
Help topic search and the command palette are unavailable here; use squad --help or squad modes.
History search and copy selection are unavailable here; export the room and use a text editor.
A quoted reply or focused reply action is unavailable here; include source text and recipient in a new message, or resume in the full terminal interface for original-reply binding.
The grid, trace overlay and diagnostic overlay are unavailable here; read saved results, export, or run squad doctor.
For full-screen actions type quit, unset SQUAD_PLAIN, and run squad without --plain in a capable terminal.";

fn error(message: impl Into<String>) -> RoomError {
    RoomError {
        code: ErrorCode::NOT_READY,
        message: message.into(),
        retryable: false,
    }
}
fn io_error(_: io::Error) -> RoomError {
    error("Cannot read or write the plain terminal.")
}
fn say(text: &str) -> Result<(), RoomError> {
    // Sanitize provider, filesystem and user text at the final output boundary.
    let text = squad_tui::markdown::sanitize(text);
    let text: String = text
        .chars()
        .filter(|c| !c.is_control() || *c == '\n')
        .collect();
    let mut out = io::stdout().lock();
    writeln!(out, "{text}").map_err(io_error)?;
    out.flush().map_err(io_error)
}

fn preview_text(text: &str, limit: usize) -> Result<(), RoomError> {
    let shown = text.chars().take(limit).collect::<String>();
    for line in shown.lines() {
        let mut lines = Vec::new();
        reading::wrapped(line, &mut lines);
        for line in lines {
            say(&line)?;
        }
    }
    if text.chars().count() > limit {
        say("The complete text is retained. This is a preview.")?;
    }
    Ok(())
}
fn narration(text: &str) -> String {
    let text = text
        .replace('·', ".")
        .replace('→', " to ")
        .replace('←', " back ");
    let mut output = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '$' && chars.peek().is_some_and(char::is_ascii_digit) {
            let mut amount = String::new();
            while chars
                .peek()
                .is_some_and(|c| c.is_ascii_digit() || *c == '.')
            {
                amount.push(chars.next().unwrap_or_default());
            }
            let sentence_end = amount.ends_with('.');
            output.push_str(amount.trim_end_matches('.'));
            output.push_str(" dollars");
            if sentence_end {
                output.push('.');
            }
        } else if !(('\u{1f000}'..='\u{1ffff}').contains(&c) || c == '\u{fe0f}' || c == '\u{200d}')
        {
            output.push(c);
        }
    }
    output
        .replace("...", ".")
        .replace("..", ".")
        .replace(" .", ".")
        .replace("Write PRD", "Write the PRD")
        .replace(
            "Enter starts paid work",
            "explicit approval starts paid work",
        )
        .trim()
        .replace(". ", ".\n")
        .replace("; ", ".\n")
        .lines()
        .filter(|line| line.chars().any(char::is_alphanumeric))
        .collect::<Vec<_>>()
        .join("\n")
}

#[derive(Debug, PartialEq)]
enum Answer {
    Text(String),
    Back,
    Quit,
}
#[derive(Default)]
struct Input {
    contest_threshold_usd: f64,
    free_roster: bool,
    ordinary_threshold_micros: u64,
    quitting: bool,
    ended: bool,
    returning: bool,
    models: bool,
    fresh: bool,
    ids: Option<Vec<usize>>,
    working_line: Vec<u8>,
    file_text: bool,
    literal_text: bool,
    used_default: bool,
    empty_default: Option<String>,
    help_context: String,
    help_prefix: Option<String>,
}
impl Input {
    async fn line(
        &mut self,
        label: &str,
        default: &str,
        secret: bool,
        literal_choices: Option<&str>,
    ) -> Result<Answer, RoomError> {
        loop {
            let _echo = if secret { Some(Echo::hide()?) } else { None };
            self.working_line.clear();
            self.literal_text = false;
            self.used_default = false;
            {
                #[cfg(unix)]
                rustix::termios::tcflush(io::stdin(), rustix::termios::QueueSelector::IFlush)
                    .map_err(|_| error("Cannot discard queued approval input."))?;
            }
            if let Some(choices) = literal_choices {
                say(choices)?;
            }
            say(label)?;
            let (tx, rx) = tokio::sync::oneshot::channel();
            std::thread::spawn(move || {
                let result = read_input_line();
                let _ = tx.send(result);
            });
            let (count, line) = rx
                .await
                .map_err(|_| error("Input reader stopped."))?
                .map_err(io_error)?;
            drop(_echo);
            if secret {
                say("")?;
            }
            if count > 65536 {
                say(
                    "Input exceeded 65536 bytes. Use file: at a text prompt or enter a shorter line. Type help to hear the choices again, back to return, or quit to leave.",
                )?;
                continue;
            }
            if !secret && !line.trim().is_empty() {
                say("Entered text:")?;
                preview_text(&line, 200)?;
            }
            if count == 0 {
                self.ended = true;
                say(
                    "Input ended. Saved work is kept. Unfinished input was discarded.\nResume command:\nsquad --plain -r",
                )?;
                self.quitting = true;
                return Ok(Answer::Quit);
            }
            let line = line.trim_end_matches(['\r', '\n']);
            self.used_default = line.is_empty();
            if let Some(literal) = line.strip_prefix('\\')
                && (matches!(
                    literal.to_ascii_lowercase().as_str(),
                    "back" | "quit" | "exit" | "help" | "?"
                ) || literal.starts_with("file:"))
            {
                self.literal_text = true;
                return Ok(Answer::Text(literal.into()));
            }
            match line.to_ascii_lowercase().as_str() {
                "?" | "help" => {
                    say(&self.help_context)?;
                    say(HELP)?;
                    continue;
                }
                "quit" | "exit" => {
                    self.quitting = true;
                    return Ok(Answer::Quit);
                }
                "back" => return Ok(Answer::Back),
                _ => {
                    return Ok(Answer::Text(if line.is_empty() {
                        self.literal_text = true;
                        default.into()
                    } else {
                        line.into()
                    }));
                }
            }
        }
    }
    async fn text(
        &mut self,
        label: &str,
        default: &str,
        secret: bool,
    ) -> Result<Answer, RoomError> {
        self.fresh = false;
        self.file_text = false;
        let default_choice = if secret {
            if default.is_empty() {
                "Leave setup without saving".to_owned()
            } else {
                "Reuse the previous hidden key".to_owned()
            }
        } else if !default.is_empty() {
            say("Default text:")?;
            preview_text(default, 1000)?;
            "Use the displayed default text".to_owned()
        } else {
            self.empty_default.take().unwrap_or_else(|| {
                if label == "Room message:" {
                    "Return to paused work without sending".to_owned()
                } else {
                    "Continue without additional human notes".to_owned()
                }
            })
        };
        let custom_choice = if secret {
            "Enter a hidden key"
        } else {
            "Enter custom text"
        };
        let prefix = self.help_prefix.take().unwrap_or_default();
        self.help_prefix = Some(format!(
            "{prefix}\nWhat would you like to do for {}?\nThe named default is {default_choice}.",
            label.trim_end_matches(':')
        ));
        say(&format!(
            "What would you like to do for {}?",
            label.trim_end_matches(':').to_lowercase()
        ))?;
        let title = format!("{} choices", label.trim_end_matches(':'));
        match self
            .menu(&title, &[default_choice.clone(), custom_choice.into()], 0)
            .await?
        {
            Answer::Text(choice) if choice == "0" => {
                self.literal_text = true;
                return Ok(Answer::Text(default.into()));
            }
            Answer::Text(_) => {}
            other => return Ok(other),
        }
        self.help_context = format!(
            "Help for {}.\n{prefix}\nThis is custom text entry. Numbers are literal answers.\nEnter chooses this default: {default_choice}.\nType back to return or quit to leave. Prefix a command word with a backslash to enter it literally.",
            label.trim_end_matches(':')
        );
        let literal_choices = format!(
            "Enter your {} on one line. Numbers are literal answers here; use the keys in brackets.\n1. {default_choice} [Enter] (default) (recommended)\n2. {custom_choice} [type text]\n3. Back [back]\n4. Quit [quit]\nPress Ctrl+D to discard unfinished input and leave.",
            label.trim_end_matches(':').to_lowercase()
        );
        loop {
            let answer = self
                .line(label, default, secret, Some(&literal_choices))
                .await?;
            if !secret
                && !self.literal_text
                && label != "Settings file:"
                && let Answer::Text(text) = &answer
                && let Some(path) = text.strip_prefix("file:")
            {
                match std::fs::metadata(path).and_then(|metadata| {
                    if !metadata.is_file() || metadata.len() > 1024 * 1024 {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidInput,
                            "file too large",
                        ));
                    }
                    let file = std::fs::File::open(path)?;
                    let mut text = String::new();
                    std::io::Read::read_to_string(
                        &mut std::io::Read::take(file, 1024 * 1024 + 1),
                        &mut text,
                    )?;
                    if text.len() > 1024 * 1024 {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidInput,
                            "file too large",
                        ));
                    }
                    Ok(text)
                }) {
                    Ok(text) => {
                        self.file_text = true;
                        return Ok(Answer::Text(text));
                    }
                    Err(_) => {
                        say(
                            "Cannot read that UTF-8 file. Limit: one mebibyte. Enter another path or text.",
                        )?;
                        continue;
                    }
                }
            }
            return Ok(answer);
        }
    }
    fn menu_option(id: usize, description: &str, recommended: bool) -> String {
        let spoken = narration(description);
        let (label, details) = spoken.split_once('\n').unwrap_or((&spoken, ""));
        let marker = if recommended {
            " (default) (recommended)"
        } else {
            ""
        };
        let mut option = format!("{id}. {label}{marker}");
        if !details.is_empty() {
            option.push('\n');
            option.push_str(details);
        }
        option
    }

    async fn menu(
        &mut self,
        title: &str,
        options: &[String],
        default: usize,
    ) -> Result<Answer, RoomError> {
        let stable = self.ids.is_some();
        let ids = self
            .ids
            .take()
            .unwrap_or_else(|| (1..=options.len()).collect());
        let back = if stable { 98 } else { options.len() + 1 };
        let quit = if stable { 99 } else { options.len() + 2 };
        let back_label = match title {
            "Approve work" => "Back; cancel this quote and keep saved work",
            "Human input" | "Census pause" | "Choose answers" => "Back; keep this work paused",
            "Read document" => "Back; close this document",
            "Choose a section" => "Back to the current document page",
            "Start" => "Back; leave plain mode",
            _ => "Back",
        };
        let back_default = if default == options.len() {
            " (default) (recommended)"
        } else {
            ""
        };
        let default_id = ids.get(default).copied().unwrap_or(back);
        let prefix = self.help_prefix.take().unwrap_or_default();
        self.help_context = format!("Help for {title}.\n{prefix}\n");
        for (index, option) in options.iter().enumerate() {
            self.help_context
                .push_str(&Self::menu_option(ids[index], option, index == default));
            self.help_context.push('\n');
        }
        self.help_context
            .push_str(&format!("{back}. {back_label}{back_default}\n{quit}. Quit"));
        loop {
            say(
                "Choose one of the following options. Enter chooses the option marked default and recommended.",
            )?;
            say(&narration(title))?;
            let mut order = (0..options.len()).collect::<Vec<_>>();
            if stable {
                order.sort_by_key(|index| ids[*index]);
            }
            for index in order {
                say(&Self::menu_option(
                    ids[index],
                    &options[index],
                    index == default,
                ))?;
            }
            say(&format!("{back}. {back_label}{back_default}"))?;
            say(&format!("{quit}. Quit"))?;
            self.fresh = matches!(
                title,
                "Approve work"
                    | "Save key and roster"
                    | "Model checks"
                    | "Startup checks"
                    | "Approve preliminary replies"
                    | "Approve recovery work"
                    | "Next step"
                    | "Recovery"
                    | "Send message"
                    | "Free model quota exhausted"
            );
            if self.fresh {
                say("Queued input is discarded. Enter a fresh answer after the prompt.")?;
            }
            match self
                .line("Choice:", &default_id.to_string(), false, None)
                .await?
            {
                Answer::Text(text) => {
                    if text == back.to_string() {
                        return Ok(Answer::Back);
                    }
                    if text == quit.to_string() {
                        self.quitting = true;
                        return Ok(Answer::Quit);
                    }
                    if let Some(index) = text
                        .parse::<usize>()
                        .ok()
                        .and_then(|id| ids.iter().position(|listed| *listed == id))
                        .or_else(|| {
                            options.iter().position(|option| {
                                option.eq_ignore_ascii_case(&text)
                                    || (option.starts_with("Write the PRD")
                                        && text == "bass_ackwards_prd")
                                    || (option.starts_with("Build a plan") && text == "tournament")
                                    || (option == "Stop work" && text == "stop")
                                    || option
                                        .replace('_', " ")
                                        .eq_ignore_ascii_case(&text.replace('_', " "))
                                    || option.split(". ").next().is_some_and(|name| {
                                        name.eq_ignore_ascii_case(&text)
                                            || name
                                                .replace('_', " ")
                                                .eq_ignore_ascii_case(&text.replace('_', " "))
                                    })
                            })
                        })
                    {
                        return Ok(Answer::Text(index.to_string()));
                    }
                    say("Choose a listed number or name.")?;
                }
                other => return Ok(other),
            }
        }
    }
}
fn choices(labels: &[&str]) -> Vec<String> {
    labels.iter().map(|s| (*s).into()).collect()
}

struct SetupRoster {
    free: bool,
    models: Vec<String>,
    price_class: Option<squad_tui::wizard::PaidPriceClass>,
}
fn remember_roster(picker: &crate::wizard::Picker, free: bool) -> SetupRoster {
    SetupRoster {
        free,
        models: picker
            .candidates
            .iter()
            .zip(&picker.checked)
            .filter_map(|(candidate, checked)| checked.then_some(candidate.id.clone()))
            .collect(),
        price_class: picker.paid_price_class,
    }
}

// Apply the same row gates as the terminal picker, then commit the selection
// atomically. A rejected line must not change the displayed default or band.
fn select_roster(picker: &mut crate::wizard::Picker, text: &str) -> Result<Vec<bool>, String> {
    let mut requested = vec![false; picker.candidates.len()];
    if text == "all" {
        requested.fill(true);
    } else {
        for token in text.split_whitespace() {
            let index = token
                .parse::<usize>()
                .ok()
                .and_then(|n| n.checked_sub(1))
                .filter(|n| *n < requested.len())
                .ok_or_else(|| {
                    "Choose only listed model numbers separated by spaces, or type back or quit."
                        .to_owned()
                })?;
            requested[index] = true;
        }
    }
    let previous = picker.checked.clone();
    let selected = picker.selected;
    let class = picker.paid_price_class;
    let range = picker.paid_price_range;
    picker.checked.fill(false);
    let mut rejected = None;
    for (index, requested) in requested.iter().enumerate() {
        if *requested {
            picker.selected = index;
            picker.toggle();
            if !picker.checked[index] {
                rejected = Some(format!(
                    "Cannot select model {}. {} In plain mode, use retry to rescan, expert for expert choices, back to return, or quit to leave.",
                    index + 1,
                    picker.message
                ));
                break;
            }
        }
    }
    picker.selected = selected;
    if rejected.is_none() && !picker.valid() {
        rejected = Some(format!(
            "Choose {} to {} eligible models. Type back to return or quit to leave.",
            constants::MIN_MEMBERS,
            constants::MAX_MEMBERS
        ));
    }
    if let Some(reason) = rejected {
        picker.checked = previous;
        picker.paid_price_class = class;
        picker.paid_price_range = range;
        return Err(reason);
    }
    if picker.checked == previous {
        picker.paid_price_class = class;
        picker.paid_price_range = range;
    }
    Ok(picker.checked.clone())
}

#[cfg(unix)]
fn read_input_line() -> io::Result<(usize, String)> {
    let mut bytes = Vec::new();
    let mut overflow = false;
    let eof = rustix::termios::tcgetattr(io::stdin())?.special_codes
        [rustix::termios::SpecialCodeIndex::VEOF];
    loop {
        let mut byte = [0];
        let count = rustix::io::read(io::stdin(), &mut byte)?;
        if count == 0 || (eof != 0 && byte[0] == eof) {
            // EOF cancels the whole unfinished answer, including any partial line.
            return Ok((0, String::new()));
        }
        if byte[0] == b'\n' {
            bytes.push(b'\n');
            break;
        }
        if matches!(byte[0], 8 | 127) {
            while bytes.pop().is_some_and(|b| b & 0xc0 == 0x80) {}
        } else if byte[0] == 21 {
            bytes.clear();
        } else if bytes.len() < 65536 {
            bytes.push(byte[0]);
        } else {
            overflow = true;
        }
    }
    Ok((
        if overflow { 65538 } else { bytes.len() },
        String::from_utf8_lossy(&bytes).into_owned(),
    ))
}

#[cfg(not(unix))]
fn read_input_line() -> io::Result<(usize, String)> {
    let mut line = String::new();
    io::stdin().read_line(&mut line).map(|n| (n, line))
}

// Own bounded line editing and echo; signal delivery remains enabled.
#[cfg(unix)]
struct Echo(rustix::termios::Termios);
#[cfg(unix)]
impl Echo {
    fn line_mode() -> Result<Self, RoomError> {
        use rustix::termios::{
            LocalModes, OptionalActions, SpecialCodeIndex, tcgetattr, tcsetattr,
        };
        let old = tcgetattr(io::stdin()).map_err(|_| error("Cannot configure line input."))?;
        let mut input = old.clone();
        input
            .local_modes
            .remove(LocalModes::ICANON | LocalModes::ECHO | LocalModes::ECHONL);
        input.special_codes[SpecialCodeIndex::VMIN] = 1;
        input.special_codes[SpecialCodeIndex::VTIME] = 0;
        tcsetattr(io::stdin(), OptionalActions::Now, &input)
            .map_err(|_| error("Cannot configure line input."))?;
        Ok(Self(old))
    }
    fn hide() -> Result<Self, RoomError> {
        use rustix::termios::{LocalModes, OptionalActions, tcgetattr, tcsetattr};
        let old = tcgetattr(io::stdin()).map_err(|_| error("Cannot disable key echo."))?;
        let mut hidden = old.clone();
        hidden
            .local_modes
            .remove(LocalModes::ECHO | LocalModes::ECHONL);
        tcsetattr(io::stdin(), OptionalActions::Now, &hidden)
            .map_err(|_| error("Cannot disable key echo."))?;
        Ok(Self(old))
    }
}
#[cfg(unix)]
impl Drop for Echo {
    fn drop(&mut self) {
        let _ =
            rustix::termios::tcsetattr(io::stdin(), rustix::termios::OptionalActions::Now, &self.0);
    }
}
#[cfg(not(unix))]
struct Echo;
#[cfg(not(unix))]
impl Echo {
    fn hide() -> Result<Self, RoomError> {
        Err(error(
            "Hidden key entry is unavailable on this platform. Configure a key with squad setup first.",
        ))
    }
}

pub async fn run(
    mut options: LoadOptions,
    mut environment: BTreeMap<String, String>,
    resume: Option<String>,
    setup: bool,
) -> Result<u8, RoomError> {
    // Register before changing terminal attributes or printing any prompt.
    #[cfg(unix)]
    let mut signals = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt())
        .map_err(io_error)?;
    #[cfg(unix)]
    let interrupt = async move {
        signals
            .recv()
            .await
            .ok_or_else(|| io::Error::other("Interrupt listener stopped."))
    };
    #[cfg(not(unix))]
    let interrupt = tokio::signal::ctrl_c();
    #[cfg(unix)]
    let _input_terminal = Echo::line_mode()?;
    say(
        "Plain mode uses line input and separate approval and document steps.\nFull-screen multiline editing, mouse controls, live layout and model-repair overlays\nrequire the terminal interface.\nTo use them, type quit, then run squad without --plain in a capable terminal.\nFor scripts, use squad send, squad run plan, or MCP.",
    )?;
    say(ACTION_LIMITS)?;

    say(
        "Input limit: 65536 bytes per line.\nTask and content prompts accept file: followed by a regular UTF-8 file path.\nFile limit: one mebibyte.\nText is confirmed after Enter.\nBackspace edits the current line.",
    )?;
    let mut input = Input::default();
    tokio::pin!(interrupt);
    let mut current: Option<std::sync::Arc<RoomHandle>> = None;
    let result = tokio::select! {
        result = launch(&mut input, &mut options, &mut environment, resume, setup, &mut current) => result,
        signal = &mut interrupt => {
            signal.map_err(io_error)?;
            say("Interrupted.\nSaved work is kept.\nResume command:\nsquad --plain -r")?;
            Ok(130)
        }
    };
    if let Some(room) = current {
        RoomApi::shutdown(room.as_ref()).await?;
    }
    result
}
async fn launch(
    input: &mut Input,
    options: &mut LoadOptions,
    environment: &mut BTreeMap<String, String>,
    resume: Option<String>,
    setup: bool,
    current: &mut Option<std::sync::Arc<RoomHandle>>,
) -> Result<u8, RoomError> {
    say("Squad plain mode.\nType ? for help at any prompt.")?;
    let effective = EffectiveEnvironment::load(options, environment);
    let config = effective.validate(options);
    let needs_setup = setup
        || config.as_ref().err().is_some_and(|errors| {
            errors
                .iter()
                .any(|e| matches!(e, ConfigError::MissingApiKey | ConfigError::InvalidApiKey))
        });
    if needs_setup && !setup_plain(input, options, environment).await? {
        return Ok(0);
    }
    let mut config =
        SquadConfig::load_with_env(options, environment).map_err(|errors| RoomError {
            code: ErrorCode::CONFIG_INVALID,
            retryable: false,
            message: errors.to_string(),
        })?;
    // Keep the configured confirmation policy for the plain result controller.
    // The room clone below separately requests all native cost preflights.
    let root = config.data_dir.clone();
    let mut selected = resume;
    let mut changed_models = false;
    'sessions: loop {
        if selected.is_none() {
            match input
                .menu("Start", &choices(&["New session", "Sessions"]), 0)
                .await?
            {
                Answer::Text(n) if n == "1" => {
                    let all = crate::sessions::list(&root).map_err(crate::adapter::error)?;
                    if all.is_empty() {
                        say("No saved sessions.")?;
                        continue;
                    }
                    session_routes(&root, &all, config.env_file.as_deref())?;
                    let labels = all
                        .iter()
                        .map(|s| {
                            format!(
                                "{} opened {}",
                                squad_protocol::room_title(Some(&s.name), Some(&s.first_prompt)),
                                s.last_opened
                            )
                        })
                        .collect::<Vec<_>>();
                    match input.menu("Sessions", &labels, 0).await? {
                        Answer::Text(n) => {
                            selected = Some(
                                all[n
                                    .parse::<usize>()
                                    .map_err(|_| error("Invalid session choice."))?]
                                .id
                                .clone(),
                            )
                        }
                        Answer::Quit => return Ok(0),
                        _ => continue,
                    }
                }
                Answer::Quit | Answer::Back => return Ok(0),
                _ => {}
            }
        }
        let session = crate::sessions::select(&root, selected.as_deref(), selected.is_none())
            .map_err(crate::adapter::error)?;
        config.data_dir = session.data_dir;
        if selected.is_some() && !changed_models {
            crate::sessions::restore_config(&mut config).map_err(crate::adapter::error)?;
        }
        crate::writer_version::observe(&root, env!("CARGO_PKG_VERSION"), true).map_err(io_error)?;
        say(&format!(
            "Session saved.\nResume command:\nsquad --plain -r {}",
            session.id
        ))?;
        if changed_models {
            crate::sessions::remember_config(&config).map_err(crate::adapter::error)?;
            changed_models = false;
        }
        input.contest_threshold_usd = config.budget.debate_confirm_usd;
        input.ordinary_threshold_micros = config.budget.ordinary_confirm_micros;
        let room = loop {
            if startup_can_spend(&config)
                && !bound_approval(input, "Startup checks", startup_remaining(&config)?).await?
            {
                if input.quitting {
                    return Ok(0);
                }
                selected = None;
                continue 'sessions;
            }
            say("Opening models.")?;
            match RoomHandle::open_plain(config.clone(), "main").await {
                Ok(room) => break std::sync::Arc::new(room),
                Err(failure) => {
                    if let Ok(report) =
                        serde_json::from_str::<squad_core::ping::PingReport>(&failure.message)
                    {
                        say("Models could not start. No work was approved.")?;
                        for model in &report.models {
                            say(&format!("{}: {}", model.nick, model.short_reason()))?;
                        }
                    } else {
                        say(&failure.message)?;
                    }
                    match input
                        .menu(
                            "Opening models failed",
                            &choices(&["Retry opening models", "Change models"]),
                            0,
                        )
                        .await?
                    {
                        Answer::Text(n) if n == "0" => continue,
                        Answer::Text(_) => {
                            if !setup_plain(input, options, environment).await? {
                                return Ok(0);
                            }
                            config = SquadConfig::load_with_env(options, environment)
                                .map_err(|e| error(e.to_string()))?;
                            selected = Some(session.id.clone());
                            changed_models = true;
                            continue 'sessions;
                        }
                        Answer::Back => {
                            selected = None;
                            continue 'sessions;
                        }
                        Answer::Quit => return Ok(0),
                    }
                }
            }
        };
        *current = Some(room.clone());
        let code = session_loop(input, room.as_ref(), &config, &session.id).await?;
        RoomApi::shutdown(room.as_ref()).await?;
        *current = None;
        if code == 0 {
            say("Session saved.\nResume command:\nsquad --plain -r")?;
            return Ok(0);
        }
        if code == 2 {
            input.models = false;
            if !setup_plain(input, options, environment).await? {
                return Ok(0);
            }
            config = SquadConfig::load_with_env(options, environment)
                .map_err(|e| error(e.to_string()))?;
            selected = Some(session.id);
            changed_models = true;
        } else {
            selected = None;
        }
    }
}
async fn save_key_later(
    input: &mut Input,
    options: &LoadOptions,
    path: &mut std::path::PathBuf,
    key: &str,
) -> Result<bool, RoomError> {
    let mut approved = true;
    loop {
        if approved {
            match crate::wizard::setup_destination::prepare_destination(path)
                .and_then(|()| crate::wizard::credential::save(path, key))
            {
                Ok(()) => return Ok(true),
                Err(reason) => say(&reason)?,
            }
        }
        approved = false;
        match input
            .menu(
                "Key could not be saved",
                &choices(&["Choose another file", "Leave without saving"]),
                0,
            )
            .await?
        {
            Answer::Text(choice) if choice == "0" => {
                let Answer::Text(file) = input
                    .text("Settings file:", "squad-settings.conf", false)
                    .await?
                else {
                    return Ok(false);
                };
                *path = options.working_dir.join(file);
                if let Err(reason) = crate::wizard::setup_destination::prepare_destination(path) {
                    say(&reason)?;
                    continue;
                }
                match input
                    .menu("Save key for later", &choices(&["Save my key"]), 0)
                    .await?
                {
                    Answer::Text(choice) if choice == "0" => approved = true,
                    Answer::Back => {}
                    _ => return Ok(false),
                }
            }
            _ => return Ok(false),
        }
    }
}
async fn setup_plain(
    input: &mut Input,
    options: &mut LoadOptions,
    environment: &mut BTreeMap<String, String>,
) -> Result<bool, RoomError> {
    say(
        "Setup.\nAn OpenRouter key is needed for free and paid models.\nGet an OpenRouter key at https://openrouter.ai/keys.\nThe key will not be echoed.\nEnter without a key leaves setup.",
    )?;
    let mut path = crate::wizard::destination(options).map_err(error)?;
    let mut session_only = false;
    loop {
        match crate::wizard::setup_destination::prepare_destination(&path) {
            Ok(()) => break,
            Err(reason) => say(&reason)?,
        }
        match input
            .menu(
                "Setup destination",
                &choices(&[
                    "Choose another file",
                    "This session only",
                    "Quit without saving",
                ]),
                0,
            )
            .await?
        {
            Answer::Text(n) if n == "0" => match input
                .text("Settings file:", "squad-settings.conf", false)
                .await?
            {
                Answer::Text(file) => {
                    path = options.working_dir.join(file);
                }
                _ => return Ok(false),
            },
            Answer::Text(n) if n == "1" => {
                session_only = true;
                break;
            }
            _ => return Ok(false),
        }
    }
    options.env_file = Some(if session_only {
        std::path::PathBuf::from("/dev/null")
    } else {
        path.clone()
    });
    if session_only {
        say("Setup is session-only. The key will not be written to a file.")?;
    } else {
        say(&format!(
            "Setup destination:\n{}\nThe saved key file is private to its owner. Nothing is saved before a labelled save choice.",
            path.display()
        ))?;
    }
    let mut key_default = String::new();
    let mut force_scan = false;
    let mut price_default = 0;
    let mut paid_class = squad_tui::wizard::PaidPriceClass::Mid;
    let mut previous_roster: Option<SetupRoster> = None;
    'key: loop {
        let (key, free_only) = loop {
            let key = match input.text("Key:", &key_default, true).await? {
                Answer::Text(s) if !s.is_empty() => s,
                _ => return Ok(false),
            };
            key_default.clone_from(&key);
            say("Checking the key. No model reply is generated.")?;
            let base = environment
                .get("OPENROUTER_BASE_URL")
                .map(String::as_str)
                .unwrap_or("https://openrouter.ai/api/v1");
            match crate::wizard::validate_key(base, &key).await {
                Ok(free_only) => break (key, free_only),
                Err(message) => {
                    key_default.clear();
                    say(&message)?;
                }
            }
        };
        'prices: loop {
            let mut free = match input
                .menu(
                    "Choose model prices",
                    &choices(&["Free models", "Paid models"]),
                    price_default,
                )
                .await?
            {
                Answer::Text(n) => n == "0",
                Answer::Back => continue 'key,
                Answer::Quit => return Ok(false),
            };
            price_default = usize::from(!free);
            let base = environment
                .get("OPENROUTER_BASE_URL")
                .map(String::as_str)
                .unwrap_or("https://openrouter.ai/api/v1");
            if !free && free_only {
                say(
                    "This key has no paid credits. Enter a funded key before paid checks. Nothing has been saved.",
                )?;
                continue 'key;
            }
            let catalog = crate::catalog::for_setup(options, environment, base).await;
            let (candidates, report, prices) = loop {
                let candidates = crate::catalog::picker_candidates(&catalog)
                    .into_iter()
                    .filter(|c| c.free == free)
                    .collect::<Vec<_>>();
                let mut scan_env = environment.clone();
                scan_env.insert("OPENROUTER_API_KEY".into(), key.clone());
                let mut scan =
                    crate::wizard::accepted_scan_config(options, &scan_env, None).map_err(error)?;
                scan.ping.force |= force_scan;
                scan.judge.model =
                    crate::wizard::scan_judge_model(&catalog, None, !free).map_err(error)?;
                let metadata = squad_core::ping::scan_catalog(&scan)
                    .await
                    .map_err(|e| error(e.message))?;
                let plan = crate::wizard::scan_plan::ScanPlan::build(
                    metadata,
                    &candidates,
                    &scan.judge.model,
                    !free,
                );
                say(&narration(&plan.consent(scan.budget.daily_max_usd)))?;
                let scan_bound = plan.bound_usd.min(scan.budget.daily_max_usd);
                let scan_threshold = scan.budget.ordinary_confirm_micros;
                let explicit = !free
                    && admission::upper_bound_from_usd(scan_bound).map_or(true, |bound| {
                        admission::exceeds_confirmation_threshold(bound, scan_threshold)
                    });
                match input
                    .menu(
                        "Model checks",
                        &choices(&["Check models", "Cancel setup without saving"]),
                        if explicit { 2 } else { 0 },
                    )
                    .await?
                {
                    Answer::Text(n) if n == "0" => {}
                    Answer::Back => continue 'prices,
                    _ => {
                        if input.ended {
                            say(PRICE_REVIEW_CANCELLED)?;
                        }
                        return Ok(false);
                    }
                }
                if free {
                    scan.budget.daily_max_usd = 0.0;
                }
                let report = squad_core::ping::diagnose_snapshot_with_progress(
                    &scan,
                    &plan.snapshot,
                    &|_| {},
                )
                .await
                .map_err(|e| error(e.message))?;
                let notice = crate::wizard::quota::for_report(&report, chrono::Utc::now());
                if let Some(notice) = &notice {
                    say(&notice.message())?;
                }
                let availability =
                    crate::wizard::Picker::new(candidates.clone(), report.clone(), free);
                if crate::wizard::unavailable::no_usable(&availability) {
                    say(
                        "No models passed the approved availability and readiness checks. No model selections were saved.",
                    )?;
                    match input
                        .menu(
                            if notice
                                .as_ref()
                                .is_some_and(|notice| notice.all_free_blocked)
                            {
                                "Free model quota exhausted"
                            } else {
                                "No usable models"
                            },
                            &choices(&[
                                if session_only {
                                    "Leave without saving"
                                } else {
                                    "Save my key and try again later"
                                },
                                "Choose paid models",
                                "Quit without saving",
                            ]),
                            0,
                        )
                        .await?
                    {
                        Answer::Text(n) if n == "0" => {
                            if !session_only {
                                if !save_key_later(input, options, &mut path, &key).await? {
                                    return Ok(false);
                                }
                                say("Key saved for later. No roster was changed.")?;
                            }
                            say("No work started. Try setup again later.")?;
                            return Ok(false);
                        }
                        Answer::Text(n) if n == "1" => {
                            if free_only {
                                say(
                                    "This key has no paid credits. Enter a funded key before paid checks.",
                                )?;
                                continue 'key;
                            }
                            free = false;
                            continue;
                        }
                        Answer::Back => continue 'prices,
                        _ => return Ok(false),
                    }
                }
                break (candidates, report, plan.snapshot.catalog.models);
            };
            if candidates.is_empty() {
                say("No models are available.\nSetup was not saved.")?;
                return Ok(false);
            }
            price_default = usize::from(!free);
            let mut picker = crate::wizard::Picker::new(candidates, report, free);
            picker.preferred_judge = catalog
                .candidates
                .iter()
                .find(|c| c.recommended_judge && c.free == free)
                .map(|c| c.model_id.clone());
            picker.apply_proven(catalog.proven.clone());
            crate::wizard::annotate_picker_prices(&mut picker, &prices);
            if !free {
                picker.apply_paid_price_class(paid_class);
            }
            if let Some(saved) = previous_roster.take().filter(|saved| saved.free == free) {
                if let Some(class) = saved.price_class {
                    // Recompute the same band against fresh prices, rather than
                    // relabelling a formerly cheap binding after a price change.
                    picker.apply_paid_price_class(class);
                    if remember_roster(&picker, free).models != saved.models {
                        say(&format!(
                            "The refreshed {} price class selects different models.\nReview the displayed models and prices before saving.",
                            class.label()
                        ))?;
                    }
                } else {
                    let numbers = saved
                        .models
                        .iter()
                        .map(|model| {
                            picker
                                .candidates
                                .iter()
                                .position(|candidate| &candidate.id == model)
                                .map(|index| (index + 1).to_string())
                        })
                        .collect::<Option<Vec<_>>>();
                    let restored = numbers
                        .and_then(|numbers| select_roster(&mut picker, &numbers.join(" ")).ok());
                    if restored.is_some() {
                        picker.paid_price_class = saved.price_class;
                    } else {
                        picker.checked.fill(false);
                        picker.paid_price_class = None;
                        picker.paid_price_range = None;
                        say(
                            "Your previous models cannot be restored. No models are selected. Choose eligible numbers, back, or quit. Enter keeps this question open until you choose eligible models.",
                        )?;
                    }
                }
            }
            let candidates = picker.candidates.clone();
            'roster: loop {
                let default = picker
                    .checked
                    .iter()
                    .enumerate()
                    .filter_map(|(i, checked)| checked.then_some((i + 1).to_string()))
                    .collect::<Vec<_>>()
                    .join(" ");
                say(
                    "Roster.\nEnter uses the listed default.\nOr type model numbers separated by spaces.\nOther commands: free, cheap, mid, premium, expert, retry.\nThe ready-model shortcut is unavailable here; select model numbers using each row's Readiness. Expert toggles eligibility but keeps the same spoken row fields.\nExpert detail columns are unavailable here; type quit, unset SQUAD_PLAIN, then run squad without --plain in a capable terminal.",
                )?;
                if let Some(class) = picker.paid_price_class {
                    say(&format!("Paid price class: {}.", class.label()))?;
                }
                for (i, c) in candidates.iter().enumerate() {
                    let result = &picker.results[i];
                    let price = if c.free {
                        "Free. Zero dollars per reply.".into()
                    } else {
                        picker.reply_prices.get(&c.nick).map(|price| format!("Approximately {price:.6} dollars per reply, assuming 500 input and 500 output tokens.")).unwrap_or_else(|| "Per-reply price is not confirmed. Not selectable.".into())
                    };
                    say(&format!(
                        "{}. {}. Model {}. {} Readiness: {}. {}",
                        i + 1,
                        c.nick,
                        c.id,
                        price,
                        result.short_reason(),
                        c.note.as_deref().unwrap_or("")
                    ))?;
                }
                say(&format!("Default models: {default}."))?;
                let checked = loop {
                    let chosen = match input
                        .text("Models (default shown):", &default, false)
                        .await?
                    {
                        Answer::Text(s) => s,
                        Answer::Back => {
                            previous_roster = Some(remember_roster(&picker, free));
                            continue 'prices;
                        }
                        Answer::Quit => return Ok(false),
                    };
                    match chosen.as_str() {
                        "retry" => {
                            previous_roster = Some(remember_roster(&picker, free));
                            force_scan = true;
                            continue 'prices;
                        }
                        "expert" => {
                            picker.toggle_expert();
                            continue 'roster;
                        }
                        "free" => {
                            if !free {
                                price_default = 0;
                                previous_roster = None;
                                continue 'prices;
                            }
                            picker.select_free();
                            continue 'roster;
                        }
                        "cheap" | "mid" | "premium" => {
                            let class = match chosen.as_str() {
                                "cheap" => squad_tui::wizard::PaidPriceClass::Cheap,
                                "premium" => squad_tui::wizard::PaidPriceClass::Premium,
                                _ => squad_tui::wizard::PaidPriceClass::Mid,
                            };
                            paid_class = class;
                            if free {
                                price_default = 1;
                                previous_roster = None;
                                continue 'prices;
                            }
                            picker.apply_paid_price_class(class);
                            continue 'roster;
                        }
                        _ => {}
                    }
                    match select_roster(&mut picker, &chosen) {
                        Ok(checked) => break checked,
                        Err(reason) => say(&reason)?,
                    }
                };
                let judge = crate::wizard::debate_judge(&picker)
                    .map(|(judge, _)| judge.to_owned())
                    .ok_or_else(|| error("No working judge is ready."))?;
                say(&format!("Judge: {judge}."))?;
                match input
                    .menu(
                        "Save key and roster",
                        &choices(&[if session_only {
                            "Use setup for this session only"
                        } else {
                            "Save setup"
                        }]),
                        0,
                    )
                    .await?
                {
                    Answer::Text(n) if n == "0" => {}
                    Answer::Back => continue 'roster,
                    _ => return Ok(false),
                }
                let mut save_approved = true;
                while !session_only {
                    if save_approved {
                        match crate::wizard::setup_destination::prepare_destination(&path).and_then(
                            |()| crate::wizard::save(&path, &key, &candidates, &checked, &judge),
                        ) {
                            Ok(()) => break,
                            Err(reason) => say(&reason)?,
                        }
                    }
                    save_approved = false;
                    match input
                        .menu(
                            "Setup could not be saved",
                            &choices(&[
                                "Choose another file",
                                "This session only",
                                "Quit without saving",
                            ]),
                            0,
                        )
                        .await?
                    {
                        Answer::Text(n) if n == "0" => {
                            let Answer::Text(file) = input
                                .text("Settings file:", "squad-settings.conf", false)
                                .await?
                            else {
                                return Ok(false);
                            };
                            path = options.working_dir.join(file);
                            if let Err(reason) =
                                crate::wizard::setup_destination::prepare_destination(&path)
                            {
                                say(&reason)?;
                                continue;
                            }
                            if input
                                .menu("Save key and roster", &choices(&["Save setup"]), 0)
                                .await?
                                != Answer::Text("0".into())
                            {
                                return Ok(false);
                            }
                            save_approved = true;
                        }
                        Answer::Text(n) if n == "1" => session_only = true,
                        _ => return Ok(false),
                    }
                }
                // The process snapshot takes precedence over files; remove its old roster.
                environment.retain(|name, _| {
                    !name.starts_with("SQUAD_MODEL_")
                        && name != "OPENROUTER_API_KEY"
                        && name != "SQUAD_JUDGE_MODEL"
                        && name != "SQUAD_JUDGE_FALLBACKS"
                });
                if session_only {
                    environment.insert("OPENROUTER_API_KEY".into(), key);
                    for (candidate, checked) in candidates.iter().zip(&checked) {
                        if *checked {
                            environment.insert(
                                format!("SQUAD_MODEL_{}", candidate.nick.to_uppercase()),
                                candidate.id.clone(),
                            );
                        }
                    }
                    environment.insert("SQUAD_JUDGE_MODEL".into(), judge);
                    say("Setup is available for this session only. Nothing was saved.")?;
                } else {
                    options.env_file = Some(path);
                    say("Setup saved.")?;
                }
                return Ok(true);
            }
        }
    }
}

fn app(config: &SquadConfig, id: &str) -> Result<App, RoomError> {
    // This is a pure capability resolver. No terminal probes or drawing occur.
    let caps =
        squad_tui::fx::TerminalCaps::resolve(|_| None, false, ratatui::layout::Size::new(80, 24))
            .map_err(|_| error("Cannot initialize result controller."))?;
    let mut app = App::new(caps);
    app.session_id = Some(id.into());
    app.confirmation_limit_usd = config.budget.debate_confirm_usd;
    app.configure_readiness(config);
    app.configure_guidance(&config.data_dir, None);
    Ok(app)
}
fn parse_request(state: &crate::adapter::State, message: &str) -> Result<Request, RoomError> {
    let context = RoomHandle::parse_context(state);
    let meta = parser::SubmissionMeta::default();
    let parsed = parse(message, &meta, &context).map_err(|e| error(e.message))?;
    Request::from_parsed_with_context(EventId::new(), parsed, &meta, &context, false)
        .map_err(|e| error(e.message))
}
fn shell_word(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

fn session_root(config: &SquadConfig) -> &std::path::Path {
    config
        .data_dir
        .parent()
        .and_then(std::path::Path::parent)
        .unwrap_or(&config.data_dir)
}

fn session_routes(
    root: &std::path::Path,
    sessions: &[crate::sessions::Summary],
    env_file: Option<&std::path::Path>,
) -> Result<(), RoomError> {
    say(
        "Session rename and delete are unavailable inside plain mode. Type quit before running these commands. Rename replaces the name; delete asks for confirmation and keeps saved files and spend records. Replace 'New session name' with your chosen name.",
    )?;
    let root = shell_word(&root.to_string_lossy());
    let settings = env_file
        .map(|path| format!(" --env-file {}", shell_word(&path.to_string_lossy())))
        .unwrap_or_default();
    for saved in sessions {
        let id = shell_word(&saved.id);
        say(&format!(
            "Session {}. ID {}.\nRename: squad sessions rename {id} 'New session name' --data-dir {root}\nDelete with confirmation: squad sessions delete {id} --data-dir {root}\nResume: squad --plain -r {id} --data-dir {root}{settings}",
            saved.name, saved.id
        ))?;
    }
    say(
        "Recommended: keep this session or choose a listed session. Back returns; quit leaves saved work intact.",
    )
}

fn export_route(
    app: &App,
    config: &SquadConfig,
    session_id: &str,
    request: &Request,
) -> Result<bool, RoomError> {
    let (scope, contest, path) = match request {
        Request::Export { scope, id } => {
            let target = match squad_tui::actions::resolve_export_target(&app.session, scope, *id) {
                Ok(target) => target,
                Err(reason) => {
                    say(&reason)?;
                    say(
                        "Recommended: use /export room to save the transcript, or select a completed result before exporting its scope. Back returns to mode choices; quit keeps saved work.",
                    )?;
                    return Ok(true);
                }
            };
            (
                serde_json::to_value(scope)
                    .ok()
                    .and_then(|value| value.as_str().map(str::to_owned))
                    .ok_or_else(|| error("Cannot name this export scope."))?,
                target.map(|id| format!(" {id}")).unwrap_or_default(),
                "squad-export.md".to_owned(),
            )
        }
        Request::Save { path } => {
            say(
                "Focused-reply Save is unavailable here. The replacement below saves the entire room transcript, including committed replies, instead. Automatic contest result saving is separate.",
            )?;
            (
                "room".to_owned(),
                String::new(),
                path.clone().unwrap_or_else(|| "squad-room.md".into()),
            )
        }
        _ => return Ok(false),
    };
    say(&format!(
        "Export uses the saved-store reader outside this plain session. No provider work was requested.\nRecommended: type quit, then run:\nsquad export {scope}{contest} -r {} --data-dir {} -o {}\nOr continue with room input; back returns to mode choices; quit keeps saved work.",
        shell_word(session_id),
        shell_word(&session_root(config).to_string_lossy()),
        shell_word(&path),
    ))?;
    Ok(true)
}

async fn session_loop(
    input: &mut Input,
    room: &RoomHandle,
    config: &SquadConfig,
    id: &str,
) -> Result<u8, RoomError> {
    let mut app = app(config, id)?;
    let mut next: Option<Request> = None;
    let mut draft: Option<String> = None;
    let mut chatting = !app.guided_menus_enabled();
    let mut mode_default = "tournament".to_owned();
    // Restore durable pending approvals and human pauses before offering new work.
    let state = RoomApi::state(room).await;
    let snapshot = squad_tui::room_adapter::snapshot(&state.room, state.events.clone());
    app.session.restore(snapshot);
    input.free_roster = app.free_room();
    app.restore_plan_chain_intent();
    app.refresh_chain_references();
    if app.now_what.chain_error.is_none() {
        app.restore_now_what();
    }
    if let Some(preflight) = app.session.snapshot.preflights.last().cloned() {
        next = approve(input, room, &preflight).await?;
    } else if RoomHandle::parse_context(&state).pending_human.is_some()
        || RoomHandle::parse_context(&state).pending_pick.is_some()
    {
        next = human(input, &state).await?;
    } else if let Some((work, _)) = plain_quota_hold(state.events.iter()) {
        wait(input, room, work.trigger_event_id).await?;
    } else if let Some((_, request)) = app.now_what.pending_reply {
        wait(input, room, request).await?;
    } else if app.session.active_contest() {
        // The engine has recovered active work on opening the saved room.
        next = None;
        if let Some(event) = state
            .events
            .iter()
            .rev()
            .find(|e| matches!(e.content, EnvelopePayload::UserMessage(_)))
        {
            wait(input, room, event.base.id).await?;
        }
    }
    'session: loop {
        if let Some(request) = next.take() {
            if export_route(&app, config, id, &request)? {
                continue;
            }
            let mut request = request;
            loop {
                if !approve_unquoted(input, room, &request).await? {
                    if input.quitting {
                        return Ok(0);
                    }
                    continue 'session;
                }
                let cancelled = matches!(
                    request,
                    Request::ContestCancel { .. }
                        | Request::DebateCancel { .. }
                        | Request::QuestionCancel { .. }
                );
                let result = submit_plain(room, request).await;
                app.acknowledge(result.clone());
                match result {
                    RequestResult::Accepted { request_id, .. } => {
                        if cancelled {
                            say("Price review cancelled. No new work was approved.")?;
                        } else {
                            wait(input, room, request_id).await?;
                        }
                        if chatting {
                            let state = RoomApi::state(room).await;
                            let related = crate::adapter::related(&state, request_id);
                            for event in state
                                .events
                                .iter()
                                .filter(|event| related.contains(&event.base.id))
                            {
                                if let EnvelopePayload::MessageFinal(reply)
                                | EnvelopePayload::AgentReply(reply) = &event.content
                                {
                                    let name = match &event.base.sender {
                                        Actor::Member(name) => name.to_string(),
                                        _ => "Judge".into(),
                                    };
                                    say(&format!("Reply from {name}."))?;
                                    if !document(input, &reply.content).await? {
                                        return Ok(0);
                                    }
                                }
                            }
                        }
                        if !cancelled {
                            draft = None;
                        }
                        break;
                    }
                    RequestResult::PendingConfirmation { preflight, .. } => {
                        match approve(input, room, &preflight).await? {
                            Some(next_request) => request = next_request,
                            None => return Ok(0),
                        }
                    }
                    RequestResult::Rejected { error: refusal, .. } => {
                        let current = RoomApi::state(room).await;
                        if let Some(pending) = RoomHandle::parse_context(&current).pending_human {
                            say(refusal
                                .text
                                .to_string()
                                .lines()
                                .next()
                                .unwrap_or("That answer is not valid."))?;
                            input.empty_default = Some(
                                match RoomHandle::parse_context(&current).active_contest {
                                    Some(ContestState::Debugging(_)) => {
                                        "Report an unknown test result"
                                    }
                                    Some(ContestState::Readback(_)) => {
                                        "Leave these questions unresolved"
                                    }
                                    _ => "Continue without additional human notes",
                                }
                                .to_owned(),
                            );
                            match input.text("Answer:", "", false).await? {
                                Answer::Text(text) => {
                                    request = Request::HumanAnswer {
                                        request_id: EventId::new(),
                                        contest_id: pending.contest_id,
                                        expected_state_version: pending.state_version,
                                        text: (!text.is_empty()).then_some(text),
                                    };
                                    continue;
                                }
                                _ => break,
                            }
                        }
                        say(&format!("Work was not started.\n{}", refusal.text))?;
                        if let Some(recovery) =
                            recover(input, &mut app, refusal, &mut draft).await?
                        {
                            request = recovery;
                            continue;
                        }
                        if input.quitting {
                            return Ok(0);
                        }
                        break;
                    }
                    RequestResult::Internal(InternalResult::Text { text }) => {
                        say(&text)?;
                        break;
                    }
                    _ => break,
                }
            }
        }
        if input.quitting {
            return Ok(0);
        }
        if input.models {
            return Ok(2);
        }
        if input.returning {
            input.returning = false;
            return Ok(1);
        }
        let state = RoomApi::state(room).await;
        app.session.restore(squad_tui::room_adapter::snapshot(
            &state.room,
            state.events.clone(),
        ));
        if let Some((contest, job)) = app.prepare_now_what() {
            let saved = squad_tui::save::save_artifact(room, job).await;
            if let Ok(saved) = &saved {
                say(&format!("Saved file: {}", saved.path.display()))?;
                if !document(input, &saved.markdown).await? {
                    return Ok(0);
                }
            } else if let Err(message) = &saved {
                say(message)?;
            }
            app.finish_now_what_save(contest, saved);
            app.refresh_chain_references();
        }
        if let Some(menu) = &app.now_what.menu {
            if app.now_what.confirmation.is_some() {
                say(SESSION_BUDGET_SCOPE)?;
            }
            // Render the existing controller's decisions in their existing order.
            for line in &menu.title {
                if line.starts_with("Approval needs Y:") {
                    continue;
                }
                say(&narration(line))?;
            }
            let rows = menu.options.clone();
            let labels = rows
                .iter()
                .enumerate()
                .map(|(i, row)| {
                    let reason = menu
                        .unavailable
                        .get(&i)
                        .map(|s| format!(". Unavailable: {s}"))
                        .unwrap_or_default();
                    format!(
                        "{}. {}{}{}",
                        if app.now_what.confirmation.is_some() && row.key == 'y' {
                            "Run this step"
                        } else { match row.action {
                            Action::Patch => "Patch",
                            Action::Prd => "Write the PRD",
                            Action::Nancy => "Negative Nancy",
                            Action::BlowUp => "Blow it up",
                            _ => row.label.as_str(),
                        } },
                        if row.action == Action::ChangeJudge {
                            "Judge-only repair requires the full terminal interface; choose for resume instructions"
                        } else {
                            row.description.as_str()
                        },
                        row.price
                            .as_ref()
                            .map(|p| format!(". {p}"))
                            .unwrap_or_default(),
                        reason
                    )
                })
                .collect::<Vec<_>>();
            let default = menu
                .folded_primary
                .unwrap_or(menu.selected)
                .min(rows.len().saturating_sub(1));
            let default = if app.now_what.confirmation.is_some()
                && app.now_what.quoted_cost.as_ref().is_none_or(|cost| {
                    !app.followup_enter_allowed(cost)
                        || (input.free_roster && app.followup_ceiling(cost) != Some(0.0))
                }) {
                say(&format!(
                    "Enter goes back when the price is unavailable or needs explicit approval under your price class, {} dollar confirmation threshold, or remaining daily limit.",
                    money(app.confirmation_limit_usd)
                ))?;
                rows.iter()
                    .position(|row| row.action == Action::Back)
                    .unwrap_or(labels.len())
            } else {
                default
            };
            input.ids = Some(rows.iter().map(|row| 101 + row.action as usize).collect());
            match input.menu("Next step", &labels, default).await? {
                Answer::Quit => {
                    if input.ended && app.now_what.confirmation.is_some() {
                        say(PRICE_REVIEW_CANCELLED)?;
                    }
                    return Ok(0);
                }
                Answer::Back => {
                    if let Some(index) = rows
                        .iter()
                        .position(|row| row.action == Action::Back)
                        .or_else(|| rows.iter().position(|row| row.action == Action::Leave))
                    {
                        next = select_result(&mut app, index, !input.used_default);
                        continue;
                    }
                    app.now_what.menu = None;
                }
                Answer::Text(n) => {
                    let index = n
                        .parse::<usize>()
                        .map_err(|_| error("Invalid next step."))?;
                    if let Some(reason) = menu.unavailable.get(&index) {
                        say(reason)?;
                        continue;
                    }
                    let action = rows[index].action;
                    match action {
                        Action::Read => {
                            if let Some(saved) =
                                app.now_what.result.as_ref().and_then(|r| r.saved.as_ref())
                                && !document(input, &saved.markdown).await?
                            {
                                return Ok(0);
                            }
                            continue;
                        }
                        Action::Models | Action::CheckKey => {
                            if let Err(message) = app.prepare_prd_model_change() {
                                say(&message)?;
                                continue;
                            }
                            input.models = true;
                            return Ok(2);
                        }
                        Action::ChangeJudge => {
                            say(
                                "Plain mode cannot change only the judge. To keep the room members and saved PRD trees, quit and resume this session in a capable terminal using the same settings file and data directory.",
                            )?;
                            say(&format!(
                                "Remove --plain, unset SQUAD_PLAIN, and run:\n{}",
                                full_resume_command(config, id)
                            ))?;
                            match input
                                .menu(
                                    "Judge repair route",
                                    &choices(&[
                                        "Back to this saved result; keep the judge and members",
                                        "Quit; resume in the full terminal interface",
                                    ]),
                                    0,
                                )
                                .await?
                            {
                                Answer::Quit => return Ok(0),
                                Answer::Text(n) if n == "1" => return Ok(0),
                                _ => continue,
                            }
                        }
                        Action::EditPlan => {
                            // The native action populates the full-screen editor. Transfer
                            // that retained request to the line-oriented editor instead.
                            let original = app
                                .now_what
                                .result
                                .as_ref()
                                .filter(|result| result.action.is_none())
                                .and_then(|result| result.rematch_command.clone());
                            next = select_result(&mut app, index, !input.used_default);
                            draft = original.or_else(|| {
                                (!app.input.text().trim().is_empty())
                                    .then(|| app.input.text().to_owned())
                            });
                            app.notice.take();
                            say(
                                "Saved work is kept. Review and edit the retained request below before retrying.",
                            )?;
                            continue;
                        }
                        Action::ErrorDetails => {
                            if let Some(message) = app
                                .now_what
                                .result
                                .as_ref()
                                .and_then(|r| r.error.as_deref())
                            {
                                say(message)?;
                            }
                            continue;
                        }
                        _ => {
                            next = select_result(&mut app, index, !input.used_default);
                            if let Some(message) = app.notice.take() {
                                say(&narration(&message))?;
                            }
                            continue;
                        }
                    }
                }
            }
        }
        if chatting {
            say(
                "Chat. Address a model by name, or use @all. Back returns to mode choices. A message can spend within your daily limit.",
            )?;
            let message = match input.text("Room message:", "@all hello", false).await? {
                Answer::Text(message) => {
                    if message.starts_with('@') || message.trim_start().starts_with('/') {
                        message
                    } else {
                        format!("@all {message}")
                    }
                }
                Answer::Back => {
                    chatting = false;
                    continue;
                }
                Answer::Quit => return Ok(0),
            };
            match message.trim() {
                "/sessions" => {
                    let sessions = crate::sessions::list(session_root(config))
                        .map_err(crate::adapter::error)?;
                    session_routes(session_root(config), &sessions, config.env_file.as_deref())?;
                    say(
                        "To open another session, use its Resume command after quit. To return to Start here, type back for mode choices, then back again.",
                    )?;
                    continue;
                }
                "/theme" => {
                    say(
                        "Theme selection is unavailable here because plain output has no colour or full-screen layout. To list installed themes, type quit then run squad theme list. To select a theme, unset SQUAD_PLAIN and resume in a capable terminal using:",
                    )?;
                    say(&full_resume_command(config, id))?;
                    say(
                        "Recommended: continue with plain room input. Back returns to mode choices; quit keeps saved work.",
                    )?;
                    continue;
                }
                _ => {}
            }
            match parse_request(&state, &message) {
                Ok(Request::Help) => {
                    say(HELP)?;
                    say(ACTION_LIMITS)?;
                    say(&format!(
                        "Full terminal resume command after quit and unsetting SQUAD_PLAIN:\n{}",
                        full_resume_command(config, id)
                    ))?;
                }
                Ok(request @ (Request::Save { .. } | Request::Export { .. })) => {
                    export_route(&app, config, id, &request)?;
                }
                Ok(Request::Models) => {
                    say("Current models.")?;
                    for agent in &config.agents {
                        say(&format!(
                            "Member {} uses model {}.",
                            agent.nick, agent.model
                        ))?;
                    }
                    say(&format!("The judge uses model {}.", config.judge.model))?;
                    match input
                        .menu(
                            "Model information",
                            &choices(&[
                                "Keep these models and return to room input",
                                "Change models using setup",
                            ]),
                            0,
                        )
                        .await?
                    {
                        Answer::Text(choice) if choice == "1" => {
                            input.models = true;
                            return Ok(2);
                        }
                        Answer::Back => chatting = false,
                        Answer::Quit => return Ok(0),
                        _ => {}
                    }
                }
                Ok(request) if message.trim_start().starts_with('/') => {
                    // Preserve native command syntax; local commands are never model chat.
                    next = Some(request);
                }
                Ok(request) => next = Some(request),
                Err(reason) => say(&reason.message)?,
            }
            continue;
        }
        if let Some(saved) = draft.take() {
            say("Draft request. Mode, targets and text are retained.")?;
            preview_text(&saved, 1000)?;
            match input
                .menu(
                    "Draft request",
                    &choices(&[
                        "Edit request",
                        "Run request",
                        "Discard request",
                        "Read complete request",
                    ]),
                    0,
                )
                .await?
            {
                Answer::Quit => return Ok(0),
                Answer::Back => {
                    draft = Some(saved);
                    continue;
                }
                Answer::Text(n) if n == "3" => {
                    if !document(input, &format!("```text\n{saved}\n``` ")).await? {
                        return Ok(0);
                    }
                    draft = Some(saved);
                    continue;
                }
                Answer::Text(n) if n == "2" => continue,
                answer => {
                    let message = if answer == Answer::Text("0".into()) {
                        say(
                            "Edit the complete request, including targets and mode. Type backslash n for a line break.",
                        )?;
                        match input.text("Request:", &saved, false).await? {
                            Answer::Text(text) => {
                                if input.file_text || input.literal_text || text == saved {
                                    text
                                } else {
                                    text.replace("\\n", "\n")
                                }
                            }
                            Answer::Back => {
                                draft = Some(saved);
                                continue;
                            }
                            Answer::Quit => return Ok(0),
                        }
                    } else {
                        saved
                    };
                    let state = RoomApi::state(room).await;
                    match parse_request(&state, &message) {
                        Ok(request) => next = Some(request),
                        Err(message) => say(&message.message)?,
                    }
                    draft = Some(message);
                    continue;
                }
            }
        }
        let modes = parser::export_scopes()
            .into_iter()
            .filter(|name| *name != "room")
            .chain(["chat", "break", "preferences"])
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let labels = modes
            .iter()
            .map(|mode| {
                let label: String = if mode == "chat" {
                    "Just chat".into()
                } else if mode == "break" {
                    "Break something".into()
                } else if mode == "preferences" {
                    "Preferences".into()
                } else if mode == "tournament" {
                    "Build a plan. Tournament".into()
                } else if mode == "bass_ackwards_prd" {
                    "Write the PRD".into()
                } else {
                    mode.replace('_', " ")
                };
                if let Some((_, description)) = squad_tui::typeahead::MODES
                    .iter()
                    .find(|(token, _)| token.trim_start_matches('$') == mode)
                {
                    format!("{label}. {description}")
                } else {
                    label
                }
            })
            .collect::<Vec<_>>();
        let mut mode = match input
            .menu(
                "Choose a mode",
                &labels,
                modes.iter().position(|m| m == &mode_default).unwrap_or(0),
            )
            .await?
        {
            Answer::Text(n) => modes[n
                .parse::<usize>()
                .map_err(|_| error("Invalid mode choice."))?]
            .clone(),
            Answer::Back => return Ok(1),
            Answer::Quit => return Ok(0),
        };
        if mode != "preferences" {
            mode_default.clone_from(&mode);
        }
        if mode == "preferences" {
            if let Answer::Text(choice) = input
                .menu(
                    "Preferences",
                    &choices(&["Guided choices", "Expert room input"]),
                    usize::from(!app.guided_menus_enabled()),
                )
                .await?
            {
                let enabled = choice == "0";
                if enabled != app.guided_menus_enabled() {
                    app.toggle_guidance();
                }
                chatting = !enabled;
            }
            if input.quitting {
                return Ok(0);
            }
            continue;
        }
        if mode == "break" {
            let modes = squad_tui::guided::modes(squad_tui::guided::Door::Break);
            let labels = modes
                .iter()
                .map(|(token, description)| {
                    format!(
                        "{}. {description}",
                        token.trim_start_matches('$').replace('_', " ")
                    )
                })
                .collect::<Vec<_>>();
            match input.menu("Break something", &labels, 0).await? {
                Answer::Text(choice) => {
                    mode = modes[choice
                        .parse::<usize>()
                        .map_err(|_| error("Invalid mode."))?]
                    .0
                    .trim_start_matches('$')
                    .into()
                }
                Answer::Back => continue,
                Answer::Quit => return Ok(0),
            }
        }
        if mode == "chat" {
            chatting = true;
            continue;
        }
        say(
            "Type the task on one line.\nUse backslash n for a line break.\nOptionally begin with target names such as @member0.\nEnter uses the displayed task.\nType back to choose a mode, or quit to leave.",
        )?;
        let mut task_default = "Build a task service".to_owned();
        'task: loop {
            let task = match input.text("Task:", &task_default, false).await? {
                Answer::Text(s) => s,
                Answer::Back => continue 'session,
                Answer::Quit => return Ok(0),
            };
            let literal = input.file_text || input.literal_text || task == task_default;
            let task = if literal {
                task
            } else {
                task.replace("\\n", "\n")
            };
            task_default.clone_from(&task);
            let mut offset = 0;
            while task[offset..].starts_with('@') {
                let Some(end) = task[offset..].find(' ') else {
                    break;
                };
                offset += end + 1;
            }
            let (targets, task) = if offset > 0 {
                (&task[..offset - 1], &task[offset..])
            } else {
                ("@all", task.as_str())
            };
            let mut targets_default = targets.to_owned();
            'participants: loop {
                say(&format!("Who takes part in {}?", mode_name(&mode)))?;
                for (i, agent) in config.agents.iter().enumerate() {
                    say(&format!(
                        "{}. {}. Model {}.",
                        i + 1,
                        agent.nick,
                        agent.model
                    ))?;
                }
                say(
                    "Type model numbers separated by spaces, or @names. Enter keeps the displayed participants.",
                )?;
                let targets = loop {
                    match input.text("Participants:", &targets_default, false).await? {
                        Answer::Text(answer) if answer == "all" || answer == "everyone" => {
                            break "@all".to_owned();
                        }
                        Answer::Text(answer) if answer.starts_with('@') => break answer,
                        Answer::Text(answer) => {
                            let selected = answer
                                .split_whitespace()
                                .map(|n| {
                                    n.parse::<usize>()
                                        .ok()
                                        .and_then(|n| n.checked_sub(1))
                                        .and_then(|n| config.agents.get(n))
                                        .map(|agent| format!("@{}", agent.nick))
                                })
                                .collect::<Option<Vec<_>>>();
                            if let Some(selected) = selected
                                && !selected.is_empty()
                            {
                                break selected.join(" ");
                            }
                            say("Choose listed model numbers or names.")?;
                        }
                        Answer::Back => continue 'task,
                        Answer::Quit => return Ok(0),
                    }
                };
                targets_default.clone_from(&targets);
                let state = RoomApi::state(room).await;
                let message = if matches!(mode.as_str(), "crosscheck" | "rank" | "trace" | "tune") {
                    let default = if mode == "rank" {
                        "Repair data loss; Improve search; Refresh icons"
                    } else {
                        "Keep the service reliable."
                    };
                    say(
                        "Provide source material on one line.\nFor rank, separate items with semicolons.\nEnter uses the example material.",
                    )?;
                    say(&format!("Default material: {default}"))?;
                    let material = match input.text("Material:", default, false).await? {
                        Answer::Text(s) => s,
                        Answer::Back => continue 'participants,
                        Answer::Quit => return Ok(0),
                    };
                    let material = if mode == "rank" {
                        material.replace(';', "\n")
                    } else {
                        material
                    };
                    let task = if mode == "tune" {
                        format!("PROMPT {task}")
                    } else {
                        task.to_owned()
                    };
                    format!("{targets} ${mode} {task}\n--\n{material}")
                } else {
                    format!("{targets} ${mode} {task}")
                };
                draft = Some(message.clone());
                match parse_request(&state, &message) {
                    Ok(request) => next = Some(request),
                    Err(message) => say(&message.message)?,
                }
                break;
            }
            break;
        }
    }
}
fn select_result(app: &mut App, index: usize, explicit: bool) -> Option<Request> {
    let key = if explicit {
        app.now_what
            .menu
            .as_ref()
            .and_then(|menu| menu.options.get(index))
            .map_or(crossterm::event::KeyCode::Enter, |row| {
                crossterm::event::KeyCode::Char(row.key)
            })
    } else {
        crossterm::event::KeyCode::Enter
    };
    if let Some(menu) = &mut app.now_what.menu {
        menu.full_list = true;
        menu.selected = index;
    }
    app.now_what_event(&crossterm::event::Event::Key(
        crossterm::event::KeyEvent::new(key, crossterm::event::KeyModifiers::NONE),
    ));
    app.pending.take()
}

async fn submit_plain(room: &RoomHandle, request: Request) -> RequestResult {
    match &request {
        Request::UserMessage {
            parsed: ParsedInput::Message { .. },
            ..
        }
        | Request::Retry { .. }
        | Request::Regen { .. } => {
            room.submit_bounded_question(
                request,
                squad_core::room::QuestionAdmissionOptions {
                    ceiling_micros: None,
                    force_review: false,
                },
            )
            .await
        }
        _ => room.submit(request).await,
    }
}

async fn submit_plain_with_review(
    input: &mut Input,
    room: &RoomHandle,
    mut request: Request,
) -> Result<Option<RequestResult>, RoomError> {
    loop {
        match submit_plain(room, request).await {
            RequestResult::PendingConfirmation { preflight, .. } => {
                let Some(reviewed) = approve(input, room, &preflight).await? else {
                    return Ok(None);
                };
                request = reviewed;
            }
            result => return Ok(Some(result)),
        }
    }
}

// These operations dispatch before a native contest preflight exists. The daily
// cap is a conservative disclosed bound, not an invented model-price estimate.
fn unquoted_work(request: &Request) -> Option<&'static str> {
    match request {
        Request::UserMessage {
            parsed: ParsedInput::Message { .. },
            ..
        }
        | Request::FreshMessage {
            parsed: ParsedInput::Message { .. },
            ..
        } => Some("Send message"),
        Request::UserMessage {
            parsed:
                ParsedInput::QuestionFirst { .. }
                | ParsedInput::Debate { .. }
                | ParsedInput::Grill { .. },
            ..
        } => Some("Approve preliminary replies"),
        Request::Ping => Some("Model checks"),
        Request::Regen { .. } | Request::Judge { .. } | Request::Retry { .. } => {
            Some("Approve recovery work")
        }
        _ => None,
    }
}
async fn approve_unquoted(
    input: &mut Input,
    room: &RoomHandle,
    request: &Request,
) -> Result<bool, RoomError> {
    let Some(title) = unquoted_work(request) else {
        return Ok(true);
    };
    let state = RoomApi::state(room).await;
    if let Request::Retry { work_id, .. } = request
        && state.events.iter().any(|event| {
            matches!(&event.content, EnvelopePayload::WorkState(work)
            if work.work_id == *work_id && work.error.as_ref().is_some_and(|error| {
                error.recovery.as_ref().is_some_and(|r| r.details["resultUnknown"] == true)
            }))
        })
    {
        say(
            "The provider outcome is unknown. This work will not be resent. Use squad doctor to review possible charges.",
        )?;
        let _ = input
            .menu(
                "Unknown provider outcome",
                &choices(&["Keep saved work"]),
                0,
            )
            .await?;
        return Ok(false);
    }
    let spend = state.room.daily_spend;
    if spend.has_unreconciled_charges {
        say(
            "Unresolved charges prevent a reliable new spending bound. No new work was approved. Use squad doctor to reconcile charges, or choose Back or Quit.",
        )?;
        let _ = input
            .menu(
                "Unresolved charges",
                &choices(&["Keep saved work without spending"]),
                0,
            )
            .await?;
        return Ok(false);
    }
    bound_approval(
        input,
        title,
        (spend.limit_usd - spend.spent_usd - spend.reserved_usd).max(0.0),
    )
    .await
}
fn startup_can_spend(config: &SquadConfig) -> bool {
    config.ping.enabled
        || config.agents.iter().any(|a| a.model.starts_with('~'))
        || config.judge.model.starts_with('~')
}
fn startup_remaining(config: &SquadConfig) -> Result<f64, RoomError> {
    let max = squad_store::accounting::reported_micros(config.budget.daily_max_usd)
        .map_err(|_| error("The daily limit is invalid."))?;
    let configured = max as f64 / 1e6;
    let path = config.data_dir.join("squad.db");
    if !path.exists() {
        return Ok(configured);
    }
    let db =
        rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(|_| {
                error("Cannot read the saved daily budget. No startup checks were approved.")
            })?;
    let only_metadata: bool = db.query_row(
        "SELECT NOT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name!='session_meta')",
        [], |row| row.get(0),
    ).map_err(|_| error("Cannot read the saved daily budget. No startup checks were approved."))?;
    if only_metadata {
        return Ok(configured);
    }
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let spend = squad_store::accounting::budget(&db, &day, max).map_err(|_| {
        error("Cannot read the saved daily budget. No startup checks were approved.")
    })?;
    Ok(if spend.unresolved_attempts > 0 {
        -1.0
    } else {
        (spend.limit_usd - spend.spent_usd - spend.reserved_usd).max(0.0)
    })
}
async fn bound_approval(input: &mut Input, title: &str, remaining: f64) -> Result<bool, RoomError> {
    say(SESSION_BUDGET_SCOPE)?;
    if remaining < 0.0 {
        say(
            "Unresolved charges prevent a reliable spending bound. No checks were approved. Run squad doctor to reconcile charges, or choose Back or Quit.",
        )?;
        let _ = input
            .menu(title, &choices(&["Keep saved work without spending"]), 0)
            .await?;
        return Ok(false);
    }
    say(&format!(
        "Cost bound up to {} dollars. Remaining daily limit: {} dollars. This is the remaining daily cap, not a model-price estimate. The engine refuses work that cannot fit. No work starts until you approve this operation.",
        money(remaining),
        money(remaining)
    ))?;
    let labels = choices(&[
        &format!("Run this operation within {} dollars", money(remaining)),
        "Cancel this operation",
    ]);
    let explicit = admission::upper_bound_from_usd(remaining).map_or(true, |bound| {
        admission::exceeds_confirmation_threshold(bound, input.ordinary_threshold_micros)
    });
    let default = if remaining <= 0.0 {
        1
    } else if explicit {
        labels.len()
    } else {
        0
    };
    let answer = input.menu(title, &labels, default).await?;
    if input.ended {
        say(PRICE_REVIEW_CANCELLED)?;
    }
    Ok(remaining > 0.0 && answer == Answer::Text("0".into()))
}

fn full_resume_command(config: &SquadConfig, id: &str) -> String {
    fn quote(text: &str) -> String {
        format!("'{}'", text.replace('\'', "'\\''"))
    }
    let root = config
        .data_dir
        .parent()
        .and_then(std::path::Path::parent)
        .unwrap_or(&config.data_dir);
    let env_file = config
        .env_file
        .as_ref()
        .map(|path| format!(" --env-file {}", quote(&path.to_string_lossy())))
        .unwrap_or_default();
    format!(
        "squad -r {} --data-dir {}{}",
        quote(id),
        quote(&root.to_string_lossy()),
        env_file
    )
}

fn mode_name(token: &str) -> String {
    if token == "bass_ackwards_prd" {
        "Write the PRD".into()
    } else {
        token.replace('_', " ")
    }
}
fn quote_money(value: f64) -> String {
    if value == 0.0 || value.abs() < 0.01 {
        return money(value);
    }
    format!("{value:.6}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

fn money(value: f64) -> String {
    if value == 0.0 {
        "0".into()
    } else if value > 0.0 && value < 0.000001 {
        "less than 0.000001".into()
    } else if value.abs() < 0.01 {
        format!("{value:.6}").trim_end_matches('0').to_owned()
    } else {
        format!("{value:.2}")
    }
}
fn guided_chain_price_review(preflight: &PendingPreflight) -> Result<(), RoomError> {
    use squad_core::router::guided_chain::Forecast;

    let PendingPreflight::Contest(plan) = preflight else {
        return Ok(());
    };
    if plan.kind != ContestKind::Tournament || plan.estimate.reserved_usd == 0.0 {
        return Ok(());
    }

    say("Whole guided path before paid work.")?;
    if let Ok(forecast) = serde_json::from_value::<Forecast>(plan.settings["guidedChain"].clone()) {
        let prices = squad_tui::guided_chain_review::forecast_prices(&forecast);
        match forecast.reserved_usd {
            Some(_) => say(&narration(&format!(
                "Planned full-attempt bound: {}. Remaining daily limit: {}.",
                prices.ceiling, prices.remaining
            )))?,
            None => say(&narration(&format!(
                "This roster cannot quote the complete path. Remaining daily limit: {}.",
                prices.remaining
            )))?,
        }
        if !forecast.affordable {
            say(
                "The whole path is not covered by the current daily limit. Review affordability stage by stage.",
            )?;
        }
        for (stage, price) in forecast.stages.iter().zip(prices.stages) {
            match price {
                Some((first, all)) => say(&narration(&format!(
                    "{}: first-pass bound {first}. All attempts {all}.",
                    stage.stage
                )))?,
                None => say(&format!("{}: no bound for this roster.", stage.stage))?,
            }
            for qualification in [
                &stage.source_coverage,
                &stage.context_warning,
                &stage.unavailable,
            ]
            .into_iter()
            .flatten()
            {
                say(qualification)?;
            }
        }
        say(&forecast.method)?;
    } else {
        say(
            "A complete path forecast is unavailable for this quote. Review each stage when it is reached.",
        )?;
    }
    say(
        "Run work keeps your chosen roster and approves only the tournament. Each later stage requires its own review. Cancel work keeps your brief without approving the tournament.\nSwitching to free models or choosing cheaper paid models from this quote requires the full terminal interface. Type quit, unset SQUAD_PLAIN, and resume this session in a capable terminal without --plain to use the whole-path model choices.",
    )
}

fn preflight_enter_runs(
    view: &squad_tui::widgets::preflight::PreflightView,
    free_roster: bool,
    threshold: f64,
) -> bool {
    (!free_roster || view.approval_ceiling() == Some(0.0)) && view.enter_runs(threshold)
}

async fn approve(
    input: &mut Input,
    room: &RoomHandle,
    preflight: &PendingPreflight,
) -> Result<Option<Request>, RoomError> {
    if let PendingPreflight::Question(question) = preflight {
        say(SESSION_BUDGET_SCOPE)?;
        let spend = room.state().await.daily_spend;
        let remaining = (spend.limit_usd - spend.spent_usd - spend.reserved_usd).max(0.0);
        let price_class = match question.quote.price_class {
            AdmissionPriceClass::Free => "Free",
            AdmissionPriceClass::Paid => "Paid",
        };
        say(&narration(&format!(
            "Exact room quote. Upper bound {}. Remaining daily limit {}. Price class {price_class}.",
            human_money::micros(question.quote.upper_bound_micros, human_money::Rounding::Up),
            human_money::usd(remaining, human_money::Rounding::Down),
        )))?;
        let labels = choices(&["Run work", "Cancel work"]);
        let answer = input.menu("Approve work", &labels, labels.len()).await?;
        if input.ended {
            say(PRICE_REVIEW_CANCELLED)?;
        }
        return Ok(if answer == Answer::Text("0".into()) {
            Some(Request::QuestionConfirm {
                request_id: EventId::new(),
                run_id: question.run_id,
                confirm: true,
            })
        } else if answer != Answer::Quit || input.ended {
            Some(Request::QuestionCancel {
                request_id: EventId::new(),
                run_id: question.run_id,
            })
        } else {
            None
        });
    }
    let estimate = match preflight {
        PendingPreflight::Contest(p) => &p.estimate,
        PendingPreflight::Debate(p) => &p.estimate,
        PendingPreflight::Question(_) => return Ok(None),
    };
    guided_chain_price_review(preflight)?;
    say(SESSION_BUDGET_SCOPE)?;
    let [estimated, reserved, remaining] = human_money::quote_usd(
        estimate.estimated_usd,
        estimate.reserved_usd,
        estimate.remaining_usd,
    );
    say(&narration(&format!(
        "Cost preview.\nEstimated cost {estimated}.\nReserved cost {reserved}.\nRemaining daily limit {remaining}.\nModel calls {}.\nThe daily spending limit applies.",
        estimate.model_calls
    )))?;
    let view = squad_tui::widgets::preflight::PreflightView {
        plan: preflight.clone(),
        pending: false,
    };
    for detail in view.disclosures(None) {
        if !detail.is_empty() {
            say(&detail.replace(" · ", ". "))?;
        }
    }
    let ceiling = view.approval_ceiling();
    let labels = if ceiling.is_some() {
        choices(&["Run work", "Cancel work"])
    } else {
        choices(&["Cancel work"])
    };
    if ceiling != Some(estimate.reserved_usd) {
        if let Some(ceiling) = ceiling {
            say(&narration(&format!(
                "Worst-case approval ceiling {}.",
                human_money::usd(ceiling, human_money::Rounding::Up)
            )))?;
        } else {
            say("Worst-case approval ceiling unavailable. Request a fresh quote before running.")?;
        }
    }
    let explicit = !preflight_enter_runs(&view, input.free_roster, input.contest_threshold_usd);
    let answer = input
        .menu(
            "Approve work",
            &labels,
            if explicit { labels.len() } else { 0 },
        )
        .await?;
    let yes = ceiling.is_some() && answer == Answer::Text("0".into());
    let id = EventId::new();
    let request = match preflight {
        PendingPreflight::Contest(p) if yes => Request::ContestConfirm {
            request_id: id,
            contest_id: p.contest_id,
            plan_id: p.plan_id,
        },
        PendingPreflight::Contest(p) => Request::ContestCancel {
            request_id: id,
            contest_id: p.contest_id,
            plan_id: p.plan_id,
        },
        PendingPreflight::Debate(p) if yes => Request::DebateConfirm {
            request_id: id,
            debate_id: p.debate_id,
            plan_id: p.plan_id,
        },
        PendingPreflight::Question(_) => return Ok(None),
        PendingPreflight::Debate(p) => Request::DebateCancel {
            request_id: id,
            debate_id: p.debate_id,
            plan_id: p.plan_id,
        },
    };
    if input.ended {
        say(PRICE_REVIEW_CANCELLED)?;
    }
    // Explicit Quit retains a resumable quote; EOF cancels its durable approval.
    Ok(if answer == Answer::Quit && !input.ended {
        None
    } else {
        Some(request)
    })
}
async fn human(
    input: &mut Input,
    state: &crate::adapter::State,
) -> Result<Option<Request>, RoomError> {
    let context = RoomHandle::parse_context(state);
    if let Some(pending) = &context.pending_human {
        say(&pending.prompt)?;
        for (i, item) in pending.items.iter().enumerate() {
            say(&format!("Item {}. {item}", i + 1))?;
        }
        input.help_prefix = Some(format!("{}\n{}", pending.prompt, pending.items.join("\n")));
        match input
            .menu(
                "Human input",
                &choices(&[
                    match &context.active_contest {
                        Some(ContestState::Debugging(_)) => "Continue with an unknown test result",
                        Some(ContestState::Readback(_)) => "Leave these questions unresolved",
                        _ => "Continue without additional human notes",
                    },
                    "Answer",
                    "Stop work",
                    "Room input",
                ]),
                0,
            )
            .await?
        {
            Answer::Text(n) if n == "0" => {
                return Ok(Some(Request::HumanAnswer {
                    request_id: EventId::new(),
                    contest_id: pending.contest_id,
                    expected_state_version: pending.state_version,
                    text: None,
                }));
            }
            Answer::Text(n) if n == "2" => return parse_request(state, "/stop").map(Some),
            Answer::Text(n) if n == "3" => match input.text("Room message:", "", false).await? {
                Answer::Text(text) if !text.is_empty() => match parse_request(state, &text) {
                    Ok(request) => return Ok(Some(request)),
                    Err(reason) => {
                        say(&reason.message)?;
                        return Ok(None);
                    }
                },
                _ => return Ok(None),
            },
            Answer::Text(_) => loop {
                input.help_prefix =
                    Some(format!("{}\n{}", pending.prompt, pending.items.join("\n")));
                say(match &context.active_contest {
                    Some(ContestState::Debugging(_)) => {
                        "Report what you observed for one of these outcomes, or use the stated default."
                    }
                    Some(ContestState::Readback(_)) => {
                        "Answer these open questions, or leave them unresolved with the stated default."
                    }
                    _ => {
                        "Provide your review notes, or continue without notes with the stated default."
                    }
                })?;
                preview_text(&narration(&pending.prompt), 2000)?;
                for (index, item) in pending.items.iter().enumerate() {
                    say(&format!("Item {}. {}", index + 1, narration(item)))?;
                }
                say(match &context.active_contest {
                    Some(ContestState::Debugging(_)) => "Enter reports an unknown test result.",
                    Some(ContestState::Readback(_)) => "Enter leaves these questions unresolved.",
                    _ => "Enter continues without additional human notes.",
                })?;

                input.empty_default = Some(
                    match &context.active_contest {
                        Some(ContestState::Debugging(_)) => "Report an unknown test result",
                        Some(ContestState::Readback(_)) => "Leave these questions unresolved",
                        _ => "Continue without additional human notes",
                    }
                    .to_owned(),
                );
                match input.text("Answer:", "", false).await? {
                    Answer::Text(text) => {
                        let message = if text.is_empty() {
                            "/continue".into()
                        } else {
                            format!("/answer {text}")
                        };
                        match parse_request(state, &message) {
                            Ok(request) => return Ok(Some(request)),
                            Err(reason) => say(reason
                                .message
                                .lines()
                                .next()
                                .unwrap_or("That answer is not valid."))?,
                        }
                    }
                    _ => return Ok(None),
                }
            },
            _ => return Ok(None),
        }
    }
    if let Some(pick) = &context.pending_pick {
        if let Some(ContestState::Selection(selection)) = &context.active_contest {
            for answer in &selection.answers {
                say(&format!("Answer from {}.", answer.nick))?;
                if !document(input, &answer.text).await? {
                    return Ok(None);
                }
            }
        }
        let required = match &context.active_contest {
            Some(ContestState::Selection(s)) => usize::from(s.required_picks),
            _ => 1,
        };
        let groups = if required == 2 {
            pick.eligible
                .iter()
                .enumerate()
                .flat_map(|(i, a)| {
                    pick.eligible
                        .iter()
                        .skip(i + 1)
                        .map(move |b| vec![a.clone(), b.clone()])
                })
                .collect::<Vec<_>>()
        } else {
            pick.eligible.iter().map(|n| vec![n.clone()]).collect()
        };
        let options = groups
            .iter()
            .map(|group| {
                group
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(" and ")
            })
            .collect::<Vec<_>>();
        match input.menu("Choose answers", &options, 0).await? {
            Answer::Text(n) => {
                let index = n
                    .parse::<usize>()
                    .map_err(|_| error("Invalid answer choice."))?;
                return Ok(Some(Request::ContestPick {
                    request_id: EventId::new(),
                    contest_id: pick.contest_id,
                    nicks: groups[index].clone(),
                }));
            }
            _ => return Ok(None),
        }
    }
    if matches!(&context.active_contest, Some(ContestState::Census(s)) if s.status == CensusStatus::WaitingForPlan)
    {
        return match input
            .menu(
                "Census pause",
                &choices(&["Continue with saved plan", "Provide a plan"]),
                0,
            )
            .await?
        {
            Answer::Text(n) if n == "0" => parse_request(state, "/continue").map(Some),
            Answer::Text(_) => loop {
                input.empty_default = Some("Continue with saved plan".into());
                match input
                    .text("Plan (Enter keeps the saved plan):", "", false)
                    .await?
                {
                    Answer::Text(plan) => {
                        let message = if plan.is_empty() {
                            "/continue".into()
                        } else {
                            format!(
                                "/continue {}",
                                serde_json::to_string(&plan)
                                    .map_err(|_| error("Cannot encode plan."))?
                            )
                        };
                        match parse_request(state, &message) {
                            Ok(request) => break Ok(Some(request)),
                            Err(reason) => say(reason
                                .message
                                .lines()
                                .next()
                                .unwrap_or("That plan is not valid."))?,
                        }
                    }
                    _ => break Ok(None),
                }
            },
            _ => Ok(None),
        };
    }
    Ok(None)
}
fn work_commands(input: &mut Input) -> Result<Vec<String>, RoomError> {
    let mut commands = Vec::new();
    #[cfg(unix)]
    {
        let available = rustix::io::ioctl_fionread(io::stdin())
            .map_err(|_| error("Cannot read work controls."))?;
        if available > 0 {
            let mut bytes = vec![0; available.min(65536) as usize];
            let count = rustix::io::read(io::stdin(), &mut bytes)
                .map_err(|_| error("Cannot read work controls."))?;
            for byte in &bytes[..count] {
                if *byte == b'\n' {
                    commands.push(
                        String::from_utf8_lossy(&std::mem::take(&mut input.working_line))
                            .trim()
                            .to_owned(),
                    );
                } else if input.working_line.len() < 65536 {
                    input.working_line.push(*byte);
                }
            }
        }
    }
    Ok(commands)
}
/// Project only the latest durable quota facts for still-queued work.
fn plain_quota_hold<'a>(
    events: impl DoubleEndedIterator<Item = &'a CommittedEnvelope> + Clone,
) -> Option<(
    &'a WorkStateEvent,
    squad_protocol::free_quota::FreeQuotaHoldFacts,
)> {
    use squad_protocol::free_quota::{FreeQuotaHoldFacts, FreeQuotaHoldState};

    let mut latest_work = BTreeMap::new();
    for event in events.clone().rev() {
        if let EnvelopePayload::WorkState(work) = &event.content {
            latest_work.entry(work.work_id).or_insert(work);
        }
    }
    let mut seen = BTreeSet::new();
    for event in events.rev() {
        let EnvelopePayload::Error(refusal) = &event.content else {
            continue;
        };
        let Some(hold) = FreeQuotaHoldFacts::from_error(refusal) else {
            continue;
        };
        if !seen.insert(hold.work_id) || hold.state != FreeQuotaHoldState::Held {
            continue;
        }
        if let Some(work) = latest_work.get(&hold.work_id)
            && work.status == WorkStatus::Queued
        {
            return Some((*work, hold));
        }
    }
    None
}

async fn review_quota_switch(
    input: &mut Input,
    room: &RoomHandle,
    work: &WorkStateEvent,
) -> Result<(), RoomError> {
    let request = |quote_id| Request::FreeQuotaPaidFor {
        request_id: EventId::new(),
        quote_id,
        contest_id: work.contest_id,
        work_id: Some(work.work_id),
    };
    let event_ids = match room.submit(request(None)).await {
        RequestResult::Accepted { event_ids, .. } => event_ids,
        RequestResult::Rejected { error, .. } => return say(&narration(error.text.as_str())),
        _ => return say("No paid quote is available. Saved work is kept."),
    };
    let state = RoomApi::state(room).await;
    let quote = state.events.iter().find_map(|event| {
        if !event_ids.contains(&event.base.id) {
            return None;
        }
        let EnvelopePayload::SystemNotice(notice) = &event.content else {
            return None;
        };
        let quote_id: EventId = notice
            .code
            .as_str()
            .strip_prefix("FREE_QUOTA_PAID_QUOTE:")?
            .parse()
            .ok()?;
        let text = notice.text.as_str();
        // The engine's quote includes a full-screen key hint. Keep the priced
        // disclosure verbatim and offer the controls for this frontend below.
        let text = text
            .strip_suffix(" Press c to accept this quote, or Enter to wait for the free reset.")
            .unwrap_or(text);
        Some((quote_id, text))
    });
    let Some((quote_id, disclosure)) = quote else {
        return say("The paid quote could not be read. No paid switch was approved.");
    };
    let disclosure = narration(disclosure);
    say(&disclosure)?;
    say(SESSION_BUDGET_SCOPE)?;
    let spend = &state.room.daily_spend;
    say(&format!(
        "Remaining daily limit: {} dollars.",
        quote_money((spend.limit_usd - spend.spent_usd - spend.reserved_usd).max(0.0))
    ))?;
    let options = choices(&[
        "Approve this exact paid quote",
        "Stay here and keep this quote",
    ]);
    loop {
        input.help_prefix = Some(disclosure.clone());
        match input.menu("Approve recovery work", &options, 1).await? {
            Answer::Text(choice) if choice == "0" => break,
            Answer::Text(_) => say(&disclosure)?,
            Answer::Back => return Ok(()),
            Answer::Quit => {
                if input.ended {
                    say(
                        "Price review cancelled. No work was approved and no new charge was made.",
                    )?;
                }
                return Ok(());
            }
        }
    }
    match room.submit(request(Some(quote_id))).await {
        RequestResult::Accepted { .. } => {
            say("Paid continuation approved. Resuming the saved work within the quote.")
        }
        RequestResult::Rejected { error, .. } => say(&narration(error.text.as_str())),
        _ => say("The paid switch was not accepted. Saved work is kept."),
    }
}

async fn quota_hold_menu(
    input: &mut Input,
    room: &RoomHandle,
    work: &WorkStateEvent,
    hold: squad_protocol::free_quota::FreeQuotaHoldFacts,
) -> Result<(), RoomError> {
    say("Account daily free-request quota exhausted. Completed work is saved.")?;
    let local_time = |at: DateTime| {
        at.with_timezone(&chrono::Local)
            .format("%Y-%m-%d %H:%M:%S %Z (%:z)")
            .to_string()
    };
    if let Some(reset) = hold.expected_reset_at {
        say(&format!("Recorded provider reset: {}.", local_time(reset)))?;
    } else if let Some(check) = hold.check_after {
        say(&format!(
            "Provider reset time is unknown. Next saved fallback check: {}.",
            local_time(check)
        ))?;
    } else {
        say("Provider reset time is unknown.")?;
    }
    let wait = "Wait and resume this saved session later";
    let stay = "Stay here and check the hold again";
    let stops_contest = work.contest_id.is_some() && work.debate_id != work.contest_id;
    let cancel = if stops_contest {
        "Stop the whole contest and keep saved results"
    } else {
        "Cancel the selected held work and keep saved results"
    };
    let mut labels = choices(&[wait, stay, cancel]);
    if work.contest_id.is_some() {
        labels.push("Review paid switching".into());
    } else {
        say(
            "This held work has no contest quote for paid switching. Keep it saved or cancel this work.",
        )?;
    }
    match input.menu("Free model quota exhausted", &labels, 0).await? {
        Answer::Text(n) if n == "0" => {
            input.quitting = true;
            say(
                "Work remains saved. Resume with squad --plain -r after the free allowance resets.",
            )?;
        }
        Answer::Text(n) if n == "2" => {
            let request_id = EventId::new();
            let request = match work.contest_id {
                Some(contest_id) if stops_contest => Request::ContestStop {
                    request_id,
                    contest_id,
                },
                _ => Request::CancelHeldWork {
                    request_id,
                    work_id: work.work_id,
                    marker_seq: hold.marker_seq,
                },
            };
            match room.submit(request).await {
                RequestResult::Accepted { .. } => {
                    say("Stopping held work. Saved evidence is kept.")?
                }
                RequestResult::Rejected { error, .. } => say(&narration(error.text.as_str()))?,
                _ => say("The held work was not cancelled. Saved work is kept.")?,
            }
        }
        Answer::Text(n) if n == "3" => review_quota_switch(input, room, work).await?,
        _ => {}
    }
    Ok(())
}

async fn wait(input: &mut Input, room: &RoomHandle, mut id: EventId) -> Result<(), RoomError> {
    const WORK_CONTROLS: &str = "1. Continue working [Enter] (default) (recommended)\n2. Stop work [stop]\n3. Quit [quit]\nType ? for help. Other input during work is discarded.";
    let mut seen = BTreeSet::new();
    let mut stage = String::new();
    let mut working_controls_printed = false;
    loop {
        let state = RoomApi::state(room).await;
        let related = crate::adapter::related(&state, id);
        if let Some((work, hold)) = plain_quota_hold(
            state
                .events
                .iter()
                .filter(|event| related.contains(&event.base.id)),
        ) {
            working_controls_printed = false;
            quota_hold_menu(input, room, work, hold).await?;
            if input.quitting {
                return Ok(());
            }
            continue;
        }
        if !working_controls_printed {
            say("Models are working.")?;
            say(WORK_CONTROLS)?;
            working_controls_printed = true;
        }
        let mut updates = Vec::new();
        let mut ignored = false;
        for command in work_commands(input)? {
            match command.as_str() {
                "" | "1" | "continue" => {}
                "2" | "stop" => {
                    let request = parse_request(&state, "/stop")?;
                    match room.submit(request).await {
                        RequestResult::Rejected { error, .. } => say(error.text.as_str())?,
                        _ => say("Stopping work. Saved evidence is kept.")?,
                    }
                }
                "3" | "quit" | "exit" => {
                    input.quitting = true;
                    return Ok(());
                }
                "?" | "help" => {
                    say(HELP)?;
                    say(WORK_CONTROLS)?;
                }
                _ => ignored = true,
            }
        }
        if ignored {
            updates.push("Input during work was discarded.".into());
            updates.push(WORK_CONTROLS.into());
        }
        let context = RoomHandle::parse_context(&state);
        if let Some(contest) = &context.active_contest
            && let Ok(value) = serde_json::to_value(contest)
        {
            let phase = value["state"]["state"]
                .as_str()
                .or_else(|| value["state"]["status"].as_str())
                .unwrap_or("working");
            let current = format!(
                "Stage: {}. {}.",
                mode_name(value["kind"].as_str().unwrap_or("models")),
                phase.replace('_', " ")
            );
            if current != stage {
                stage = current;
                updates.push(stage.clone());
            }
        }

        for event in &state.events {
            if !related.contains(&event.base.id) || !seen.insert(event.base.id) {
                continue;
            }
            if let EnvelopePayload::SystemNotice(notice) = &event.content
                && notice.code.as_str() == "MODEL_FAILOVER"
            {
                updates.push(narration(notice.text.as_str()));
            }
            if let EnvelopePayload::TournamentState(tournament) = &event.content {
                let status = serde_json::to_value(&tournament.state)
                    .ok()
                    .and_then(|value| value.as_str().map(|text| text.replace('_', " ")))
                    .unwrap_or_else(|| "working".into());
                let current = if tournament.round > 0 {
                    format!("Stage: Tournament. Round {}. {status}.", tournament.round)
                } else {
                    format!("Stage: Tournament. {status}.")
                };
                if current != stage {
                    stage = current;
                    updates.push(stage.clone());
                }
            }
            if let EnvelopePayload::WorkState(work) = &event.content {
                let who = match &work.target {
                    Target::Member(nick) => nick.to_string(),
                    Target::Judge => "Judge".into(),
                };
                let status = match work.status {
                    WorkStatus::Running => "is working",
                    WorkStatus::Completed => "answered",
                    WorkStatus::Failed => "failed",
                    WorkStatus::Cancelled => "was cancelled",
                    WorkStatus::Queued => continue,
                };
                updates.push(format!("{who} {status}."));
            }
        }
        // One appended batch per second, independent of token arrival rate.
        if !updates.is_empty() {
            say(&updates.join("\n"))?;
        }
        let context = RoomHandle::parse_context(&state);
        if context.pending_human.is_some()
            || context.pending_pick.is_some()
            || matches!(&context.active_contest, Some(ContestState::Census(s)) if s.status == CensusStatus::WaitingForPlan)
        {
            let Some(mut request) = human(input, &state).await? else {
                if input.quitting {
                    return Ok(());
                }
                continue;
            };
            loop {
                if !approve_unquoted(input, room, &request).await? {
                    if input.quitting {
                        return Ok(());
                    }
                    break;
                }
                match submit_plain(room, request).await {
                    RequestResult::Accepted { request_id, .. } => {
                        id = request_id;
                        break;
                    }
                    RequestResult::PendingConfirmation { preflight, .. } => {
                        let Some(confirmed) = approve(input, room, &preflight).await? else {
                            return Ok(());
                        };
                        request = confirmed;
                    }
                    RequestResult::Rejected { error: refusal, .. } => {
                        say(refusal.text.as_str())?;
                        break;
                    }
                    _ => break,
                }
            }
            continue;
        }
        match RoomHandle::progress(&state, id) {
            Progress::Running => {}
            Progress::AwaitingHuman => match human(input, &state).await {
                Ok(Some(request)) => {
                    if !approve_unquoted(input, room, &request).await? {
                        if input.quitting {
                            return Ok(());
                        }
                        continue;
                    }
                    match submit_plain_with_review(input, room, request).await? {
                        Some(RequestResult::Accepted { request_id, .. }) => id = request_id,
                        Some(RequestResult::Rejected { error: refusal, .. }) => {
                            say(refusal.text.as_str())?
                        }
                        _ => {}
                    }
                }
                Ok(None) => {
                    if input.quitting {
                        return Ok(());
                    }
                    continue;
                }
                Err(message) => say(&message.message)?,
            },
            Progress::Failed => {
                say("Work stopped.\nSaved results are kept.")?;
                for event in state
                    .events
                    .iter()
                    .rev()
                    .filter(|e| related.contains(&e.base.id))
                    .take(20)
                {
                    if let EnvelopePayload::Error(refusal) = &event.content {
                        say(refusal.text.as_str())?;
                        break;
                    }
                }
                if let Some(refusal) = state
                    .events
                    .iter()
                    .rev()
                    .filter(|e| related.contains(&e.base.id))
                    .find_map(|e| match &e.content {
                        EnvelopePayload::WorkState(w) => w.error.as_ref(),
                        EnvelopePayload::Error(e) => Some(e),
                        _ => None,
                    })
                    && let Some(retry) = squad_tui::actions::retry_for(refusal)
                {
                    match input
                        .menu(
                            "Recovery",
                            &choices(&["Keep saved results", "Retry failed work"]),
                            0,
                        )
                        .await?
                    {
                        Answer::Text(n) if n == "1" => {
                            if !approve_unquoted(input, room, &retry).await? {
                                return Ok(());
                            }
                            if let Some(RequestResult::Accepted { request_id, .. }) =
                                submit_plain_with_review(input, room, retry).await?
                            {
                                id = request_id;
                                continue;
                            }
                        }
                        Answer::Back => input.returning = true,
                        _ => {}
                    }
                }
                return Ok(());
            }
            Progress::Succeeded => {
                say("Work completed.")?;
                return Ok(());
            }
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}
async fn document(input: &mut Input, markdown: &str) -> Result<bool, RoomError> {
    let (body, details) = squad_tui::markdown::split_run_details(markdown);
    let mut technical = false;
    let mut rendered = reading::render(&body);
    say("Document sections.")?;
    if rendered.sections.is_empty() {
        say("This document has no section headings.")?;
    }
    for (index, (_, title)) in rendered.sections.iter().enumerate() {
        say(&format!("{}. {}", index + 1, title))?;
    }
    let mut offset = 0;
    loop {
        let lines = &rendered.lines;
        let page_start = offset;
        let end = (offset + 10).min(lines.len());
        say(&lines[offset..end].join("\n"))?;
        offset = end;
        if offset == lines.len() {
            say("End of document.")?;
            if details.is_none() {
                return Ok(true);
            }
        }
        let mut options = choices(&["More", "Skip to section", "Done"]);
        if details.is_some() {
            options.push(if technical {
                "Hide technical details".into()
            } else {
                "Show technical details".into()
            });
        }
        match input.menu("Read document", &options, 0).await? {
            Answer::Quit => return Ok(false),
            Answer::Back => return Ok(true),
            Answer::Text(n) if n == "0" && offset == lines.len() => return Ok(true),
            Answer::Text(n) if n == "3" => {
                technical = !technical;
                rendered = reading::render(if technical {
                    details.as_deref().unwrap_or("")
                } else {
                    &body
                });
                offset = 0;
                say(if technical {
                    "Technical details."
                } else {
                    "Document body."
                })?;
            }
            Answer::Text(n) if n == "2" => return Ok(true),
            Answer::Text(n) if n == "1" => {
                let headings = &rendered.sections;
                if headings.is_empty() {
                    say("No sections in this document.")?;
                    continue;
                }
                let labels = headings.iter().map(|(_, s)| s.clone()).collect::<Vec<_>>();
                match input.menu("Choose a section", &labels, 0).await? {
                    Answer::Text(n) => {
                        offset = headings[n
                            .parse::<usize>()
                            .map_err(|_| error("Invalid section choice."))?]
                        .0
                    }
                    Answer::Quit => return Ok(false),
                    Answer::Back => offset = page_start,
                }
            }
            _ => {}
        }
    }
}

async fn recover(
    input: &mut Input,
    app: &mut App,
    refusal: ErrorPayload,
    draft: &mut Option<String>,
) -> Result<Option<Request>, RoomError> {
    app.session.error_payload = Some(refusal);
    squad_tui::recovery::ensure_decision(app);
    let Some(decision) = squad_tui::recovery::decision(app).cloned() else {
        return Ok(None);
    };
    let labels = decision
        .options
        .iter()
        .map(|o| o.label.clone())
        .collect::<Vec<_>>();
    let default = decision
        .options
        .iter()
        .position(|o| {
            o.selected
                && !matches!(
                    o.action,
                    RecoveryAction::RaiseLimit | RecoveryAction::Submit
                )
        })
        .or_else(|| {
            decision
                .options
                .iter()
                .position(|o| o.action == RecoveryAction::Cancel)
        })
        .unwrap_or(labels.len());
    input.help_prefix = app
        .session
        .error_payload
        .as_ref()
        .map(|error| error.text.to_string());
    let index = match input.menu("Recovery", &labels, default).await? {
        Answer::Text(n) => n
            .parse::<usize>()
            .map_err(|_| error("Invalid recovery choice."))?,
        _ => return Ok(None),
    };
    let option = &decision.options[index];
    if option.action == RecoveryAction::Submit {
        let disclosure = decision.details["stageQuoteApprovals"]
            .get(&option.key)
            .and_then(|authority| authority["disclosure"].as_str());
        if let Some(disclosure) = disclosure {
            say(disclosure)?;
            input.help_prefix = Some(disclosure.to_owned());
        }
        let price = squad_tui::recovery::tournament_recovery_price(&decision, &option.key);
        if let Some(price) = &price {
            say(&narration(&format!(
                "Tournament worst-case approval ceiling: {price}."
            )))?;
        }
        let safe_default = match squad_tui::recovery::repair_enter_decision(app, option) {
            squad_tui::recovery::enter_policy::EnterPolicy::ApproveInsideLimit => 0,
            _ => 1,
        };
        let approval = [format!("Run recovery: {}", option.label)];
        if input
            .menu("Approve recovery work", &approval, safe_default)
            .await?
            != Answer::Text("0".into())
        {
            if input.ended {
                say(PRICE_REVIEW_CANCELLED)?;
            }
            return Ok(None);
        }
        if price.is_some() {
            squad_tui::recovery::record_plain_recovery_price(app, &option.key);
        }
    }

    // A recovery draft can be a serialized saved-source identity, not editor
    // text. Resolve it before handing it to the plain request editor.
    let retained_edit = if option.action == RecoveryAction::Edit {
        let resolved = option
            .draft
            .as_deref()
            .and_then(|text| serde_json::from_str::<SavedFollowup>(text).ok())
            .and_then(|source| {
                resolve_saved_followup(&source, |id| {
                    app.session
                        .snapshot
                        .events
                        .iter()
                        .find(|event| event.base.id == id)
                        .map(|event| event.content.clone())
                })
                .ok()
                .map(|content| {
                    format!(
                        "{}{}",
                        source.mode.editor_prefix(),
                        content.material(source.mode, false)
                    )
                })
            });
        resolved
            .or_else(|| draft.clone())
            .or_else(|| option.draft.clone())
    } else {
        None
    };
    let code = match option.key.as_str() {
        "enter" => crossterm::event::KeyCode::Enter,
        "esc" | "escape" => crossterm::event::KeyCode::Esc,
        _ => crossterm::event::KeyCode::Char(option.key.chars().next().unwrap_or('q')),
    };
    squad_tui::recovery::key(
        app,
        &crossterm::event::KeyEvent::new(code, crossterm::event::KeyModifiers::NONE),
    );
    if option.action == RecoveryAction::Edit {
        *draft = retained_edit
            .or_else(|| (!app.input.text().trim().is_empty()).then(|| app.input.text().to_owned()));
        app.now_what.menu = None;
        app.notice.take();
        say("Saved work is kept. Review and edit the retained request below before retrying.")?;
        return Ok(None);
    }
    if option.action == RecoveryAction::Models && app.picker_requested {
        input.models = true;
    }
    if let Some(message) = app.notice.take() {
        say(&message)?;
    }
    Ok(app.pending.take())
}

#[cfg(test)]
mod tests {
    #[test]
    fn four_dollar_threshold_requires_explicit_approval_of_nine_dollar_ceiling() {
        use super::*;
        let plan = ContestPreflight {
            kind: ContestKind::Tournament,
            contest_id: ContestId::new(),
            plan_id: PlanId::new(),
            expires_at: "2027-01-01T00:00:00Z".parse().unwrap(),
            estimate: DebateEstimate {
                estimated_usd: 2.35,
                reserved_usd: 3.52,
                remaining_usd: 150.0,
                model_calls: 9,
            },
            participants: vec![],
            confirmation_required: false,
            warning: None,
            settings: serde_json::json!({"worstCaseUsd": 9.0, "rollingReservation": true}),
        };
        let mut view = squad_tui::widgets::preflight::PreflightView {
            plan: PendingPreflight::Contest(plan),
            pending: false,
        };
        assert!(!preflight_enter_runs(&view, false, 4.0));
        assert!(preflight_enter_runs(&view, false, 9.0));
        let PendingPreflight::Contest(plan) = &mut view.plan else {
            unreachable!();
        };
        plan.confirmation_required = true;
        assert!(!preflight_enter_runs(&view, false, 9.0));
    }

    #[test]
    fn native_preview_preserves_subcent_precision() {
        assert_eq!(super::quote_money(0.0144), "0.0144");
        assert_eq!(super::quote_money(0.001234), "0.001234");
    }

    #[test]
    fn cost_quotes_keep_sentence_punctuation_after_the_currency() {
        assert_eq!(
            super::narration("Likely $0.67; at most $1.91. Remaining today: $200.00."),
            "Likely 0.67 dollars.\nat most 1.91 dollars.\nRemaining today: 200.00 dollars."
        );
    }
}
