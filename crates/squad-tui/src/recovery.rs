//! A pre-start refusal owns an explicit choice surface; headless clients receive
//! the same options in ErrorPayload and never enter this input loop.
use crate::{app::App, widgets::input::EditorAction};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    Frame,
    layout::Rect,
    text::Line,
    widgets::{Clear, Paragraph, Widget, Wrap},
};
use squad_protocol::{
    EventId, RecoveryAction, RecoveryDecision, Request, SavedFollowup, constants,
};

/// Keep computed options intact. Ordinary work failures use their reply actions;
/// only unscoped notices need this safe choice surface.
pub fn ensure_decision(app: &mut App) {
    if let Some(error) = &mut app.session.error_payload
        && error.work_id.is_none()
        && (error.contest_id.is_none()
            || error
                .recovery
                .as_ref()
                .is_some_and(|r| r.details["preStart"] == true))
        && error
            .recovery
            .as_ref()
            .is_none_or(|recovery| recovery.options.is_empty())
    {
        error.recovery = Some(crate::help::recovery::fallback_decision());
    }
}

pub fn decision(app: &App) -> Option<&RecoveryDecision> {
    let error = app.session.error_payload.as_ref()?;
    // The destination editor already owns this failure and offers retry, a new
    // filename and Cancel. A fallback notice must not intercept those keys.
    if app.export_path.is_some()
        && error
            .recovery
            .as_ref()
            .is_some_and(|r| r.details["displayOnly"] == true)
    {
        return None;
    }
    if error.work_id.is_some()
        || (error.contest_id.is_some()
            && error
                .recovery
                .as_ref()
                .is_none_or(|r| r.details["preStart"] != true))
    {
        return None;
    }
    error.recovery.as_ref()
}

pub fn key(app: &mut App, key: &KeyEvent) -> bool {
    ensure_decision(app);
    let Some(recovery) = decision(app) else {
        return false;
    };
    if key.kind != KeyEventKind::Press {
        return true;
    }
    if key.code == KeyCode::F(1) {
        return false;
    }
    if let KeyCode::Char(marker @ ('$' | '@')) = key.code
        && !key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
    {
        if let Some((_, mode, material, recipients)) = app.guided.admission_origin.as_ref() {
            // Keep the material in place while the user changes mode or seats.
            // The empty token has a trailing space so even a leading combining
            // mark in the material cannot put the caret inside a grapheme.
            let (draft, cursor) = if marker == '$' {
                (format!("{recipients}  {material}"), recipients.len() + 1)
            } else {
                (format!(" {mode} {material}"), 0)
            };
            if crate::widgets::input::validate_input(&draft).is_err() {
                app.notice = Some(
                    "Material is too long for this command. Choose Edit or Cancel; Ctrl+C exits."
                        .into(),
                );
                app.dirty = true;
                return true;
            }
            app.input.save_for_replacement();
            app.input.restore_submission(&draft);
            app.input.move_to(cursor, false);
            app.guided.admission_origin = None;
            app.guided.screen = None;
            app.submitted_draft = None;
        }
        app.session.dismiss_error();
        app.focus_input = true;
        app.refresh_preview();
        return false;
    }
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        app.interrupt();
        return true;
    }
    if key.code == crate::help::bindings::QUIT_LETTER && key.modifiers.is_empty() {
        return crate::recovery::key(
            app,
            &KeyEvent::new(crate::help::bindings::ESCAPE, KeyModifiers::NONE),
        );
    }
    let guided = app.guided_menus_enabled() && app.guided.admission_origin.is_some();
    if guided && !matches!(key.code, KeyCode::PageUp | KeyCode::PageDown) {
        let mut menu = recovery_menu(recovery);
        match menu.key(*key) {
            crate::widgets::menu::Choice::Pending => {
                let selected = menu.selected;
                if let Some(recovery) = app
                    .session
                    .error_payload
                    .as_mut()
                    .and_then(|e| e.recovery.as_mut())
                {
                    for (i, o) in recovery.options.iter_mut().enumerate() {
                        o.selected = i == selected;
                    }
                }
                app.dirty = true;
                return true;
            }
            crate::widgets::menu::Choice::Selected(index) => {
                let option = recovery.options[index].clone();
                return apply_option(app, option);
            }
            crate::widgets::menu::Choice::Prompt => return false,
        }
    }
    let selected = recovery
        .options
        .iter()
        .position(|o| o.selected)
        .unwrap_or(0);
    if matches!(key.code, KeyCode::Up | KeyCode::Down) {
        let len = recovery.options.len();
        if len == 0 {
            return true;
        }
        let next = if key.code == KeyCode::Up {
            (selected + len - 1) % len
        } else {
            (selected + 1) % len
        };
        for (i, o) in app
            .session
            .error_payload
            .as_mut()
            .unwrap()
            .recovery
            .as_mut()
            .unwrap()
            .options
            .iter_mut()
            .enumerate()
        {
            o.selected = i == next;
        }
    } else if matches!(key.code, KeyCode::PageUp | KeyCode::PageDown) {
        app.recovery_scroll = if key.code == KeyCode::PageUp {
            app.recovery_scroll.saturating_sub(5)
        } else {
            app.recovery_scroll.saturating_add(5)
        };
    } else {
        let option = match key.code {
            KeyCode::Enter => recovery.options.get(selected),
            KeyCode::Esc => recovery
                .options
                .iter()
                .find(|o| o.action == RecoveryAction::Cancel),
            KeyCode::Char(c) if key.modifiers.is_empty() => {
                recovery.options.iter().find(|o| o.key == c.to_string())
            }
            _ => None,
        }
        .cloned();
        if let Some(option) = option {
            let index = recovery
                .options
                .iter()
                .position(|o| o.key == option.key)
                .unwrap();
            if recovery.details["disabled"]
                .get(index.to_string())
                .is_some()
            {
                return true;
            }
            app.session.dismiss_error();
            app.notice = None;
            app.recovery_scroll = 0;
            match option.action {
                RecoveryAction::RaiseLimit => {
                    if let Some(limit) = option.draft.and_then(|s| s.parse().ok()) {
                        app.pending = Some(Request::RaiseDailyLimit {
                            request_id: EventId::new(),
                            limit_micros: limit,
                        });
                        app.now_what.unavailable_actions.clear();
                        app.rebuild_now_what();
                    }
                }
                RecoveryAction::Models => {
                    app.recovery_entry_tokens = Some(
                        option
                            .entry_tokens
                            .unwrap_or(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS),
                    );
                    app.picker_requested = true;
                    app.quit = true;
                }
                RecoveryAction::Edit | RecoveryAction::Cancel => {
                    if option.action == RecoveryAction::Cancel
                        && app.now_what.blocked_action.is_some()
                        && app.now_what.result.is_some()
                    {
                        app.choose_now_what(crate::now_what::Action::Back);
                    } else if !app.return_to_guided_admission(option.action == RecoveryAction::Edit)
                    {
                        app.focus_input = true;
                    }
                }
                RecoveryAction::Submit => {
                    if let Some(draft) = option.draft {
                        if let Ok(source) = serde_json::from_str::<SavedFollowup>(&draft) {
                            if let (Some(prior), Some(action)) =
                                (app.now_what.result.clone(), app.now_what.blocked_action)
                            {
                                app.now_what.lineage = Some((prior, action));
                            }
                            app.pending = Some(Request::FollowupStart {
                                request_id: EventId::new(),
                                source,
                            });
                            app.now_what.menu = None;
                            app.now_what.unavailable_actions.clear();
                            app.dirty = true;
                            return true;
                        }
                        app.input.save_for_replacement();
                        let _ = app.input.apply(EditorAction::Insert(draft));
                        app.refresh_preview();
                        app.submit();
                        if let Some(squad_protocol::Request::UserMessage { input, .. }) =
                            &mut app.pending
                        {
                            input.tournament_entry_tokens = option.entry_tokens;
                        }
                    }
                }
            }
        }
    }
    app.dirty = true;
    true
}

fn apply_option(app: &mut App, option: squad_protocol::RecoveryOption) -> bool {
    // Reuse the same recovery actions; only selection/painting is shared with menus.
    let origin = app.guided.admission_origin.take();
    let event_key = KeyEvent::new(
        match option.key.to_ascii_lowercase().as_str() {
            "esc" | "escape" => KeyCode::Esc,
            "enter" => KeyCode::Enter,
            _ => KeyCode::Char(option.key.chars().next().unwrap_or('q')),
        },
        KeyModifiers::NONE,
    );
    let handled = key(app, &event_key);
    // Selecting the computed, priced shorter plan is the guided confirmation.
    // Preserve it through submission rather than opening an Enter-to-cancel prompt.
    if origin.is_some()
        && option.action == RecoveryAction::Submit
        && option.entry_tokens.is_some()
        && let Some(Request::UserMessage { preconfirmed, .. }) = &mut app.pending
    {
        *preconfirmed = true;
    }
    app.guided.admission_origin = origin;
    if matches!(option.action, RecoveryAction::Cancel | RecoveryAction::Edit) {
        app.return_to_guided_admission(option.action == RecoveryAction::Edit);
    }
    handled
}
fn recovery_menu(recovery: &RecoveryDecision) -> crate::widgets::menu::Menu<usize> {
    use crate::widgets::menu::{Menu, OptionRow};
    let options = recovery
        .options
        .iter()
        .enumerate()
        .map(|(i, o)| {
            let price = o
                .label
                .rsplit_once("; forecast ")
                .map(|(_, price)| price.trim_end_matches(')').to_owned());
            let label = if price.is_some() {
                o.label
                    .split_once(" (")
                    .map_or(o.label.as_str(), |(label, _)| label)
                    .to_owned()
            } else {
                o.label.clone()
            };
            OptionRow {
                key: o.key.chars().next().unwrap_or('q'),
                label,
                compact_label: None,
                description: format!("Currently selected: {}", o.label),
                price,
                action: i,
            }
        })
        .collect();
    let exit = recovery
        .options
        .iter()
        .position(|o| o.action == RecoveryAction::Cancel)
        .unwrap_or_else(|| recovery.options.len().saturating_sub(1));
    let mut menu = Menu::new(vec![], options, exit);
    menu.selected = recovery
        .options
        .iter()
        .position(|o| o.selected)
        .unwrap_or(0);
    if let Some(disabled) = recovery.details["disabled"].as_object() {
        for (index, reason) in disabled {
            if let (Ok(index), Some(reason)) = (index.parse(), reason.as_str()) {
                menu.unavailable.insert(index, reason.to_owned());
            }
        }
    }
    menu.groups = vec![(0, "Ways forward".into())];
    menu.hint = String::new();
    menu
}
pub fn render(app: &App, frame: &mut Frame<'_>) {
    if app.help.is_some() || app.palette.is_some() {
        return;
    }
    let Some(recovery) = decision(app) else {
        return;
    };
    let area = frame.area();
    Clear.render(area, frame.buffer_mut());
    let inner = Rect::new(
        area.x + 1,
        area.y + 1,
        area.width.saturating_sub(2),
        area.height.saturating_sub(2),
    );
    let options = recovery
        .options
        .iter()
        .map(|o| {
            Line::from(format!(
                "{} {}. {}",
                if o.selected { ">" } else { " " },
                o.key,
                o.label
            ))
        })
        .collect::<Vec<_>>();
    let options = Paragraph::new(options).wrap(Wrap { trim: false });
    let guided = app.guided_menus_enabled() && app.guided.admission_origin.is_some();
    let rows = if guided {
        let selected_rows = recovery
            .options
            .iter()
            .find(|option| option.selected)
            .map(|option| {
                Paragraph::new(format!("Currently selected: {}", option.label))
                    .wrap(Wrap { trim: true })
                    .line_count(inner.width.saturating_sub(4).max(1))
            })
            .unwrap_or(0);
        recovery
            .options
            .len()
            .saturating_add(selected_rows)
            .saturating_add(4)
            .min(usize::from(inner.height.saturating_sub(3))) as u16
    } else {
        options.line_count(inner.width) as u16
    };
    let text_rows = inner.height.saturating_sub(rows + 3);
    let error = app.session.error_payload.as_ref().unwrap();
    let display_only = recovery.details["displayOnly"] == true;
    Paragraph::new(if display_only {
        "This request needs attention"
    } else {
        "Request cannot start as configured"
    })
    .style(app.theme.accent())
    .render(Rect { height: 1, ..inner }, frame.buffer_mut());
    let cause = error.text.as_str();
    let repair = crate::help::recovery::repair(error.code);
    let text = if !cause.contains(repair) {
        std::borrow::Cow::Owned(format!("{repair}\n\n{cause}"))
    } else {
        std::borrow::Cow::Borrowed(cause)
    };
    let details = Rect {
        y: inner.y + 2,
        height: text_rows,
        ..inner
    };
    let lines = Paragraph::new(text.as_ref())
        .wrap(Wrap { trim: false })
        .line_count(inner.width);
    let scroll =
        usize::from(app.recovery_scroll).min(lines.saturating_sub(usize::from(text_rows))) as u16;
    Paragraph::new(text.as_ref())
        .wrap(Wrap { trim: false })
        .scroll((scroll, 0))
        .render(details, frame.buffer_mut());
    let options_area = Rect {
        y: details.bottom(),
        height: rows,
        ..inner
    };
    if guided {
        recovery_menu(recovery).render(options_area, frame.buffer_mut(), &app.theme, false);
    } else {
        options.render(options_area, frame.buffer_mut());
    }
    Paragraph::new("↑/↓ move · Enter choose · PgUp/PgDn read · F1 help · Esc cancel · Ctrl+C exit")
        .render(
            Rect {
                y: inner.bottom() - 1,
                height: 1,
                ..inner
            },
            frame.buffer_mut(),
        );
}
