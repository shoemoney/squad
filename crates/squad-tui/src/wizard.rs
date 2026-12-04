//! First-run views, drawn in the room's own language: the overlay frame the help and
//! preflight panels use, quiet labels, one accent for keys, and colour only where it means
//! something. Pure drawing; key input is represented only by its length.
use crate::{
    fx::{Background, ColorTier, Role, TerminalCaps, ThemeMode},
    theme::Theme,
};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Paragraph, Widget, Wrap},
};
use squad_core::ping::{FREE_NOTICE, FailureKind, PingReport, PingResult};
use squad_protocol::human_money::{Rounding as MoneyRounding, usd as human_usd};
use squad_protocol::roster::PickerCandidate;
use std::cell::{Cell, RefCell};
use unicode_width::UnicodeWidthStr;

pub const KEY_URL: &str = "https://openrouter.ai/keys";
pub const KEY_INTRO: &str = "Squad compares model answers, has models review them, and saves the result.\nYour first contest with free models: $0.00. An OpenRouter key is required.\nWithout a key: read help and quit setup; no offline demo is included.\nCreating a key is free.";
/// The most members one room can hold.
pub const MAX_MEMBERS: usize = 12;
pub const DEFAULT_ROSTER_SIZE: usize = squad_protocol::config::DEFAULT_MODELS.len();

/// A sample reply estimate for the stated token workload, not an actual-reply cap.
fn reply_price_hint(price: f64) -> String {
    format!("about {}", human_usd(price, MoneyRounding::Nearest))
}

/// The theme every first-run screen draws with, resolved like the room's: the environment
/// first, then the terminal's own background answer when it has given one.
pub fn setup_theme(background: Option<Background>) -> Theme {
    match TerminalCaps::detect(false) {
        Ok(mut caps) => {
            caps.apply_background(background);
            caps.theme_name
                .as_deref()
                .and_then(|name| {
                    Theme::named(caps.color, name, &crate::theme::data::config_dir()).ok()
                })
                .unwrap_or_else(|| Theme::with_mode(caps.color, caps.theme))
        }
        Err(_) => Theme::with_mode(ColorTier::NoColor, ThemeMode::Mono),
    }
}

fn plain_theme() -> Theme {
    Theme::with_mode(ColorTier::NoColor, ThemeMode::Mono)
}

/// One line of keys: each key in the accent, what it does beside it, dots between.
pub fn hint_line(theme: &Theme, pairs: &[(&str, &str)]) -> Line<'static> {
    let mut spans = Vec::new();
    for (i, (key, label)) in pairs.iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled(" · ", theme.quiet_chrome()));
        }
        spans.push(Span::styled((*key).to_owned(), theme.chrome()));
        spans.push(Span::raw(format!(" {label}")));
    }
    Line::from(spans)
}

/// Wrap labelled controls without hiding a choice, its default or the exit.
fn hint_lines(theme: &Theme, pairs: &[(&str, &str)], width: usize) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    let mut row = Vec::new();
    for &pair in pairs {
        row.push(pair);
        if row.len() > 1 && hint_line(theme, &row).width() > width {
            row.pop();
            lines.push(hint_line(theme, &row));
            row.clear();
            row.push(pair);
        }
    }
    if !row.is_empty() {
        lines.push(hint_line(theme, &row));
    }
    lines
}

/// Body geometry shared by drawing and paid-disclosure measurement.
pub(crate) fn frame_body(theme: &Theme, area: Rect, footer: &[(&str, &str)]) -> Rect {
    let inner = if area.width >= 30 && area.height >= 10 {
        theme.overlay("").inner(area)
    } else {
        area
    };
    let rows = (hint_lines(theme, footer, usize::from(inner.width)).len() as u16)
        .min(inner.height.saturating_sub(1));
    let gap = u16::from(inner.height > rows + 8);
    Rect::new(
        inner.x,
        inner.y,
        inner.width,
        inner.height.saturating_sub(rows + gap),
    )
}

/// Paint the shared frame and controls, returning the measured body rectangle.
pub fn frame(
    theme: &Theme,
    area: Rect,
    buf: &mut Buffer,
    title: &str,
    footer: &[(&str, &str)],
) -> Rect {
    let roomy = area.width >= 30 && area.height >= 10;
    let inner = if roomy {
        let block = theme.overlay(title);
        let inner = block.inner(area);
        block.render(area, buf);
        inner
    } else {
        area
    };
    let lines = hint_lines(theme, footer, usize::from(inner.width));
    let rows = (lines.len() as u16).min(inner.height.saturating_sub(1));
    let top = inner.bottom() - rows;
    for (i, line) in lines.into_iter().take(usize::from(rows)).enumerate() {
        Paragraph::new(line).render(Rect::new(inner.x, top + i as u16, inner.width, 1), buf);
    }
    frame_body(theme, area, footer)
}

pub fn free_badge(theme: &Theme, free: bool) -> Span<'static> {
    if free {
        Span::styled("FREE", theme.role_style("free"))
    } else {
        Span::styled("PAID", theme.role_style("paid"))
    }
}

/// How a key-screen message reads: neutral, in progress, or something that went wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Working,
    Problem,
}

pub fn render_key(area: Rect, buffer: &mut Buffer, length: usize, status: &str) {
    render_key_themed(&plain_theme(), area, buffer, length, status, Tone::Plain);
}

pub fn render_key_themed(
    theme: &Theme,
    area: Rect,
    buffer: &mut Buffer,
    length: usize,
    status: &str,
    tone: Tone,
) {
    render_key_at(
        theme,
        area,
        buffer,
        length,
        status,
        tone,
        "~/.config/squad/.env",
    );
}

pub fn render_key_at(
    theme: &Theme,
    area: Rect,
    buffer: &mut Buffer,
    length: usize,
    status: &str,
    tone: Tone,
    path: &str,
) {
    render_key_at_destination(theme, area, buffer, length, status, tone, Some(path));
}

/// None explicitly means an in-memory credential with no settings-file write.
pub fn render_key_at_destination(
    theme: &Theme,
    area: Rect,
    buffer: &mut Buffer,
    length: usize,
    status: &str,
    tone: Tone,
    path: Option<&str>,
) {
    let checking = matches!(tone, Tone::Working);
    let entry_keys = &[
        ("Alt+o", "Open key page"),
        ("Enter", "Check key"),
        ("Esc", "Quit setup options"),
        ("F1", "Help"),
    ];
    let checking_keys = &[
        ("Esc", "Back to key entry"),
        ("Ctrl+C", "Cancel check"),
        ("F1", "Help"),
    ];
    let body = frame(
        theme,
        area,
        buffer,
        "Squad setup · 1 of 3 · Your OpenRouter key",
        if checking { checking_keys } else { entry_keys },
    );
    let link = match theme.palette.role(Role::Link) {
        Color::Reset => Style::default().add_modifier(Modifier::UNDERLINED),
        colour => Style::default()
            .fg(colour)
            .add_modifier(Modifier::UNDERLINED),
    };
    let mut lines: Vec<Line<'static>> = KEY_INTRO
        .lines()
        .map(|line| Line::raw(line.to_owned()))
        .collect();
    lines.push(Line::raw(""));
    lines.push(Line::from(vec![
        Span::styled("Get one here: ", theme.quiet_chrome()),
        Span::styled(KEY_URL, link),
    ]));
    let paragraph = Paragraph::new(lines).wrap(Wrap { trim: false });
    let head = paragraph
        .line_count(body.width)
        .min(usize::from(body.height)) as u16;
    paragraph.render(body, buffer);
    // The key field: its own small panel, bullets only, a bar where typing continues.
    let field = Rect::new(
        body.x,
        body.y + head + 1,
        body.width.min(60),
        3.min(body.height.saturating_sub(head + 1)),
    );
    let shown = length.min(usize::from(field.width.saturating_sub(5)));
    let bullets = "•".repeat(shown) + if length > shown { "…" } else { "" };
    Paragraph::new(Line::from(vec![
        Span::raw(bullets),
        Span::styled("▏", theme.chrome()),
    ]))
    .block(theme.panel_focused("Key: paste it here"))
    .render(field, buffer);
    let action_y = field.bottom();
    if action_y < body.bottom() {
        Paragraph::new(format!(
            "{:<width$}",
            if checking {
                "> Wait (recommended)"
            } else if body.width < 38 {
                "> [Enter] Check key (recommended)"
            } else {
                "> [Enter] Check this key (recommended)"
            },
            width = body.width as usize
        ))
        .style(theme.selected())
        .render(Rect::new(body.x, action_y, body.width, 1), buffer);
    }
    let mut y = field.bottom() + 1;
    let (symbol, style) = match tone {
        Tone::Problem => ("✗ ", theme.error()),
        Tone::Working => ("… ", theme.accent()),
        Tone::Plain => ("", Style::default()),
    };
    if !status.is_empty() && y < body.bottom() {
        let height = body.bottom() - y;
        let line = Line::from(vec![
            Span::styled(symbol, style),
            Span::styled(status.to_owned(), style),
        ]);
        let used = Paragraph::new(line.clone())
            .wrap(Wrap { trim: false })
            .line_count(body.width)
            .min(usize::from(height)) as u16;
        Paragraph::new(line)
            .wrap(Wrap { trim: false })
            .render(Rect::new(body.x, y, body.width, used), buffer);
        y += used + 1;
    }
    if y < body.bottom() {
        Paragraph::new(path.map_or_else(||"Session only: the key stays in memory and is not saved. Only nonsecret model IDs are retained. Supply the key again after exit.".into(),|path|format!(
            "Saved only when you finish setup or choose Save my key and try again later:\n{}",
            crate::startup::wrap_path(path, usize::from(body.width))
        )))
        .style(theme.quiet_chrome())
        .wrap(Wrap { trim: false })
        .render(Rect::new(body.x, y, body.width, body.bottom() - y), buffer);
    }
}

/// Paid checks are an explicit choice, with a price bound supplied by the caller.
pub fn render_scan_consent(theme: &Theme, area: Rect, buffer: &mut Buffer, estimate: &str) {
    render_scan_consent_with_default(theme, area, buffer, estimate, false);
}

pub fn render_scan_consent_with_default(
    theme: &Theme,
    area: Rect,
    buffer: &mut Buffer,
    estimate: &str,
    include_paid: bool,
) {
    let body = frame(
        theme,
        area,
        buffer,
        "Squad setup · 2 of 3 · Scan models before choosing",
        &[
            (
                if include_paid { "f" } else { "Enter/f" },
                "Check free models",
            ),
            (
                if include_paid { "Enter/a" } else { "a" },
                "Include paid models",
            ),
            ("Esc", "Back to key entry"),
            ("q", "Back"),
            ("?", "Help"),
        ],
    );
    Paragraph::new(vec![
        ratatui::text::Line::from(
            "Squad asks each model for a short reply, so you only choose ones that work.",
        ),
        ratatui::text::Line::from(""),
        ratatui::text::Line::styled(
            format!(
                "{:<width$}",
                if include_paid {
                    "  Free scan: $0.00 (f Check free models) (no charge)"
                } else {
                    "> Enter/f Free scan: $0.00 (recommended)"
                },
                width = body.width as usize
            ),
            if include_paid {
                theme.chrome()
            } else {
                theme.selected()
            },
        ),
        ratatui::text::Line::from(""),
        ratatui::text::Line::from(vec![
            ratatui::text::Span::styled(
                if include_paid { "> Enter/a  " } else { "a  " },
                if include_paid {
                    theme.selected()
                } else {
                    theme.chrome()
                },
            ),
            ratatui::text::Span::raw(if include_paid {
                "Include paid models (recommended) "
            } else {
                "Optional paid scan "
            }),
            ratatui::text::Span::styled("(billed)", theme.quiet_chrome()),
        ]),
        ratatui::text::Line::styled(estimate.replace("Daily budget", "Session limit").replace("daily budget", "session limit"), theme.quiet_chrome()),
        ratatui::text::Line::from("Applies to this session only; resets each local calendar day. New sessions have separate ledgers."),
        ratatui::text::Line::from(
            "Change session limit: quit, then run SQUAD_DAILY_MAX_USD=5 squad.",
        ),
        ratatui::text::Line::from(""),
        ratatui::text::Line::styled(
            if include_paid {
                "This saved room uses paid models. Enter includes them; f switches to free-only."
            } else {
                "No paid model is called unless you choose a."
            },
            theme.quiet_chrome(),
        ),
    ])
    .wrap(Wrap { trim: false })
    .render(body, buffer);
}

/// Price bands for a normal 500-input + 500-output-token reply, including fees.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PaidPriceClass {
    Cheap,
    #[default]
    Mid,
    Premium,
}
impl PaidPriceClass {
    pub fn label(self) -> &'static str {
        match self {
            Self::Cheap => "Cheap",
            Self::Mid => "Mid-price",
            Self::Premium => "Premium",
        }
    }
}
impl Picker {
    pub fn paid_scanned(&self) -> bool {
        !self.free_only
            && self
                .results
                .iter()
                .any(|result| !result.free && result.ok && result.price_known)
    }
    fn cached_paid_preset_evidence(&self) -> (String, bool) {
        let mut checked_models = std::collections::BTreeMap::<&str, u64>::new();
        for result in self.results.iter().filter(|result| {
            !result.free
                && result.ok
                && result.price_known
                && self.proven.contains(&result.model)
                && result.contest_readiness() != squad_core::ping::readiness::Readiness::NotReady
                && self
                    .reply_prices
                    .get(&result.nick)
                    .is_some_and(|price| price.is_finite() && *price > 0.)
        }) {
            if let Some(age) = result.cached_age_seconds {
                checked_models
                    .entry(result.model.as_str())
                    .and_modify(|previous| *previous = (*previous).max(age))
                    .or_insert(age);
            }
        }
        if checked_models.is_empty() {
            return (String::new(), true);
        }
        let dates = checked_models
            .keys()
            .filter_map(|model| {
                self.proof_checked_dates.get(*model).filter(|date| {
                    date.len() == 10
                        && format!("{date}T00:00:00Z")
                            .parse::<squad_protocol::DateTime>()
                            .is_ok()
                })
            })
            .collect::<Vec<_>>();
        let (proof, dated) = if dates.len() == checked_models.len()
            && let Some((oldest, newest)) = dates.iter().min().zip(dates.iter().max())
        {
            (format!("Earlier proof checked {oldest}–{newest}."), true)
        } else {
            (
                "Earlier working checks; full proof date unavailable.".into(),
                false,
            )
        };
        let Some((newest, oldest)) = checked_models
            .values()
            .min()
            .zip(checked_models.values().max())
        else {
            return (String::new(), true);
        };
        (
            format!(
                "{proof} Earlier cached checks: {} models, {newest}–{oldest}s ago; not repeated this scan. ",
                checked_models.len()
            ),
            dated,
        )
    }
    /// Presets never elevate a ping into proof or silently spill into another tier.
    pub fn apply_paid_price_class(&mut self, class: PaidPriceClass) {
        self.free_selection_ack = false;
        self.paid_price_class = Some(class);
        self.paid_price_range = None;
        let mut eligible = self
            .results
            .iter()
            .enumerate()
            .filter(|(_, result)| {
                !result.free
                    && result.ok
                    && result.price_known
                    && self.proven.contains(&result.model)
                    && result.contest_readiness()
                        != squad_core::ping::readiness::Readiness::NotReady
                    && self
                        .reply_prices
                        .get(&result.nick)
                        .is_some_and(|price| price.is_finite() && *price > 0.)
            })
            .collect::<Vec<_>>();
        eligible.sort_by(|(_, left), (_, right)| {
            self.reply_prices[&left.nick].total_cmp(&self.reply_prices[&right.nick])
        });
        let mut distinct = std::collections::BTreeSet::new();
        let eligible = eligible
            .into_iter()
            .filter(|(_, result)| distinct.insert(&result.model))
            .collect::<Vec<_>>();
        let start = match class {
            PaidPriceClass::Cheap => 0,
            PaidPriceClass::Mid => eligible.len().saturating_sub(3) / 2,
            PaidPriceClass::Premium => eligible.len().saturating_sub(3),
        };
        let selected = eligible
            .iter()
            .skip(start)
            .take(3)
            .map(|(index, _)| *index)
            .collect::<Vec<_>>();
        let (earlier_evidence, dated_cached_proof) = self.cached_paid_preset_evidence();
        let qualification = if dated_cached_proof {
            "proven working"
        } else {
            "working"
        };
        self.checked.fill(false);
        if selected.len() < 3 {
            let reason = format!(
                "{earlier_evidence}{} preset has {} {qualification} models; three are needed. 1 Cheap · 2 Mid-price · 3 Premium · f Free · e Expert · r Rescan · Esc Back. No other class was substituted.",
                class.label(),
                selected.len()
            );
            self.message = reason.clone();
            self.no_selection_reason = Some(reason);
            return;
        }
        self.paid_price_range = Some((
            self.reply_prices[&self.results[selected[0]].nick],
            self.reply_prices[&self.results[*selected.last().unwrap_or(&selected[0])].nick],
        ));
        self.selected = selected[0];
        for index in selected {
            self.checked[index] = true;
        }
        let qualification = if dated_cached_proof {
            "proven models"
        } else {
            "working models"
        };
        self.message = format!(
            "{earlier_evidence}{}: three distinct {qualification} selected by relative price rank. Presets overlap when the pool is small. 1 Cheapest three · 2 Middle three · 3 Highest three · f Free; Space customises.",
            class.label()
        );
        self.no_selection_reason = None;
    }
}

pub struct Picker {
    pub expert: bool,
    pub low_ready_ack: bool,
    pub proven: std::collections::BTreeSet<String>,
    /// Actual checked dates from complete catalog proof; never inferred from ping age.
    pub proof_checked_dates: std::collections::BTreeMap<String, String>,
    pub candidates: Vec<PickerCandidate>,
    pub results: Vec<PingResult>,
    pub judge: Option<PingResult>,
    pub preferred_judge: Option<String>,
    pub checked: Vec<bool>,
    pub selected: usize,
    pub recovery_recommended: usize,
    pub message: String,
    pub no_selection_reason: Option<String>,
    free_selection_ack: bool,
    pub free_only: bool,
    pub paid_price_class: Option<PaidPriceClass>,
    pub paid_price_range: Option<(f64, f64)>,
    pub reply_prices: std::collections::BTreeMap<String, f64>,
    top: Cell<usize>,
    // Rendering receives the judge's original evidence from the CLI. Retain that
    // same visible notice for F1 without changing the upstream technical record.
    technical_judge_notice: RefCell<Option<String>>,
}
/// Explain saved check results without exposing the check's wire format in setup.
/// Keep the original reason in help so cached evidence remains inspectable.
fn setup_check_summary(text: &str) -> String {
    text.replace(
        "Strict ballot JSON and labels passed",
        "Passed a short ranking check; returned a usable vote for each entry",
    )
    .replace(
        "full catalog proof incomplete (contest-chain evidence only)",
        "Passed the recorded plan contest; the full model check has not finished",
    )
}

fn help_explanation(result: &PingResult) -> String {
    let mut answer = result.explanation();
    if let Some(age) = result.cached_age_seconds {
        answer = format!("Earlier cached check {age}s ago. {answer}");
    }
    if result.ok
        && let Some(check) = &result.readiness
    {
        answer.push_str(&format!(
            " · {}: {}\nTechnical check evidence: {}: {} · check version {} · checked at {}",
            check.status.label(),
            setup_check_summary(&crate::markdown::sanitize(&check.reason)),
            check.status.label(),
            crate::markdown::sanitize(&check.reason),
            crate::markdown::sanitize(&check.catalog_version),
            check.checked_at,
        ));
    }
    if result.ok && !result.price_known {
        answer.push_str(" · Price is unconfirmed. This model cannot be selected yet; r rescans, or choose a model with a confirmed price.");
    }
    answer
}

impl Picker {
    pub fn help(&self) -> crate::widgets::help::HelpState {
        let mut help =
            crate::widgets::help::HelpState::read_only(crate::help::HelpContext::ModelPicker);
        let mut lines = vec![format!(
            "Choose models: {} ready; {} selected.",
            self.ready_count(),
            self.count()
        )];
        lines.push("Ready means a short ranking check passed. Proven means the full recorded model check passed. A recorded plan contest alone does not complete that check. These checks cannot guarantee future answers or availability. Technical check evidence appears below.".into());
        if let Some(notice) = self.technical_judge_notice.borrow().as_ref() {
            lines.push(format!("Technical judge evidence: {notice}"));
        }
        if self.paid_scanned() {
            let (earlier_evidence, dated_cached_proof) = self.cached_paid_preset_evidence();
            if !earlier_evidence.is_empty() {
                lines.push(earlier_evidence);
            }
            let qualification = if dated_cached_proof {
                "fully proven working"
            } else {
                "working"
            };
            lines.push(format!("Relative paid presets among {qualification} models: 1 Cheap selects the cheapest three, 2 Mid-price (recommended) the centered three, 3 Premium the highest-priced three. Presets overlap when the pool is small. Prices include fees for a 500+500-token reply. f Free; Space customises."));
        }
        if self.nothing_works() {
            let action = [
                "retry the scan",
                "change the key",
                "use free models ($0.00)",
                "go back",
            ][self.selected.min(3)];
            lines.push(format!("Enter will {action} (preselected). r retries; k changes the key; f scans free models; b goes back. ↑/↓ choose. Nothing is saved."));
        } else if self.low_ready() {
            let default = [
                "use the ready models",
                "include shaky models",
                "return to the key",
            ][self.low_ready_default()];
            lines.push(format!("Too few ready models. Enter will {default} (preselected). u uses ready models when any exist; s includes shaky models; a returns to the key; e opens the expert picker. Esc or q returns to the key during setup, or to the saved session when editing models."));
        } else if let Some(result) = self.results.get(self.selected) {
            lines.push(format!(
                "Highlighted member {}: {}",
                result.nick,
                help_explanation(result)
            ));
            if let Some(candidate) = self.candidates.get(self.selected) {
                lines.push(format!(
                    "OpenRouter ID: {}",
                    crate::markdown::sanitize(&candidate.id)
                ));
                if let Some(note) = &candidate.note {
                    lines.push(crate::markdown::sanitize(note));
                }
                if !candidate.free {
                    lines.push(self.reply_prices.get(&candidate.nick).map_or_else(
                        || "Selected member reply price is unavailable.".into(),
                        |price| {
                            format!(
                                "Selected member: {} per reply; 500 input + 500 output tokens.",
                                reply_price_hint(*price)
                            )
                        },
                    ));
                }
            }
        }
        if self.nothing_works() || self.low_ready() {
            lines.extend(
                self.results
                    .iter()
                    .map(|result| format!("{}: {}", result.nick, help_explanation(result))),
            );
        }
        if let Some((low, high)) = self.paid_price_range {
            lines.push(format!(
                "Sample reply range {}–{}; presets may overlap. Fees included.",
                human_usd(low, MoneyRounding::Nearest),
                human_usd(high, MoneyRounding::Nearest)
            ));
        }
        lines.extend(self.paid_reply_total());
        if !self.message.is_empty() {
            lines.push(crate::markdown::sanitize(&self.message));
        }
        help.notice = Some(lines.join("\n"));
        help
    }

    pub fn new(mut candidates: Vec<PickerCandidate>, report: PingReport, free_only: bool) -> Self {
        candidates.retain(|c| !c.hidden);
        candidates.sort_by_key(|c| c.order);
        let mut pairs: Vec<(PickerCandidate, PingResult)> = candidates
            .into_iter()
            .map(|mut c| {
                let mut r = report
                    .models
                    .iter()
                    .find(|r| r.nick == c.nick)
                    .cloned()
                    .unwrap_or(PingResult {
                        nick: c.nick.clone(),
                        model: c.id.clone(),
                        free: false,
                        price_known: false,
                        ok: false,
                        detail: "provider error; retry scan".into(),
                        response: None,
                        latency_ms: 0,
                        cached_age_seconds: None,
                        readiness: None,
                    });
                // An unresolved seat has no authoritative price. Keep the catalog
                // eligibility hint, but never make it selectable from that hint.
                if r.price_known {
                    c.free = r.free;
                }
                if !r.price_known && r.ok {
                    r.detail = "Price is unconfirmed; retry scan.".into();
                }
                (c, r)
            })
            .collect();
        // Free models first, paid below; each group keeps the catalog's own order.
        pairs.sort_by_key(|(c, r)| (readiness_order(r), !c.free, c.order));
        let (candidates, results): (Vec<_>, Vec<_>) = pairs.into_iter().unzip();
        let mut remaining = DEFAULT_ROSTER_SIZE;
        let checked = results
            .iter()
            .map(|r| {
                let choose = remaining > 0
                    && r.price_known
                    && r.ok
                    && (!free_only || r.free)
                    && (r.free
                        || r.contest_readiness() == squad_core::ping::readiness::Readiness::Ready)
                    && readiness_order(r) == 0;
                if choose {
                    remaining -= 1;
                }
                choose
            })
            .collect();
        let selected = results
            .iter()
            .position(|r| Self::selectable(r) && r.price_known && (!free_only || r.free))
            .unwrap_or(0);
        Self {
            expert: false,
            low_ready_ack: false,
            proven: Default::default(),
            proof_checked_dates: Default::default(),
            judge: report.models.iter().find(|r| r.nick == "judge").cloned(),
            preferred_judge: None,
            candidates,
            results,
            checked,
            selected,
            recovery_recommended: 0,
            message: String::new(),
            no_selection_reason: None,
            free_selection_ack: false,
            free_only,
            reply_prices: Default::default(),
            paid_price_class: None,
            paid_price_range: None,
            top: Cell::new(0),
            technical_judge_notice: RefCell::new(None),
        }
    }
    /// Catalog evidence cannot override the latest scan's availability or prices.
    pub fn currently_proven(&self, result: &PingResult) -> bool {
        result.ok
            && result.price_known
            && result.cached_age_seconds.is_none()
            && self.proven.contains(&result.model)
            && result.contest_readiness() != squad_core::ping::readiness::Readiness::NotReady
    }
    pub fn apply_proven(&mut self, proven: std::collections::BTreeSet<String>) {
        self.free_selection_ack = false;
        self.message.clear();
        self.proven = proven
            .into_iter()
            .filter(|id| self.candidates.iter().any(|c| &c.id == id))
            .collect();
        let mut pairs: Vec<_> = self
            .candidates
            .drain(..)
            .zip(self.results.drain(..))
            .collect();
        pairs.sort_by_key(|(c, r)| {
            let priority = if !r.ok || !r.price_known {
                3
            } else if r.contest_readiness() == squad_core::ping::readiness::Readiness::NotReady {
                2
            } else if self.proven.contains(&r.model) {
                0
            } else {
                readiness_order(r)
            };
            (priority, !c.free, c.order)
        });
        (self.candidates, self.results) = pairs.into_iter().unzip();
        let mut remaining = DEFAULT_ROSTER_SIZE;
        if self.free_only {
            let eligible = self
                .results
                .iter()
                .filter(|r| {
                    r.ok && r.price_known
                        && r.free
                        && self.proven.contains(&r.model)
                        && r.contest_readiness() != squad_core::ping::readiness::Readiness::NotReady
                })
                .map(|r| &r.model)
                .collect::<std::collections::BTreeSet<_>>()
                .len();
            if eligible >= 4 {
                remaining = remaining.min(eligible - 1);
            }
        }
        let mut selected_models = std::collections::BTreeSet::new();
        self.checked = self
            .results
            .iter()
            .map(|r| {
                let choose = remaining > 0
                    && r.ok
                    && r.price_known
                    && (!self.free_only || r.free)
                    && (!self.free_only || self.proven.contains(&r.model))
                    && r.contest_readiness() != squad_core::ping::readiness::Readiness::NotReady
                    && (self.proven.contains(&r.model)
                        || r.contest_readiness() == squad_core::ping::readiness::Readiness::Ready
                        || (r.readiness.is_none() && r.free))
                    && (!self.free_only || selected_models.insert(r.model.clone()));
                if choose {
                    remaining -= 1;
                }
                choose
            })
            .collect();
        self.selected = self
            .results
            .iter()
            .position(|r| self.tickable(r))
            .unwrap_or(0);
        // An automatic three-model preset must not erase a valid smaller
        // selection: chat can use one healthy proven model.
        let priced_paid = self
            .results
            .iter()
            .filter(|result| {
                !result.free
                    && result.ok
                    && result.price_known
                    && self.proven.contains(&result.model)
                    && result.contest_readiness()
                        != squad_core::ping::readiness::Readiness::NotReady
                    && self
                        .reply_prices
                        .get(&result.nick)
                        .is_some_and(|price| price.is_finite() && *price > 0.)
            })
            .map(|result| &result.model)
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        // A partial chat roster may survive only when every provisional
        // default already has proof. Ready-but-unproven rows cannot become a
        // substitute when a strict three-member paid preset is unavailable.
        let unproven_defaults = self
            .results
            .iter()
            .zip(&self.checked)
            .any(|(result, checked)| *checked && !self.proven.contains(&result.model));
        if self.paid_scanned() && (priced_paid >= 3 || unproven_defaults) {
            self.apply_paid_price_class(PaidPriceClass::Mid);
        }
    }
    pub fn ready_count(&self) -> usize {
        self.results
            .iter()
            .filter(|r| {
                r.ok && r.price_known
                    && (!self.free_only || r.free)
                    && r.contest_readiness() != squad_core::ping::readiness::Readiness::NotReady
                    && (readiness_order(r) == 0 || self.proven.contains(&r.model))
            })
            .count()
    }
    pub fn low_ready_default(&self) -> usize {
        if self.ready_count() > 0 {
            0
        } else if self.results.iter().any(|r| {
            r.ok && r.price_known
                && (!self.free_only || r.free)
                && r.contest_readiness() == squad_core::ping::readiness::Readiness::Shaky
        }) {
            1
        } else {
            2
        }
    }
    pub fn low_ready(&self) -> bool {
        !self.nothing_works()
            && !self.low_ready_ack
            && self.results.iter().any(|r| r.readiness.is_some())
            && self.ready_count() < 3
    }
    pub fn use_ready(&mut self) {
        self.free_selection_ack = false;
        self.low_ready_ack = true;
        self.message.clear();
        let mut remaining = DEFAULT_ROSTER_SIZE;
        for (checked, result) in self.checked.iter_mut().zip(&self.results) {
            *checked = remaining > 0
                && result.ok
                && result.price_known
                && (!self.free_only || result.free)
                && result.contest_readiness() != squad_core::ping::readiness::Readiness::NotReady
                && (readiness_order(result) == 0 || self.proven.contains(&result.model));
            if *checked {
                remaining -= 1;
            }
        }
    }
    pub fn include_shaky(&mut self) {
        self.free_selection_ack = false;
        self.message.clear();
        self.low_ready_ack = true;
        let mut remaining = DEFAULT_ROSTER_SIZE.saturating_sub(self.count());
        for (tick, r) in self.checked.iter_mut().zip(&self.results) {
            if !*tick
                && remaining > 0
                && r.ok
                && r.price_known
                && (!self.free_only || r.free)
                && r.contest_readiness() == squad_core::ping::readiness::Readiness::Shaky
            {
                *tick = true;
                remaining -= 1;
            }
        }
    }
    pub fn toggle_expert(&mut self) {
        self.free_selection_ack = false;
        self.expert = !self.expert;
        self.message = if self.expert {
            "Expert model list on: all readiness levels are visible. Ctrl+G changes room guidance after saving.".into()
        } else {
            "Expert model list off: not-ready models are hidden.".into()
        };
        if !self.expert {
            for (tick, r) in self.checked.iter_mut().zip(&self.results) {
                if r.contest_readiness() == squad_core::ping::readiness::Readiness::NotReady {
                    *tick = false;
                }
            }
            if self.results.get(self.selected).is_some_and(|r| {
                r.contest_readiness() == squad_core::ping::readiness::Readiness::NotReady
            }) {
                self.selected = self
                    .results
                    .iter()
                    .position(|r| {
                        r.contest_readiness() != squad_core::ping::readiness::Readiness::NotReady
                    })
                    .unwrap_or(0);
            }
        }
    }
    pub fn move_row(&mut self, down: bool) {
        let visible = |i: usize| {
            self.expert
                || self.results[i].contest_readiness()
                    != squad_core::ping::readiness::Readiness::NotReady
        };
        if down {
            if let Some(i) = (self.selected + 1..self.results.len()).find(|i| visible(*i)) {
                self.selected = i;
            }
        } else if let Some(i) = (0..self.selected).rev().find(|i| visible(*i)) {
            self.selected = i;
        }
    }
    fn selectable(result: &PingResult) -> bool {
        result.ok || result.failure() == Some(FailureKind::Busy)
    }
    /// Whether this row can be ticked: it answered (or is only busy), its price is confirmed,
    /// and a free-tier key is not being asked to pay.
    fn tickable(&self, result: &PingResult) -> bool {
        Self::selectable(result)
            && result.price_known
            && (!self.free_only || result.free)
            && (self.expert
                || result.contest_readiness() != squad_core::ping::readiness::Readiness::NotReady)
    }
    /// True when no row can be ticked. The picker then offers no Save at all, so it never
    /// shows a list with nothing in it that can be chosen.
    pub fn nothing_works(&self) -> bool {
        !self
            .results
            .iter()
            .any(|r| Self::selectable(r) && r.price_known && (!self.free_only || r.free))
    }
    pub fn count(&self) -> usize {
        self.checked.iter().filter(|v| **v).count()
    }
    pub fn toggle(&mut self) {
        self.paid_price_class = None;
        self.paid_price_range = None;
        self.free_selection_ack = false;
        if let Some(result) = self.results.get(self.selected) {
            if result.contest_readiness() == squad_core::ping::readiness::Readiness::NotReady
                && !self.expert
            {
                self.message =
                    "Not ready for contests. Press e for expert mode, or choose a ready model."
                        .into();
            } else if Self::selectable(result) && !result.price_known {
                self.message = "Price is unconfirmed; retry scan.".into();
            } else if Self::selectable(result) && (!self.free_only || result.free) {
                if !self.checked[self.selected] && self.count() >= MAX_MEMBERS {
                    self.message =
                        format!("Maximum {MAX_MEMBERS} models. Untick one before ticking another.");
                    return;
                }
                self.checked[self.selected] = !self.checked[self.selected];
                self.message.clear();
            } else {
                self.message = match result.failure() {
                    Some(FailureKind::NeedsCredits) => result.explanation(),
                    Some(FailureKind::NotChecked) => "That paid model was not checked. Press r, then a to include it.".into(),
                    _ => "That model did not answer, so it cannot be ticked. Tick one that did, or press r to check again."
                        .into(),
                };
            }
        }
    }
    pub fn select_free(&mut self) {
        self.paid_price_class = None;
        self.paid_price_range = None;
        self.no_selection_reason = None;
        self.message.clear();
        self.free_selection_ack = true;
        let mut remaining = MAX_MEMBERS;
        for (checked, result) in self.checked.iter_mut().zip(&self.results) {
            *checked = remaining > 0
                && result.price_known
                && result.free
                && result.ok
                && readiness_order(result) == 0;
            if *checked {
                remaining -= 1;
            }
        }
    }
    pub fn valid(&mut self) -> bool {
        let count = self.count();
        if count == 0
            && let Some(reason) = &self.no_selection_reason
        {
            self.message = reason.clone();
            return false;
        }
        if self.nothing_works() {
            self.message = "No model answered yet, so there is nothing to save. Press r to try again, or Esc to change your key.".into();
            return false;
        }
        if !(1..=MAX_MEMBERS).contains(&count) {
            self.message = format!(
                "Selected {count}; choose 1–{MAX_MEMBERS}. Space ticks one; f ticks all free answers."
            );
            return false;
        }
        true
    }

    pub fn render(&self, area: Rect, buffer: &mut Buffer) {
        self.render_themed(&plain_theme(), area, buffer);
    }

    pub fn render_themed(&self, theme: &Theme, area: Rect, buffer: &mut Buffer) {
        self.render_themed_with_judge(theme, area, buffer, None);
    }

    /// Draw the picker. `judge_notice` says who will judge debates when that model is not in
    /// the ticked room; it reads with the other summary lines under the list.
    pub fn render_themed_with_judge(
        &self,
        theme: &Theme,
        area: Rect,
        buffer: &mut Buffer,
        judge_notice: Option<&str>,
    ) {
        *self.technical_judge_notice.borrow_mut() = judge_notice.map(crate::markdown::sanitize);
        if self.low_ready() {
            let body = frame(
                theme,
                area,
                buffer,
                "Fewer than three ready models",
                &[
                    ("Enter", "Use recommended"),
                    ("e", "Expert picker"),
                    ("s", "Include shaky"),
                    ("a", "Add paid key"),
                    ("Esc/q", "Back"),
                ],
            );
            Paragraph::new(vec![
                Line::raw(format!(
                    "{} models are ready for contests.",
                    self.ready_count()
                )),
                Line::raw("Tournaments need three entrants. Chat works with one."),
                Line::raw(""),
                Line::raw(if self.low_ready_default() == 0 {
                    "> Enter/u Use the ones that are ready (recommended)"
                } else {
                    "  u       Use the ones that are ready (none available)"
                }),
                Line::raw(if self.low_ready_default() == 1 {
                    "> Enter/s Include shaky ones (recommended); may fumble contests"
                } else {
                    "  s       Include shaky ones; they may fumble contests"
                }),
                Line::raw(if self.low_ready_default() == 2 {
                    "> Enter/a Add a key for paid models (recommended)"
                } else {
                    "  a       Add a key for paid models"
                }),
                Line::raw("  e       Expert: choose not-ready models"),
                Line::raw("  Esc/q  Back"),
            ])
            .wrap(Wrap { trim: false })
            .render(body, buffer);
            return;
        }
        if self.nothing_works() {
            return self.render_none(theme, area, buffer);
        }
        // Keep the decision keys together at 80 columns. Secondary shortcuts live
        // in the title so none are dropped and the model list keeps its height.
        let mut title = format!(
            "Choose models · {} proven · ↑/↓ Move · e Expert{}",
            self.results
                .iter()
                .filter(|result| self.currently_proven(result))
                .count(),
            if self.expert { " ON" } else { "" }
        );
        if self.results.iter().any(|r| r.free && r.ok) {
            title.push_str(" · f All free");
        }
        title.push_str(" · F1 Help");
        let mut footer = vec![("Space", "Tick")];
        if self.count() > 0 {
            footer.push(("Enter", "Save and open"));
        }
        footer.extend([
            ("r", "Retry scan"),
            ("Esc", "Back"),
            ("q", "Back"),
            ("?", "Help"),
        ]);
        let body = frame(theme, area, buffer, &title, &footer);
        let width = usize::from(body.width);
        let count = self.count();
        let (free_n, paid_n) = self
            .checked
            .iter()
            .zip(&self.candidates)
            .filter(|(checked, _)| **checked)
            .fold(
                (0, 0),
                |(f, p), (_, c)| if c.free { (f + 1, p) } else { (f, p + 1) },
            );

        // Bottom block: the highlighted row in full, then the ticked total and what it means.
        let detail = self.detail(theme);
        let paid_judge = usize::from(
            judge_notice.is_some_and(|n| n.contains("PAID") && n.contains("not in the room")),
        );
        let mut bottom = detail;
        let action_index = bottom.len();
        bottom.push(Line::raw(if count > 0 {
            "> Enter Save and open (recommended)"
        } else {
            "> r Retry scan (recommended)"
        }));
        if self.paid_scanned() {
            bottom.push(Line::styled(
                format!(
                    "Paid preset: {} · 1 Cheap · 2 Mid-price · 3 Premium · f Free",
                    self.paid_price_class
                        .map_or("Custom", PaidPriceClass::label)
                ),
                theme.chrome(),
            ));
            if let Some((low, high)) = self.paid_price_range {
                bottom.push(Line::raw(format!(
                    "Sample reply range {}–{}; presets may overlap. Fees included.",
                    human_usd(low, MoneyRounding::Nearest),
                    human_usd(high, MoneyRounding::Nearest)
                )));
            }
        }
        // Reserve the actual wrapped height before choosing how many rows to show.
        // Every warning and action must survive a narrow terminal.
        if self
            .results
            .iter()
            .any(|r| r.contest_readiness() == squad_core::ping::readiness::Readiness::Shaky)
        {
            bottom.push(Line::styled(
                "Shaky: may fumble contests; fine for chat",
                theme.warning(),
            ));
        }
        let summary_index = bottom.len();
        bottom.push(Line::raw(""));
        if count >= 2
            && let Some(judge) = judge_notice
        {
            bottom.push(Line::styled(
                setup_check_summary(judge),
                theme.quiet_chrome(),
            ));
        }
        if count == 0
            && !self.results.iter().any(|r| self.tickable(r) && r.free)
            && self.results.iter().any(|r| self.tickable(r) && !r.free)
        {
            bottom.push(Line::styled(
                "No free model answered. Paid models cost money.",
                theme.warning(),
            ));
            bottom.push(Line::raw(
                "> Space Tick a paid model · r Retry the check · q Back",
            ));
        } else if paid_n + paid_judge > 0 || free_n > 0 {
            bottom.push(self.notice(
                theme,
                free_n,
                paid_n + paid_judge,
                judge_notice.is_some_and(|n| n.contains("PAID")),
            ));
        } else if self.results.iter().any(|r| r.ok && !r.free) {
            bottom.push(Line::styled(
                "Paid models answered. Space ticks one (costs money).",
                theme.warning(),
            ));
        }
        if count == 1 {
            bottom.push(Line::raw(
                "One model can chat. Tournaments need three entrants.",
            ));
            bottom.push(Line::raw(
                "Debates need two speakers and a separate judge. Tick another,",
            ));
            bottom.push(Line::raw("or press Enter to continue with one."));
        }
        let available = self
            .results
            .iter()
            .filter(|r| self.tickable(r))
            .chain(
                self.judge
                    .iter()
                    .filter(|r| r.ok && r.price_known && r.free),
            )
            .map(|r| &r.model)
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        if count >= 2 && available < 3 {
            bottom.push(Line::raw(format!(
                "Chat works with {}. Tournaments need three entrants;",
                if available == 1 { "one" } else { "two" }
            )));
            bottom.push(Line::raw(
                "judged debates need two speakers and a separate third model.",
            ));
        }
        if !self.message.is_empty() {
            bottom.push(Line::styled(self.message.clone(), theme.warning()));
        }
        if let Some(total) = self.paid_reply_total() {
            bottom.push(Line::raw(total));
        } else if self.candidates.iter().any(|c| !c.free) {
            bottom.push(Line::styled(
                "Prices per reply: 500 input + 500 output tokens (about 375 words each).",
                theme.quiet_chrome(),
            ));
        }
        let bottom_rows = Paragraph::new(bottom.clone())
            .wrap(Wrap { trim: false })
            .line_count(body.width) as u16;
        // A selected row is mandatory; optional details use only the remaining
        // body. They must never paint over the frame's reserved key footer.
        let bottom_height = bottom_rows.min(body.height.saturating_sub(1));
        let details_overflow = bottom_rows > bottom_height;
        let list_height = usize::from(body.height.saturating_sub(bottom_height));

        // Display lines: a heading before each group, then its rows.
        let mut display: Vec<(Option<usize>, Line<'static>)> = Vec::new();
        let nick_width = 14;
        let status_width = 18;
        let mut last_free = None;
        let mut unready_heading = false;
        for i in 0..self.candidates.len() {
            if self.results[i].contest_readiness()
                == squad_core::ping::readiness::Readiness::NotReady
            {
                if !unready_heading {
                    display.push((
                        None,
                        Line::styled(
                            if self.expert {
                                "▾ Not ready for contests (expert)"
                            } else {
                                "▸ Not ready for contests · e Expert to expand"
                            },
                            theme.warning(),
                        ),
                    ));
                    unready_heading = true;
                }
                if !self.expert {
                    continue;
                }
            }
            let free = self.candidates[i].free;
            if last_free != Some(free) {
                display.push((None, self.group_heading(theme, free)));
                last_free = Some(free);
            }
            display.push((Some(i), self.row(theme, i, nick_width, status_width, width)));
        }
        let selected_line = display
            .iter()
            .position(|(i, _)| *i == Some(self.selected))
            .unwrap_or(0);
        let total = display.len();
        let mut top = self.top.get().min(total.saturating_sub(list_height));
        if selected_line < top {
            top = selected_line;
        }
        if selected_line >= top + list_height {
            top = selected_line + 1 - list_height;
        }
        // Reaching a group's first row shows its heading too.
        if list_height > 1 && top > 0 && selected_line == top && display[top - 1].0.is_none() {
            top -= 1;
        }
        self.top.set(top);
        let shown: Vec<Line<'static>> = display
            .iter()
            .skip(top)
            .take(list_height)
            .map(|(_, line)| line.clone())
            .collect();
        Paragraph::new(shown).render(
            Rect::new(body.x, body.y, body.width, list_height as u16),
            buffer,
        );

        let rows_first = display
            .iter()
            .take(top)
            .filter(|(i, _)| i.is_some())
            .count();
        let rows_last = rows_first
            + display
                .iter()
                .skip(top)
                .take(list_height)
                .filter(|(i, _)| i.is_some())
                .count();
        let more_below = top + list_height < total;
        let mut summary = format!("{count} ticked. You can tick up to {MAX_MEMBERS}.");
        if count > 0 {
            summary.push_str(if details_overflow {
                " Enter saves (recommended)."
            } else {
                " Enter saves."
            });
        }
        if more_below {
            summary.push_str(&format!(
                " {} more models below ↓",
                self.candidates.len() - rows_last
            ));
        } else if rows_first > 0 {
            summary.push_str(&format!(" {rows_first} more models above ↑"));
        }
        if count > 0 && summary.width() > width {
            // The footer names Enter's Save and open action. Compact this cue
            // only when it would wrap the hidden count into the next row.
            summary = summary.replacen(" Enter saves (recommended).", "", 1);
            summary.push_str(" Enter (recommended).");
            if summary.width() > width {
                summary = summary.replacen(
                    &format!("You can tick up to {MAX_MEMBERS}."),
                    &format!("Max {MAX_MEMBERS}."),
                    1,
                );
            }
        }
        bottom[summary_index] = Line::styled(
            summary,
            if count == 0 {
                theme.error()
            } else {
                theme.chrome()
            },
        );
        if details_overflow {
            // The pinned count carries the sole recommendation when details overflow.
            for span in &mut bottom[action_index].spans {
                span.content = span.content.replace(" (recommended)", "").into();
            }
            // Keep the selection count, prices and route to complete details
            // ahead of optional prose. F1 is the existing scrollable reader.
            let mut compact = vec![bottom[summary_index].clone()];
            if let Some(total) = self.paid_reply_total() {
                compact.push(Line::raw(total));
            }
            compact.push(Line::raw(
                if crate::widgets::help::modal_rect(area).is_some() {
                    "F1 Read full model details and prices"
                } else {
                    "Full details: resize to 60×16, then F1"
                },
            ));
            compact.extend(bottom.into_iter().take(summary_index));
            bottom = compact;
        }
        Paragraph::new(bottom).wrap(Wrap { trim: false }).render(
            Rect::new(
                body.x,
                body.y + list_height as u16,
                body.width,
                bottom_height,
            ),
            buffer,
        );
    }

    fn paid_reply_total(&self) -> Option<String> {
        let selected: Vec<_> = self
            .candidates
            .iter()
            .zip(&self.checked)
            .filter(|(candidate, tick)| **tick && !candidate.free)
            .map(|(candidate, _)| candidate)
            .collect();
        if selected.is_empty() {
            return None;
        }
        let total: f64 = selected
            .iter()
            .filter_map(|candidate| self.reply_prices.get(&candidate.nick))
            .sum();
        let missing = selected
            .iter()
            .any(|candidate| !self.reply_prices.contains_key(&candidate.nick));
        Some(format!(
            "Ticked replies: {}{}; 500 input + 500 output tokens each.",
            reply_price_hint(total),
            if missing { " + unpriced models" } else { "" }
        ))
    }

    fn group_heading(&self, theme: &Theme, free: bool) -> Line<'static> {
        let text = if free {
            "no cost; limited and not always reliable"
        } else if self.free_only {
            "need credits on your OpenRouter account"
        } else {
            "each message is charged to your OpenRouter credits"
        };
        Line::from(vec![
            free_badge(theme, free),
            Span::styled(format!("  {text}"), theme.quiet_chrome()),
        ])
    }

    /// The status cell for a row: a symbol and a short word, so colour is never the only cue.
    fn status_cell(&self, theme: &Theme, r: &PingResult) -> (String, Style) {
        // A current failed or uncalled scan wins over retained readiness and
        // catalog evidence. Neither is proof that this binding answered now.
        if let Some(kind) = r.failure() {
            return match kind {
                FailureKind::Busy => (format!("✗ {}", r.short_reason()), theme.warning()),
                FailureKind::NeedsCredits | FailureKind::NotChecked => {
                    (format!("○ {}", kind.short()), theme.quiet_chrome())
                }
                _ => (format!("✗ {}", r.short_reason()), theme.error()),
            };
        }
        if !r.price_known {
            return ("○ price unknown".into(), theme.quiet_chrome());
        }
        if self.currently_proven(r) {
            return ("✓ proven".into(), theme.success());
        }
        match r.contest_readiness() {
            squad_core::ping::readiness::Readiness::Ready => {
                return ("✓ ready".into(), theme.success());
            }
            squad_core::ping::readiness::Readiness::Shaky => {
                return ("! shaky".into(), theme.warning());
            }
            squad_core::ping::readiness::Readiness::NotReady => {
                return ("✗ not ready".into(), theme.error());
            }
            _ => (),
        }
        match r.failure() {
            None => ("✓ answered".into(), theme.success()),
            Some(FailureKind::Busy) => (format!("✗ {}", r.short_reason()), theme.warning()),
            Some(kind @ (FailureKind::NeedsCredits | FailureKind::NotChecked)) => {
                (format!("○ {}", kind.short()), theme.quiet_chrome())
            }
            Some(_) => (format!("✗ {}", r.short_reason()), theme.error()),
        }
    }

    fn row(
        &self,
        theme: &Theme,
        i: usize,
        nick_width: usize,
        status_width: usize,
        width: usize,
    ) -> Line<'static> {
        let c = &self.candidates[i];
        let r = &self.results[i];
        let (status, status_style) = self.status_cell(theme, r);
        let used = 6 + nick_width + 1 + 4 + 1 + status_width + 1;
        let note_width = width.saturating_sub(used);
        let note = c
            .note
            .clone()
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| maker(&c.id));
        let note = if r.failure().is_some() {
            r.explanation()
        } else if r.contest_readiness() == squad_core::ping::readiness::Readiness::Shaky {
            "may fumble contests; fine for chat".into()
        } else if r.contest_readiness() == squad_core::ping::readiness::Readiness::NotReady {
            r.readiness
                .as_ref()
                .map_or_else(|| "Contest output unusable".into(), |c| c.reason.clone())
        } else if !c.free {
            self.reply_prices.get(&c.nick).map_or_else(
                || "price unavailable; retry scan".into(),
                |price| format!("{} per reply", reply_price_hint(*price)),
            )
        } else if r.failure().is_some() {
            r.explanation()
        } else {
            note
        };
        let selected = i == self.selected;
        let mut spans = vec![
            Span::raw(format!(
                "{} [{}] ",
                if selected { ">" } else { " " },
                if self.checked[i] { "x" } else { " " }
            )),
            Span::styled(
                format!("{:nick_width$} ", fit(&c.nick, nick_width)),
                theme.author(&c.nick, i),
            ),
            free_badge(theme, c.free),
            Span::raw(" "),
            Span::styled(
                format!(
                    "{status}{} ",
                    " ".repeat(status_width.saturating_sub(status.width()))
                ),
                status_style,
            ),
        ];
        if note_width >= 10 {
            spans.push(Span::styled(fit(&note, note_width), theme.quiet_chrome()));
        }
        if selected {
            // One flat reversed bar: colours inside a reversed row turn into loud blocks, and
            // the words (FREE, ok, not found) already carry the meaning.
            let text: String = spans.iter().map(|s| s.content.as_ref()).collect();
            let pad = width.saturating_sub(text.width());
            return Line::styled(format!("{text}{}", " ".repeat(pad)), theme.selected());
        }
        Line::from(spans)
    }

    /// The highlighted model in full: its whole name, then one sentence about it and what to do.
    fn detail(&self, theme: &Theme) -> Vec<Line<'static>> {
        let (Some(c), Some(r)) = (
            self.candidates.get(self.selected),
            self.results.get(self.selected),
        ) else {
            return vec![Line::raw(""), Line::raw("")];
        };
        let first = Line::from(vec![
            Span::styled(c.nick.clone(), theme.author(&c.nick, self.selected)),
            Span::styled(format!("  OpenRouter ID: {}", c.id), theme.quiet_chrome()),
        ]);
        // One true sentence per kind that fits a single row at 80 columns, with the step that
        // helps: here the next step is always in this picker (untick, tick another, r).
        let sentence = if r.failure().is_none()
            && let Some(check) = &r.readiness
        {
            match check.status {
                squad_core::ping::readiness::Readiness::Shaky => {
                    "may fumble contests; fine for chat".into()
                }
                squad_core::ping::readiness::Readiness::NotReady => format!(
                    "Not ready: {}. Expert mode can still select it.",
                    check.reason
                ),
                _ => setup_check_summary(&check.reason),
            }
        } else {
            match r.failure() {
                None => format!(
                    "{}Answered in {} ms.",
                    c.note
                        .as_deref()
                        .map(|n| format!("{n}. "))
                        .unwrap_or_default(),
                    r.latency_ms
                ),
                Some(FailureKind::NeedsCredits) => r.explanation(),
                Some(FailureKind::NotChecked) => {
                    "Paid, not checked yet. Press r, then a, to include paid models.".into()
                }
                Some(FailureKind::Busy)
                    if r.detail.contains("ignored an implausible daily reset") =>
                {
                    r.explanation()
                }
                Some(FailureKind::Busy) => {
                    "Busy (rate limited) right now. You can still tick it; it clears soon.".into()
                }
                Some(FailureKind::NotFound) => {
                    "OpenRouter has no model by this name any more. Leave it unticked.".into()
                }
                Some(FailureKind::NoAccess) => {
                    "OpenRouter would not let your key use this model. Leave it unticked.".into()
                }
                Some(FailureKind::TimedOut) => {
                    "No answer in time. Leave it unticked, or press r to check again.".into()
                }
                Some(_) => r.explanation(),
            }
        };
        let sentence = if let Some(age) = r.cached_age_seconds {
            format!("Earlier cached check {age}s ago. {sentence}")
        } else {
            sentence
        };
        let style = match r.failure() {
            None => Style::default(),
            Some(FailureKind::Busy) => theme.warning(),
            Some(FailureKind::NeedsCredits | FailureKind::NotChecked) => theme.quiet_chrome(),
            Some(_) => theme.error(),
        };
        vec![first, Line::styled(sentence, style)]
    }

    /// What ticking these means for the bill, said plainly.
    fn notice(
        &self,
        theme: &Theme,
        free_n: usize,
        paid_n: usize,
        paid_judge: bool,
    ) -> Line<'static> {
        if paid_n > 0 {
            Line::styled(
                format!(
                    "{free_n} free + {paid_n} paid model{}{}: each message costs money.",
                    if paid_n == 1 { "" } else { "s" },
                    if paid_judge {
                        " (includes paid judge)"
                    } else {
                        " ticked"
                    },
                ),
                theme.warning(),
            )
        } else if free_n > 0 {
            Line::styled(
                if self.free_selection_ack {
                    format!(
                        "Selected {} free models; limited and unreliable. No reply cost.",
                        self.count()
                    )
                } else {
                    FREE_NOTICE.into()
                },
                theme.quiet_chrome(),
            )
        } else {
            Line::raw("")
        }
    }

    /// Nothing answered: say so, say why in the ways that apply, and offer only what can help.
    fn render_none(&self, theme: &Theme, area: Rect, buffer: &mut Buffer) {
        let body = frame(
            theme,
            area,
            buffer,
            if self.results.iter().any(|r| r.ok && !r.price_known) {
                "Squad setup · 3 of 3 · No models to choose"
            } else {
                "Squad setup · 3 of 3 · No models answered"
            },
            &[
                ("Enter", "Select recovery"),
                ("↑/↓", "Choose"),
                ("r", "Retry scan"),
                ("Esc", "Back to key / saved session"),
                ("q", "Back"),
                ("?", "Help"),
            ],
        );
        let actions = [
            "[r] Retry scan",
            "[k] Change key",
            "[f] Use free models ($0.00)",
            "[b] Back",
        ];
        for (i, label) in actions.iter().enumerate().take(usize::from(body.height)) {
            Paragraph::new(format!(
                "{} {label}{}",
                if i == self.selected { ">" } else { " " },
                if i == self.recovery_recommended {
                    " (recommended)"
                } else {
                    ""
                }
            ))
            .style(if i == self.selected {
                theme.selected()
            } else {
                theme.chrome()
            })
            .render(Rect::new(body.x, body.y + i as u16, body.width, 1), buffer);
        }
        let body = Rect::new(
            body.x,
            body.y + 5,
            body.width,
            body.height.saturating_sub(5),
        );
        let checked: Vec<&PingResult> = self
            .results
            .iter()
            .filter(|r| r.failure().is_some())
            .collect();
        let answered_check = checked
            .iter()
            .filter(|r| {
                r.failure() != Some(FailureKind::NotChecked)
                    && r.failure() != Some(FailureKind::PriceUnavailable)
                    && !(r.failure() == Some(FailureKind::NeedsCredits)
                        && r.detail == "no access; needs credits"
                        && !r.price_known
                        && !r.free)
            })
            .count();
        if self.candidates.is_empty() {
            Paragraph::new(vec![
                Line::from(vec![
                    Span::styled("✗ ", theme.error()),
                    Span::styled("There are no models to choose from yet.", theme.error()),
                ]),
                Line::raw(""),
                Line::raw(self.message.clone()),
                Line::raw("Press r to fetch the list again. If it keeps happening, press Esc to return (setup: key; saved session: room)."),
            ])
            .wrap(Wrap { trim: false })
            .render(body, buffer);
            return;
        }
        let unpriced = self
            .results
            .iter()
            .filter(|r| {
                (r.ok && !r.price_known) || r.failure() == Some(FailureKind::PriceUnavailable)
            })
            .count();
        let headline = if unpriced > 0 {
            format!(
                "Squad could not confirm the price of {unpriced} model{}, so it cannot tell which are free and ticks none.",
                if unpriced == 1 { "" } else { "s" }
            )
        } else {
            format!(
                "None of the {answered_check} model{} Squad checked answered, so the room cannot open yet.",
                if answered_check == 1 { "" } else { "s" }
            )
        };
        let mut lines = vec![
            Line::from(vec![
                Span::styled("✗ ", theme.error()),
                Span::styled(headline, theme.error()),
            ]),
            Line::raw(""),
        ];
        let mut kinds: Vec<FailureKind> = Vec::new();
        for r in &checked {
            if let Some(kind) = r.failure()
                && !kinds.contains(&kind)
                && kind != FailureKind::NotChecked
                && !(kind == FailureKind::NeedsCredits
                    && r.detail == "no access; needs credits"
                    && !r.price_known
                    && !r.free)
            {
                kinds.push(kind);
            }
        }
        for kind in &kinds {
            let n = checked
                .iter()
                .filter(|r| r.failure() == Some(*kind))
                .count();
            let noun = if n == 1 { "model" } else { "models" };
            let sentence = if *kind == FailureKind::NotFound {
                format!(
                    "{n} {noun} {} not found: OpenRouter no longer lists {}.",
                    if n == 1 { "was" } else { "were" },
                    if n == 1 { "it" } else { "them" }
                )
            } else {
                format!(
                    "{n} {noun}: {}. {}",
                    kind.short(),
                    checked
                        .iter()
                        .find(|r| r.failure() == Some(*kind))
                        .map(|r| r.explanation())
                        .unwrap_or_default()
                )
            };
            lines.push(Line::styled(sentence, theme.error()));
        }
        let unapproved_paid = checked.iter().any(|result| {
            result.failure() == Some(FailureKind::NotChecked)
                || (result.failure() == Some(FailureKind::NeedsCredits)
                    && result.detail == "no access; needs credits"
                    && !result.price_known
                    && !result.free)
        });
        if unapproved_paid {
            lines.push(Line::styled(
                if self.free_only {
                    "Paid models were not tried: they need credits on your OpenRouter account."
                } else {
                    "Paid models were not tried. Press r, then a to include them."
                },
                theme.quiet_chrome(),
            ));
        }
        if !self.message.is_empty() {
            lines.push(Line::styled(self.message.clone(), theme.warning()));
        }
        lines.push(Line::raw(""));
        let cause = if unpriced > 0 {
            "Press r to check again so each price is confirmed. If it keeps happening, press Esc to return (setup: key; saved session: room)."
        } else if kinds.contains(&FailureKind::NoAccess) {
            "OpenRouter would not let this key use them. Esc returns (setup: key; saved session: room). Check your key at openrouter.ai/keys."
        } else if kinds.iter().all(|k| k.temporary()) {
            "OpenRouter looks busy. Wait a minute, then press r to try again."
        } else if kinds.contains(&FailureKind::NotFound) {
            "The model list may be out of date, or OpenRouter is having trouble. Press r to try again in a minute; if it keeps happening, press Esc to return (setup: key; saved session: room)."
        } else {
            "Press r to try again. If it keeps happening, press Esc to return (setup: key; saved session: room)."
        };
        lines.push(Line::raw(cause));
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .render(body, buffer);
    }
}

/// With no curated note, show only the maker, never a raw model slug.
fn maker(id: &str) -> String {
    id.trim_start_matches('~')
        .split_once('/')
        .map_or("", |(maker, _)| maker)
        .to_owned()
}

/// Fit `text` in `width` columns, ending at a word and marking any cut with an ellipsis.
fn fit(text: &str, width: usize) -> String {
    use unicode_width::UnicodeWidthChar;
    if text.width() <= width {
        return text.to_owned();
    }
    if width == 0 {
        return String::new();
    }
    let budget = width - 1;
    let mut cut = 0;
    let mut used = 0;
    let mut last_space = None;
    for (index, c) in text.char_indices() {
        let w = c.width().unwrap_or(0);
        if used + w > budget {
            break;
        }
        used += w;
        cut = index + c.len_utf8();
        if c == ' ' {
            last_space = Some(index);
        }
    }
    // Back up to the last whole word unless that would leave almost nothing.
    let end = match last_space {
        Some(space) if space * 2 >= cut => space,
        _ => cut,
    };
    format!("{}…", text[..end].trim_end())
}

fn readiness_order(r: &PingResult) -> u8 {
    use squad_core::ping::readiness::Readiness;
    match r.contest_readiness() {
        Readiness::Ready | Readiness::Unknown => 0,
        Readiness::Shaky => 1,
        Readiness::NotReady => 2,
    }
}
