//! Terminal approval must yield so cancellation can reach the room.
use crate::output::Output;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use std::{
    io::{self, IsTerminal},
    time::Duration,
};

pub(crate) async fn read(output: &mut Output<'_>) -> io::Result<Option<bool>> {
    if output.json || output.quiet || !io::stdin().is_terminal() {
        return Ok(None);
    }
    write!(output.stderr, "Confirm plan? [y/N] ")?;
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
                    KeyCode::Enter => {
                        return Ok(Some(matches!(
                            answer.trim().to_ascii_lowercase().as_str(),
                            "y" | "yes"
                        )));
                    }
                    KeyCode::Esc => return Ok(Some(false)),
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
                if answer.len() > 16 {
                    return Ok(Some(false));
                }
            }
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}
