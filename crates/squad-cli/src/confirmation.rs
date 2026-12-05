//! Terminal approval must yield so cancellation can reach the room.
use crate::output::Output;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use std::{
    io::{self, IsTerminal},
    time::Duration,
};

pub(crate) async fn line(
    output: &mut Output<'_>,
    prompt: &str,
    limit: usize,
) -> io::Result<Option<String>> {
    if output.json || output.quiet || !io::stdin().is_terminal() {
        return Ok(None);
    }
    write!(output.stderr, "{prompt}")?;
    output.stderr.flush()?;
    let mut answer = String::new();
    loop {
        let ready = match event::poll(Duration::ZERO) {
            Ok(ready) => ready,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => false,
            Err(error) => return Err(error),
        };
        if ready {
            let input = match event::read() {
                Ok(input) => Some(input),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => None,
                Err(error) => return Err(error),
            };
            if let Some(Event::Key(key)) = input
                && matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat)
            {
                match key.code {
                    KeyCode::Enter => return Ok(Some(answer)),
                    KeyCode::Esc => return Ok(None),
                    KeyCode::Backspace => {
                        answer.pop();
                    }
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        // A caller may have left stdin in raw mode. Forward its
                        // key event through the same cancellation path as SIGINT.
                        #[cfg(unix)]
                        signal_hook::low_level::raise(signal_hook::consts::SIGINT)?;
                    }
                    KeyCode::Char(character) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                        answer.push(character)
                    }
                    _ => {}
                }
                if answer.len() > limit {
                    return Ok(None);
                }
            }
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

pub(crate) async fn read(output: &mut Output<'_>) -> io::Result<Option<bool>> {
    read_with_prompt(output, "Confirm plan? [y/N] ").await
}

pub(crate) fn question_prompt_available(output: &Output<'_>) -> bool {
    !output.json && !output.quiet && io::stdin().is_terminal()
}

pub(crate) async fn read_question(output: &mut Output<'_>) -> io::Result<Option<bool>> {
    if !question_prompt_available(output) {
        return Ok(None);
    }
    let raw = !crossterm::terminal::is_raw_mode_enabled()?;
    if raw {
        crossterm::terminal::enable_raw_mode()?;
    }
    struct RestoreTerminal(bool);
    impl Drop for RestoreTerminal {
        fn drop(&mut self) {
            if self.0 {
                let _ = crossterm::terminal::disable_raw_mode();
            }
        }
    }
    let _restore = RestoreTerminal(raw);
    let answer = line(
        output,
        "1. Cancel (recommended) [Enter/Esc]\r\n2. Approve this exact quote [2 or y, then Enter]\r\nChoice: ",
        16,
    ).await?;
    Ok(Some(answer.is_some_and(|s| {
        matches!(s.trim().to_ascii_lowercase().as_str(), "2" | "y" | "yes")
    })))
}

async fn read_with_prompt(output: &mut Output<'_>, prompt: &str) -> io::Result<Option<bool>> {
    if output.json || output.quiet || !io::stdin().is_terminal() {
        return Ok(None);
    }
    Ok(Some(line(output, prompt, 16).await?.is_some_and(|s| {
        matches!(s.trim().to_ascii_lowercase().as_str(), "y" | "yes")
    })))
}
