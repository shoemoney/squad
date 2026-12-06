//! A pre-start refusal owns an explicit choice surface; headless clients receive
//! the same options in ErrorPayload and never enter this input loop.
pub mod debate;
pub mod enter_policy;
mod ordinary;
use crate::{app::App, widgets::input::EditorAction};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use enter_policy::{EnterPolicy, PriceClass, QuoteState, RepairMode, repair_enter_policy};
use ratatui::{
    Frame,
    layout::Rect,
    text::Line,
    widgets::{Clear, Paragraph, Widget, Wrap},
};
use squad_protocol::{
    EventId, FollowupQuoteAuthority, RecoveryAction, RecoveryDecision, Request, SavedFollowup,
    constants,
};

/// Keep computed options intact. Ordinary work failures use their reply actions;
/// only unscoped notices need this safe choice surface.
pub fn ensure_decision(app: &mut App) {
    ordinary::ensure(app);
    if app.debate_repair.is_none() {
        debate::ensure(app);
    }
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
    safe_paid_default(app);
}

fn submit_source(option: &squad_protocol::RecoveryOption) -> Option<SavedFollowup> {
    (option.action == RecoveryAction::Submit).then_some(())?;
    serde_json::from_str(option.draft.as_deref()?).ok()
}
// This adapter resolves execution facts; only repair_enter_policy grants Enter.
fn model_price_class(app: &App, actor: squad_protocol::Actor) -> PriceClass {
    let Some(model) = app
        .session
        .snapshot
        .models
        .iter()
        .find(|model| model.nick == actor)
    else {
        return PriceClass::Unknown;
    };
    if model.free() {
        return PriceClass::Free;
    }
    let known = ["prompt", "completion"].into_iter().all(|key| {
        model
            .pricing
            .get(key)
            .and_then(|value| match value {
                serde_json::Value::String(value) => value.parse::<f64>().ok(),
                serde_json::Value::Number(value) => value.as_f64(),
                _ => None,
            })
            .is_some_and(|price| price.is_finite() && price >= 0.)
    });
    let paid_rate = model.pricing.as_object().is_some_and(|prices| {
        prices.values().any(|value| {
            let rate = match value {
                serde_json::Value::String(value) => value.parse::<f64>().ok(),
                serde_json::Value::Number(value) => value.as_f64(),
                _ => None,
            };
            rate.is_some_and(|rate| rate.is_finite() && rate > 0.)
        })
    });
    if known && paid_rate {
        PriceClass::Paid
    } else {
        PriceClass::Unknown
    }
}
fn room_price_class(app: &App) -> PriceClass {
    let classes = app
        .session
        .snapshot
        .models
        .iter()
        .map(|model| model_price_class(app, model.nick.clone()))
        .collect::<Vec<_>>();
    if classes.contains(&PriceClass::Paid) {
        PriceClass::Paid
    } else if classes.is_empty() || classes.contains(&PriceClass::Unknown) {
        PriceClass::Unknown
    } else {
        PriceClass::Free
    }
}
fn called_models(app: &App, source: &SavedFollowup) -> Vec<PriceClass> {
    use squad_protocol::FollowupMode::*;
    match source.mode {
        // Core can replace Patch's failed author using Store-only failure
        // history. The TUI cannot prove that binding, so it stays unknown.
        Patch | FinalWrite | RepeatOriginal | DebateRematch => vec![PriceClass::Unknown],
        Ask => vec![
            source
                .leader
                .as_ref()
                .filter(|leader| source.participants.contains(leader))
                .map_or(PriceClass::Unknown, |leader| {
                    model_price_class(app, squad_protocol::Actor::Member(leader.clone()))
                }),
        ],
        BlowItUp | NegativeNancy | Forge | Prd | Grill | TournamentRematch => {
            if source.participants.is_empty() {
                return vec![PriceClass::Unknown];
            }
            let mut models = source
                .participants
                .iter()
                .map(|nick| model_price_class(app, squad_protocol::Actor::Member(nick.clone())))
                .collect::<Vec<_>>();
            if source.mode == Prd && source.prd_free_roster {
                // Core verifies every selected seat is free and freezes a
                // free participant as judge; it never uses the room's paid judge.
                if models.iter().any(|class| *class != PriceClass::Free) {
                    return vec![PriceClass::Unknown];
                }
                models.push(PriceClass::Free);
            } else if matches!(source.mode, BlowItUp | Forge | Prd | TournamentRematch) {
                // Peer tournaments also reserve the judge fallback binding.
                models.push(model_price_class(app, squad_protocol::Actor::Judge));
            }
            models
        }
    }
}
fn option_authority(recovery: &RecoveryDecision, key: &str) -> Option<FollowupQuoteAuthority> {
    serde_json::from_value(recovery.details["stageQuoteApprovals"].get(key)?.clone()).ok()
}

fn tournament_price(authority: &FollowupQuoteAuthority) -> Option<String> {
    let ceiling = authority.tournament.as_ref()?.worst_case_usd;
    if !ceiling.is_finite() || ceiling < 0.0 {
        return None;
    }
    Some(format!(
        "at most {}",
        squad_protocol::human_money::usd(ceiling, squad_protocol::human_money::Rounding::Up,)
    ))
}

fn option_label(recovery: &RecoveryDecision, option: &squad_protocol::RecoveryOption) -> String {
    if option_authority(recovery, &option.key)
        .as_ref()
        .and_then(tournament_price)
        .is_some()
        && let Some((label, _)) = option.label.split_once(" (at most ")
    {
        return if option.label.contains("(recommended)") {
            format!("{label} (recommended)")
        } else {
            label.to_owned()
        };
    }
    option.label.clone()
}

fn repair_enter_decision(app: &App, option: &squad_protocol::RecoveryOption) -> EnterPolicy {
    let authority =
        decision(app).and_then(|recovery| recovery.details["stageQuoteApprovals"].get(&option.key));
    let mut quote = if authority.is_some() {
        QuoteState::Unmatched
    } else {
        QuoteState::Missing
    };
    let source = submit_source(option);
    let (mode, models) = if let Some(source) = &source {
        let received = authority
            .cloned()
            .and_then(|value| serde_json::from_value::<FollowupQuoteAuthority>(value).ok());
        if app.now_what.quoted_stage.as_ref().is_some_and(|quoted| {
            quoted.source == *source
                && received
                    .as_ref()
                    .is_some_and(|authority| quoted.authority.as_ref() == Some(authority))
        }) {
            quote = if app
                .now_what
                .quoted_cost
                .as_ref()
                .is_some_and(|cost| app.followup_enter_allowed(cost))
            {
                QuoteState::MatchedInsideLimit
            } else {
                QuoteState::MatchedOutsideLimit
            };
        }
        (RepairMode::Saved(source.mode), called_models(app, source))
    } else if option.action == RecoveryAction::Submit && option.entry_tokens.is_some() {
        let meta = squad_protocol::parser::SubmissionMeta::default();
        let context = &app.session.snapshot.context;
        match option
            .draft
            .as_deref()
            .and_then(|draft| squad_protocol::parse(draft, &meta, context).ok())
            .and_then(|parsed| {
                Request::from_parsed_with_context(EventId::new(), parsed, &meta, context, false)
                    .ok()
            }) {
            Some(Request::UserMessage {
                parsed: squad_protocol::ParsedInput::Tournament { entrants, .. },
                ..
            }) => {
                let mut models = entrants
                    .iter()
                    .map(|nick| model_price_class(app, squad_protocol::Actor::Member(nick.clone())))
                    .collect::<Vec<_>>();
                // Core may call Judge for peer-tournament fallback as well.
                models.push(model_price_class(app, squad_protocol::Actor::Judge));
                (RepairMode::TournamentEntry, models)
            }
            _ => (RepairMode::Unknown, vec![PriceClass::Unknown]),
        }
    } else {
        (RepairMode::Unknown, vec![PriceClass::Unknown])
    };
    repair_enter_policy(
        mode,
        &models,
        room_price_class(app),
        quote,
        app.now_what.blocked_action.is_some(),
    )
}
fn spending_key_allowed(
    app: &App,
    option: &squad_protocol::RecoveryOption,
    key: &KeyEvent,
) -> bool {
    if option.action != RecoveryAction::Submit {
        return true;
    }
    if !crate::widgets::menu::is_plain_press(key) {
        return false;
    }
    if let Some(recovery) = decision(app)
        && let Some(raw_authority) = recovery.details["stageQuoteApprovals"].get(&option.key)
        && (raw_authority["tournament"].is_object()
            || submit_source(option).is_some_and(|source| {
                source.mode == squad_protocol::FollowupMode::TournamentRematch
            }))
        && !option_authority(recovery, &option.key).is_some_and(|authority| {
            tournament_price(&authority).is_some()
                && app.recovery_tournament_price_drawn(&option.key, &authority)
        })
    {
        return false;
    }
    match key.code {
        KeyCode::Enter => repair_enter_decision(app, option) != EnterPolicy::Back,
        KeyCode::Char(character) => option.key == character.to_string(),
        _ => false,
    }
}
fn safe_paid_default(app: &mut App) {
    let forward = decision(app).and_then(|recovery| {
        recovery.options.iter().position(|option| {
            option.selected
                && option.action == RecoveryAction::Submit
                && repair_enter_decision(app, option) != EnterPolicy::Back
        })
    });
    if let Some(selected) = forward {
        let options = &mut app
            .session
            .error_payload
            .as_mut()
            .unwrap()
            .recovery
            .as_mut()
            .unwrap()
            .options;
        let mut changed = false;
        for (index, option) in options.iter_mut().enumerate() {
            let previous = option.label.clone();
            option.label = option
                .label
                .replace(" (recommended)", "")
                .replace("(recommended)", "")
                .trim()
                .to_owned();
            if index == selected {
                if let Some(start) = option.label.find(" (") {
                    option.label.insert_str(start, " (recommended)");
                } else {
                    option.label.push_str(" (recommended)");
                }
            }
            changed |= option.label != previous;
        }
        if changed {
            app.recovery_menu_view = None;
        }
    }
    let unsafe_selected = decision(app).is_some_and(|recovery| {
        recovery.options.iter().any(|option| {
            option.selected
                && option.action == RecoveryAction::Submit
                && repair_enter_decision(app, option) == EnterPolicy::Back
        })
    });
    if !unsafe_selected {
        return;
    }
    let Some(recovery) = app
        .session
        .error_payload
        .as_mut()
        .and_then(|error| error.recovery.as_mut())
    else {
        return;
    };
    if let Some(back) = recovery
        .options
        .iter()
        .position(|option| option.action == RecoveryAction::Cancel)
    {
        for (index, option) in recovery.options.iter_mut().enumerate() {
            option.selected = index == back;
            option.label = option
                .label
                .replace(" (recommended)", "")
                .replace("(recommended)", "")
                .trim()
                .to_owned();
            if option.selected {
                option.label.push_str(" (recommended)");
            }
        }
        app.recovery_menu_view = None;
    }
}
fn enter_is_back(recovery: &RecoveryDecision) -> bool {
    recovery
        .options
        .iter()
        .any(|option| option.action == RecoveryAction::Submit)
        && recovery
            .options
            .iter()
            .filter(|option| option.selected)
            .all(|option| option.action == RecoveryAction::Cancel)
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
    if (error.work_id.is_some()
        && error
            .recovery
            .as_ref()
            .is_none_or(|r| r.details["ordinaryWork"].is_null()))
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
    if debate::key(app, key) {
        return true;
    }
    ensure_decision(app);
    let Some(recovery) = decision(app).cloned() else {
        return false;
    };
    if recovery.details["ordinaryWork"].is_string()
        && crate::help::bindings::matches(key, crate::help::bindings::Action::Focus)
    {
        app.session.dismiss_error();
        return false;
    }
    if recovery.details["ordinaryWork"].is_string()
        && !app.focus_input
        && crate::help::bindings::matches(key, crate::help::bindings::Action::Retry)
    {
        app.session.dismiss_error();
        return false;
    }
    if key.kind != KeyEventKind::Press {
        return true;
    }
    if app.transient.is_some() || matches!(key.code, KeyCode::F(1) | KeyCode::F(7)) {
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
    let budget = recovery.details["budget"] == true;
    let shared_menu = (app.guided_menus_enabled() && app.guided.admission_origin.is_some())
        || recovery.options.len() > 4
        || budget;
    if shared_menu
        && !app.recovery_dispatching
        && !matches!(key.code, KeyCode::PageUp | KeyCode::PageDown)
    {
        let signature = presentation_signature(app, &recovery);
        let mut menu = presentation_menu(app, &recovery);
        match menu.key(*key) {
            crate::widgets::menu::Choice::Pending => {
                let selected = menu.selected;
                app.recovery_menu_view = Some((signature, menu));
                if !budget
                    && let Some(recovery) = app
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
                if !spending_key_allowed(app, &option, key) {
                    return true;
                }
                if let Some(recovery) = app
                    .session
                    .error_payload
                    .as_mut()
                    .and_then(|e| e.recovery.as_mut())
                {
                    for (i, row) in recovery.options.iter_mut().enumerate() {
                        row.selected = i == index;
                    }
                }
                app.recovery_menu_view = None;
                let navigation_enter = key.code == KeyCode::Enter
                    && repair_enter_decision(app, &option) == EnterPolicy::Navigate;
                return apply_option(app, option, navigation_enter);
            }
            crate::widgets::menu::Choice::Prompt => return false,
        }
    }
    let selected = selected_option(app, &recovery);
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
            if !spending_key_allowed(app, &option, key) {
                return true;
            }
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
            if debate::choose(app, &option) || ordinary::choose(app, &option) {
                return true;
            }
            let prd_refusal = recovery.details["prdProgression"].is_object()
                || app.now_what.blocked_action == Some(crate::now_what::Action::Prd)
                || app.now_what.confirmation == Some(crate::now_what::Action::Prd);
            let prd_free_scan = recovery.details["prdFreeScan"] == true;
            // Enter on a repair navigates with a fresh unapproved request.
            // Its printed key can separately approve the frozen option quote.
            let navigation_enter = key.code == KeyCode::Enter
                && repair_enter_decision(app, &option) == EnterPolicy::Navigate;
            let authority = (!navigation_enter)
                .then(|| {
                    recovery.details["stageQuoteApprovals"]
                        .get(&option.key)
                        .cloned()
                        .and_then(|value| {
                            serde_json::from_value::<FollowupQuoteAuthority>(value).ok()
                        })
                })
                .flatten();

            if option.action == RecoveryAction::Models && !prd_refusal {
                app.recovery_min_context = recovery.details["contextFailures"]
                    .as_array()
                    .and_then(|failures| {
                        failures
                            .iter()
                            .filter_map(|failure| failure["requiredUpperBound"].as_u64())
                            .max()
                    })
                    .or_else(|| {
                        app.session
                            .error_payload
                            .as_ref()
                            .filter(|error| {
                                matches!(
                                    error.code,
                                    squad_protocol::ErrorCode::CONTEXT_TOO_LARGE
                                        | squad_protocol::ErrorCode::MODEL_PARAMETER_UNSUPPORTED
                                )
                            })
                            .and_then(|_| {
                                app.session
                                    .snapshot
                                    .models
                                    .iter()
                                    .map(|model| model.context_length)
                                    .max()
                            })
                            .map(|context| context.saturating_add(1))
                    });
                app.recovery_review = true;
            }
            if option.action == RecoveryAction::Models && prd_refusal {
                // Full-source bounds are irrelevant after the PRD draft has
                // selected summary and smaller stages; quote the new recipe.
                app.recovery_min_context = None;
            }
            app.record_prd_recovery_choice(&option);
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
                    if let Some(source) = option
                        .draft
                        .as_deref()
                        .and_then(|draft| serde_json::from_str::<SavedFollowup>(draft).ok())
                        .filter(|source| source.mode == squad_protocol::FollowupMode::Prd)
                    {
                        app.remember_prd_source(&source);
                    }
                    if let Err(error) = app.prepare_prd_model_change() {
                        app.notice = Some(error);
                        app.dirty = true;
                        return true;
                    }
                    if app.request_model_picker() {
                        app.recovery_entry_tokens = Some(
                            option
                                .entry_tokens
                                .unwrap_or(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS),
                        );
                        app.prd_free_scan_requested = prd_free_scan;
                    }
                }
                RecoveryAction::Edit | RecoveryAction::Cancel => {
                    if option.action == RecoveryAction::Edit
                        && let Some(draft) = option.draft.as_deref()
                    {
                        app.input.save_for_replacement();
                        app.input.restore_submission(draft);
                        app.quotes.clear();
                        app.submitted_draft = None;
                        app.now_what.menu = None;
                        app.now_what.blocked_action = None;
                        app.now_what.confirmation = None;
                        app.now_what.lineage = None;
                        app.now_what.pending_request = None;
                        app.now_what.pending_reply = None;
                        app.now_what.overrides = None;
                        app.guided.screen = None;
                        app.focus_input = true;
                        app.notice = Some("Edit a fresh brief below. The saved result is kept; Enter reviews the edited request.".into());
                        app.refresh_preview();
                        app.dirty = true;
                        return true;
                    }
                    if option.action == RecoveryAction::Cancel
                        && app.now_what.blocked_action.is_some()
                        && app.now_what.result.is_some()
                    {
                        app.choose_now_what(crate::now_what::Action::Back);
                    } else if !app.return_to_guided_admission(option.action == RecoveryAction::Edit)
                        && !(option.action == RecoveryAction::Edit
                            && prd_refusal
                            && app.edit_prd_recovery())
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
                            app.remember_prd_source(&source);
                            let request_id = EventId::new();
                            let request = if let Some(authority) = authority {
                                Request::FollowupApprove {
                                    request_id,
                                    quote_request_id: authority.quote_request_id,
                                    fingerprint: authority.fingerprint,
                                    source,
                                }
                            } else {
                                Request::FollowupStart { request_id, source }
                            };
                            if let Request::FollowupStart { request_id, source }
                            | Request::FollowupApprove {
                                request_id, source, ..
                            } = &request
                                && matches!(
                                    source.mode,
                                    squad_protocol::FollowupMode::Patch
                                        | squad_protocol::FollowupMode::Ask
                                )
                            {
                                app.now_what.pending_reply = Some((
                                    request_id.to_string().parse().expect("same UUID"),
                                    *request_id,
                                ));
                            }
                            app.now_what.pending_request = Some(request.clone());
                            if let Err(error) = app.persist_plan_chains() {
                                app.notice = Some(error);
                                app.dirty = true;
                                return true;
                            }
                            app.now_what.menu = None;
                            app.now_what.unavailable_actions.clear();
                            app.queue(request);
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

fn apply_option(
    app: &mut App,
    option: squad_protocol::RecoveryOption,
    navigation_enter: bool,
) -> bool {
    // Reuse the same recovery actions; only selection/painting is shared with menus.
    let verified_free_entry = option.entry_tokens.is_some()
        && app.free_room()
        && app.now_what.overrides.is_none()
        && repair_enter_decision(app, &option) == EnterPolicy::Navigate;
    let origin = app.guided.admission_origin.take();
    let event_key = KeyEvent::new(
        if navigation_enter {
            KeyCode::Enter
        } else {
            match option.key.to_ascii_lowercase().as_str() {
                "esc" | "escape" => KeyCode::Esc,
                "enter" => KeyCode::Enter,
                _ => KeyCode::Char(option.key.chars().next().unwrap_or('q')),
            }
        },
        KeyModifiers::NONE,
    );
    app.recovery_dispatching = true;
    let handled = key(app, &event_key);
    app.recovery_dispatching = false;
    // A context repair approves the smaller entry allowance. A paid first
    // tournament still needs its whole-chain financial forecast before dispatch.
    // Free repairs retain their existing single guided confirmation.
    let needs_chain_review = app
        .pending
        .as_ref()
        .is_some_and(|request| app.guided_chain_forecast_required(request));
    // Intended legacy behavior: a shared, verified-free entry repair may
    // confirm its zero-cost allowance; this never approves paid work.
    if !needs_chain_review
        && verified_free_entry
        && origin.is_some()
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
fn presentation_signature(app: &App, recovery: &RecoveryDecision) -> String {
    format!(
        "{}:{:?}:{}",
        app.session
            .error_payload
            .as_ref()
            .map(|e| e.text.as_str())
            .unwrap_or_default(),
        recovery
            .options
            .iter()
            .map(|o| (&o.key, &o.label, &o.action))
            .collect::<Vec<_>>(),
        recovery.details
    )
}
fn presentation_menu(app: &App, recovery: &RecoveryDecision) -> crate::widgets::menu::Menu<usize> {
    let signature = presentation_signature(app, recovery);
    if let Some((prior, menu)) = &app.recovery_menu_view
        && prior == &signature
    {
        return menu.clone();
    }
    let selected = selected_option(app, recovery);
    let forward = recovery.options.get(selected).is_some_and(|option| {
        option.action == RecoveryAction::Submit
            && repair_enter_decision(app, option) != EnterPolicy::Back
    });
    let mut menu = recovery_menu(recovery, selected);
    menu.folded_primary = Some(menu.selected);
    if recovery.details["budget"] != true
        && recovery.options[menu.exit].action == RecoveryAction::Cancel
    {
        if forward {
            let label = &mut menu.options[menu.exit].label;
            if let Some(plain) = label.strip_prefix("Recommended: ") {
                *label = plain.to_owned();
            }
        } else {
            menu.selected = menu.exit;
        }
    }
    menu
}
fn selected_option(app: &App, recovery: &RecoveryDecision) -> usize {
    let selected = recovery
        .options
        .iter()
        .position(|option| option.selected)
        .unwrap_or(0);
    if recovery.details["budget"] == true
        && recovery.options.get(selected).is_some_and(|option| {
            option.action == RecoveryAction::Submit
                && repair_enter_decision(app, option) == EnterPolicy::Back
        })
    {
        return recovery
            .options
            .iter()
            .position(|option| option.action == RecoveryAction::Cancel)
            .unwrap_or(selected);
    }
    selected
}
fn recovery_menu(
    recovery: &RecoveryDecision,
    selected: usize,
) -> crate::widgets::menu::Menu<usize> {
    use crate::widgets::menu::{Menu, OptionRow};
    let options = recovery
        .options
        .iter()
        .enumerate()
        .map(|(i, o)| {
            let option_label = option_label(recovery, o);
            let price = option_label
                .rsplit_once("; forecast ")
                .map(|(_, price)| format!("forecast {}", price.trim_end_matches(')')));
            let label = if price.is_some() {
                option_label
                    .split_once(" (")
                    .map_or(option_label.as_str(), |(label, _)| label)
                    .to_owned()
            } else {
                option_label
                    .split_once(" — unavailable:")
                    .map_or(option_label.as_str(), |(label, _)| label)
                    .to_owned()
            };
            let price = option_authority(recovery, &o.key)
                .as_ref()
                .and_then(tournament_price)
                .or(price);
            let label =
                if option_label.contains("(recommended)") && !label.contains("(recommended)") {
                    format!("{label} (recommended)")
                } else {
                    label
                };
            OptionRow {
                key: o.key.chars().next().unwrap_or('q'),
                label: if (recovery.details["budget"] == true && i == selected)
                    || (recovery.details["budget"] != true && o.action == RecoveryAction::Cancel)
                {
                    format!("Recommended: {label}")
                } else {
                    label
                },
                compact_label: None,
                description: recovery.details["stageQuoteApprovals"]
                    .get(&o.key)
                    .and_then(|authority| authority["disclosure"].as_str())
                    .map_or_else(
                        || format!("Currently selected: {option_label}"),
                        |disclosure| format!("Currently selected: {option_label}. {disclosure}"),
                    ),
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
    menu.selected = selected;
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
pub fn render(app: &mut App, frame: &mut Frame<'_>) {
    if app.help.is_some() || app.palette.is_some() || app.transient.is_some() {
        return;
    }
    if debate::render(app, frame) {
        return;
    }
    safe_paid_default(app);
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
    let menu = presentation_menu(app, recovery);
    let shared_menu = (app.guided_menus_enabled() && app.guided.admission_origin.is_some())
        || recovery.options.len() > 4
        || recovery.details["budget"] == true;
    let options = Paragraph::new(
        recovery
            .options
            .iter()
            .enumerate()
            .map(|(index, o)| {
                let selected = index == selected_option(app, recovery);
                let price = option_authority(recovery, &o.key)
                    .as_ref()
                    .and_then(tournament_price)
                    .map(|price| format!("{price} · "))
                    .unwrap_or_default();
                Line::from(format!(
                    "{} {}. {price}{}",
                    if selected { ">" } else { " " },
                    o.key,
                    if o.action == RecoveryAction::Cancel && selected {
                        format!("Recommended: {}", option_label(recovery, o))
                    } else {
                        option_label(recovery, o)
                    }
                ))
            })
            .collect::<Vec<_>>(),
    )
    .wrap(Wrap { trim: false });
    let rows = if shared_menu {
        menu.content_height(inner.width)
    } else {
        options.line_count(inner.width) as u16
    }
    .min(inner.height.saturating_sub(5));
    let text_rows = inner.height.saturating_sub(rows + 3);
    let error = app.session.error_payload.as_ref().unwrap();
    let display_only = recovery.details["displayOnly"] == true;
    let ordinary = recovery.details["ordinaryWork"].is_string();
    Paragraph::new(if ordinary {
        "Reply failed · choose what to do"
    } else if display_only {
        "This request needs attention"
    } else {
        "Request cannot start as configured"
    })
    .style(app.theme.accent())
    .render(Rect { height: 1, ..inner }, frame.buffer_mut());
    let cause = error.text.as_str();
    let repair = crate::help::recovery::repair(error.code);
    let text = if ordinary {
        std::borrow::Cow::Owned(format!(
            "{}\n\n{}",
            recovery.details["accounting"]
                .as_str()
                .unwrap_or("charged: unknown"),
            cause
        ))
    } else if !cause.contains(repair) {
        std::borrow::Cow::Owned(format!("{repair}\n\n{cause}"))
    } else {
        std::borrow::Cow::Borrowed(cause)
    };
    // Full unavailable reasons belong to the scrollable explanation, rather
    // than being shortened into an action row at narrow terminal widths.
    let unavailable = recovery.details["disabled"]
        .as_object()
        .map(|disabled| {
            recovery
                .options
                .iter()
                .enumerate()
                .filter_map(|(index, option)| {
                    let reason = disabled.get(&index.to_string())?.as_str()?;
                    let label = option
                        .label
                        .split_once(" — unavailable:")
                        .map_or(option.label.as_str(), |(label, _)| label);
                    Some(format!("[{}] {label} — unavailable: {reason}", option.key))
                })
                .collect::<Vec<_>>()
                .join("\n\n")
        })
        .unwrap_or_default();
    let selected_disclosure = recovery
        .options
        .iter()
        .find(|option| option.selected)
        .and_then(|option| recovery.details["stageQuoteApprovals"].get(&option.key))
        .and_then(|authority| authority["disclosure"].as_str());
    let text = if let Some(disclosure) = selected_disclosure {
        std::borrow::Cow::Owned(format!("{disclosure}\n\n{text}"))
    } else {
        text
    };
    let price = if recovery.details["prd"] == true {
        recovery.details.pointer("/quotedFailure/originalQuote")
    } else if recovery.details["budget"] == true {
        Some(&recovery.details)
    } else {
        None
    };
    let text = if let Some(price) = price
        && let Some(required) = price["reservedUsd"].as_f64()
        && let Some(remaining) = price["remainingUsd"].as_f64()
        && required.is_finite()
        && remaining.is_finite()
        && required >= 0.0
        && remaining >= 0.0
    {
        use squad_protocol::human_money::{Rounding, compare_usd};
        let [required, remaining] =
            compare_usd((required, Rounding::Up), (remaining, Rounding::Down));
        std::borrow::Cow::Owned(format!(
            "Reserve needed {required} · session remaining {remaining}.\n\n{text}"
        ))
    } else {
        text
    };
    let text = if unavailable.is_empty() {
        text
    } else {
        std::borrow::Cow::Owned(format!("{text}\n\n{unavailable}"))
    };
    let text = if recovery.details["prdLoopGuard"].is_object() {
        std::borrow::Cow::Owned(format!(
            "This PRD configuration was already refused. The selected option changes the approach.\n\n{text}"
        ))
    } else {
        text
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
    if shared_menu {
        menu.render(options_area, frame.buffer_mut(), &app.theme, false);
    } else {
        options.render(options_area, frame.buffer_mut());
    }
    let tournament_quotes = recovery
        .options
        .iter()
        .filter_map(|option| {
            let authority = option_authority(recovery, &option.key)?;
            let price = tournament_price(&authority)?;
            Some((&option.key, authority, price))
        })
        .collect::<Vec<_>>();
    let drawn_tournament_quotes = (!tournament_quotes.is_empty()).then(|| {
        let buffer = frame.buffer_mut();
        let rows: Vec<String> = (options_area.y..options_area.bottom())
            .map(|y| {
                (options_area.x..options_area.right())
                    .map(|x| buffer[(x, y)].symbol())
                    .collect()
            })
            .collect();
        tournament_quotes
            .into_iter()
            .filter_map(|(key, authority, price)| {
                let bracketed = format!("[{key}] ");
                let numbered = format!("{key}. ");
                rows.iter()
                    .any(|row| {
                        let row = row.trim_start_matches(['>', ' ']);
                        row.strip_prefix(&numbered)
                            .is_some_and(|label| label.starts_with(&format!("{price} · ")))
                            || ((row.starts_with(&bracketed)
                                || row
                                    .split_once(". ")
                                    .is_some_and(|(_, label)| label.starts_with(&bracketed)))
                                && row.trim_end().ends_with(&price))
                    })
                    .then(|| {
                        (
                            key.clone(),
                            authority.quote_request_id,
                            authority.fingerprint,
                        )
                    })
            })
            .collect()
    });
    Paragraph::new(if enter_is_back(recovery) {
        "Esc cancel · Ctrl+C exit · Enter Back · row key chooses · PgUp/PgDn · F1"
    } else if recovery.options.len() > 4 {
        "Esc cancel · Ctrl+C exit · ↑/↓ Enter · Tab more · PgUp/PgDn · F1 help"
    } else {
        "Esc cancel · Ctrl+C exit · Option key · Enter choose · PgUp/PgDn · F1 help"
    })
    .render(
        Rect {
            y: inner.bottom() - 1,
            height: 1,
            ..inner
        },
        frame.buffer_mut(),
    );
    if let Some(shown) = drawn_tournament_quotes {
        app.mark_price_drawn(crate::paid_disclosure::ReviewId::RecoveryTournament(shown));
    }
}

#[cfg(test)]
mod presentation_tests {
    use super::*;
    #[test]
    fn shared_recovery_labels_cancel_instead_of_paid_submission() {
        let recovery = serde_json::from_value(serde_json::json!({"options":[{"key":"s","label":"Submit request","selected":true,"action":"submit"},{"key":"q","label":"Keep draft","selected":false,"action":"cancel"}],"details":{}})).unwrap();
        let menu = recovery_menu(&recovery, 0);
        assert!(!menu.options[0].label.contains("Recommended"));
        assert!(menu.options[1].label.starts_with("Recommended:"));
    }
    #[test]
    fn first_enter_never_submits_an_unapproved_budget_repair() {
        for guided in [false, true] {
            let mut app = App::new(
                crate::fx::TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap(),
            );
            app.guided.enabled = guided;
            app.session.error_payload = Some(serde_json::from_value(serde_json::json!({
                "code":"DAILY_MAX_REACHED","text":"Budget refusal","retryable":false,
                "recovery":{"details":{"preStart":true,"budget":true},"options":[
                    {"key":"1","label":"Run with fewer models","action":"submit","selected":true,"draft":"@all $blow_it_up fixture"},
                    {"key":"Esc","label":"Keep the saved result","action":"cancel","selected":false}
                ]}
            })).unwrap());
            let menu = presentation_menu(&app, decision(&app).unwrap());
            assert!(
                menu.options[menu.selected]
                    .label
                    .starts_with("Recommended:")
            );
            assert_eq!(menu.selected, menu.exit);
            assert!(key(
                &mut app,
                &KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)
            ));
            assert!(app.pending.is_none());
            assert!(decision(&app).is_none());
        }
    }
    #[test]
    fn refusal_actions_expand_without_changing_the_recovery_inventory() {
        let mut app =
            App::new(crate::fx::TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
        let options = (0..6)
            .map(|i| {
                serde_json::json!({
                    "key":if i == 5 { "q".into() } else { char::from(b'a' + i).to_string() },
                    "label":format!("Choice {i}"),"selected":i == 0,
                    "action":if i == 5 { "cancel" } else { "edit" }
                })
            })
            .collect::<Vec<_>>();
        app.session.error_payload = Some(
            serde_json::from_value(serde_json::json!({
                "code":"CONTEXT_TOO_LARGE","text":"fixture refusal","retryable":false,
                "recovery":{"options":options,"details":{"preStart":true}}
            }))
            .unwrap(),
        );
        let original = decision(&app).unwrap().options.clone();
        let menu = presentation_menu(&app, decision(&app).unwrap());
        assert_eq!(menu.selected, menu.exit);
        assert!(key(
            &mut app,
            &KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)
        ));
        assert_eq!(app.recovery_menu_view.as_ref().unwrap().1.selected, 6);
        assert!(key(
            &mut app,
            &KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)
        ));
        assert!(app.recovery_menu_view.as_ref().unwrap().1.full_list);
        assert_eq!(decision(&app).unwrap().options.len(), original.len());
        for (before, after) in original.iter().zip(&decision(&app).unwrap().options) {
            assert_eq!(
                (&before.key, &before.label, &before.action),
                (&after.key, &after.label, &after.action)
            );
        }
        assert!(app.session.error_payload.is_some());
        assert!(app.pending.is_none());
        while {
            let menu = &app.recovery_menu_view.as_ref().unwrap().1;
            menu.selected != menu.exit
        } {
            assert!(key(
                &mut app,
                &KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)
            ));
        }
        assert!(key(
            &mut app,
            &KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)
        ));
        assert!(decision(&app).is_none());
        assert!(app.pending.is_none());
    }
}
