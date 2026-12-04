use crate::app::App;
use crossterm::event::{KeyCode, KeyEvent};
use squad_protocol::{Nick, RecoveryAction, RecoveryDecision, RecoveryOption};

pub struct Picker {
    pub selected: Vec<Nick>,
    row: usize,
    draft: String,
    notice: String,
}
pub(super) fn ensure(app: &mut App) {
    let Some(error) = app.session.error_payload.as_mut() else {
        return;
    };
    if error.work_id.is_some()
        || !error
            .text
            .as_str()
            .contains("$debate requires exactly two distinct")
    {
        return;
    }
    let enough = app.session.snapshot.context.roster.len() >= 2;
    error.recovery = Some(RecoveryDecision {
        options: vec![
            RecoveryOption {
                key: "p".into(),
                label: if enough {
                    "Pick exactly two members (recommended)"
                } else {
                    "Pick exactly two members (unavailable: add a second member)"
                }
                .into(),
                action: RecoveryAction::Edit,
                selected: enough,
                entry_tokens: None,
                draft: None,
            },
            RecoveryOption {
                key: "m".into(),
                label: if enough {
                    "Change team"
                } else {
                    "Add a second member (recommended)"
                }
                .into(),
                action: RecoveryAction::Models,
                selected: !enough,
                entry_tokens: None,
                draft: None,
            },
            RecoveryOption {
                key: "q".into(),
                label: "Leave; keep draft".into(),
                action: RecoveryAction::Cancel,
                selected: false,
                entry_tokens: None,
                draft: None,
            },
        ],
        details: serde_json::json!({"debateCount": true, "disabled": if enough { serde_json::json!({}) } else { serde_json::json!({"0":"Add a second member first"}) }}),
    });
}
pub(super) fn choose(app: &mut App, option: &RecoveryOption) -> bool {
    if option.key != "p"
        || !app
            .session
            .error_payload
            .as_ref()
            .and_then(|e| e.recovery.as_ref())
            .is_some_and(|r| r.details["debateCount"] == true)
    {
        return false;
    }
    app.debate_repair = Some(Picker {
        selected: Vec::new(),
        row: 0,
        draft: app.input.text().into(),
        notice: "Select exactly two existing members. No request is sent here.".into(),
    });
    app.dirty = true;
    true
}
pub(super) fn key(app: &mut App, key: &KeyEvent) -> bool {
    if key.code == KeyCode::F(1) {
        return false;
    }
    let Some(mut picker) = app.debate_repair.take() else {
        return false;
    };
    let roster = &app.session.snapshot.context.roster;
    match key.code {
        KeyCode::Esc => {
            app.dirty = true;
            return true;
        }
        KeyCode::Up => picker.row = picker.row.saturating_sub(1),
        KeyCode::Down => picker.row = (picker.row + 1).min(roster.len() + 1),
        KeyCode::Enter | KeyCode::Char(' ') => {
            if picker.row == 0 {
                app.dirty = true;
                return true;
            }
            if picker.row <= roster.len() {
                let member = &roster[picker.row - 1];
                if let Some(i) = picker.selected.iter().position(|n| n == member) {
                    picker.selected.remove(i);
                } else if picker.selected.len() < 2 {
                    picker.selected.push(member.clone());
                } else {
                    picker.notice = "Two selected. Uncheck one before choosing another.".into();
                }
            } else if picker.selected.len() == 2 {
                use squad_protocol::parser::lexer::{TokenKind, tokenize};
                if let Ok(tokens) = tokenize(&picker.draft) {
                    let mut material = picker.draft.clone();
                    for token in tokens.iter().rev() {
                        if matches!(&token.kind, TokenKind::Mention(n) if n != "judge")
                            || matches!(token.kind, TokenKind::Exclusion(_))
                        {
                            material.replace_range(token.span.start..token.span.end, "");
                        }
                    }
                    let draft = format!(
                        "@{} @{} {}",
                        picker.selected[0],
                        picker.selected[1],
                        material.trim()
                    );
                    if crate::widgets::input::validate_input(&draft).is_ok() {
                        app.input.restore_submission(&draft);
                        app.session.dismiss_error();
                        app.guided.screen = None;
                        app.focus_input = true;
                        app.refresh_preview();
                        app.dirty = true;
                        return true;
                    }
                }
                picker.notice = "Could not preserve this draft. Esc goes back; edit the recipients in the draft.".into();
            } else {
                picker.notice = "Choose exactly two members before reviewing the draft.".into();
            }
        }
        _ => {}
    }
    app.debate_repair = Some(picker);
    app.dirty = true;
    true
}
pub(super) fn render(app: &App, frame: &mut ratatui::Frame<'_>) -> bool {
    use ratatui::widgets::{Clear, Paragraph, Widget, Wrap};
    let Some(picker) = &app.debate_repair else {
        return false;
    };
    Clear.render(frame.area(), frame.buffer_mut());
    let mut rows = vec![
        "Debate: pick exactly two members".to_owned(),
        picker.notice.clone(),
        String::new(),
        format!(
            "{} Back (recommended)",
            if picker.row == 0 { ">" } else { " " }
        ),
    ];
    let visible = usize::from(frame.area().height.saturating_sub(7)).max(1);
    let start = picker.row.saturating_sub(visible);
    for (i, nick) in app
        .session
        .snapshot
        .context
        .roster
        .iter()
        .enumerate()
        .skip(start)
        .take(visible)
    {
        rows.push(format!(
            "{} [{}] @{}",
            if picker.row == i + 1 { ">" } else { " " },
            if picker.selected.contains(nick) {
                "x"
            } else {
                " "
            },
            nick
        ));
    }
    rows.push(format!(
        "{} Use selected two; review draft ({}/2)",
        if picker.row == app.session.snapshot.context.roster.len() + 1 {
            ">"
        } else {
            " "
        },
        picker.selected.len()
    ));
    rows.push("Up/Down move · Space select · Enter choose · F1 help · Esc back".into());
    Paragraph::new(rows.join("\n"))
        .wrap(Wrap { trim: false })
        .render(frame.area(), frame.buffer_mut());
    true
}
