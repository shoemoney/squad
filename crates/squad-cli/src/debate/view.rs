//! Drawing for every Model Debate step. Pure functions of the state and the clock.
use super::{
    BEAT_NAMES, BEAT_WINNER, Debate, Live, Pane, Phase, Stage, TurnState, outcome_line,
    rules::{self, Outcome, Side},
    runner::ModelRow,
};
use crate::{
    app::Look,
    money::{Micros, fmt_usd},
    plain, start,
    stream::{self, ViewStyles},
};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Clear, Paragraph, Widget, Wrap},
};
use squad_ui::{
    frame::frame,
    fx::{battle::BattleCues, milestone::Motion},
    text,
    theme::Theme,
};
use std::time::Duration;

const TITLE: &str = "Squad · Model Debate";
/// Two columns need this much room; narrower screens show one side at a time.
const WIDE: u16 = 100;

pub fn draw(d: &mut Debate, look: &Look, area: Rect, buf: &mut Buffer) {
    let theme = look.theme.clone();
    let motion = Debate::motion(look);
    d.still = motion == Motion::Still;
    match d.phase {
        Phase::Loading => loading(d, &theme, area, buf),
        Phase::CatalogFailed => catalog_failed(d, &theme, area, buf),
        Phase::Pick(slot) => pick(d, &theme, area, buf, slot),
        Phase::Rounds => rounds(d, &theme, area, buf),
        Phase::Prompt => prompt(d, &theme, area, buf),
        Phase::Pricing { summary } => pricing(d, &theme, area, buf, summary),
        Phase::Consent { summary } => consent(d, &theme, area, buf, summary),
        Phase::Live => live(d, look, motion, area, buf),
        Phase::Ruling => ruling(d, look, motion, area, buf),
        Phase::End => end(d, &theme, area, buf),
        Phase::Summarizing => summarizing(d, &theme, area, buf),
        Phase::Saved => super::saved::draw(d, &theme, area, buf),
    }
    if let Some(overlay) = &d.recovery {
        draw_seat_overlay(&theme, overlay, area, buf);
    }
}

/// Greedy word wrap by display width.
fn wrap_words(line: &str, width: usize) -> Vec<String> {
    let mut out = vec![String::new()];
    for word in line.split_whitespace() {
        let cur = out.last_mut().expect("one row");
        if !cur.is_empty() && text::display_width(cur) + 1 + text::display_width(word) > width {
            out.push(word.to_owned());
        } else {
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(word);
        }
    }
    out
}

/// The frame title, with the YOLO state beside it so it is never hidden.
pub(super) fn title(d: &Debate, base: &str) -> String {
    if d.yolo {
        format!("{base} · 🎲 YOLO on")
    } else {
        base.to_owned()
    }
}

fn centered(buf: &mut Buffer, body: Rect, y: u16, text: &str, style: Style) {
    if y < body.bottom() {
        Paragraph::new(Line::styled(text.to_owned(), style).centered())
            .render(Rect::new(body.x, y, body.width, 1), buf);
    }
}

fn dots(clock: Duration) -> &'static str {
    ["", ".", "..", "..."][(clock.as_millis() / 400 % 4) as usize]
}

fn loading(d: &Debate, theme: &Theme, area: Rect, buf: &mut Buffer) {
    let body = frame(
        theme,
        area,
        buf,
        &title(d, TITLE),
        &[("Esc", "Back to menu")],
    );
    centered(
        buf,
        body,
        body.y + 1,
        &format!("Loading the model list{}", dots(d.clock)),
        theme.chrome(),
    );
    centered(
        buf,
        body,
        body.y + 2,
        "Nothing has been sent and nothing is spent yet.",
        theme.quiet_chrome(),
    );
}

fn catalog_failed(d: &Debate, theme: &Theme, area: Rect, buf: &mut Buffer) {
    let body = frame(
        theme,
        area,
        buf,
        &title(d, TITLE),
        &[("↑/↓", "Move"), ("Enter", "Choose"), ("1/2", "Jump")],
    );
    centered(
        buf,
        body,
        body.y + 1,
        "Squad could not load OpenRouter's model list.",
        theme.error(),
    );
    let reason = d.catalog_error.clone().unwrap_or_default();
    let reason = plain::summarize(&reason).unwrap_or(reason);
    centered(
        buf,
        body,
        body.y + 2,
        &plain::ellipsize(&reason, usize::from(body.width)),
        theme.quiet_chrome(),
    );
    start::draw_options(
        theme,
        body,
        buf,
        body.y + 4,
        &["🔁 Try again (recommended)", "← Back to the start menu"],
        d.selected.min(1),
    );
}

fn price_text(row: &ModelRow) -> String {
    let money = |v: f64| {
        if v >= 10.0 {
            format!("${v:.0}")
        } else if v >= 0.1 {
            format!("${v:.2}")
        } else {
            format!("${v:.3}")
        }
    };
    if row.prompt_m == 0.0 && row.output_m == 0.0 {
        "free".to_owned()
    } else {
        format!(
            "{} in / {} out per M",
            money(row.prompt_m),
            money(row.output_m)
        )
    }
}

/// A scrolling list with one row marked, in the same look as the saved-plan picker.
fn draw_rows(theme: &Theme, buf: &mut Buffer, rect: Rect, items: &[String], selected: usize) {
    let room = usize::from(rect.height).max(1);
    let first = (selected + 1).saturating_sub(room);
    for (i, item) in items.iter().enumerate().skip(first).take(room) {
        let chosen = i == selected;
        let style = if chosen {
            theme
                .chrome()
                .add_modifier(Modifier::REVERSED | Modifier::BOLD)
        } else {
            theme.body()
        };
        let text = format!(" {} {item} ", if chosen { "▸" } else { " " });
        let y = rect.y + (i - first) as u16;
        buf.set_stringn(rect.x, y, &text, usize::from(rect.width), style);
        // Keep the reverse bar one solid colour across the row.
        if chosen {
            let used = text::display_width(&text).min(usize::from(rect.width)) as u16;
            for x in rect.x + used..rect.right() {
                buf[(x, y)].set_style(style);
            }
        }
    }
}

fn pick(d: &Debate, theme: &Theme, area: Rect, buf: &mut Buffer, slot: usize) {
    let body = frame(
        theme,
        area,
        buf,
        &title(d, TITLE),
        &[
            ("Type", "Filter"),
            ("↑/↓", "Move"),
            ("Enter", "Pick"),
            ("Esc", "Back"),
        ],
    );
    let rec_visible = d
        .rows(slot)
        .first()
        .is_some_and(|r| r.id == d.default_id(slot));
    let (title, sub) = match slot {
        0 => (
            "Pick model 1 of 3: it argues side A".to_owned(),
            if rec_visible {
                "Type to filter by name or company. The recommended model is first.".to_owned()
            } else {
                "Type to filter by name or company.".to_owned()
            },
        ),
        1 => (
            "Pick model 2 of 3: it argues side B".to_owned(),
            format!(
                "Model 1 is {}, so it is not in this list.",
                rules::label(&d.picks[0])
            ),
        ),
        _ => (
            "Pick the judge (3 of 3)".to_owned(),
            "Pick a model from a third company so the judge has no family bias.".to_owned(),
        ),
    };
    let sub = if d.missing.contains(&slot) && d.filter.is_empty() {
        format!("⚠ {} Pick a replacement.", d.pick_problem(slot))
    } else {
        sub
    };
    centered(buf, body, body.y, &title, theme.chrome());
    centered(
        buf,
        body,
        body.y + 1,
        &plain::ellipsize(&sub, usize::from(body.width)),
        theme.quiet_chrome(),
    );
    let filter = if d.filter.is_empty() {
        Line::styled("Type to filter", theme.quiet_chrome())
    } else {
        Line::from(vec![
            Span::styled("Filter: ", theme.quiet_chrome()),
            Span::styled(format!("{}▏", d.filter), theme.chrome()),
        ])
    };
    if body.y + 2 < body.bottom() {
        Paragraph::new(filter.centered()).render(Rect::new(body.x, body.y + 2, body.width, 1), buf);
    }
    let rows = d.rows(slot);
    let top = body.y + 4;
    if top >= body.bottom() {
        return;
    }
    let list = Rect::new(
        body.x + 1,
        top,
        body.width.saturating_sub(2),
        body.bottom() - top,
    );
    if rows.is_empty() {
        centered(
            buf,
            body,
            top,
            &format!("No model matches “{}”. Backspace to widen it.", d.filter),
            theme.quiet_chrome(),
        );
        return;
    }
    let default = d.default_id(slot).to_owned();
    let width = usize::from(list.width);
    let items: Vec<String> = rows
        .iter()
        .map(|r| {
            let rec = if r.id == default {
                " (recommended)"
            } else {
                ""
            };
            let room = width.saturating_sub(4);
            // The id goes last and only whole: a cut id cannot be read or searched for.
            let head = format!("{}{rec}", r.label);
            let with_price = format!("{head}  {}", price_text(r));
            let full = format!("{with_price}  {}", r.id);
            if text::display_width(&full) <= room {
                full
            } else if text::display_width(&with_price) <= room {
                with_price
            } else {
                plain::ellipsize(&head, room)
            }
        })
        .collect();
    draw_rows(theme, buf, list, &items, d.selected);
}

fn rounds(d: &Debate, theme: &Theme, area: Rect, buf: &mut Buffer) {
    let body = frame(
        theme,
        area,
        buf,
        &title(d, TITLE),
        &[
            ("Type", "Number"),
            ("↑/↓", "Move"),
            ("Enter", "Pick"),
            ("Esc", "Back"),
        ],
    );
    centered(buf, body, body.y, "How many rounds?", theme.chrome());
    centered(
        buf,
        body,
        body.y + 1,
        "A round is one turn from each side. More rounds cost more.",
        theme.quiet_chrome(),
    );
    let rows = d.round_rows();
    let items: Vec<String> = rows
        .iter()
        .map(|n| {
            format!(
                "{n} round{}{}",
                if *n == 1 { "" } else { "s" },
                if *n == rules::DEFAULT_ROUNDS {
                    " (recommended)"
                } else {
                    ""
                }
            )
        })
        .collect();
    let top = body.y + 3;
    if top >= body.bottom() {
        return;
    }
    let width = 30.min(body.width);
    let list = Rect::new(
        body.x + body.width.saturating_sub(width) / 2,
        top,
        width,
        (body.bottom() - top).min(10),
    );
    draw_rows(theme, buf, list, &items, d.selected);
}

fn prompt(d: &Debate, theme: &Theme, area: Rect, buf: &mut Buffer) {
    let enter = if !d.missing.is_empty() {
        "Pick a replacement"
    } else if d.yolo {
        "Start at once (YOLO)"
    } else {
        "Get the price, then start"
    };
    // The way to change models stays in the footer so a short screen never loses it.
    let mut footer: Vec<(&str, &str)> = vec![("Enter", enter)];
    footer.push(("Ctrl+O", "Models"));
    footer.push(("Esc", "Back"));
    let inner_width = usize::from(area.width.saturating_sub(2));
    let mut with_newline = footer.clone();
    with_newline.insert(1, ("Shift+Enter", "New line"));
    // Shift+Enter outranks the long Enter wording: shorten that first on a narrow screen.
    let short = if d.missing.is_empty() && !d.yolo {
        Some("Price, then start")
    } else {
        None
    };
    if squad_ui::frame::hint_line(theme, &with_newline).width() <= inner_width {
        footer = with_newline;
    } else if let Some(short) = short {
        with_newline[0].1 = short;
        if squad_ui::frame::hint_line(theme, &with_newline).width() <= inner_width {
            footer = with_newline;
        }
    }
    let body = frame(theme, area, buf, &title(d, TITLE), &footer);
    let mut y = body.y + 1;
    centered(buf, body, y, "What should they debate?", theme.chrome());
    y += 1;
    let who = if d.quick {
        let (who, how) = d.who_parts();
        let one = format!("🥊 {who} · {how}");
        if text::display_width(&one) < usize::from(body.width) {
            one
        } else {
            format!("🥊 {who}\n{how}")
        }
    } else {
        let names = rules::names(&d.picks[0], &d.picks[1]);
        format!(
            "{} (A) vs {} (B) · judge {} · {} round{}",
            names[0],
            names[1],
            rules::label(&d.picks[2]),
            d.rounds,
            if d.rounds == 1 { "" } else { "s" }
        )
    };
    for line in who
        .lines()
        .flat_map(|l| wrap_words(l, usize::from(body.width.saturating_sub(2)).max(10)))
        .take(3)
    {
        centered(buf, body, y, &line, theme.quiet_chrome());
        y += 1;
    }
    for slot in &d.missing {
        centered(
            buf,
            body,
            y,
            &plain::ellipsize(
                &format!("⚠ {}", d.pick_problem(*slot)),
                usize::from(body.width),
            ),
            theme.error(),
        );
        y += 1;
    }
    y += 1;
    if y + 3 > body.bottom() {
        return;
    }
    let width = body.width.saturating_sub(4).clamp(10, 100);
    let x = body.x + body.width.saturating_sub(width) / 2;
    let available = body.bottom().saturating_sub(y + 3 + 4);
    let inner_width = usize::from(width.saturating_sub(4));
    let rows = text::wrap(&d.prompt, inner_width.max(1));
    let shown = (rows.len() as u16).clamp(1, available.clamp(1, 6));
    let input = Rect::new(x, y, width, shown + 2);
    let block = theme.panel_focused("Your debate question");
    let inner = block.inner(input);
    block.render(input, buf);
    let (cursor_row, cursor_col) = text::cursor_position(&rows, d.prompt_cursor());
    let first = (cursor_row + 1).saturating_sub(usize::from(inner.height));
    if d.prompt.is_empty() {
        // The faded example; it changes every few seconds while the box is empty.
        Paragraph::new(Line::styled(d.hint().to_owned(), theme.quiet_chrome()))
            .wrap(Wrap { trim: true })
            .render(inner, buf);
    } else {
        let lines: Vec<Line> = rows
            .iter()
            .skip(first)
            .take(usize::from(inner.height))
            .map(|row| {
                Line::raw(
                    row.cells
                        .iter()
                        .map(|c| c.display.as_str())
                        .collect::<String>(),
                )
            })
            .collect();
        Paragraph::new(lines).render(inner, buf);
    }
    let cx = inner.x + cursor_col.min(usize::from(inner.width.saturating_sub(1))) as u16;
    let cy = inner.y
        + cursor_row
            .saturating_sub(first)
            .min(usize::from(inner.height.saturating_sub(1))) as u16;
    if cx < inner.right() && cy < inner.bottom() {
        buf[(cx, cy)].modifier.insert(Modifier::REVERSED);
    }
    let mut below = input.bottom();
    {
        let missing = !d.missing.is_empty();
        let rows: [(&str, &str); 3] = [
            (
                "Enter",
                if missing {
                    "Pick a replacement model (recommended)"
                } else if d.yolo {
                    "Start the debate at once (YOLO, recommended)"
                } else {
                    "Get the price, then start (recommended)"
                },
            ),
            (
                "Ctrl+O",
                if missing {
                    "Change models or rounds"
                } else {
                    "Change models or rounds (keeps your question)"
                },
            ),
            (
                "Esc",
                if d.quick {
                    "Back to the start menu"
                } else {
                    "Back to the rounds"
                },
            ),
        ];
        for (i, (key, label)) in rows.iter().enumerate() {
            if below < body.bottom() {
                let style = if i == 0 { theme.chrome() } else { theme.body() };
                Paragraph::new(Line::styled(
                    plain::ellipsize(
                        &format!(" {} {key:<7} {label}", if i == 0 { "▸" } else { " " }),
                        usize::from(width),
                    ),
                    style,
                ))
                .render(Rect::new(x, below, width, 1), buf);
                below += 1;
            }
        }
    }
    below += 1;
    if d.yolo && below < body.bottom() {
        centered(
            buf,
            body,
            below,
            "🎲 YOLO is on: no price screen. The daily cap still applies.",
            theme.warning(),
        );
        below += 1;
    }
    if let Some(notice) = &d.notice
        && below < body.bottom()
    {
        Paragraph::new(Line::styled(notice.clone(), theme.warning()))
            .wrap(Wrap { trim: false })
            .render(Rect::new(x, below, width, body.bottom() - below), buf);
    }
}

fn pricing(d: &Debate, theme: &Theme, area: Rect, buf: &mut Buffer, summary: bool) {
    let body = frame(
        theme,
        area,
        buf,
        &title(d, "Squad · Checking prices"),
        &[("Esc", "Cancel")],
    );
    centered(
        buf,
        body,
        body.y + 1,
        &format!(
            "{}{}",
            if summary {
                "Pricing the summary"
            } else {
                "Looking up what the debate costs"
            },
            dots(d.clock)
        ),
        theme.chrome(),
    );
    centered(
        buf,
        body,
        body.y + 2,
        "Nothing has been sent and nothing is spent yet.",
        theme.quiet_chrome(),
    );
}

fn money_or_free(micros: Micros) -> String {
    if micros == 0 {
        "free".to_owned()
    } else {
        format!("up to {}", fmt_usd(micros))
    }
}

fn consent(d: &Debate, theme: &Theme, area: Rect, buf: &mut Buffer, summary: bool) {
    if !d.seat_notes.is_empty() {
        return seat_consent(d, theme, area, buf);
    }
    let Some(quote) = d.quote.clone() else {
        return;
    };
    let body = frame(
        theme,
        area,
        buf,
        &title(
            d,
            if summary {
                "Squad · Before the summary is spent"
            } else {
                "Squad · Before the debate is spent"
            },
        ),
        &[
            ("Enter", "Approve and start"),
            ("Esc", "Cancel; nothing is sent"),
        ],
    );
    let mut lines: Vec<Line> = vec![
        Line::styled(quote.title.clone(), theme.chrome()),
        Line::styled(
            "Worst case: the prompt plus every allowed output token at the listed prices. You are usually charged far less.",
            theme.quiet_chrome(),
        ),
        Line::raw(""),
    ];
    let name_width = quote
        .lines
        .iter()
        .map(|l| text::display_width(&l.label))
        .max()
        .unwrap_or(0)
        .max(8);
    for line in &quote.lines {
        lines.push(Line::from(vec![
            Span::styled(format!("{:<name_width$}  ", line.label), theme.accent()),
            Span::raw(format!("{:>14}  ", money_or_free(line.micros))),
            Span::styled(line.model.clone(), theme.quiet_chrome()),
        ]));
    }
    if let Some(extra) = &quote.extra {
        lines.push(Line::from(vec![
            Span::styled(extra.label.clone(), theme.accent()),
            Span::raw(format!(
                ": {} extra, included in this price",
                money_or_free(extra.micros)
            )),
        ]));
        lines.push(Line::styled(
            "Each extra try is held against your daily cap as it happens; Squad stops if the cap would be passed.",
            theme.quiet_chrome(),
        ));
    }
    lines.push(Line::raw(""));
    let shown_total = quote
        .lines
        .iter()
        .chain(quote.contingent.iter())
        .chain(quote.extra.iter())
        .map(|l| super::shown_micros(l.micros))
        .sum::<Micros>();
    lines.push(Line::from(vec![
        Span::styled("Worst-case total, retries included  ", theme.chrome()),
        Span::styled(
            if shown_total == 0 {
                "free".to_owned()
            } else {
                format!("up to {}", super::fmt_shown(shown_total))
            },
            theme.chrome(),
        ),
    ]));
    lines.push(Line::raw(""));
    lines.push(Line::styled(
        if summary {
            "After you approve: the summary usually takes about a minute."
        } else {
            "After you approve: each turn takes 10-60 s, then the judge rules and you pick what to save."
        },
        theme.quiet_chrome(),
    ));
    lines.push(Line::from(vec![
        Span::styled("> [Enter] ", theme.chrome()),
        Span::raw(if quote.total() == 0 {
            "Start (free) (recommended)"
        } else {
            "Approve this price and start (recommended)"
        }),
    ]));
    lines.push(Line::from(vec![
        Span::styled("  [Esc]   ", theme.chrome()),
        Span::raw("Cancel; nothing is sent"),
    ]));
    Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .render(body, buf);
}

fn seat_consent(d: &Debate, theme: &Theme, area: Rect, buf: &mut Buffer) {
    let Some(quote) = &d.quote else {
        return;
    };
    let body = frame(
        theme,
        area,
        buf,
        "Squad · Debate price (plan seats)",
        &[
            ("PgUp/PgDn", "Read details"),
            ("Enter/1", "Approve"),
            ("Esc/2", "Cancel"),
        ],
    );
    if body.height < 5 {
        return;
    }
    let total = format!(
        "Worst-case total including retries: {}",
        fmt_usd(quote.total())
    );
    Paragraph::new(total)
        .style(theme.chrome())
        .render(Rect::new(body.x, body.y, body.width, 1), buf);
    let mut rows = Vec::new();
    for line in &quote.lines {
        rows.push(format!(
            "{} · {} · {}",
            line.label,
            line.model,
            fmt_usd(line.micros)
        ));
    }
    if let Some(extra) = &quote.extra {
        rows.push(format!(
            "{}: {} extra (included above)",
            extra.label,
            fmt_usd(extra.micros)
        ));
    }
    rows.extend(d.seat_notes.clone());
    let width = body.width.max(1) as usize;
    let lines: Vec<Line> = rows
        .iter()
        .flat_map(|s| wrap_words(s, width))
        .map(Line::raw)
        .collect();
    let visible = body.height.saturating_sub(5) as usize;
    let max_scroll = lines.len().saturating_sub(visible).min(u16::MAX as usize) as u16;
    d.seat_price_max_scroll.set(max_scroll);
    let scroll = d.seat_price_scroll.min(max_scroll);
    Paragraph::new(lines).scroll((scroll, 0)).render(
        Rect::new(
            body.x,
            body.y + 2,
            body.width,
            body.height.saturating_sub(5),
        ),
        buf,
    );
    Paragraph::new("▸ 1 [Enter] Approve this price and start (recommended)")
        .style(theme.chrome())
        .render(Rect::new(body.x, body.bottom() - 2, body.width, 1), buf);
    Paragraph::new("  2 [Esc] Cancel; nothing is sent")
        .style(theme.body())
        .render(Rect::new(body.x, body.bottom() - 1, body.width, 1), buf);
}

// ---- the live debate ----

fn styles(theme: &Theme, d: &Debate) -> ViewStyles {
    ViewStyles {
        label: theme.chrome(),
        text: theme.body(),
        thinking: theme.quiet_chrome(),
        error: theme.error(),
        warning: theme.warning(),
        prompt: theme.quiet_chrome(),
        show_prompt: d.show_prompt,
        show_details: d.show_details,
        show_thinking: d.show_thinking,
        thinking_secs: None,
    }
}

/// The cue on the last visible row of anything that can scroll further down.
pub(super) const MORE_BELOW: &str = "↓ more below · ↑/↓ scroll";

/// One framed text with a status row under it.
#[allow(clippy::too_many_arguments)]
fn pane_panel(
    theme: &Theme,
    st: &ViewStyles,
    pane: &mut Pane,
    rect: Rect,
    buf: &mut Buffer,
    title: &str,
    focused: bool,
    writing: bool,
) {
    let block = if focused {
        theme.panel_focused(title)
    } else {
        theme.panel(title)
    };
    let inner = block.inner(rect);
    block.render(rect, buf);
    if inner.height < 2 || inner.width < 4 {
        return;
    }
    let text_h = usize::from(inner.height - 1);
    let st = &ViewStyles {
        thinking_secs: pane.since.map(|at| pane.now.saturating_sub(at).as_secs()),
        ..st.clone()
    };
    let lines = stream::view(
        &mut pane.transcript,
        &mut pane.view,
        usize::from(inner.width),
        text_h,
        writing,
        st,
    );
    Paragraph::new(lines).render(
        Rect::new(inner.x, inner.y, inner.width, inner.height - 1),
        buf,
    );
    let v = &pane.view;
    let status = if let Some(retry) = &pane.retry {
        Line::styled(
            plain::ellipsize(
                &plain::summarize(retry).unwrap_or_else(|| retry.clone()),
                usize::from(inner.width),
            ),
            theme.warning(),
        )
    } else if v.follow {
        Line::styled(
            "following the newest text · ↑ to scroll back",
            theme.success(),
        )
    } else if v.top + text_h < v.total {
        Line::styled(
            plain::ellipsize(
                &format!(
                    "{MORE_BELOW} · row {} of {} · End: newest",
                    v.top + 1,
                    v.total
                ),
                usize::from(inner.width),
            ),
            theme.warning(),
        )
    } else {
        Line::styled(
            format!(
                "paused at row {} of {} · End jumps to the newest",
                v.top + 1,
                v.total
            ),
            theme.warning(),
        )
    };
    Paragraph::new(status).render(Rect::new(inner.x, inner.bottom() - 1, inner.width, 1), buf);
}

fn pips(live: &Live) -> String {
    let now = live.round();
    (1..=live.rounds)
        .map(|r| {
            let done = live
                .states
                .get((r - 1) * 2 + 1)
                .is_some_and(|s| *s == TurnState::Done);
            if done {
                "●"
            } else if r == now && live.stage == Stage::Debating {
                "◉"
            } else {
                "○"
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn live(d: &mut Debate, look: &Look, motion: Motion, area: Rect, buf: &mut Buffer) {
    let theme = look.theme.clone();
    let wide = area.width >= WIDE + 2;
    let judging = d.live.as_ref().is_some_and(|l| l.stage == Stage::Judging);
    let hints: Vec<(&str, &str)> = if judging {
        vec![
            ("t", "Raw ruling (spoilers)"),
            ("p", "Prompts"),
            ("↑/↓", "Scroll"),
            ("Esc", "Stop…"),
        ]
    } else if wide {
        vec![
            ("p", "Prompts"),
            ("t", "Reasoning"),
            ("↑/↓", "Scroll"),
            ("Esc", "Stop…"),
        ]
    } else {
        vec![
            ("p", "Prompts"),
            ("t", "Reasoning"),
            ("Tab", "Other side"),
            ("↑/↓", "Scroll"),
            ("Esc", "Stop…"),
        ]
    };
    let body = frame(&theme, area, buf, &title(d, TITLE), &hints);
    let st = styles(&theme, d);
    let raw_ruling = d.show_raw_ruling;
    let clock = d.clock;
    let Some(live) = d.live.as_mut() else { return };
    for pane in live.panes.iter_mut().chain([&mut live.judge_pane]) {
        pane.now = clock;
    }
    if body.height < 6 {
        Paragraph::new("Debate in progress").render(body, buf);
        return;
    }
    // Header: round counter and who speaks, the question, the latest cue.
    let flashing = live.round_flash.is_some_and(|(_, at)| {
        motion != Motion::Still && clock >= at && clock - at < Duration::from_millis(900)
    });
    let counter_style = if flashing {
        theme
            .accent()
            .add_modifier(Modifier::REVERSED | Modifier::BOLD)
    } else {
        theme.chrome().add_modifier(Modifier::BOLD)
    };
    let status = match (live.stage, live.speaker()) {
        (Stage::Judging, _) => "🔨 the judge is ruling".to_owned(),
        (Stage::Over, _) => "the debate is over".to_owned(),
        (_, Some(side)) => {
            let pane = &live.panes[side.index()].transcript;
            let name = &live.names[side.index()];
            if !pane.latest_answer().is_empty() {
                format!("{name} is speaking")
            } else if !pane.latest_thinking().is_empty() {
                format!("{name} is up · 💭 thinking")
            } else {
                format!("{name} is up · waiting for the first words")
            }
        }
        _ => "waiting for the next turn".to_owned(),
    };
    Paragraph::new(Line::from(vec![
        Span::styled(
            format!("🥊 Round {} of {}", live.round(), live.rounds),
            counter_style,
        ),
        Span::raw("  "),
        Span::styled(pips(live), theme.accent()),
        Span::raw("  "),
        Span::styled(status, theme.quiet_chrome()),
    ]))
    .render(Rect::new(body.x, body.y, body.width, 1), buf);
    Paragraph::new(Line::styled(
        plain::ellipsize(&format!("Q: {}", live.question), usize::from(body.width)),
        theme.body(),
    ))
    .render(Rect::new(body.x, body.y + 1, body.width, 1), buf);
    if let Some((text, at)) = &live.cue {
        let age = clock.saturating_sub(*at);
        let mut style = theme.accent().add_modifier(Modifier::BOLD);
        if motion != Motion::Still
            && age < Duration::from_millis(1500)
            && (age.as_millis() / 150).is_multiple_of(2)
        {
            style = style.add_modifier(Modifier::REVERSED);
        }
        // Two columns: the cue sits over the speaking side's pane, in that side's colour.
        // Nobody speaking (judging, between turns): the cue spans the full width, uncoloured.
        let speaker = live.speaker().filter(|_| live.stage != Stage::Judging);
        let side = speaker.unwrap_or(Side::from_index(live.focus));
        let (x, width) = if wide && speaker.is_some() {
            let half = body.width / 2;
            if side == Side::A {
                (body.x, half)
            } else {
                (body.x + half, body.width - half)
            }
        } else {
            (body.x, body.width)
        };
        if speaker.is_some() {
            style = style.patch(if side == Side::A {
                theme.accent()
            } else {
                theme.success()
            });
        }
        Paragraph::new(Line::styled(
            plain::ellipsize(text, usize::from(width)),
            style,
        ))
        .render(Rect::new(x, body.y + 2, width, 1), buf);
    }
    let panels = Rect::new(body.x, body.y + 3, body.width, body.height - 3);
    if live.stage == Stage::Judging {
        // The judge's raw answer is the machine format and gives the winner away: it stays
        // hidden until asked for with t (or the prompt and details toggles).
        let raw = raw_ruling;
        if raw {
            let title = format!(
                " 🔨 The judge · {} · raw ruling, spoilers ",
                rules::label(&live.judge)
            );
            pane_panel(
                &theme,
                &st,
                &mut live.judge_pane,
                panels,
                buf,
                &title,
                true,
                true,
            );
        } else {
            let title = format!(" 🔨 The judge · {} ", rules::label(&live.judge));
            weighing(&theme, live, panels, buf, &title);
        }
    } else if wide {
        let half = panels.width / 2;
        for side in [Side::A, Side::B] {
            let rect = if side == Side::A {
                Rect::new(panels.x, panels.y, half, panels.height)
            } else {
                Rect::new(
                    panels.x + half,
                    panels.y,
                    panels.width - half,
                    panels.height,
                )
            };
            let speaking = live.speaker() == Some(side);
            let title = side_title(live, side, speaking);
            let writing = speaking;
            pane_panel(
                &theme,
                &st,
                &mut live.panes[side.index()],
                rect,
                buf,
                &title,
                speaking,
                writing,
            );
        }
    } else {
        let side = Side::from_index(live.focus);
        let speaking = live.speaker() == Some(side);
        let title = format!(
            "{} · Tab for the other side ",
            side_title(live, side, speaking).trim_end()
        );
        pane_panel(
            &theme,
            &st,
            &mut live.panes[side.index()],
            panels,
            buf,
            &title,
            true,
            speaking,
        );
    }
    if let Some(overlay) = &live.overlay {
        draw_overlay(&theme, overlay, body, buf);
    }
}

/// What the judge is weighing, shown for the whole ruling. No scores: the reveal comes after.
fn weighing(theme: &Theme, live: &Live, rect: Rect, buf: &mut Buffer, title: &str) {
    let block = theme.panel_focused(title);
    let inner = block.inner(rect);
    block.render(rect, buf);
    let secs = live
        .judge_pane
        .since
        .map(|at| live.judge_pane.now.saturating_sub(at).as_secs());
    let words = live
        .judge_pane
        .transcript
        .latest_answer()
        .split_whitespace()
        .count();
    let turns = |side: Side| live.transcript.iter().filter(|t| t.side == side).count();
    let mut lines: Vec<Line> = vec![
        Line::styled(
            if words == 0 {
                format!(
                    "🔨 The judge is weighing the whole debate{}",
                    secs.map_or(String::new(), |s| format!(" · {s} s"))
                )
            } else {
                format!(
                    "🔨 The judge is writing its ruling… {words} word{}{}",
                    if words == 1 { "" } else { "s" },
                    secs.map_or(String::new(), |s| format!(" · {s} s"))
                )
            },
            theme.chrome().add_modifier(Modifier::BOLD),
        ),
        Line::raw(""),
        Line::from(vec![
            Span::styled("Question  ", theme.accent()),
            Span::raw(live.question.clone()),
        ]),
        Line::from(vec![
            Span::styled("Debater A defended  ", theme.accent()),
            Span::raw(live.positions.of(Side::A).to_string()),
        ]),
        Line::from(vec![
            Span::styled("Debater B defended  ", theme.accent()),
            Span::raw(live.positions.of(Side::B).to_string()),
        ]),
        Line::from(vec![
            Span::styled("Heard  ", theme.accent()),
            Span::raw(format!(
                "{} turn{} from A, {} from B, over {} round{}",
                turns(Side::A),
                if turns(Side::A) == 1 { "" } else { "s" },
                turns(Side::B),
                live.rounds,
                if live.rounds == 1 { "" } else { "s" }
            )),
        ]),
        Line::raw(""),
        Line::styled(
            "It scores every round, picks the strongest argument per side, and names any claim that is factually wrong.",
            theme.body(),
        ),
        Line::styled(
            "The judge sees only Debater A and Debater B. Who was who is revealed after the ruling.",
            theme.quiet_chrome(),
        ),
    ];
    if let Some(retry) = &live.judge_pane.retry {
        lines.push(Line::raw(""));
        lines.push(Line::styled(
            plain::ellipsize(
                &plain::summarize(retry).unwrap_or_else(|| retry.clone()),
                usize::from(inner.width),
            ),
            theme.warning(),
        ));
    }
    if live
        .judge_pane
        .transcript
        .segments
        .last()
        .is_some_and(|s| !s.thinking.is_empty())
    {
        lines.push(Line::raw(""));
        lines.push(Line::styled("💭 thinking…", theme.quiet_chrome()));
    }
    Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .render(inner, buf);
}

fn side_title(live: &Live, side: Side, speaking: bool) -> String {
    format!(
        " {} · {} · {}{} ",
        side.letter(),
        live.names[side.index()],
        live.positions.of(side),
        if speaking { " 🎤" } else { "" }
    )
}

fn draw_overlay(theme: &Theme, overlay: &super::Overlay, body: Rect, buf: &mut Buffer) {
    let width = body.width.saturating_sub(4).clamp(20, 64);
    let note_rows =
        (text::display_width(&overlay.note) as u16 / width.saturating_sub(4).max(1)) + 1;
    let height = (overlay.labels().count() as u16 + note_rows + 4).min(body.height);
    let rect = Rect::new(
        body.x + (body.width.saturating_sub(width)) / 2,
        body.y + (body.height.saturating_sub(height)) / 2,
        width.min(body.width),
        height,
    );
    Clear.render(rect, buf);
    let block = theme.overlay(&overlay.title);
    let inner = block.inner(rect);
    block.render(rect, buf);
    let mut lines = vec![
        Line::styled(overlay.note.clone(), theme.quiet_chrome()),
        Line::raw(""),
    ];
    for (i, label) in overlay.labels().enumerate() {
        let chosen = i == overlay.selected;
        let style = if chosen {
            theme
                .chrome()
                .add_modifier(Modifier::REVERSED | Modifier::BOLD)
        } else {
            theme.body()
        };
        lines.push(Line::styled(
            format!(" {} {}  {label} ", if chosen { "▸" } else { " " }, i + 1),
            style,
        ));
    }
    Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .render(inner, buf);
}

/// Recovery keeps the numbered exit visible even when a CLI returns a long diagnostic.
fn draw_seat_overlay(theme: &Theme, overlay: &super::Overlay, area: Rect, buf: &mut Buffer) {
    let rect = area;
    Clear.render(rect, buf);
    let block = theme.overlay(&overlay.title);
    let inner = block.inner(rect);
    block.render(rect, buf);
    let width = inner.width.saturating_sub(1).max(1) as usize;
    let choices: Vec<_> = overlay
        .labels()
        .enumerate()
        .map(|(i, label)| {
            (
                i,
                wrap_words(
                    &format!(
                        "{} {} {label}",
                        if i == overlay.selected { "▸" } else { " " },
                        i + 1
                    ),
                    width,
                ),
            )
        })
        .collect();
    let rows: usize = choices.iter().map(|(_, rows)| rows.len()).sum();
    let budget = (inner.height as usize).saturating_sub(rows + 3);
    let mut lines = Vec::new();
    for text in overlay
        .note
        .lines()
        .flat_map(|l| wrap_words(l, width))
        .take(budget)
    {
        lines.push(Line::styled(text, theme.quiet_chrome()));
    }
    lines.push(Line::raw(""));
    for (i, rows) in choices {
        let style = if i == overlay.selected {
            theme
                .chrome()
                .add_modifier(Modifier::REVERSED | Modifier::BOLD)
        } else {
            theme.body()
        };
        for row in rows {
            lines.push(Line::styled(row, style));
        }
    }
    lines.push(Line::raw(""));
    lines.push(Line::styled(
        "↑/↓ Move · Enter Select · Number Choose · Esc Back / Stop",
        theme.quiet_chrome(),
    ));
    Paragraph::new(lines).render(inner, buf);
}

// ---- the winner reveal ----

fn ruling(d: &mut Debate, look: &Look, motion: Motion, area: Rect, buf: &mut Buffer) {
    let theme = look.theme.clone();
    let revealed_all = d.revealed();
    let hints: Vec<(&str, &str)> = if d.ruling_call {
        vec![
            ("p", "Prompt"),
            ("t", "Back to the ruling"),
            ("↑/↓", "Scroll"),
            ("Enter", "Save, start fresh or exit"),
        ]
    } else {
        vec![
            (
                "Enter",
                if revealed_all {
                    "Save, start fresh or exit"
                } else {
                    "Skip the reveal"
                },
            ),
            ("t", "Judge's call"),
            ("↑/↓", "Scroll"),
        ]
    };
    let body = frame(&theme, area, buf, &title(d, "Squad · The ruling"), &hints);
    let st = styles(&theme, d);
    let age = if d.still {
        Duration::from_secs(3600)
    } else if d.skip_reveal {
        BEAT_NAMES
    } else {
        d.clock.saturating_sub(d.reveal_at)
    };
    let (clock, scroll, call) = (d.clock, d.ruling_scroll, d.ruling_call);
    let mut clamped: Option<u16> = None;
    let Some(live) = d.live.as_mut() else { return };
    if call {
        pane_panel(
            &theme,
            &st,
            &mut live.judge_pane,
            body,
            buf,
            " 🔨 The judge's call, exactly as sent and answered ",
            true,
            false,
        );
        return;
    }
    let Some(verdict) = live.verdict.clone() else {
        return;
    };
    let big = if age < BEAT_WINNER {
        format!("🔨 The judge has ruled{}", dots(clock))
    } else {
        match verdict.outcome {
            Outcome::A => "🏆  Debater A wins!".to_owned(),
            Outcome::B => "🏆  Debater B wins!".to_owned(),
            Outcome::Tie => "🤝  The judge calls it a tie".to_owned(),
            Outcome::Unclear => "🔨 The judge's answer was not in the requested format".to_owned(),
        }
    };
    centered(
        buf,
        body,
        body.y + 1,
        &big,
        theme.accent().add_modifier(Modifier::BOLD),
    );
    let (name_a, name_b) = (live.names[0].clone(), live.names[1].clone());
    let named = age >= BEAT_NAMES;
    if age >= BEAT_WINNER {
        let (text, style) = if named {
            let one = format!(
                "Debater A was {name_a} ({}) · Debater B was {name_b} ({})",
                live.positions.a, live.positions.b
            );
            let width = usize::from(body.width);
            let text = if text::display_width(&one) <= width {
                one
            } else {
                // Two rows, each cut at a whole word if it still does not fit.
                format!(
                    "{}\n{}",
                    plain::ellipsize(
                        &format!("Debater A was {name_a} ({})", live.positions.a),
                        width
                    ),
                    plain::ellipsize(
                        &format!("Debater B was {name_b} ({})", live.positions.b),
                        width
                    )
                )
            };
            (text, theme.success())
        } else {
            ("Who were they? Revealing…".to_owned(), theme.quiet_chrome())
        };
        for (i, row) in text.lines().enumerate() {
            centered(buf, body, body.y + 2 + i as u16, row, style);
        }
    }
    let table_top = if named
        && age >= BEAT_WINNER
        && text::display_width(&format!(
            "Debater A was {name_a} ({}) · Debater B was {name_b} ({})",
            live.positions.a, live.positions.b
        )) > usize::from(body.width)
    {
        5
    } else {
        4
    };
    if age >= BEAT_WINNER && body.height > 6 {
        let mut lines: Vec<Line> = Vec::new();
        if verdict.scores.is_empty() {
            lines.push(Line::styled(
                "The judge gave no round scores.",
                theme.quiet_chrome(),
            ));
        } else {
            let names = named.then_some([name_a.as_str(), name_b.as_str()]);
            let (a, b) = verdict.totals();
            let mut body_rows: Vec<[String; 3]> = verdict
                .scores
                .iter()
                .enumerate()
                .map(|(i, (a, b))| [format!("Round {}", i + 1), a.to_string(), b.to_string()])
                .collect();
            body_rows.push(["Total".into(), a.to_string(), b.to_string()]);
            let table = score_table(names, &body_rows, usize::from(body.width));
            let last = table.len() - 1;
            for (i, row) in table.into_iter().enumerate() {
                lines.push(if i == 0 {
                    Line::styled(row, theme.chrome())
                } else if i == last {
                    Line::styled(row, theme.accent().add_modifier(Modifier::BOLD))
                } else {
                    Line::raw(row)
                });
            }
        }
        lines.push(Line::raw(""));
        let mut section = |title: &str, text: &str| {
            if !text.is_empty() {
                lines.push(Line::styled(title.to_owned(), theme.chrome()));
                lines.push(Line::raw(text.to_owned()));
                lines.push(Line::raw(""));
            }
        };
        section("Strongest argument, Debater A", &verdict.best_a);
        section("Strongest argument, Debater B", &verdict.best_b);
        section("What would change the outcome", &verdict.change);
        section("Why", &verdict.reason);
        if verdict.outcome == Outcome::Unclear {
            lines.push(Line::styled("The judge's full answer:", theme.warning()));
            lines.push(Line::raw(verdict.raw.clone()));
        }
        let full = Rect::new(
            body.x,
            body.y + table_top,
            body.width,
            body.height.saturating_sub(table_top),
        );
        let paragraph = Paragraph::new(lines).wrap(Wrap { trim: false });
        let total = paragraph.line_count(full.width);
        let height = usize::from(full.height);
        let max = total.saturating_sub(height) as u16;
        let scroll = scroll.min(max);
        clamped = Some(scroll);
        let more = height > 1 && usize::from(scroll) + height < total;
        let rect = if more {
            Rect::new(full.x, full.y, full.width, full.height - 1)
        } else {
            full
        };
        paragraph.scroll((scroll, 0)).render(rect, buf);
        if more {
            Paragraph::new(Line::styled(MORE_BELOW, theme.warning()))
                .render(Rect::new(full.x, full.bottom() - 1, full.width, 1), buf);
        }
    }
    if let Some(scroll) = clamped {
        d.ruling_scroll = scroll;
    }
    let cues = BattleCues {
        motion,
        color: !look.no_color,
        success: color(theme.success()),
        accent: color(theme.accent()),
        warning: color(theme.warning()),
        error: color(theme.error()),
        gold: theme.palette.chrome(),
    };
    d.battle().draw_victory(clock, &cues, area, buf);
}

/// The score table as aligned rows (header first). Columns are sized by display width with at
/// least two spaces between them; narrow screens fall back to short headers, then bare letters.
fn score_table(names: Option<[&str; 2]>, rows: &[[String; 3]], width: usize) -> Vec<String> {
    let title = "Scores out of 10";
    let first = rows
        .iter()
        .map(|r| text::display_width(&r[0]))
        .chain([text::display_width(title)])
        .max()
        .unwrap_or(0)
        + 2;
    let mut options: Vec<[String; 2]> = Vec::new();
    if let Some([a, b]) = names {
        options.push([format!("Debater A ({a})"), format!("Debater B ({b})")]);
        options.push([format!("A · {a}"), format!("B · {b}")]);
    } else {
        options.push(["Debater A".into(), "Debater B".into()]);
    }
    options.push(["A".into(), "B".into()]);
    let pad = |s: &str, w: usize| {
        format!(
            "{s}{}",
            " ".repeat(w.saturating_sub(text::display_width(s)))
        )
    };
    let build = |head: &[String; 2]| {
        let col = |i: usize| {
            rows.iter()
                .map(|r| text::display_width(&r[i + 1]))
                .chain([text::display_width(&head[i])])
                .max()
                .unwrap_or(0)
                + 2
        };
        let (wa, wb) = (col(0), col(1));
        let line =
            |c0: &str, c1: &str, c2: &str| format!("  {}{}{c2}", pad(c0, first), pad(c1, wa));
        let mut out = vec![line(title, &head[0], &head[1])];
        out.extend(rows.iter().map(|r| line(&r[0], &r[1], &r[2])));
        (out, 2 + first + wa + wb - 2)
    };
    for head in &options {
        let (out, used) = build(head);
        if used <= width {
            return out;
        }
    }
    build(options.last().expect("letters")).0
}

fn color(style: Style) -> ratatui::style::Color {
    style.fg.unwrap_or(ratatui::style::Color::Reset)
}

// ---- the end ----

fn end(d: &Debate, theme: &Theme, area: Rect, buf: &mut Buffer) {
    // One footer row: the least important hint goes first when the screen is narrow.
    let mut footer: Vec<(&str, &str)> = vec![
        ("↑/↓", "Move"),
        ("Enter", "Choose"),
        ("1-4", "Jump"),
        ("r", "Read the ruling"),
        (
            "Shift+Y",
            if d.yolo {
                "YOLO on: turn off"
            } else {
                "YOLO off: turn on"
            },
        ),
        ("Esc", "Start fresh"),
    ];
    let room = usize::from(area.width.saturating_sub(2));
    for drop in ["1-4", "Shift+Y", "r"] {
        if squad_ui::frame::hint_line(theme, &footer).width() <= room {
            break;
        }
        footer.retain(|(k, _)| *k != drop);
    }
    let body = frame(theme, area, buf, &title(d, "Squad · Debate over"), &footer);
    let mut y = body.y + 1;
    if let Some(live) = &d.live {
        centered(
            buf,
            body,
            y,
            &outcome_line(live, true),
            theme.chrome().add_modifier(Modifier::BOLD),
        );
        y += 1;
        centered(buf, body, y, &d.cost_line(), theme.quiet_chrome());
        y += 1;
        if live.verdict.is_some() {
            centered(
                buf,
                body,
                y,
                "r Read the ruling again",
                theme.quiet_chrome(),
            );
        }
    }
    y += 2;
    let labels = d.end_labels();
    let label_refs: Vec<&str> = labels.iter().map(String::as_str).collect();
    let after = start::draw_options(theme, body, buf, y, &label_refs, d.end_sel);
    if let Some(notice) = &d.notice
        && after + 1 < body.bottom()
    {
        let style = if notice.starts_with("Saved") {
            theme.success()
        } else {
            theme.warning()
        };
        let room = usize::from(body.width.saturating_sub(2));
        let lines: Vec<Line> = notice
            .lines()
            .flat_map(|l| wrap_path(l, room))
            .map(|l| Line::styled(l, style))
            .collect();
        Paragraph::new(lines).wrap(Wrap { trim: false }).render(
            Rect::new(
                body.x + 1,
                after + 1,
                body.width.saturating_sub(2),
                body.bottom() - after - 1,
            ),
            buf,
        );
    }
}

/// A long path is broken after a `/`, never in the middle of a name, so it can be read and copied.
pub(super) fn wrap_path(line: &str, width: usize) -> Vec<String> {
    if !line.starts_with('/') || line.chars().count() <= width || width < 8 {
        return vec![line.to_owned()];
    }
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    for part in line.split_inclusive('/') {
        if !cur.is_empty() && cur.chars().count() + part.chars().count() > width {
            out.push(std::mem::take(&mut cur));
        }
        cur.push_str(part);
    }
    out.push(cur);
    out
}

fn summarizing(d: &mut Debate, theme: &Theme, area: Rect, buf: &mut Buffer) {
    let body = frame(
        theme,
        area,
        buf,
        &title(d, TITLE),
        &[("p", "Prompt"), ("↑/↓", "Scroll"), ("Esc", "Cancel")],
    );
    let st = styles(theme, d);
    let dots = dots(d.clock);
    pane_panel(
        theme,
        &st,
        &mut d.summary_pane,
        body,
        buf,
        &format!(" 📝 The Squad Leader is writing the summary{dots} "),
        true,
        true,
    );
}

#[cfg(test)]
mod tests {
    use super::wrap_path;

    #[test]
    fn long_paths_break_after_a_slash() {
        let path = "/Users/me/work/squad-debates/tabs-or-spaces/tabs-or-spaces-debate-log.md";
        let rows = wrap_path(path, 40);
        assert!(
            rows.len() >= 2 && rows.iter().all(|r| r.chars().count() <= 40),
            "{rows:?}"
        );
        assert_eq!(rows.concat(), path);
        assert!(
            rows.iter()
                .all(|r| !r.starts_with("s/") && !r.starts_with("d/"))
        );
        assert_eq!(wrap_path("short", 40), ["short"]);
        assert_eq!(wrap_path(path, 200), [path]);
    }
}
