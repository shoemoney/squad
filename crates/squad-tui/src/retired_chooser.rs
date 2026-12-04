//! Pre-open retirement review. This module never sends model requests itself.
//!
//! The host supplies metadata-only alias resolution and atomic roster persistence.
//! A room must remain closed until `review` returns `Ready`. Confirmed choices are
//! saved individually; leaving midway keeps those choices, as stated on screen.
mod terminal;
pub(crate) use terminal::review_startup;
pub use terminal::{PreparedRetirement, open_session, review};

use crate::session::RoomFuture;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{Block, Paragraph, Widget, Wrap},
};
use squad_protocol::SquadConfig;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::atomic::{AtomicBool, Ordering},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PriceClass {
    Free,
    Cheap,
    Mid,
    Premium,
    Unknown,
}
impl PriceClass {
    pub fn label(self) -> &'static str {
        match self {
            Self::Free => "Free",
            Self::Cheap => "Cheap",
            Self::Mid => "Mid-price",
            Self::Premium => "Premium",
            Self::Unknown => "Unknown price",
        }
    }
    fn can_recommend(self, original: Self) -> bool {
        self != Self::Unknown && original != Self::Unknown && self <= original
    }
}
#[derive(Clone, Debug)]
pub struct ModelChoice {
    pub id: String,
    pub class: PriceClass,
}
#[derive(Clone, Debug)]
pub struct Inventory {
    /// Includes retired metadata when available, to retain the original class.
    pub models: Vec<ModelChoice>,
    /// Exact configured alias -> current concrete ID. Resolve before any ping.
    pub aliases: BTreeMap<String, String>,
    /// Catalog-provided successor; absence never invents a replacement.
    pub replacements: BTreeMap<String, String>,
    /// Configured concrete IDs absent from a successful provider listing.
    pub unavailable_models: BTreeSet<String>,
    /// Only durable, explicit proof authorizations accepted by the runtime gate.
    pub approved_keeps: BTreeSet<String>,
    /// None means the backend can account for proof AND authorize runtime Keep.
    pub keep_unavailable: Option<String>,
    /// Existing proof budget, shown before explicit consent; never inferred by UI.
    pub proof_budget_usd: Option<f64>,
}
impl Default for Inventory {
    fn default() -> Self {
        Self {
            models: Vec::new(),
            aliases: BTreeMap::new(),
            replacements: BTreeMap::new(),
            unavailable_models: BTreeSet::new(),
            approved_keeps: BTreeSet::new(),
            proof_budget_usd: None,
            keep_unavailable: Some(
                "provider proof and runtime authorization are unavailable".into(),
            ),
        }
    }
}
/// Receipt returned only after an explicitly requested, accounted proof succeeds.
#[derive(Clone, Debug)]
pub struct KeepProof {
    pub model: String,
    pub receipt: String,
}
/// Implemented by the host that owns the saved roster and runtime retirement gate.
/// No implementation may call a retired model from `inspect` or `commit`.
pub trait RetirementBackend: Send + Sync {
    fn inspect<'a>(&'a self, config: &'a SquadConfig) -> RoomFuture<'a, Result<Inventory, String>>;
    /// The user has explicitly approved the displayed model and price class.
    /// Failure/cancellation must settle accounting and must not authorize Keep.
    fn prove<'a>(
        &'a self,
        config: &'a SquadConfig,
        model: &'a str,
        max_usd: f64,
    ) -> RoomFuture<'a, Result<KeepProof, String>>;
    /// Atomically persist the roster and, for Keep, its proof authorization.
    /// On error leave both unchanged. Never accept a receipt for another model.
    fn commit<'a>(
        &'a self,
        config: &'a SquadConfig,
        proof: Option<&'a KeepProof>,
    ) -> RoomFuture<'a, Result<(), String>>;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Ready,
    Cancelled,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision {
    Replace(String),
    Remove,
    Keep,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    None,
    Cancel,
    Confirm(Decision),
}
#[derive(Clone, Debug)]
struct RetiredModel {
    id: String,
    configured: Vec<String>,
    class: PriceClass,
    reason: String,
}
#[derive(Clone, Debug)]
enum Page {
    Choices,
    Models { query: String },
    Proof,
}
/// Deterministic keyboard journey; no mutation reaches the live roster until saved.
#[derive(Clone)]
pub struct RetirementChooser {
    config: SquadConfig,
    inventory: Inventory,
    retired: Vec<RetiredModel>,
    index: usize,
    minimum_seats: usize,
    selected: usize,
    page: Page,
    pub notice: Option<String>,
}
impl RetirementChooser {
    pub fn new(config: &SquadConfig, mut inventory: Inventory, minimum_seats: usize) -> Self {
        inventory.models.sort_by(|a, b| a.id.cmp(&b.id));
        inventory.models.dedup_by(|a, b| a.id == b.id);
        let mut retired: Vec<RetiredModel> = Vec::new();
        for configured in config
            .agents
            .iter()
            .map(|a| &a.model)
            .chain(std::iter::once(&config.judge.model))
        {
            let concrete = inventory.aliases.get(configured).unwrap_or(configured);
            // A retired alias itself also needs a decision, even if its target changed.
            let id = if squad_agents::catalog::retirement::reason(configured).is_some() {
                configured
            } else {
                concrete
            };
            let Some(reason) = squad_agents::catalog::retirement::reason(id).or_else(|| {
                inventory.unavailable_models.contains(id).then(|| {
                    "OpenRouter no longer lists this saved model. Esc cancels review.".to_owned()
                })
            }) else {
                continue;
            };
            if inventory.approved_keeps.contains(id) {
                continue;
            }
            if let Some(group) = retired.iter_mut().find(|g| &g.id == id) {
                if !group.configured.contains(configured) {
                    group.configured.push(configured.clone());
                }
            } else {
                let class = inventory
                    .models
                    .iter()
                    .find(|m| &m.id == id)
                    .map_or(PriceClass::Unknown, |m| m.class);
                retired.push(RetiredModel {
                    id: id.clone(),
                    configured: vec![configured.clone()],
                    class,
                    reason,
                });
            }
        }
        let mut chooser = Self {
            config: config.clone(),
            inventory,
            retired,
            index: 0,
            minimum_seats,
            selected: 0,
            page: Page::Choices,
            notice: None,
        };
        chooser.selected = chooser.recommended();
        chooser
    }
    pub fn config(&self) -> &SquadConfig {
        &self.config
    }
    pub fn complete(&self) -> bool {
        self.index == self.retired.len()
    }
    pub fn current_model(&self) -> Option<&str> {
        self.retired.get(self.index).map(|r| r.id.as_str())
    }
    fn current(&self) -> &RetiredModel {
        &self.retired[self.index]
    }
    fn current_models(&self) -> Vec<&ModelChoice> {
        self.inventory
            .models
            .iter()
            .filter(|m| {
                squad_agents::catalog::retirement::reason(&m.id).is_none()
                    && !self.inventory.aliases.contains_key(&m.id)
            })
            .collect()
    }
    fn suggestion(&self) -> Option<&ModelChoice> {
        let id = self.inventory.replacements.get(&self.current().id)?;
        self.current_models().into_iter().find(|m| &m.id == id)
    }
    fn recommended(&self) -> usize {
        if self.complete() {
            return 0;
        }
        if self
            .suggestion()
            .is_some_and(|m| m.class.can_recommend(self.current().class))
        {
            0
        } else {
            1
        }
    }
    fn affected_seats(&self) -> Vec<String> {
        let group = self.current();
        let mut seats: Vec<_> = self
            .config
            .agents
            .iter()
            .filter(|a| group.configured.contains(&a.model))
            .map(|a| a.nick.to_string())
            .collect();
        if group.configured.contains(&self.config.judge.model) {
            seats.push("judge".into());
        }
        seats
    }
    fn remove_reason(&self) -> Option<String> {
        let group = self.current();
        if group.configured.contains(&self.config.judge.model) {
            return Some("the judge is required".into());
        }
        let remaining = self
            .config
            .agents
            .iter()
            .filter(|a| !group.configured.contains(&a.model))
            .count();
        (remaining < self.minimum_seats).then(|| {
            format!(
                "this mode needs {} seats; only {remaining} would remain",
                self.minimum_seats
            )
        })
    }
    fn keep_reason(&self) -> Option<String> {
        self.inventory.keep_unavailable.clone().or_else(|| {
            if self.current().class == PriceClass::Unknown {
                Some("current proof pricing is unknown".into())
            } else if !self
                .inventory
                .proof_budget_usd
                .is_some_and(|v| v.is_finite() && v >= 0.0)
            {
                Some("no valid explicit proof budget is available".into())
            } else if self.current().class != PriceClass::Free
                && self.inventory.proof_budget_usd == Some(0.0)
            {
                Some("paid proof needs a positive explicit budget".into())
            } else {
                None
            }
        })
    }
    fn matching_models(&self, query: &str) -> Vec<&ModelChoice> {
        let query = query.to_lowercase();
        self.current_models()
            .into_iter()
            .filter(|m| m.id.to_lowercase().contains(&query))
            .collect()
    }
    fn model_default(&self, query: &str) -> usize {
        self.matching_models(query)
            .iter()
            .position(|m| m.class.can_recommend(self.current().class))
            .map_or(0, |i| i + 1)
    }
    pub fn key(&mut self, key: KeyEvent) -> Action {
        if self.complete() || key.kind != KeyEventKind::Press {
            return Action::None;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return Action::Cancel;
        }
        if key.code == KeyCode::Esc {
            if matches!(self.page, Page::Choices) {
                return Action::Cancel;
            }
            self.page = Page::Choices;
            self.selected = self.recommended();
            self.notice = None;
            return Action::None;
        }
        let count = match &self.page {
            Page::Choices => 4,
            Page::Proof => 2,
            Page::Models { query } => self.matching_models(query).len() + 1,
        };
        match key.code {
            KeyCode::Up => self.selected = (self.selected + count - 1) % count,
            KeyCode::Down => self.selected = (self.selected + 1) % count,
            KeyCode::Char(c) if matches!(self.page, Page::Choices) && ('1'..='4').contains(&c) => {
                self.selected = c as usize - '1' as usize
            }
            KeyCode::Char(c) if !c.is_control() => {
                if let Page::Models { query } = &mut self.page {
                    query.push(c);
                    let query = query.clone();
                    self.selected = self.model_default(&query);
                }
            }
            KeyCode::Backspace => {
                if let Page::Models { query } = &mut self.page {
                    query.pop();
                    let query = query.clone();
                    self.selected = self.model_default(&query);
                }
            }
            KeyCode::Enter => match &self.page {
                Page::Choices => match self.selected {
                    0 => {
                        if let Some(model) = self.suggestion() {
                            return Action::Confirm(Decision::Replace(model.id.clone()));
                        }
                    }
                    1 => {
                        self.page = Page::Models {
                            query: String::new(),
                        };
                        self.selected = self.model_default("");
                    }
                    2 => {
                        if self.remove_reason().is_none() {
                            return Action::Confirm(Decision::Remove);
                        }
                    }
                    3 if self.keep_reason().is_none() => {
                        self.page = Page::Proof;
                        self.selected = 0;
                    }
                    _ => (),
                },
                Page::Models { query } => {
                    if self.selected == 0 {
                        self.page = Page::Choices;
                        self.selected = self.recommended();
                    } else if let Some(model) = self.matching_models(query).get(self.selected - 1) {
                        return Action::Confirm(Decision::Replace(model.id.clone()));
                    }
                }
                Page::Proof => {
                    if self.selected == 0 {
                        self.page = Page::Choices;
                        self.selected = self.recommended();
                    } else {
                        return Action::Confirm(Decision::Keep);
                    }
                }
            },
            _ => (),
        }
        Action::None
    }
    /// Save before updating the displayed/live roster. A failed save stays here.
    pub async fn confirm(
        &mut self,
        decision: Decision,
        backend: &dyn RetirementBackend,
    ) -> Result<(), String> {
        self.confirm_cancellable(decision, backend, &AtomicBool::new(false))
            .await
    }
    async fn confirm_cancellable(
        &mut self,
        decision: Decision,
        backend: &dyn RetirementBackend,
        cancelled: &AtomicBool,
    ) -> Result<(), String> {
        if self.complete() {
            return Err("Retirement review is already complete.".into());
        }
        if cancelled.load(Ordering::Acquire) {
            return Err("Review cancelled before saving or proving.".into());
        }
        let group = self.current();
        let mut next = self.config.clone();
        let proof = match &decision {
            Decision::Replace(id) => {
                if !self.current_models().iter().any(|m| &m.id == id) {
                    return Err("Choose a current concrete model.".into());
                }
                for agent in &mut next.agents {
                    if group.configured.contains(&agent.model) {
                        agent.model = id.clone();
                    }
                }
                if group.configured.contains(&next.judge.model) {
                    next.judge.model = id.clone();
                }
                None
            }
            Decision::Remove => {
                if let Some(reason) = self.remove_reason() {
                    return Err(reason);
                }
                next.agents.retain(|a| !group.configured.contains(&a.model));
                next.judge
                    .conflict_fallbacks
                    .retain(|nick| next.agents.iter().any(|a| &a.nick == nick));
                None
            }
            Decision::Keep => {
                if !matches!(self.page, Page::Proof) || self.selected != 1 {
                    return Err("Keep requires explicit proof consent.".into());
                }
                if let Some(reason) = self.keep_reason() {
                    return Err(reason);
                }
                let proof = backend
                    .prove(
                        &next,
                        &group.id,
                        self.inventory.proof_budget_usd.unwrap_or(0.0),
                    )
                    .await?;
                if proof.model != group.id || proof.receipt.trim().is_empty() {
                    return Err("Proof did not authorize this retired model. Nothing saved.".into());
                }
                Some(proof)
            }
        };
        if cancelled.load(Ordering::Acquire) {
            return Err(
                "Review cancelled. Any proof accounting is settled; no roster change saved.".into(),
            );
        }
        backend.commit(&next, proof.as_ref()).await?;
        self.config = next;
        self.index += 1;
        self.page = Page::Choices;
        self.selected = self.recommended();
        self.notice = None;
        Ok(())
    }
    fn row(&self, index: usize, recommended: usize, label: String) -> String {
        format!(
            "{} {}. {}{}",
            if index == self.selected {
                "> selected"
            } else {
                "          "
            },
            index + 1,
            label,
            if index == recommended {
                " [recommended]"
            } else {
                ""
            }
        )
    }
    pub fn render(&self, area: Rect, buffer: &mut Buffer) {
        if self.complete() {
            return;
        }
        let group = self.current();
        let mut lines = vec![
            format!(
                "{} model · {} of {}",
                if self.inventory.unavailable_models.contains(&group.id) {
                    "Unavailable"
                } else {
                    "Retired"
                },
                self.index + 1,
                self.retired.len()
            ),
            format!("{} [{}]", group.id, group.class.label()),
            format!("Saved binding: {}", group.configured.join(", ")),
            format!("Affected seats: {}", self.affected_seats().join(", ")),
            group.reason.clone(),
            String::new(),
        ];
        match &self.page {
            Page::Choices => {
                let suggested = self.suggestion();
                let swap = suggested.map_or_else(|| "Swap to suggested replacement — unavailable: catalog has no current suggestion".into(), |m| format!("Swap to {} [{}]",m.id,m.class.label()));
                let affected = self.affected_seats();
                let removal_label = format!(
                    "Continue without {} {} ({})",
                    affected.len(),
                    if affected.len() == 1 { "seat" } else { "seats" },
                    affected.join(", ")
                );
                let removal = self.remove_reason().map_or_else(
                    || removal_label.clone(),
                    |r| format!("{removal_label} — unavailable: {r}"),
                );
                let keep = self.keep_reason().as_ref().map_or_else(
                    || "Keep — review explicit proof first".into(),
                    |r| format!("Keep — unavailable: {r}"),
                );
                for (i, label) in [
                    swap,
                    "Pick another model (type to filter)".into(),
                    removal,
                    keep,
                ]
                .into_iter()
                .enumerate()
                {
                    lines.push(self.row(i, self.recommended(), label));
                }
                if let Some(model) = suggested
                    && !model.class.can_recommend(group.class)
                {
                    let reason = if group.class == PriceClass::Unknown {
                        "the original price class is unknown".into()
                    } else if model.class == PriceClass::Unknown {
                        "the replacement price class is unknown".into()
                    } else {
                        format!(
                            "{} is costlier than {}",
                            model.class.label(),
                            group.class.label()
                        )
                    };
                    lines.push(format!(
                        "Not recommended: {reason}. The default keeps your price class."
                    ));
                }
            }
            Page::Models { query } => {
                lines.push(format!("Pick another model · Filter: {query}"));
                let models = self.matching_models(query);
                let recommended = self.model_default(query);
                let mut rows = vec![self.row(0, recommended, "Back to retirement choices".into())];
                rows.extend(models.iter().enumerate().map(|(i, m)| {
                    self.row(
                        i + 1,
                        recommended,
                        format!("{} [{}]", m.id, m.class.label()),
                    )
                }));
                let visible = usize::from(area.height.saturating_sub(12)).max(1);
                let start = self.selected.saturating_sub(visible.saturating_sub(1));
                lines.extend(rows.into_iter().skip(start).take(visible));
                if models.is_empty() {
                    lines.push("No current models match. Backspace edits; Esc returns.".into());
                }
            }
            Page::Proof => {
                lines.push(format!(
                    "Keep {} [{}] only after a successful explicit proof.",
                    group.id,
                    group.class.label()
                ));
                lines.push(format!("Explicit proof limit: ${:.6}. Proof may make billed calls in this price class. Existing accounting applies. Failure keeps the roster closed.", self.inventory.proof_budget_usd.unwrap_or(0.0)));
                lines.push(self.row(0, 0, "Back without proof".into()));
                lines.push(self.row(
                    1,
                    0,
                    format!(
                        "Run explicit proof and keep {} [{}]",
                        group.id,
                        group.class.label()
                    ),
                ));
            }
        }
        if let Some(notice) = &self.notice {
            lines.push(String::new());
            lines.push(notice.clone());
        }
        let block = Block::bordered().title("Roster retirement review");
        let inner = block.inner(area);
        block.render(area, buffer);
        let footer = format!(
            "{} confirmed choice(s) already saved. Esc leaves remaining bindings unchanged; room stays closed.\nUp/Down selects · Enter confirms selected row · Esc goes back · Ctrl+C leaves",
            self.index
        );
        let footer_widget = Paragraph::new(footer).wrap(Wrap { trim: false });
        let footer_height = (footer_widget.line_count(inner.width) as u16).min(inner.height);
        let body = Rect {
            height: inner.height.saturating_sub(footer_height),
            ..inner
        };
        let footer_area = Rect {
            y: inner.y + body.height,
            height: footer_height,
            ..inner
        };
        let selected_line = lines
            .iter()
            .position(|line| line.starts_with("> selected"))
            .unwrap_or(0);
        let before_selected = if selected_line == 0 {
            0
        } else {
            Paragraph::new(lines[..selected_line].join("\n"))
                .wrap(Wrap { trim: false })
                .line_count(body.width)
        };
        let selected_height = Paragraph::new(lines[selected_line].as_str())
            .wrap(Wrap { trim: false })
            .line_count(body.width);
        let scroll = (before_selected + selected_height).saturating_sub(usize::from(body.height));
        Paragraph::new(crate::markdown::sanitize(&lines.join("\n")))
            .wrap(Wrap { trim: false })
            .scroll((scroll.min(usize::from(u16::MAX)) as u16, 0))
            .render(body, buffer);
        footer_widget.render(footer_area, buffer);
    }
}
