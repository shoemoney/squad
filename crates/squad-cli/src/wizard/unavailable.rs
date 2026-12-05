//! A scan with no usable models must still end in an explicit decision.
use super::*;
use squad_tui::widgets::menu::{Choice, Menu, OptionRow};
#[derive(Clone, Copy)]
pub(super) enum Decision {
    Later,
    Paid,
    Quit,
}
pub(super) fn no_usable(picker: &Picker) -> bool {
    !picker.results.iter().any(|result| {
        result.ok
            && result.price_known
            && (!picker.free_only || result.free)
            && result.contest_readiness() != squad_core::ping::readiness::Readiness::NotReady
    })
}
pub(super) async fn choose(
    picker: &Picker,
    cause: Option<&quota::QuotaNotice>,
    session_only: bool,
    terminal: &mut Terminal<squad_tui::terminal::FrameBackend<squad_tui::terminal::TerminalOutput>>,
    guard: &mut squad_tui::terminal::TerminalGuard,
    pending: &mut std::collections::VecDeque<Event>,
) -> Result<Decision, String> {
    let mut menu = menu(cause, session_only);
    let mut help = None;
    loop {
        let theme = setup_theme(guard.capabilities().background);
        squad_tui::review_state::observe_setup(
            "setup.unavailable",
            help.as_ref(),
            menu.selected,
            0,
            true,
            &[],
        );
        terminal
            .draw(|frame| {
                menu.render(frame.area(), frame.buffer_mut(), &theme, false);
                if let Some(help) = &help {
                    squad_tui::widgets::help::render_themed(
                        help,
                        frame.area(),
                        frame.buffer_mut(),
                        &theme,
                    );
                }
            })
            .map_err(|_| "Cannot draw model availability choices.")?;
        let input = next_event(guard, pending)
            .await
            .map_err(|_| "Cannot read model availability choices.")?;
        if interrupted(&input) {
            return Ok(Decision::Quit);
        }
        // Handle help before Esc so closing help never dismisses this decision.
        if member_recovery_help_event(&mut help, &input, &menu, picker) {
            continue;
        }
        if stopped(&input) {
            return Ok(Decision::Quit);
        }
        if let Event::Key(key) = input
            && key.kind != KeyEventKind::Release
            && let Choice::Selected(action) = menu.key(key)
        {
            return Ok(action);
        }
    }
}

pub(super) fn menu(cause: Option<&quota::QuotaNotice>, session_only: bool) -> Menu<Decision> {
    let row = |key, label: &str, description: &str, action| OptionRow {
        key,
        label: label.into(),
        description: description.into(),
        compact_label: None,
        price: None,
        action,
    };
    let mut title=vec!["No usable models right now".into(),cause.map(|cause|cause.message()).unwrap_or_else(||"No models passed the approved availability and readiness checks. No model selections were saved.".into())];
    if session_only {
        title.push(
            "Session-only: the validated key is in memory and will be forgotten on exit.".into(),
        );
    } else {
        title.push(
            "Your validated key is only in memory. Nothing is saved unless you choose to save."
                .into(),
        );
    }
    let mut menu = Menu::new(
        title,
        vec![
            row(
                's',
                if session_only {
                    "Try later (key is not saved)"
                } else {
                    "Save my key and try again later"
                },
                if session_only {
                    "Exit setup without writing settings; supply the key again next time."
                } else {
                    "Save only the key privately, leave model settings unchanged, and exit. Run squad again to retry."
                },
                Decision::Later,
            ),
            row(
                'p',
                "Choose paid models",
                "Open a fresh priced scan consent. No paid checks start until you approve that consent. Free-tier accounts may need credits or another key.",
                Decision::Paid,
            ),
            row(
                'q',
                "Quit without saving the key",
                "Exit without writing the key or changing model selections.",
                Decision::Quit,
            ),
        ],
        2,
    );
    menu.selected = 0;
    menu.recommended = Some(0);
    menu.hint = "↑/↓ choose · Enter selected action · Esc/q quit · F1/? help".into();
    menu
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_models_footer_keeps_exit_and_help_at_all_sizes() {
        for (width, height) in [(80, 24), (160, 50)] {
            let menu = menu(None, false);
            let area = ratatui::layout::Rect::new(0, 0, width, height);
            let mut buffer = ratatui::buffer::Buffer::empty(area);
            menu.render(area, &mut buffer, &setup_theme(None), false);
            let screen = buffer
                .content
                .iter()
                .map(|c| c.symbol())
                .collect::<String>();
            assert!(screen.contains("Esc/q quit"), "{screen}");
            assert!(screen.contains("F1/? help"), "{screen}");
            if width == 80 {
                let screen = buffer
                    .content
                    .chunks(80)
                    .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
                    .collect::<Vec<_>>()
                    .join("\n");
                insta::assert_snapshot!("no_usable_models_80x24", screen);
            }
        }
    }
}
