//! Approval belongs to an exact quote rendered at the current terminal size.
use crate::app::App;
use squad_protocol::{ContestId, Cursor, EnvelopePayload, EventId, PendingPreflight, PlanId};

// View authority is scoped to an exact plan, including its owner and carrier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PreflightKey {
    Debate(ContestId, PlanId),
    Contest(ContestId, PlanId),
}
impl PreflightKey {
    fn owner(self) -> ContestId {
        match self {
            Self::Debate(owner, _) | Self::Contest(owner, _) => owner,
        }
    }
    fn of(plan: &PendingPreflight) -> Option<Self> {
        Some(match plan {
            PendingPreflight::Question(_) => return None,
            PendingPreflight::Debate(plan) => Self::Debate(plan.debate_id, plan.plan_id),
            PendingPreflight::Contest(plan) => Self::Contest(plan.contest_id, plan.plan_id),
        })
    }
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct AcknowledgedPreflight {
    key: PreflightKey,
    cursor: Cursor,
    owner_signature: Option<(u64, squad_protocol::ContestKind)>,
}
fn quoted_plan(payload: &EnvelopePayload) -> Option<PreflightKey> {
    let plan = match payload {
        EnvelopePayload::DebatePreflight(plan) => {
            return Some(PreflightKey::Debate(plan.debate_id, plan.plan_id));
        }
        EnvelopePayload::ContestPreflight(plan)
        | EnvelopePayload::TunePreflight(plan)
        | EnvelopePayload::BassAckwardsPrdPreflight(plan)
        | EnvelopePayload::ForgePreflight(plan)
        | EnvelopePayload::ForecastPreflight(plan)
        | EnvelopePayload::DecidePreflight(plan)
        | EnvelopePayload::NegotiatePreflight(plan)
        | EnvelopePayload::BlowItUpPreflight(plan)
        | EnvelopePayload::NegativeNancyPreflight(plan)
        | EnvelopePayload::ReadbackPreflight(plan)
        | EnvelopePayload::DebuggingPreflight(plan)
        | EnvelopePayload::TracePreflight(plan)
        | EnvelopePayload::RankPreflight(plan) => plan,
        EnvelopePayload::TournamentPreflight(plan) => &plan.base,
        EnvelopePayload::ProbePreflight(plan) => &plan.base,
        EnvelopePayload::CrosscheckPreflight(plan) => &plan.base,
        _ => return None,
    };
    Some(PreflightKey::Contest(plan.contest_id, plan.plan_id))
}
impl App {
    fn preflight_owner_state(&self, owner: ContestId) -> Option<&squad_protocol::ContestState> {
        self.session
            .contests
            .get(&owner)
            .and_then(|view| view.state.as_ref())
            .or_else(|| {
                self.session
                    .snapshot
                    .context
                    .active_contest
                    .as_ref()
                    .filter(|state| crate::widgets::contest_status::identity(state).0 == owner)
            })
    }
    fn preflight_owner_signature(
        &self,
        owner: ContestId,
    ) -> Option<(u64, squad_protocol::ContestKind)> {
        self.preflight_owner_state(owner).map(|state| {
            let (_, version, kind) = crate::widgets::contest_status::identity(state);
            (version, kind)
        })
    }
    pub(crate) fn acknowledge_preflight(&mut self, plan: &PendingPreflight, cursor: Cursor) {
        self.acknowledged_preflight = PreflightKey::of(plan).map(|key| AcknowledgedPreflight {
            key,
            cursor,
            owner_signature: self.preflight_owner_signature(key.owner()),
        });
    }
    /// A restored vector can lag committed resolution and terminal owner state.
    /// Fresh exact acknowledgements bridge the feed lag of a deliberate repair.
    pub(crate) fn preflight_is_live(&self, plan: &PendingPreflight) -> bool {
        if matches!(plan, PendingPreflight::Question(_)) {
            return true;
        }
        let Some(key) = PreflightKey::of(plan) else {
            return false;
        };
        let owner = key.owner();
        let mut quote_cursor = None;
        let mut state_cursor = None;
        for event in &self.session.snapshot.events {
            let resolved = match &event.content {
                EnvelopePayload::DebatePreflightResult(result) => {
                    Some(PreflightKey::Debate(result.debate_id, result.plan_id))
                }
                EnvelopePayload::ContestPreflightResult(result) => {
                    Some(PreflightKey::Contest(result.contest_id, result.plan_id))
                }
                _ => None,
            };
            // Every result status consumes this exact immutable plan identity.
            if resolved == Some(key) {
                return false;
            }
            if quoted_plan(&event.content) == Some(key) {
                quote_cursor = Some(quote_cursor.map_or(event.commit.seq, |cursor: Cursor| {
                    cursor.max(event.commit.seq)
                }));
            }
            if crate::widgets::contest_status::event_contest_id(&event.content) == Some(owner) {
                state_cursor = Some(state_cursor.map_or(event.commit.seq, |cursor: Cursor| {
                    cursor.max(event.commit.seq)
                }));
            }
        }
        let terminal = self
            .preflight_owner_state(owner)
            .is_some_and(|state| !crate::session::contest_active(state));
        if !terminal {
            return true;
        }
        let acknowledged = self.acknowledged_preflight.filter(|ack| ack.key == key);
        match state_cursor {
            Some(state) => {
                quote_cursor.is_some_and(|quote|quote > state)
                // A speculative acknowledgement may use the current head cursor.
                || acknowledged.is_some_and(|ack|ack.cursor >= state)
            }
            None => acknowledged.is_some_and(|ack| {
                // Opaque snapshots can advance for unrelated work. Preserve the
                // same owner version, or a fresh acknowledgement at this head;
                // a later changed terminal owner cannot keep an old review.
                self.session
                    .snapshot
                    .cursor
                    .is_some_and(|head| ack.cursor >= head)
                    || (ack.owner_signature.is_some()
                        && ack.owner_signature == self.preflight_owner_signature(owner))
            }),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ReviewId {
    Question(EventId, String, String, bool),
    Preflight(PlanId),
    Guided(PlanId),
    Quota(EventId),
    RecoveryTournament(Vec<(String, EventId, String)>),
    Followup {
        quote: Option<EventId>,
        result: Option<squad_protocol::ContestId>,
        action: crate::now_what::Action,
        costs: [u64; 4],
        calls: u32,
    },
}
#[derive(Clone, Debug)]
pub(crate) struct Receipt {
    id: ReviewId,
    size: ratatui::layout::Size,
}
impl App {
    /// Higher modal surfaces own their keys and invalidate hidden paid reviews.
    pub(crate) fn paid_review_covered(&self) -> bool {
        self.paid_review_modal_covered() || crate::recovery::decision(self).is_some()
    }

    fn paid_review_modal_covered(&self) -> bool {
        self.help.is_some()
            || self.quit_confirmation
            || self.transient.is_some()
            || self.palette.is_some()
            || self.theme_picker.is_some()
            || self.session_picker.is_some()
            || self.participant_details
            || self.debug_open
            || self.export_path.is_some()
            || self.readiness_admission.pending.is_some()
            || self.debate_repair.is_some()
    }

    pub(crate) fn paid_disclosure_covered(&self) -> bool {
        self.paid_review_modal_covered()
            || (crate::recovery::decision(self).is_some()
                && !self
                    .paid_disclosure
                    .as_ref()
                    .is_some_and(|receipt| matches!(receipt.id, ReviewId::RecoveryTournament(_))))
    }
    pub(crate) fn mark_price_drawn(&mut self, id: ReviewId) {
        self.paid_disclosure = Some(Receipt {
            id,
            size: self.viewport_size,
        });
    }
    pub(crate) fn question_controls_were_drawn(
        &self,
        q: &squad_protocol::QuestionPreflight,
    ) -> Option<bool> {
        [false, true].into_iter().find(|stale| {
            self.price_was_drawn(ReviewId::Question(
                q.run_id,
                q.receipt_id.clone(),
                q.quote.fingerprint.clone(),
                *stale,
            ))
        })
    }

    pub(crate) fn recovery_tournament_price_drawn(
        &self,
        key: &str,
        authority: &squad_protocol::FollowupQuoteAuthority,
    ) -> bool {
        self.paid_disclosure.as_ref().is_some_and(|receipt| {
            receipt.size == self.viewport_size
                && matches!(&receipt.id, ReviewId::RecoveryTournament(shown)
                if shown.iter().any(|(shown_key, id, fingerprint)| {
                    shown_key == key && *id == authority.quote_request_id
                        && *fingerprint == authority.fingerprint
                }))
        })
    }

    pub(crate) fn price_was_drawn(&self, id: ReviewId) -> bool {
        self.paid_disclosure
            .as_ref()
            .is_some_and(|receipt| receipt.id == id && receipt.size == self.viewport_size)
    }
}

/// A financial fallback offers only safe actions and names the supported size.
pub(crate) fn render_too_small(area: ratatui::layout::Rect, buffer: &mut ratatui::buffer::Buffer) {
    use ratatui::widgets::{Paragraph, Widget, Wrap};
    Paragraph::new(format!("Window too small for paid approval: needs {}×{}; has {}×{}.\nResize to read the complete price.\n> [Enter/Esc/q] Back (recommended)\n[F1] Help · [Ctrl+C] Cancel preview",crate::layout::MIN_WIDTH,crate::layout::MIN_HEIGHT,area.width,area.height))
      .wrap(Wrap{trim:false}).render(area,buffer);
}

pub(crate) fn cost_is_valid(cost: &squad_protocol::DebateEstimate) -> bool {
    [cost.estimated_usd, cost.reserved_usd, cost.remaining_usd]
        .into_iter()
        .all(|n| n.is_finite() && n >= 0.)
}
pub(crate) fn within_limit(cost: &squad_protocol::DebateEstimate, limit: f64) -> bool {
    within_ceiling(cost, cost.reserved_usd, limit)
}

pub(crate) fn within_ceiling(
    cost: &squad_protocol::DebateEstimate,
    ceiling: f64,
    limit: f64,
) -> bool {
    limit.is_finite()
        && limit > 0.
        && cost_is_valid(cost)
        && ceiling <= limit
        && ceiling <= cost.remaining_usd
}
impl App {
    pub(crate) fn followup_is_free(&self, cost: &squad_protocol::DebateEstimate) -> bool {
        cost.estimated_usd == 0. && self.followup_ceiling(cost) == Some(0.)
    }

    pub(crate) fn followup_ceiling(&self, cost: &squad_protocol::DebateEstimate) -> Option<f64> {
        if let Some(stage) = &self.now_what.quoted_stage {
            if let Some(quote) = stage
                .authority
                .as_ref()
                .and_then(|authority| authority.tournament.as_ref())
            {
                let ceiling = quote.worst_case_usd;
                return (ceiling.is_finite() && ceiling >= cost.reserved_usd).then_some(ceiling);
            }
            if stage.source.mode == squad_protocol::FollowupMode::TournamentRematch {
                return None;
            }
        }
        Some(cost.reserved_usd)
    }

    pub(crate) fn followup_requires_confirmation(&self) -> bool {
        self.now_what
            .quoted_stage
            .as_ref()
            .and_then(|stage| stage.authority.as_ref())
            .and_then(|authority| authority.tournament.as_ref())
            .is_some_and(|quote| quote.confirmation_required)
    }

    pub(crate) fn followup_enter_allowed(&self, cost: &squad_protocol::DebateEstimate) -> bool {
        !self.followup_requires_confirmation()
            && self
                .followup_ceiling(cost)
                .is_some_and(|ceiling| within_ceiling(cost, ceiling, self.confirmation_limit_usd))
    }

    pub(crate) fn followup_disclosure_id(&self) -> Option<ReviewId> {
        let action = self.now_what.confirmation?;
        let cost = self.now_what.quoted_cost.as_ref()?;
        if !cost_is_valid(cost) {
            return None;
        }
        Some(ReviewId::Followup {
            quote: self.now_what.quoted_stage.as_ref().map(|q| q.request_id),
            result: self.now_what.result.as_ref().map(|r| r.id),
            action,
            costs: [
                cost.estimated_usd.to_bits(),
                cost.reserved_usd.to_bits(),
                cost.remaining_usd.to_bits(),
                self.followup_ceiling(cost)?.to_bits(),
            ],
            calls: cost.model_calls,
        })
    }
    /// This financial-only gate runs before the unchanged result-menu controller.
    pub(crate) fn paid_followup_event(&mut self, event: &crossterm::event::Event) -> bool {
        use crate::{now_what::Action, widgets::menu::Choice};
        use crossterm::event::{Event, KeyCode, KeyEventKind};
        let Some(action) = self.now_what.confirmation else {
            return false;
        };
        // Unquoted legacy actions request fresh core admission; they do not
        // possess a paid-quote authority to approve here.
        if self.now_what.quoted_cost.is_none() {
            return false;
        }
        if self.read_only_surface()
            || self.now_what.reading
            || self.search_open
            || self.export_path.is_some()
        {
            return false;
        }
        let Event::Key(key) = event else {
            return false;
        };
        if key.kind != KeyEventKind::Press {
            return true;
        }
        let Some(menu) = self.now_what.menu.as_ref() else {
            return false;
        };
        let selected = menu.clone().key(*key);
        if !matches!(selected,Choice::Selected(selected) if selected==action) {
            return false;
        }
        // Generic numbered menu shortcuts never carry paid approval intent.
        if key.code != KeyCode::Enter && !matches!(key.code, KeyCode::Char('y' | 'Y')) {
            return true;
        }
        let drawn = self
            .followup_disclosure_id()
            .is_some_and(|id| self.price_was_drawn(id));
        let allowed = self
            .now_what
            .quoted_cost
            .as_ref()
            .is_some_and(|cost| self.followup_enter_allowed(cost));
        if key.code == KeyCode::Enter && (!allowed || !drawn) {
            self.choose_now_what(Action::Back);
            self.dirty = true;
            return true;
        }
        if !drawn {
            self.notice=Some("Read the complete quote before approving. Resize if prompted; Enter/Esc/q Back · F1 Help.".into());
            self.dirty = true;
            return true;
        }
        false
    }
}

/// Saved-result approval uses the same complete-disclosure rule as other reviews.
pub(crate) fn render_followup(
    app: &App,
    area: ratatui::layout::Rect,
    buffer: &mut ratatui::buffer::Buffer,
    theme: &crate::theme::Theme,
) -> bool {
    use ratatui::{
        text::Line,
        widgets::{Clear, Paragraph, Widget, Wrap},
    };
    use unicode_width::UnicodeWidthStr;
    let Some(cost) = app.now_what.quoted_cost.as_ref() else {
        return false;
    };
    let Some(menu) = app.now_what.menu.as_ref() else {
        return false;
    };
    Clear.render(area, buffer);
    let free = app.followup_is_free(cost);
    let allowed = app.followup_enter_allowed(cost);
    let approve = menu
        .options
        .iter()
        .find(|o| Some(o.action) == app.now_what.confirmation)
        .map(|o| if o.key == 'y' { 'Y' } else { o.key }.to_string())
        .unwrap_or_else(|| "Y".into());
    let footer = [
        ("↑/↓", "Choose"),
        ("Enter", if allowed { "Use selected" } else { "Back" }),
        (approve.as_str(), "Run"),
        ("Esc/q", "Back"),
        ("F1", "Help"),
    ];
    let body = crate::wizard::frame_body(theme, area, &footer);
    let ceiling = app.followup_ceiling(cost);
    let prices = squad_protocol::human_money::quote_usd(
        cost.estimated_usd,
        ceiling.unwrap_or(cost.reserved_usd),
        cost.remaining_usd,
    );
    let mut lines = vec![Line::raw(if ceiling.is_some() {
        format!(
            "Likely {}; at most {}; session remaining {}.",
            prices[0], prices[1], prices[2]
        )
    } else {
        "Tournament ceiling unavailable. Enter goes back.".into()
    })];
    lines.extend(menu.title.iter().map(|line| {
        // The header already presents the exact capped quote. Keep the
        // uncapped comparison from the disclosure without repeating Likely.
        if let Some((_, maximum)) = line.split_once("; uncapped maximum ")
            && line.starts_with("Likely ")
        {
            Line::raw(format!("Uncapped maximum {maximum}"))
        } else {
            Line::raw(line.clone())
        }
    }));
    for (index, option) in menu.options.iter().enumerate() {
        lines.push(Line::styled(
            format!(
                "{} [{}] {}{}{}",
                if index == menu.selected { ">" } else { " " },
                if option.key == 'y' && Some(option.action) == app.now_what.confirmation {
                    'Y'
                } else {
                    option.key
                },
                option.label,
                option
                    .price
                    .as_ref()
                    .map(|p| format!(" · {p}"))
                    .unwrap_or_default(),
                if index == if allowed { 0 } else { menu.exit } {
                    " (recommended)"
                } else {
                    ""
                }
            ),
            if index == menu.selected {
                theme.selected()
            } else {
                theme.chrome()
            },
        ));
    }
    let longest = lines
        .iter()
        .map(ToString::to_string)
        .flat_map(|line| {
            line.split_whitespace()
                .filter(|word| word.contains('$'))
                .map(UnicodeWidthStr::width)
                .collect::<Vec<_>>()
        })
        .max()
        .unwrap_or(0);
    let needed_width = longest
        .saturating_add(usize::from(area.width.saturating_sub(body.width)))
        .max(usize::from(crate::layout::MIN_WIDTH))
        .min(usize::from(u16::MAX)) as u16;
    let paragraph = Paragraph::new(lines).wrap(Wrap { trim: false });
    let rows = paragraph.line_count(body.width.max(1));
    if app.followup_disclosure_id().is_none()
        || area.width < needed_width
        || area.height < crate::layout::MIN_HEIGHT
        || rows > usize::from(body.height)
    {
        let height = rows
            .saturating_add(usize::from(area.height.saturating_sub(body.height)) + 1)
            .max(usize::from(crate::layout::MIN_HEIGHT))
            .min(usize::from(u16::MAX));
        let body = crate::wizard::frame(
            theme,
            area,
            buffer,
            if free {
                "Free quote needs more room"
            } else {
                "Paid quote needs more room"
            },
            &[("Enter/Esc/q", "Back (recommended)"), ("F1", "Help")],
        );
        Paragraph::new(format!("Window needs {needed_width}×{height} to show the complete quote. Resize to read it before approving."))
            .wrap(Wrap{trim:false}).render(body,buffer);
        return false;
    }
    let body = crate::wizard::frame(
        theme,
        area,
        buffer,
        if free {
            "Review the free follow-up quote"
        } else {
            "Review the paid follow-up quote"
        },
        &footer,
    );
    paragraph.render(body, buffer);
    true
}
