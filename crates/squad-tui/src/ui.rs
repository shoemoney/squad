//! Complete static shell. Region adapters are intentionally thin so the widget
//! workers can replace them without changing application or scheduler state.
use crate::help::bindings;
use crate::{
    app::App,
    fx::FxCue,
    layout,
    widgets::{
        completion,
        input::InputWidget,
        preflight::{self, PreflightView},
    },
};
use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
    widgets::{Clear, Paragraph, Widget, Wrap},
};
use std::time::Duration;

fn paint_help(app: &App, area: Rect, frame: &mut Frame<'_>, theme: &crate::theme::Theme) {
    if let Some(help) = &app.help {
        if let Some(rect) = crate::widgets::help::modal_rect(area) {
            clear_overlay_rows(rect, area, frame.buffer_mut());
            theme.dim_outside(frame.buffer_mut(), area, rect);
        }
        crate::widgets::help::render_themed(help, area, frame.buffer_mut(), theme);
    }
}
fn paint_theme_picker(
    app: &App,
    area: Rect,
    outcome_area: Rect,
    frame: &mut Frame<'_>,
    theme: &crate::theme::Theme,
) {
    if let Some(picker) = &app.theme_picker {
        let preview = Rect::new(
            area.x,
            area.y,
            area.width,
            outcome_area
                .y
                .saturating_sub(area.y)
                .saturating_add(3)
                .min(area.height),
        );
        picker.render(preview, frame.buffer_mut(), theme);
    }
}

pub fn render(app: &mut App, frame: &mut Frame<'_>, now: Duration) {
    app.paid_disclosure = None;
    app.viewport_size = frame.area().as_size();
    let quota_screen = crate::free_quota::render(app, frame);
    if quota_screen {
        let area = frame.area();
        paint_quit_confirmation(app, area, frame, &app.theme);
        paint_help(app, area, frame, &app.theme);
        app.theme.palette.finish_buffer(frame.buffer_mut());
    } else {
        render_with_waits(app, frame, now, &squad_core::waiting_notices());
    }
    let covered = if quota_screen {
        app.help.is_some() || app.quit_confirmation
    } else {
        app.paid_review_covered()
    };
    if covered {
        app.paid_disclosure = None;
    }
    crate::markdown::sanitize_buffer(frame.buffer_mut());
}

fn render_with_waits(app: &mut App, frame: &mut Frame<'_>, now: Duration, waits: &[String]) {
    let area = frame.area();
    app.viewport_size = area.as_size();
    // Choice lists retain the draft but reserve their rows; multiline editing
    // resumes when the user returns to the material step or normal prompt.
    let input_rows = if matches!(
        app.guided.screen,
        Some(
            crate::guided::Screen::Start
                | crate::guided::Screen::Modes(_)
                | crate::guided::Screen::Offer
        )
    ) {
        2
    } else {
        app.input.desired_height(area.width, area.height)
    };
    let mut geometry = layout::with_input_rows(area, input_rows);
    if app.theme_picker.is_some() {
        let panel = layout::drawer_width(area.width);
        geometry.transcript.width = geometry.transcript.width.saturating_sub(panel);
    }
    app.input_area = geometry.input;
    let theme = app.theme.clone();
    if geometry.viewport == layout::Viewport::TooSmall {
        app.palette = None;
        let work = app.contest_running() || app.reply_running();
        let action = if app.awaiting_ack && app.preflight_cancel_pending {
            "Quit after cancel"
        } else if app.cost_review().is_some() && !app.awaiting_ack {
            "Cancel preview"
        } else if work || (app.awaiting_ack && !app.now_what.quote_pending) {
            "Cancel work"
        } else {
            "Quit"
        };
        if (app.cost_review().is_some() || app.now_what.confirmation.is_some()) && !app.awaiting_ack
        {
            crate::paid_disclosure::render_too_small(area, frame.buffer_mut());
        } else {
            crate::screens::terminal_too_small_with_controls(
                area,
                frame.buffer_mut(),
                &app.session.snapshot.daily_spend.label(),
                action,
                app.quit_confirmation,
            );
        }
        if let Some(help) = &app.help {
            crate::widgets::help::render_themed(help, area, frame.buffer_mut(), &theme);
        }
        app.fx.settle();
        theme.palette.finish_buffer(frame.buffer_mut());
        return;
    }
    let mut notice = app
        .session
        .last_error
        .clone()
        .or_else(|| app.notice.clone());
    if app.guided.screen.is_none()
        && let Some(state) = crate::help::dead_end(app)
    {
        let next = crate::help::recovery_message(app, state);
        notice = Some(match notice {
            Some(text) if text.starts_with("Storage operation failed:") => format!(
                "{}\nNext: {next}",
                text.split(" [store:").next().unwrap_or(&text)
            ),
            Some(text) => format!("{text}\nNext: {next}"),
            None => format!("Next: {next}"),
        });
    }
    // A refused debate explains the missing judge and recovery in its card.
    if crate::help::dead_end(app) == Some(crate::help::DeadEnd::NoJudge)
        && app
            .session
            .error_payload
            .as_ref()
            .and_then(|e| e.contest_id)
            .and_then(|id| app.session.contests.get(&id))
            .and_then(|v| v.state.as_ref())
            .is_some_and(|state| {
                matches!(state, squad_protocol::ContestState::Debate(s)
                if s.terminal_reason.as_deref() == Some("MODEL_UNAVAILABLE"))
            })
    {
        notice = None;
    }
    // The confirm panel names the keys that answer it; saying so again underneath is noise.
    if app.cost_review().is_some() || app.guided_chain_review.is_some() {
        notice = None;
    }
    if notice.is_none()
        && !app.session.transcript.follow
        && app.session.transcript.new_activity() > 0
    {
        notice = Some(format!(
            "↓ {} new · back to live · End",
            app.session.transcript.new_activity()
        ));
    }
    let active_replacement = app.session.active_replacement_notice();
    let replacing = active_replacement.is_some();
    let primary = active_replacement
        .as_ref()
        .and_then(|_| {
            app.session
                .provider_wait_hint(squad_protocol::DateTime::from(std::time::SystemTime::now()))
        })
        .or_else(|| {
            app.session
                .phase_notice
                .as_ref()
                .map(|(_, text)| text.clone())
        })
        .or_else(|| {
            app.session
                .provider_wait_hint(squad_protocol::DateTime::from(std::time::SystemTime::now()))
        })
        .or_else(|| {
            app.awaiting_ack.then(|| {
                app.working
                    .clone()
                    .unwrap_or_else(|| "Waiting for acknowledgement…".into())
            })
        });
    let mut notices: Vec<String> = notice.into_iter().collect();
    if let Some(replacement) = active_replacement {
        // Preserve failed-attempt details in F7 while current recovery leads.
        notices.insert(0, replacement);
    }
    notices.extend(waits.iter().cloned());
    if app.search_open {
        notices.insert(
            0,
            format!("{} · {}", app.search.status(), app.search.hint()),
        );
    }
    let complete_room = app
        .session
        .latest_lifecycle()
        .is_some_and(|l| l.status == crate::session::LifecycleStatus::Complete)
        && app.guided.screen.is_none()
        && app.now_what.menu.is_none();
    if complete_room {
        notices.retain(|s| !s.starts_with("Expert mode on"));
    }
    if replacing
        && let Some((_, phase)) = &app.session.phase_notice
        && !notices.contains(phase)
    {
        notices.push(phase.clone());
    }
    app.status_notices.clone_from(&notices);
    if let Some(menu) = &app.now_what.menu {
        app.status_notices.extend(menu.title.iter().cloned());
        if let Some(error) = app.now_what.result.as_ref().and_then(|r| r.error.as_ref()) {
            app.status_notices.push(error.clone());
        }
        if let Some(reason) = menu.unavailable.get(&menu.selected) {
            app.status_notices.push(reason.clone());
        } else if let Some(option) = menu.options.get(menu.selected) {
            app.status_notices.push(option.description.clone());
        }
    }
    let exceptional = notices.first().map(|text| {
        let mut suffix = if notices.len() > 1 {
            format!(" · +{} notices · F7", notices.len() - 1)
        } else {
            " · F7 details".into()
        };
        let escape = app.escape_action(now).hint();
        if !escape.is_empty() {
            suffix.push_str(&format!(" · {escape}"));
        }
        let summary = if text.contains("Cost unknown: pending is a held reserve") {
            "Cost unknown · Esc dismiss · F7: reserves and pending calls".to_owned()
        } else if let Some(storage) = text.strip_prefix("Storage operation failed: ") {
            storage
                .split(" [store:")
                .next()
                .unwrap_or(storage)
                .to_owned()
        } else {
            text.clone()
        };
        if app.session.phase_notice.is_some()
            || app
                .session
                .error_payload
                .as_ref()
                .is_some_and(|e| e.contest_id.is_some())
        {
            crate::markdown::wrap_lines(
                &[Line::raw(format!("{summary}{suffix}"))],
                usize::from(area.width),
            )
            .into_iter()
            .map(|line| line.to_string())
            .collect::<Vec<_>>()
        } else {
            vec![compact_notice(
                &summary,
                area.width,
                if complete_room { "" } else { &suffix },
            )]
        }
    });
    let mut notice = primary
        .iter()
        .flat_map(|text| {
            crate::markdown::wrap_lines(&[Line::raw(text.as_str())], usize::from(area.width))
                .into_iter()
                .map(|line| line.to_string())
        })
        .chain(exceptional.into_iter().flatten())
        .collect::<Vec<_>>();
    // Keep the room's controls visible even when a phase/diagnostic is long.
    // The complete primary remains in F7 instead of overrunning the viewport.
    let available = geometry
        .transcript
        .height
        .saturating_sub(3)
        .min(3)
        .min(geometry.input.y.saturating_sub(area.y));
    if notice.len() > usize::from(available) {
        if let Some(primary) = primary
            && !app.status_notices.contains(&primary)
        {
            app.status_notices.push(primary);
        }
        notice.truncate(usize::from(available));
    }
    let rows = notice.len() as u16;
    geometry.transcript.height = geometry.transcript.height.saturating_sub(rows);
    if geometry.viewport == layout::Viewport::Wide {
        geometry.participants.height = geometry.participants.height.saturating_sub(rows);
    }
    geometry.divider.height = geometry.divider.height.saturating_sub(rows);
    let notice_area = Rect::new(
        area.x,
        geometry.input.y.saturating_sub(rows),
        area.width,
        rows,
    );
    let compact_start_area = if matches!(app.guided.screen, Some(crate::guided::Screen::Start))
        && app.compact_start_menu()
    {
        let line = Rect::new(
            geometry.transcript.x,
            geometry.transcript.y,
            geometry.transcript.width,
            1,
        );
        geometry.transcript.y += 1;
        geometry.transcript.height = geometry.transcript.height.saturating_sub(1);
        Some(line)
    } else {
        None
    };
    app.composed
        .set_outcome_width(if app.theme_picker.is_some() {
            area.width.saturating_sub(layout::drawer_width(area.width))
        } else {
            area.width
        });
    if app.composed.completion_footer != complete_room {
        app.composed.completion_footer = complete_room;
        app.composed.invalidate_theme();
    }
    app.composed.session_id = app.session_id.clone();
    app.composed
        .prepare(&app.session, geometry.transcript.width, &theme.palette);
    let outcome_rows = app
        .composed
        .outcome_bar
        .len()
        .min(if complete_room { 1 } else { 2 }) as u16;
    geometry.transcript.height = geometry.transcript.height.saturating_sub(outcome_rows);
    if geometry.viewport == layout::Viewport::Wide {
        geometry.participants.height = geometry.participants.height.saturating_sub(outcome_rows);
    }
    geometry.divider.height = geometry.divider.height.saturating_sub(outcome_rows);
    let outcome_area = Rect::new(
        area.x,
        notice_area.y - outcome_rows,
        area.width,
        outcome_rows,
    );
    let top = if app.session.transcript.follow {
        app.composed
            .transcript
            .total_rows()
            .saturating_sub(usize::from(geometry.transcript.height.saturating_sub(1)))
    } else {
        app.composed
            .anchor
            .and_then(|anchor| app.composed.transcript.row_for_anchor(anchor))
            .or_else(|| {
                app.session
                    .transcript
                    .anchor
                    .and_then(|(id, source_grapheme)| {
                        app.composed.transcript.row_for_anchor(
                            crate::widgets::transcript::TranscriptAnchor {
                                id,
                                source_grapheme,
                                row_in_header: None,
                            },
                        )
                    })
            })
            .unwrap_or(0)
    };
    let buffer = frame.buffer_mut();
    Clear.render(area, buffer);
    // One bold element per row: the headline leads, its actions follow at normal weight.
    Paragraph::new(
        app.composed
            .outcome_bar
            .iter()
            .take(usize::from(outcome_rows))
            .enumerate()
            .map(|(row, text)| {
                Line::styled(
                    text.as_str(),
                    if row == 0 {
                        theme.event_accent()
                    } else {
                        theme.accent()
                    },
                )
            })
            .collect::<Vec<_>>(),
    )
    .render(outcome_area, buffer);
    let restored = app
        .session
        .restored_messages
        .filter(|count| *count > 0)
        .map(|count| {
            format!(
                " · Resumed: {count} {}",
                if count == 1 { "message" } else { "messages" }
            )
        })
        .unwrap_or_default();
    let room_headline = format!(" SQUAD / {}{restored}", app.room_title());
    Paragraph::new(room_headline.clone())
        .style(theme.quiet_chrome())
        .render(geometry.status, buffer);
    let free: Vec<_> = app
        .session
        .snapshot
        .models
        .iter()
        .filter(|m| m.free())
        .filter_map(|m| match &m.nick {
            squad_protocol::Actor::Member(n) => Some(if app.guided.screen.is_some() {
                crate::now_what::display_member(n.as_str())
            } else {
                n.to_string()
            }),
            _ => None,
        })
        .collect();
    let paid_names: Vec<String> = app
        .session
        .snapshot
        .models
        .iter()
        .filter(|m| !m.free())
        .filter_map(|m| match &m.nick {
            squad_protocol::Actor::Member(n) => Some(if app.guided.screen.is_some() {
                crate::now_what::display_member(n.as_str())
            } else {
                n.to_string()
            }),
            squad_protocol::Actor::Judge => Some("judge".into()),
            _ => None,
        })
        .collect();
    if !free.is_empty() {
        // The resumed-session line shares this row: wipe it so none of its tail shows.
        ratatui::widgets::Clear.render(geometry.status, buffer);
        let width = usize::from(geometry.status.width);
        // A mixed room must not read as free: the names that cost money lead the line.
        let line = if paid_names.is_empty() {
            free_header(&free, width)
        } else {
            mixed_header(&paid_names, free.len(), width)
        };
        let line = format!(
            "{room_headline} · {}",
            line.trim_start_matches(" SQUAD").trim_start_matches(" · ")
        );
        Paragraph::new(line)
            .style(theme.quiet_chrome())
            .render(geometry.status, buffer);
    }
    let spend = &app.session.snapshot.daily_spend;
    let budget = crate::widgets::budget::DailySpendView {
        day: spend.day.clone(),
        actual: crate::widgets::budget::micros(spend.spent_usd),
        pending: crate::widgets::budget::micros(spend.reserved_usd),
        max: crate::widgets::budget::micros(spend.limit_usd),
        unknown_calls: spend.unknown_calls,
        refusal: None,
    };
    let spend_area = geometry.spend;
    let budget_rects = if app.free_room() {
        crate::widgets::budget::render_free(spend_area, buffer, app.replies_in_progress())
    } else {
        crate::widgets::budget::render_effect(
            &budget,
            spend_area,
            buffer,
            &theme.palette,
            app.fx.caps().level,
            now,
        )
    };
    let mut transcript_area = geometry.transcript;
    let participants_area = geometry.participants;
    let active = app.session.debates.values().find(|v| {
        matches!(
            v.state.state,
            squad_protocol::DebateStatus::RoundRunning
                | squad_protocol::DebateStatus::RoundCommitting
                | squad_protocol::DebateStatus::Judging
        )
    });
    if let Some(view) = active {
        Paragraph::new(format!(
            "{} vs {} · {}{}",
            view.state.debaters[0],
            view.state.debaters[1],
            crate::widgets::debate::status_label(&view.state),
            view.tally.as_ref().map_or(String::new(), |t| format!(
                " · total {} : {}",
                t.get(&view.state.debaters[0]).copied().unwrap_or(0),
                t.get(&view.state.debaters[1]).copied().unwrap_or(0)
            ))
        ))
        .style(theme.event_accent())
        .render(
            Rect::new(
                transcript_area.x,
                transcript_area.y,
                transcript_area.width,
                1,
            ),
            buffer,
        );
        transcript_area.y += 1;
        transcript_area.height = transcript_area.height.saturating_sub(1);
    }
    let top = if app.session.transcript.follow {
        app.composed
            .transcript
            .total_rows()
            .saturating_sub(usize::from(transcript_area.height))
    } else {
        top
    };
    let members = participant_models(app);
    let roster = crate::widgets::participants::render(
        &crate::widgets::participants::ParticipantsView {
            members: &members,
            palette: &theme.palette,
            scroll: app.composed.participants.scroll,
        },
        participants_area,
        buffer,
    );
    if geometry.viewport == layout::Viewport::Narrow && participants_area.height > 0 {
        use ratatui::widgets::Widget;
        let summary = if members.is_empty() {
            "No members · /models to choose".to_owned()
        } else {
            format!(
                "Members · {}",
                members
                    .iter()
                    .map(|m| if m.replaced_by.is_some() {
                        format!("{} (replaced)", m.nick)
                    } else {
                        m.nick.clone()
                    })
                    .collect::<Vec<_>>()
                    .join(" · ")
            )
        };
        let focused = !app.focus_input && !app.read_only_surface();
        let summary = if focused {
            format!("Transcript · {summary}")
        } else {
            summary
        };
        ratatui::widgets::Clear.render(participants_area, buffer);
        buffer.set_string(
            participants_area.x,
            participants_area.y,
            crate::widgets::menu::compact_text(&summary, participants_area.width as usize),
            theme.quiet_chrome(),
        );
        if focused {
            buffer.set_string(
                participants_area.x,
                participants_area.y,
                "Transcript",
                theme.focus_label(),
            );
        }
    }
    let transcript = crate::widgets::transcript::render(
        &app.composed.transcript,
        top,
        transcript_area,
        buffer,
        &theme.palette,
    );
    app.composed.top = top;
    app.composed.viewport = transcript_area;
    app.composed.roster_area = participants_area;
    app.composed.roster_rows = roster.total_rows;
    app.composed.logo = Rect::default();
    if app.composed.transcript.is_empty()
        && app.guided.screen.is_none()
        && app.guided_menus_enabled()
    {
        let first = app
            .session
            .snapshot
            .context
            .roster
            .first()
            .map(ToString::to_string)
            .unwrap_or_else(|| "all".into());
        let mode_count = [crate::guided::Door::Build, crate::guided::Door::Break]
            .into_iter()
            .map(|door| crate::guided::modes(door).len())
            .sum::<usize>();
        let mut guide = format!(
            "Ask everyone: @all <question>\nAsk one: @{first} …\nRun a contest: type $ to see {mode_count} modes\n{} commands · {}",
            bindings::key(bindings::Action::Palette),
            bindings::help_quit_hint()
        );
        // Paid models in the room are said plainly, once, before the first question.
        let paid: Vec<String> = app
            .session
            .snapshot
            .models
            .iter()
            .filter(|m| !m.free())
            .filter_map(|m| match &m.nick {
                squad_protocol::Actor::Member(n) => Some(n.to_string()),
                squad_protocol::Actor::Judge => Some("judge".into()),
                _ => None,
            })
            .collect();
        // Only a mixed room needs it said: an all-paid room is plainly all paid.
        let mixed = app.session.snapshot.models.iter().any(|m| m.free());
        if mixed && !paid.is_empty() {
            guide = format!(
                "Paid: {} · every reply is charged to your OpenRouter credits\n{guide}",
                paid.join(", ")
            );
        }
        if let Some(saved) = &app.saved_notice {
            let saved = saved
                .lines()
                .map(|line| {
                    if line.starts_with('/') || line.starts_with("~/") {
                        crate::startup::wrap_path(
                            line,
                            usize::from(transcript_area.width.min(76).saturating_sub(4)),
                        )
                    } else {
                        line.to_owned()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            guide = format!("{saved}\n{guide}");
        }
        if app.tips_enabled
            && app.input.text().is_empty()
            && !app.completion_open
            && !app.search_open
        {
            guide.push_str(&format!(
                "\n{}",
                crate::typeahead::tip(&app.session.snapshot.context, now.as_secs())
            ));
        }
        if app.session.cleared_notice {
            guide.push_str("\nCleared messages and contest results; kept spend.");
        }
        let lines: Vec<Line> = guide
            .lines()
            .map(|line| match line.split_once(": ") {
                Some((label, rest)) if !label.contains(' ') || label.len() < 16 => {
                    Line::from(vec![
                        Span::styled(format!("{label}: "), theme.quiet_chrome()),
                        Span::raw(rest.to_owned()),
                    ])
                }
                _ => Line::styled(line.to_owned(), theme.quiet_chrome()),
            })
            .collect();
        let panel = theme.panel("Start here");
        let width = transcript_area.width.min(76);
        let wanted = Paragraph::new(lines.clone())
            .wrap(Wrap { trim: false })
            .line_count(width.saturating_sub(4)) as u16
            + 2;
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .block(panel)
            .render(
                Rect::new(
                    transcript_area.x,
                    transcript_area.y,
                    width,
                    wanted.min(transcript_area.height),
                ),
                buffer,
            );
    }
    let mut protected = transcript.protected.clone();
    protected.extend(roster.protected.iter().copied());
    protected.push(geometry.input);
    protected.push(budget_rects.labels);
    protected.push(budget_rects.amounts);
    let mut graphics = roster.names.iter().map(|(_, r)| *r).collect::<Vec<_>>();
    for (id, shapes) in &app.composed.graphics {
        for rect in shapes
            .banners
            .iter()
            .map(|(_, r)| *r)
            .chain([shapes.versus, shapes.tug, shapes.verdict])
            .chain(shapes.scores.iter().map(|(_, _, r)| *r))
        {
            let rect = app.composed.graphic_rect(*id, rect, top, transcript_area);
            if !rect.is_empty() {
                graphics.push(rect);
            }
        }
    }
    // Dedicated graphic cells are available to catalogue painters; prose stays protected.
    protected = protected
        .into_iter()
        .flat_map(|row| subtract_graphics(row, &graphics))
        .collect();
    if !app.composed.started {
        app.composed.started = true;
        app.fx.queue_mut().push(
            crate::fx::FeedOrigin::Live,
            crate::fx::TimedCue {
                event_id: squad_protocol::EventId::new(),
                at: now,
                cue: FxCue::Catalogue {
                    effect: crate::fx::CatalogueEffect::Chrome,
                    target: "startup".into(),
                    duration: Duration::from_millis(1100),
                },
            },
        );
    }
    // Financial disclosure must stay byte-for-byte readable through effect passes.
    if app.cost_review().is_some() || app.guided_chain_review.is_some() {
        protected.push(area);
    }
    let mut context = app.fx_context(protected);
    app.fx.pre(&mut context);
    crate::ui_fx::attach(
        app,
        &context,
        &geometry,
        transcript_area,
        &roster,
        top,
        &transcript,
        budget_rects.meter,
    );
    let editor = Rect::new(
        geometry.input.x,
        geometry.input.y + 1,
        geometry.input.width,
        geometry.input.height.saturating_sub(1),
    );
    let recipients = app
        .preview
        .as_ref()
        .ok()
        .filter(|v| !v.recipients.is_empty())
        .map_or("squad".into(), |v| v.recipients.join(" "));
    let label_style = if app.composer_active() {
        theme.focus_label()
    } else {
        theme.quiet_chrome()
    };
    let mut input_status = String::new();
    if let Some((at, total)) = app.input.history_position() {
        input_status.push_str(&format!(
            " · history {at}/{total} · Down newer · {} restore draft",
            crate::help::bindings::key(crate::help::bindings::Action::Escape),
        ));
    }
    if let Some(receipt) = app.input.paste_receipt() {
        input_status.push_str(&format!(" · {receipt}"));
    }
    let mut to_status = String::new();
    if let Some(pick) = &app.session.snapshot.context.pending_pick {
        // The names are on the pick card; the title only has to say what to do, and must not
        // be cut off mid-name when many members are eligible.
        let names = pick
            .eligible
            .iter()
            .map(|n| format!("@{n}"))
            .collect::<Vec<_>>()
            .join(" ");
        if names.chars().count() <= 24 {
            to_status.push_str(&format!(" · Pick: {names}"));
        } else {
            to_status.push_str(&format!(
                " · Pick: choose {} of {}",
                if matches!(pick.mode, squad_protocol::parser::QuestionFirstMode::Grill) {
                    "one"
                } else {
                    "two"
                },
                pick.eligible.len()
            ));
        }
    }
    for update in &app.pending_updates {
        let name = update.name.as_str();
        to_status.push_str(&format!(" · {name}={} pending", update.value));
    }
    // The label carries focus; the rule behind it stays dim so it never competes with the text.
    let title = Rect::new(geometry.input.x, geometry.input.y, geometry.input.width, 1);
    Paragraph::new(Line::from(vec![
        Span::styled(
            crate::widgets::menu::compact_text(
                &format!(
                    "─ Input{input_status} · To {recipients}{to_status}{} ",
                    if app.quotes.ids.is_empty() {
                        String::new()
                    } else {
                        format!(
                            " · {} quoted {}",
                            app.quotes.ids.len(),
                            if app.quotes.ids.len() == 1 {
                                "reply"
                            } else {
                                "replies"
                            }
                        )
                    }
                ),
                usize::from(title.width.saturating_sub(1)),
            ),
            label_style,
        ),
        Span::styled("─".repeat(usize::from(geometry.input.width)), theme.rule()),
    ]))
    .render(title, frame.buffer_mut());
    app.input.cursor_in(editor);
    if let Some(position) = app.input.position_label(editor.height) {
        let label = format!(" {position} ─");
        let width = label.chars().count() as u16;
        if title.width > width + 2 {
            frame
                .buffer_mut()
                .set_string(title.right() - width, title.y, label, label_style);
        }
    }
    InputWidget::render_with_hint(
        editor,
        frame.buffer_mut(),
        &mut app.input,
        complete_room && app.theme_picker.is_none(), // Completion hints omit the global help key.
    );
    if app.composer_active()
        && app.theme_picker.is_none()
        && app.now_what.menu.is_none()
        && crate::recovery::decision(app).is_none()
        && app.guided.screen.as_ref().is_none_or(|screen| {
            matches!(
                screen,
                crate::guided::Screen::Input(..) | crate::guided::Screen::Participants(..)
            )
        })
        && let Some((x, y)) = app.input.cursor_in(editor)
    {
        frame.set_cursor_position((x, y));
    }
    Paragraph::new(
        notice
            .into_iter()
            .map(|s| Line::raw(crate::markdown::sanitize(&s)))
            .collect::<Vec<_>>(),
    )
    .render(notice_area, frame.buffer_mut());
    let footer = room_key_help_at(app, now);
    let footer = fit_room_footer(app, &footer, usize::from(geometry.help.width));
    // Full menus paint their own controls. The compact resumed Start strip
    // paints choices only, so it still needs the room's idle quit/active stop row.
    let footer = if app
        .transient
        .as_ref()
        .is_some_and(|text| text.contains("Cost unknown: pending is a held reserve"))
    {
        "PANEL · Esc/q/F7 close · ↑/↓ scroll · F1 help · Ctrl+C stop/quit options".into()
    } else if app
        .notice
        .as_ref()
        .is_some_and(|text| text.starts_with("Edit the request below"))
    {
        "INPUT · Enter send · Esc dismiss notice · Ctrl+C quit options · F1 help".into()
    } else if (app.theme_picker.is_some()
        || app.now_what.menu.is_some()
        || (app.guided.screen.is_some() && compact_start_area.is_none()))
        && !app.quit_confirmation
    {
        String::new()
    } else if complete_room
        && room_navigation_available(app)
        && !app.session.execution_in_flight()
        && !app.session.active_contest()
    {
        completion_hints_with_interrupt(
            app.session
                .latest_lifecycle()
                .expect("complete lifecycle")
                .kind
                .as_str(),
            usize::from(geometry.help.width),
            app.session.transcript.follow,
            interrupt_hint(app),
        )
    } else {
        footer
    };
    Paragraph::new(footer.trim_end_matches([' ', '·']))
        .style(theme.quiet_chrome())
        .render(geometry.help, frame.buffer_mut());
    if app.participant_details
        && let Some(member) = members.get(app.composed.participants.focused)
    {
        let details = Rect::new(
            transcript_area.x,
            transcript_area.y,
            transcript_area.width,
            transcript_area.height.min(12),
        );
        clear_overlay_rows(details, area, frame.buffer_mut());
        theme.dim_outside(frame.buffer_mut(), area, details);
        let mut lines = vec![ratatui::text::Line::styled(
            format!("↑/↓ choose · {}", bindings::close_hint("F8")),
            theme.quiet_chrome(),
        )];
        lines.extend(member.lines(&theme.palette));
        Paragraph::new(lines)
            .wrap(ratatui::widgets::Wrap { trim: false })
            .block(theme.panel_focused("Model details"))
            .render(details, frame.buffer_mut());
    }
    if !app.quotes.ids.is_empty() {
        let previews = app.quotes.previews(&app.session.snapshot.context);
        let text = previews
            .iter()
            .enumerate()
            .map(|(i, p)| {
                format!(
                    "Quote {} · {} · {}",
                    i + 1,
                    p.author,
                    crate::markdown::sanitize(&p.text)
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        let height = (previews.len() as u16)
            .min(3)
            .min(geometry.transcript.height);
        let rect = Rect::new(
            geometry.transcript.x,
            geometry.transcript.bottom() - height,
            geometry.transcript.width,
            height,
        );
        clear_overlay_rows(rect, area, frame.buffer_mut());
        Paragraph::new(text).render(rect, frame.buffer_mut());
    }
    if app.completion_open
        && app.composer_active()
        && !app.search_open
        && !app.participant_details
        && app.export_path.is_none()
    {
        let grouped = app
            .completion
            .items
            .iter()
            .all(|s| s.starts_with('$') && crate::typeahead::MODES.iter().any(|(m, _)| m == s));
        let height = ((app.completion.items.len().min(6) + if grouped { 2 } else { 0 }) as u16)
            .min(geometry.transcript.height);
        let popup = Rect::new(
            geometry.input.x + 2,
            geometry.transcript.bottom() - height,
            geometry.input.width.saturating_sub(2),
            height,
        );
        clear_overlay_rows(popup, area, frame.buffer_mut());
        theme.dim_outside(frame.buffer_mut(), area, popup);
        completion::render_themed(&app.completion, popup, frame.buffer_mut(), &theme);
    }
    // The rectangle of a modal dialog, if one is open: everything outside it is quieted below.
    let mut dialog: Option<Rect> = None;
    if app.guided_chain_review.is_none()
        && let Some(plan) = app.cost_review()
    {
        let view = PreflightView {
            plan: plan.clone(),
            pending: app.awaiting_ack,
        };
        let source = preflight::source_preview(plan, &app.session);
        let rect = preflight::dialog_rect_with_limit(
            &view,
            &source,
            area,
            &theme,
            app.confirmation_limit_usd,
        );
        dialog = Some(rect);
        clear_overlay_rows(rect, area, frame.buffer_mut());
        let price_visible = preflight::render_themed_with_limit(
            &view,
            &source,
            rect,
            frame.buffer_mut(),
            &theme,
            view.enter_runs(app.confirmation_limit_usd),
            app.confirmation_limit_usd,
        );
        if price_visible && !view.pending {
            app.mark_price_drawn(crate::paid_disclosure::ReviewId::Preflight(view.plan_id()));
        }
    }
    if let Some(review) = &app.guided_chain_review {
        let rect = crate::guided_chain_review::rect(area);
        dialog = Some(rect);
        clear_overlay_rows(rect, area, frame.buffer_mut());
        let id = review.disclosure_id();
        if crate::guided_chain_review::render(review, &theme, rect, frame.buffer_mut()) {
            app.mark_price_drawn(id);
        }
    }
    if let Some(text) = &app.transient {
        let ping = text.starts_with("Model ping check\n");
        let target = if ping { area } else { geometry.transcript };
        dialog = Some(target);
        clear_overlay_rows(target, area, frame.buffer_mut());
        let content = if ping {
            text.lines()
                .map(|line| {
                    crate::widgets::menu::compact_text(
                        line,
                        usize::from(area.width.saturating_sub(2)),
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        } else if text.contains("Cost unknown: pending is a held reserve") {
            format!("{text}\n\n> Wait (recommended) · Esc closes this explanation")
        } else {
            text.clone()
        };
        let rendered = if ping {
            content
                .lines()
                .map(|s| ratatui::text::Line::from(s.to_owned()))
                .collect()
        } else {
            crate::markdown::rendered_lines(&content, usize::from(target.width.saturating_sub(4)))
        };
        let status = app.scrollable_details();
        let paragraph = Paragraph::new(rendered).wrap(Wrap { trim: false });
        if status {
            let max = paragraph
                .line_count(target.width.saturating_sub(2))
                .saturating_sub(usize::from(target.height.saturating_sub(2)))
                .min(usize::from(u16::MAX)) as u16;
            app.status_scroll = app.status_scroll.min(max);
        }
        paragraph
            .scroll((if status { app.status_scroll } else { 0 }, 0))
            .block(theme.overlay(if status {
                "↑/↓ PgUp/PgDn Home/End scroll · F7/Esc/q close"
            } else if ping {
                "Model ping · Esc Close · ? Help"
            } else {
                "Esc / q close"
            }))
            .render(target, frame.buffer_mut());
    }
    if let Some(path) = &mut app.export_path {
        dialog = Some(geometry.transcript.union(geometry.input));
        clear_overlay_rows(geometry.transcript, area, frame.buffer_mut());
        Paragraph::new(format!("Save Markdown export\n\nEnter a destination path below. Existing files are preserved.\nEnter Save · Esc Cancel\n{}", app.export_error.as_deref().unwrap_or(""))).wrap(Wrap { trim: false }).block(theme.overlay("Export")).render(geometry.transcript, frame.buffer_mut());
        frame.render_stateful_widget(InputWidget, geometry.input, path);
        if app.theme_picker.is_none()
            && let Some((x, y)) = path.cursor_in(geometry.input)
        {
            frame.set_cursor_position((x, y));
        }
    }
    if app.fx.caps().level != crate::fx::FxLevel::Off {
        for cursor in &transcript.cursors {
            let point = ratatui::layout::Position::new(cursor.x, cursor.y);
            let hue = frame.buffer_mut()[(transcript_area.x, cursor.y)].fg;
            let bubble = crate::fx::bubble::Bubble {
                area: transcript_area,
                rail: Rect::default(),
                header: Rect::default(),
                footer: Rect::default(),
                cursor: Some(point),
                tail: std::array::from_fn(|i| {
                    cursor
                        .x
                        .checked_sub(i as u16 + 1)
                        .filter(|x| *x > transcript_area.x)
                        .map(|x| ratatui::layout::Position::new(x, cursor.y))
                }),
                status: Rect::default(),
                hue,
                text: ratatui::style::Color::Reset,
                error: theme.palette.role(crate::fx::Role::Error),
                level: app.fx.caps().level,
                no_color: theme.palette.tier == crate::fx::ColorTier::NoColor,
                moment: crate::fx::bubble::Moment::Streaming,
            };
            bubble.apply(now, frame.buffer_mut(), &context.protected);
        }
    }
    app.fx.post(frame.buffer_mut(), area, now);
    if app.debug_open || app.fx.debug_tag().is_some() {
        let debug_rect = if app.debug_open {
            let mut region = geometry.transcript;
            if geometry.viewport == layout::Viewport::Narrow {
                region.height += region.y.saturating_sub(geometry.participants.y);
                region.y = geometry.participants.y;
            }
            clear_overlay_rows(region, area, frame.buffer_mut());
            let panel = theme.panel_focused("Diagnostics");
            let inner = panel.inner(region);
            panel.render(region, frame.buffer_mut());
            inner
        } else {
            geometry.status
        };
        crate::widgets::debug::render(
            &crate::widgets::debug::DebugView {
                tag: app.fx.debug_tag(),
                draws: app.draws,
                feed_items: app.feed_items,
            },
            debug_rect,
            frame.buffer_mut(),
        );
        if app.debug_open {
            let mut diagnostics = crate::widgets::debug::Diagnostics::default();
            diagnostics
                .counter("draws", app.draws)
                .counter("feed_items", app.feed_items)
                .counter("max_feed_batch", app.max_feed_batch as u64);
            let mut diagnostic_rect = debug_rect;
            Paragraph::new(
                "draws = frames · feed = events · max_feed_batch = peak events per tick",
            )
            .style(theme.quiet_chrome())
            .wrap(Wrap { trim: false })
            .render(
                Rect::new(debug_rect.x, debug_rect.y + 1, debug_rect.width, 2),
                frame.buffer_mut(),
            );
            diagnostic_rect.y += 3;
            diagnostic_rect.height = diagnostic_rect.height.saturating_sub(3);
            crate::widgets::debug::render_diagnostics(
                &diagnostics,
                diagnostic_rect,
                frame.buffer_mut(),
            );
            let mut details = app
                .session
                .debates
                .values()
                .map(|v| {
                    format!(
                        "Debate {} · {} · cases {}",
                        v.state.debate_id,
                        squad_protocol::human::label(&v.state.state),
                        squad_protocol::human::label(&v.state.case_ids)
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            for id in app.session.cases.keys() {
                details.push_str(&format!("\nCase {id}"));
            }
            for id in app.session.contests.keys() {
                details.push_str(&format!("\nContest {id}"));
            }
            let mut detail_rect = debug_rect;
            detail_rect.y += 7;
            detail_rect.height = detail_rect.height.saturating_sub(7);
            Paragraph::new(details)
                .wrap(Wrap { trim: false })
                .render(detail_rect, frame.buffer_mut());
        }
    }
    // The pane that has the keys is marked: a heavy bar down the gutter between roster and
    // transcript while the transcript is focused (the composer's label carries its own focus).
    if !app.focus_input
        && !app.read_only_surface()
        && app.help.is_none()
        && app.palette.is_none()
        && app.theme_picker.is_none()
        && app.guided.screen.is_none()
        && app.now_what.menu.is_none()
        && geometry.divider.height > 0
    {
        for y in geometry.divider.y..geometry.divider.bottom() {
            frame
                .buffer_mut()
                .set_string(geometry.divider.x, y, "┃", theme.chrome());
        }
    }
    // An overlay owns the screen: what is behind it is quieted, and it carries the one heavy,
    // accented border. Only drawn while open, so ordinary frames pay nothing for it.
    if let Some(rect) = dialog
        && app.help.is_none()
        && app.palette.is_none()
    {
        theme.dim_outside(frame.buffer_mut(), area, rect);
    }
    if let Some(menu) = &app.now_what.menu
        && !app.read_only_surface()
        && app.export_path.is_none()
        && !app.search_open
    {
        if app.now_what.reading {
            Clear.render(area, frame.buffer_mut());
            if let Some(saved) = app.now_what.result.as_ref().and_then(|r| r.saved.as_ref()) {
                Paragraph::new(crate::startup::path_line(
                    &saved.path,
                    usize::from(area.width),
                ))
                .style(theme.body())
                .render(Rect::new(area.x, area.y, area.width, 1), frame.buffer_mut());
                if app
                    .now_what
                    .reader_source
                    .as_ref()
                    .is_none_or(|(raw, _)| raw != &saved.markdown)
                {
                    let human = squad_protocol::human::deduplicate_finding_descriptions(
                        &crate::markdown::without_comments(&saved.markdown),
                    );
                    let (body, details) = crate::markdown::split_run_details(&human);
                    app.now_what.reader_source = Some((saved.markdown.clone(), body));
                    app.now_what.reader_details = details;
                }
                let source = if app.now_what.reading_details {
                    app.now_what.reader_details.as_deref().unwrap_or("")
                } else {
                    &app.now_what
                        .reader_source
                        .as_ref()
                        .expect("prepared reader source")
                        .1
                };
                let reader = app
                    .now_what
                    .reader_markdown
                    .get_or_insert_with(crate::markdown::MarkdownRenderer::new);
                reader.update(
                    "saved-result",
                    source,
                    true,
                    usize::from(area.width.min(94)),
                );
                let height = usize::from(area.height.saturating_sub(3));
                app.now_what.reader_height = height;
                let start = crate::markdown::reader_top(
                    app.now_what.read_scroll,
                    reader.reader_row_count(),
                    height,
                );
                app.now_what.read_scroll = start;
                reader.render_rows_themed(
                    start..(start + height).min(reader.reader_row_count()),
                    Rect::new(
                        area.x + area.width.saturating_sub(94) / 2,
                        area.y + 1,
                        area.width.min(94),
                        area.height.saturating_sub(3),
                    ),
                    frame.buffer_mut(),
                    &theme.palette,
                );
                if reader.reader_row_count() == 0 && height > 0 {
                    Paragraph::new("  Empty document")
                        .style(theme.body())
                        .render(
                            Rect::new(area.x, area.y + 1, area.width, 1),
                            frame.buffer_mut(),
                        );
                }
                let total = reader.reader_row_count().max(1);
                let end = (start + height).min(total);
                let position = if end >= total {
                    "100% · End of document".to_owned()
                } else {
                    format!("{}%", end * 100 / total)
                };
                let view = if app.now_what.reading_details {
                    "Technical details"
                } else {
                    "Result"
                };
                Paragraph::new(format!("{view} · {position}"))
                    .style(theme.body())
                    .render(
                        Rect::new(area.x, area.bottom().saturating_sub(2), area.width, 1),
                        frame.buffer_mut(),
                    );
                let toggle = if app.now_what.reader_details.is_some() {
                    format!(
                        " · {}: {}",
                        crate::help::bindings::key(crate::help::bindings::Action::ResultDetails),
                        if app.now_what.reading_details {
                            "result"
                        } else {
                            "technical details"
                        }
                    )
                } else {
                    String::new()
                };
                let back = if app.now_what.reading_details {
                    "result"
                } else {
                    "menu"
                };
                Paragraph::new(format!(
                    "PgUp/Dn Home/End{toggle} · Esc: {back} · Enter/q: room · F1"
                ))
                .style(theme.body())
                .render(
                    Rect::new(area.x, area.bottom().saturating_sub(1), area.width, 1),
                    frame.buffer_mut(),
                );
            }
        } else if app.now_what.confirmation.is_some() && app.now_what.quoted_cost.is_some() {
            let id = app.followup_disclosure_id();
            if crate::paid_disclosure::render_followup(app, area, frame.buffer_mut(), &theme)
                && let Some(id) = id
            {
                app.mark_price_drawn(id);
            }
        } else {
            menu.render(
                area,
                frame.buffer_mut(),
                &theme,
                crate::now_what::expert_mode(app),
            );
        }
    }
    if let Some(picker) = &app.session_picker {
        crate::session_picker::render(picker, area, frame.buffer_mut());
    }
    if app.guided.screen.is_some()
        && !app.read_only_surface()
        && app.export_path.is_none()
        && !app.search_open
    {
        crate::guided::render(
            app,
            compact_start_area.unwrap_or(Rect::new(
                area.x,
                area.y + 2,
                area.width,
                notice_area.y.saturating_sub(area.y + 2),
            )),
            frame.buffer_mut(),
        );
    }
    crate::recovery::render(app, frame);
    if app.readiness_admission.pending.is_some() {
        crate::readiness_admission::render(
            &app.readiness_admission,
            &app.theme,
            frame.area(),
            frame.buffer_mut(),
        );
    }
    crate::widgets::help::HelpState::sync_prompt(app);
    if let Some(palette) = &app.palette {
        clear_overlay_rows(
            crate::widgets::palette::modal_rect(area),
            area,
            frame.buffer_mut(),
        );
        theme.dim_outside(
            frame.buffer_mut(),
            area,
            crate::widgets::palette::modal_rect(area),
        );
        crate::widgets::palette::render_themed(palette, area, frame.buffer_mut(), &theme);
    }
    paint_theme_picker(app, area, outcome_area, frame, &theme);
    paint_quit_confirmation(app, area, frame, &theme);
    // Help owns input and the final visual layer above every room modal.
    paint_help(app, area, frame, &theme);
    theme.palette.finish_buffer(frame.buffer_mut());
}

fn paint_quit_confirmation(
    app: &App,
    area: Rect,
    frame: &mut Frame<'_>,
    theme: &crate::theme::Theme,
) {
    if app.quit_confirmation {
        let rect = Rect::new(
            area.x + area.width.saturating_sub(66) / 2,
            area.y + area.height.saturating_sub(7) / 2,
            area.width.min(66),
            area.height.min(7),
        );
        clear_overlay_rows(rect, area, frame.buffer_mut());
        theme.dim_outside(frame.buffer_mut(), area, rect);
        Paragraph::new("Unsaved text will be lost.\n\n▶ [Enter / Esc / n] Keep editing (recommended)\n  [y] Discard and quit · F1 / ? Help")
            .block(theme.overlay("Discard unsaved draft?"))
            .wrap(Wrap { trim: false })
            .render(rect, frame.buffer_mut());
    }
}

fn subtract_graphics(row: Rect, graphics: &[Rect]) -> Vec<Rect> {
    let mut pieces = vec![row];
    for graphic in graphics {
        pieces = pieces
            .into_iter()
            .flat_map(|piece| {
                let overlap = piece.intersection(*graphic);
                if overlap.is_empty() {
                    return vec![piece];
                }
                let mut out = Vec::new();
                if overlap.x > piece.x {
                    out.push(Rect::new(
                        piece.x,
                        piece.y,
                        overlap.x - piece.x,
                        piece.height,
                    ));
                }
                if overlap.right() < piece.right() {
                    out.push(Rect::new(
                        overlap.right(),
                        piece.y,
                        piece.right() - overlap.right(),
                        piece.height,
                    ));
                }
                out
            })
            .collect();
    }
    pieces
}
fn participant_models(app: &App) -> Vec<crate::widgets::participants::ParticipantView> {
    let any_free = app.session.snapshot.models.iter().any(|m| m.free());
    let mut members: Vec<crate::widgets::participants::ParticipantView> = app
        .session
        .snapshot
        .context
        .roster
        .iter()
        .enumerate()
        .map(|(slot, nick)| {
            let presence = app
                .session
                .snapshot
                .participants
                .iter()
                .find(|p| &p.nick == nick);
            let durable_work = crate::widgets::participants::latest_started_member_work(
                &app.session.snapshot.events,
                nick,
            );
            // Core snapshots intentionally clear terminal Presence.work_id.
            // Read the committed work lineage instead; an unrelated current
            // call on this physical seat takes precedence over old history.
            let other_active_work = presence.and_then(|p| p.work_id).is_some_and(|id| {
                app.session.work_in_flight(id) && durable_work.is_none_or(|work| work.work_id != id)
            });
            let replaced_by = if other_active_work {
                None
            } else {
                durable_work
                    .and_then(|work| {
                        crate::widgets::participants::replacement_work(
                            &app.session.snapshot.events,
                            work.work_id,
                        )
                    })
                    .map(|work| work.target.to_string())
            };
            let durable_presence = if other_active_work {
                None
            } else {
                durable_work.and_then(|work| match work.status {
                    squad_protocol::WorkStatus::Running
                        if presence.is_some_and(|p| p.work_id == Some(work.work_id))
                            && app.session.work_in_flight(work.work_id) =>
                    {
                        Some(
                            if presence.is_some_and(|p| {
                                p.work_id == Some(work.work_id)
                                    && p.status == squad_protocol::PresenceStatus::Streaming
                            }) {
                                squad_protocol::PresenceStatus::Streaming
                            } else {
                                squad_protocol::PresenceStatus::Thinking
                            },
                        )
                    }
                    squad_protocol::WorkStatus::Failed
                        if app
                            .session
                            .error_payload
                            .as_ref()
                            .is_some_and(|e| e.work_id == Some(work.work_id)) =>
                    {
                        Some(squad_protocol::PresenceStatus::Error)
                    }
                    squad_protocol::WorkStatus::Completed
                    | squad_protocol::WorkStatus::Cancelled => {
                        Some(squad_protocol::PresenceStatus::Idle)
                    }
                    _ => None,
                })
            };
            let score = app
                .session
                .snapshot
                .scoreboard
                .iter()
                .find(|s| &s.nick == nick);
            let latest =
                app.session
                    .snapshot
                    .events
                    .iter()
                    .rev()
                    .find_map(|event| match &event.content {
                        squad_protocol::EnvelopePayload::MessageFinal(value)
                        | squad_protocol::EnvelopePayload::AgentReply(value)
                            if event.base.sender == squad_protocol::Actor::Member(nick.clone()) =>
                        {
                            Some((
                                value.completed.model.to_string(),
                                value.completed.usage.as_ref(),
                            ))
                        }
                        squad_protocol::EnvelopePayload::ProbeExplanation(v)
                            if event.base.sender == squad_protocol::Actor::Member(nick.clone()) =>
                        {
                            Some((v.completed.model.to_string(), v.completed.usage.as_ref()))
                        }
                        squad_protocol::EnvelopePayload::ProbeCheck(v)
                            if event.base.sender == squad_protocol::Actor::Member(nick.clone()) =>
                        {
                            Some((v.completed.model.to_string(), v.completed.usage.as_ref()))
                        }
                        squad_protocol::EnvelopePayload::ProbePrediction(v)
                            if event.base.sender == squad_protocol::Actor::Member(nick.clone()) =>
                        {
                            Some((v.completed.model.to_string(), v.completed.usage.as_ref()))
                        }
                        squad_protocol::EnvelopePayload::DebateTurn(turn)
                            if &turn.speaker == nick =>
                        {
                            if let squad_protocol::DebateTurnOutcome::Completed {
                                model,
                                usage,
                                ..
                            } = &turn.outcome
                            {
                                Some((model.to_string(), usage.as_ref()))
                            } else {
                                None
                            }
                        }
                        _ => None,
                    });
            let model = app
                .session
                .snapshot
                .models
                .iter()
                .find(|m| m.nick == squad_protocol::Actor::Member(nick.clone()))
                .map(|m| m.resolved_slug.to_string())
                .unwrap_or_else(|| latest.as_ref().map_or(String::new(), |v| v.0.clone()));
            let version = if app
                .session
                .snapshot
                .models
                .iter()
                .any(|m| m.nick == squad_protocol::Actor::Member(nick.clone()) && m.free())
            {
                "FREE".into()
            } else if any_free {
                // In a mixed room the money is the thing to see: a paid member says PAID.
                "PAID".into()
            } else {
                crate::widgets::participants::short_version(&model)
            };
            let (tokens, cost_usd, unreported_calls) =
                crate::widgets::participants::recorded_usage(&app.session.snapshot.events, nick);
            crate::widgets::participants::ParticipantView {
                nick: nick.to_string(),
                version,
                model,
                slot,
                presence: if replaced_by.is_some() {
                    squad_protocol::PresenceStatus::Idle
                } else if let Some(status) = durable_presence {
                    status
                } else {
                    presence.map_or(squad_protocol::PresenceStatus::Idle, |p| {
                        if matches!(
                            p.status,
                            squad_protocol::PresenceStatus::Thinking
                                | squad_protocol::PresenceStatus::Streaming
                        ) && p.work_id.is_some_and(|id| !app.session.work_in_flight(id))
                        {
                            squad_protocol::PresenceStatus::Idle
                        } else {
                            p.status.clone()
                        }
                    })
                },
                queue_depth: presence.map_or(0, |p| p.queue_depth),
                replaced_by,
                contest: app.session.probe_participant_status(nick),
                tokens,
                cost_usd,
                unreported_calls,
                tokens_per_second: app.session.stream_rates.get(nick).copied(),
                wins: score.map_or(0, |s| s.wins as u32),
                losses: score.map_or(0, |s| s.losses as u32),
                trophies: app
                    .session
                    .snapshot
                    .trophies
                    .get(nick)
                    .copied()
                    .unwrap_or(0) as u32,
                eliminated: app.session.tournaments.values().any(|v| {
                    v.state != "COMPLETE"
                        && v.entrants
                            .iter()
                            .any(|e| e.nick == nick.as_str() && e.eliminated)
                }),
            }
        })
        .collect();
    // Paid members first in a mixed room, so a short sidebar never hides the ones that cost money.
    if any_free {
        members.sort_by_key(|m| m.version != "PAID");
    }
    members
}

/// The free-members header. It lists every name when they fit; otherwise it lists the names
/// that fit followed by `+N more`, and falls back to a count, so it never ends mid-word.
fn free_header(names: &[String], width: usize) -> String {
    use unicode_width::UnicodeWidthStr;
    let head = " SQUAD · FREE: ";
    let full = format!("{head}{}", names.join(", "));
    if full.width() <= width {
        return full;
    }
    for shown in (1..names.len()).rev() {
        let line = format!(
            "{head}{}, +{} more",
            names[..shown].join(", "),
            names.len() - shown
        );
        if line.width() <= width {
            return line;
        }
    }
    let count = format!("{head}{} members", names.len());
    if count.width() <= width {
        return count;
    }
    format!(" SQUAD · FREE: {}", names.len())
}

/// The header of a room with both paid and free members: the paid names first, because those
/// are the ones that cost money, then how many are free. Like the free header it keeps whole
/// names, then `+N more`, then plain counts, so it never ends mid-word.
fn mixed_header(paid: &[String], free: usize, width: usize) -> String {
    use unicode_width::UnicodeWidthStr;
    let head = " SQUAD · PAID: ";
    let tail = format!(" · {free} free");
    let full = format!("{head}{}{tail}", paid.join(", "));
    if full.width() <= width {
        return full;
    }
    for shown in (1..paid.len()).rev() {
        let line = format!(
            "{head}{}, +{} more{tail}",
            paid[..shown].join(", "),
            paid.len() - shown
        );
        if line.width() <= width {
            return line;
        }
    }
    let counts = format!(" SQUAD · {} paid · {free} free", paid.len());
    if counts.width() <= width {
        return counts;
    }
    format!(" SQUAD · {} paid", paid.len())
}

#[cfg(test)]
mod mixed_header_tests {
    use super::mixed_header;
    use unicode_width::UnicodeWidthStr;

    fn paid(n: usize) -> Vec<String> {
        ["claude", "fable", "openai", "gemini", "grok"][..n]
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    #[test]
    fn paid_names_lead_and_free_is_counted() {
        assert_eq!(
            mixed_header(&paid(3), 9, 80),
            " SQUAD · PAID: claude, fable, openai · 9 free"
        );
        assert!(!mixed_header(&paid(3), 9, 80).contains("FREE"));
    }

    #[test]
    fn a_narrow_header_keeps_whole_names_then_counts() {
        for width in [20, 30, 40, 50, 60, 80] {
            for count in 1..=5 {
                let line = mixed_header(&paid(count), 9, width);
                assert!(line.width() <= width.max(16), "{width} {count}: {line}");
                if !line.starts_with(" SQUAD · PAID: ") {
                    assert!(line.contains(" paid"), "{width} {count}: {line}");
                    continue;
                }
                for name in line
                    .trim_start_matches(" SQUAD · PAID: ")
                    .split(" · ")
                    .next()
                    .unwrap()
                    .split(", ")
                {
                    assert!(
                        paid(5).iter().any(|n| n == name)
                            || name.starts_with('+')
                            || name.contains("paid"),
                        "{width} {count}: `{name}` in {line}"
                    );
                }
            }
        }
        assert_eq!(
            mixed_header(&paid(5), 7, 46),
            " SQUAD · PAID: claude, fable, +3 more · 7 free"
        );
        assert_eq!(mixed_header(&paid(5), 7, 24), " SQUAD · 5 paid · 7 free");
    }
}

#[cfg(test)]
mod free_header_tests {
    use super::free_header;
    use unicode_width::UnicodeWidthStr;

    fn names(n: usize) -> Vec<String> {
        [
            "ernie",
            "super",
            "ultra",
            "lightning",
            "gemma",
            "particle",
            "flint",
            "free8",
            "free9",
            "free10",
            "free11",
            "judge",
        ][..n]
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    #[test]
    fn every_name_is_listed_when_the_header_fits() {
        assert_eq!(free_header(&names(1), 80), " SQUAD · FREE: ernie");
        assert_eq!(
            free_header(&names(7), 100),
            " SQUAD · FREE: ernie, super, ultra, lightning, gemma, particle, flint"
        );
    }

    #[test]
    fn a_long_list_is_summarised_and_never_cut_mid_word() {
        for width in [80, 100] {
            for count in [1, 7, 12] {
                let list = names(count);
                let line = free_header(&list, width);
                assert!(line.width() <= width, "{width} {count}: {line}");
                let kept = line.trim_start_matches(" SQUAD · FREE: ");
                if kept != list.join(", ") {
                    assert!(
                        kept.ends_with(" more") || kept.ends_with(" members"),
                        "{width} {count}: {line}"
                    );
                }
                for name in line.trim_start_matches(" SQUAD · FREE: ").split(", ") {
                    assert!(
                        list.iter().any(|n| n == name)
                            || name.starts_with('+')
                            || name.ends_with("members"),
                        "{width} {count}: `{name}` in {line}"
                    );
                }
            }
        }
        assert_eq!(
            free_header(&names(12), 80),
            " SQUAD · FREE: ernie, super, ultra, lightning, gemma, particle, flint, +5 more"
        );
    }

    #[test]
    fn a_tiny_width_still_ends_on_a_whole_word() {
        assert_eq!(free_header(&names(12), 22), " SQUAD · FREE: 12");
    }
}

/// Keep one exceptional row; the full wrapped text remains available through F7.
fn compact_notice(text: &str, width: u16, suffix: &str) -> String {
    let budget = usize::from(width).saturating_sub(Line::raw(suffix).width());
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut head = String::new();
    for ch in flat.chars() {
        let mut next = head.clone();
        next.push(ch);
        if Line::raw(next.as_str()).width() + 1 > budget {
            break;
        }
        head.push(ch);
    }
    if head.len() < flat.len() {
        head.push('…');
    }
    format!("{}{suffix}", head.trim_end_matches([' ', '·']))
}

#[cfg(test)]
mod waiting_tests {
    use super::*;
    use crate::fx::TerminalCaps;
    use ratatui::{Terminal, backend::TestBackend, layout::Size};

    #[test]
    fn nine_members_retain_fourteen_transcript_rows_with_recovery_and_waits() {
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
        app.guided.screen = None;
        app.notice = Some("Recovery: change models before retrying.".into());
        app.session.snapshot.participants = (0..9)
            .map(|i| squad_protocol::Presence {
                nick: format!("member{i}").parse().unwrap(),
                status: squad_protocol::PresenceStatus::Idle,
                work_id: None,
                queue_depth: 0,
                error_code: None,
                observed_at: std::time::SystemTime::now().into(),
            })
            .collect();
        let waits = vec![
            "Rate limited: next retry in 12 s.".into(),
            "Reserve held until settlement.".into(),
        ];
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|frame| render_with_waits(&mut app, frame, Duration::ZERO, &waits))
            .unwrap();
        assert!(
            app.composed.viewport.height >= 14,
            "{:?}",
            app.composed.viewport
        );
        let screen = terminal
            .backend()
            .buffer()
            .content
            .chunks(80)
            .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(screen.contains("Recovery: change models"), "{screen}");
        assert!(screen.contains("+2 notices · F7"), "{screen}");
        assert_eq!(app.status_notices.len(), 3);
    }
}

/// One completion hint row, retaining the export scope even in an 80-column room.
pub fn completion_hints(scope: &str, width: usize, follow: bool) -> String {
    completion_hints_with_interrupt(scope, width, follow, "Ctrl+C stop/quit")
}
fn completion_hints_with_interrupt(
    scope: &str,
    width: usize,
    follow: bool,
    interrupt: &str,
) -> String {
    let mut parts = vec![
        "/save".to_owned(),
        format!("/export {scope}"),
        "F7 details".to_owned(),
        "Esc dismiss".to_owned(),
        "Ctrl+G mode".to_owned(),
        interrupt.to_owned(),
    ];
    if !follow {
        parts.insert(0, "End: back to live".to_owned());
        parts.retain(|part| part != "Ctrl+G mode");
    }
    let mut row = parts.join(" · ");
    if unicode_width::UnicodeWidthStr::width(row.as_str()) > width {
        row = row.replace("F7 details", "F7");
    }
    if unicode_width::UnicodeWidthStr::width(row.as_str()) > width {
        row = row.replace("Esc dismiss", "Esc");
    }
    for optional in ["Ctrl+G mode", "Esc dismiss", "F7 details"] {
        if unicode_width::UnicodeWidthStr::width(row.as_str()) <= width {
            break;
        }
        parts.retain(|part| part != optional);
        row = parts
            .join(" · ")
            .replace("F7 details", "F7")
            .replace("Esc dismiss", "Esc");
    }
    row
}

pub fn clear_overlay_rows(rect: Rect, canvas: Rect, buffer: &mut ratatui::buffer::Buffer) {
    Clear.render(
        Rect::new(canvas.x, rect.y, canvas.width, rect.height).intersection(canvas),
        buffer,
    );
}

/// A room footer advertises only the input owner’s controls.
pub fn room_key_help(app: &App) -> String {
    room_key_help_at(app, Duration::ZERO)
}
pub fn room_key_help_at(app: &App, now: Duration) -> String {
    if app.quit_confirmation {
        return "Enter/Esc/n keep editing · y discard and quit · F1 help".into();
    }
    if app.help.is_some() {
        return "HELP · Esc / F1 close help".into();
    }
    let interrupt = interrupt_hint(app);
    let controls = if app.guided_chain_review.is_some() {
        // This overlay paints its own controls; the underlying room row must
        // not expose room navigation through it.
        return interrupt.to_owned();
    } else if let Some(palette) = &app.palette {
        if palette.matches().is_empty() {
            "Esc close palette · Enter clear filter · F1 help".to_owned()
        } else if palette
            .selected_entry()
            .is_some_and(|e| e.unavailable.is_some())
        {
            "Esc close palette · Enter why unavailable · F1 help".to_owned()
        } else {
            "Esc close palette · Enter selected row · F1 help".to_owned()
        }
    } else if app.search_open {
        if app.search.matches.len() > 1 {
            "Esc close · Enter/Down next · Up previous · F1".to_owned()
        } else {
            "Esc close search · type query · F1 help".to_owned()
        }
    } else if app.export_path.is_some() {
        if app.awaiting_ack {
            "EXPORT · Waiting · F1 help".to_owned()
        } else {
            "Esc cancel · Enter write · F1 help".to_owned()
        }
    } else if !app.session.snapshot.preflights.is_empty() && app.awaiting_ack {
        "PLAN · Waiting for acknowledgement · F1 help".to_owned()
    } else if !app.session.snapshot.preflights.is_empty() {
        "Esc/n/q cancel · y approve · F1 help".to_owned()
    } else if app.completion_open && app.composer_active() && app.focus_input {
        if app.enter_accepts_completion() {
            "Enter accept · Tab accept · Esc close · F1 help".to_owned()
        } else {
            "Enter send · Tab accept · Esc close · F1 help".to_owned()
        }
    } else if matches!(
        app.guided.screen,
        Some(
            crate::guided::Screen::Start
                | crate::guided::Screen::Modes(_)
                | crate::guided::Screen::Offer
        )
    ) {
        "MENU · Enter choose · Esc back · F1 help".to_owned()
    } else if app.read_only_surface() {
        "PANEL · Esc close panel · F1 help".to_owned()
    } else if app.session.active_contest() || app.session.execution_in_flight() {
        return format!(
            "{} · {interrupt} · F6 · Ctrl+F · Ctrl+P · F1",
            escape_hint(app, now)
        );
    } else {
        return crate::help::bindings::key_strip(app.text_entry_focused())
            .replace("Ctrl+C quit", interrupt);
    };
    format!("{controls} · {interrupt}")
}

fn room_navigation_available(app: &App) -> bool {
    !app.read_only_surface()
        && !app.search_open
        && app.export_path.is_none()
        && app.help.is_none()
        && !app.quit_confirmation
        && app.palette.is_none()
        && app.guided_chain_review.is_none()
        && !matches!(
            app.guided.screen,
            Some(
                crate::guided::Screen::Start
                    | crate::guided::Screen::Modes(_)
                    | crate::guided::Screen::Offer
            )
        )
}

/// Describe the current global interrupt outcome without clipping other keys.
pub fn interrupt_hint(app: &App) -> &'static str {
    if !app.session.snapshot.preflights.is_empty() && !app.awaiting_ack {
        "Ctrl+C cancel plan"
    } else if app.session.active_contest() || app.session.execution_in_flight() || app.awaiting_ack
    {
        "Ctrl+C stop"
    } else if !app.input.text().is_empty()
        || app.export_path.is_some()
        || matches!(&app.guided.screen, Some(crate::guided::Screen::Participants(_, _, material)) if !material.is_empty())
    {
        "Ctrl+C confirm quit"
    } else {
        "Ctrl+C quit"
    }
}

/// Escape precedence is shared with dispatch; no cancellation policy lives here.
pub fn escape_hint(app: &App, now: Duration) -> &'static str {
    use crate::app::EscapeAction::*;
    match app.escape_action(now) {
        Stop if app.session.active_contest() => "Esc: stop the contest",
        Stop => "Esc: stop this reply",
        Arm => "Esc twice: stop the contest (2s)",
        Notice => "Esc: dismiss notice; work continues",
        Completion => "Esc: close suggestions; work continues",
        History => "Esc: restore draft; work continues",
        Quotes => "Esc: clear quotes; work continues",
        Wait => "Esc: keep waiting",
        Help => "Esc: close help",
        Export => "Esc: cancel export",
        Plan => "Esc: cancel plan",
        Search => "Esc: close search",
        _ => "Esc: close panel",
    }
}

/// Preserve current-state actions first; append optional navigation only if it fits.
pub fn fit_room_footer(app: &App, controls: &str, width: usize) -> String {
    let mut parts: Vec<&str> = controls.split(" · ").collect();
    parts.sort_by_key(|p| {
        if p.contains("Esc")
            || p.contains("Enter")
            || p.contains("Ctrl+C")
            || p.starts_with("y ")
            || p.starts_with("n ")
        {
            0
        } else {
            1
        }
    });
    let mut row = parts.join(" · ");
    while unicode_width::UnicodeWidthStr::width(row.as_str()) > width {
        if let Some(i) = parts.iter().rposition(|p| {
            matches!(
                *p,
                "Ctrl+P" | "Ctrl+F" | "F6" | "F1" | "F1 help" | "Up previous"
            )
        }) {
            parts.remove(i);
        } else {
            break;
        }
        row = parts.join(" · ");
    }
    if room_navigation_available(app) {
        for extra in [
            if !app.session.transcript.follow {
                "End: back to live"
            } else {
                ""
            },
            "Ctrl+P commands",
        ] {
            if !extra.is_empty() && !row.contains(extra.split_whitespace().next().unwrap()) {
                let candidate = format!("{row} · {extra}");
                if unicode_width::UnicodeWidthStr::width(candidate.as_str()) <= width {
                    row = candidate;
                }
            }
        }
    }
    row
}
