//! Exact setup scan authority. Display quotes never authorize a provider request.
use squad_agents::{
    openrouter::{OpenRouterClient, ProbeRequest},
    resolver::{PinnedModel, ResolutionSnapshot},
};
use squad_core::admission::*;
use squad_core::{
    ping::{PingReport, PingResult},
    room::RoomError,
};
use squad_protocol::{ErrorCode, config::SquadConfig};
use std::time::{Duration, Instant};

pub(super) type PaintedScan = (String, Option<String>);

pub(super) struct ScanAdmission {
    db: rusqlite::Connection,
    store: squad_store::Store,
    run: RunBudget,
    id: String,
    job: JobContract,
    calls: Vec<DispatchContract>,
    prepared: Vec<String>,
    policy: AdmissionPolicy,
    review: Option<ReviewQuote>,
    ready: bool,
    funded_quote: Option<Quote>,
    refusal: Option<String>,
    _lock: Option<squad_store::room_lock::RoomLock>,
    snapshot: ResolutionSnapshot,
    #[cfg(test)]
    pub fault: Option<u8>,
}
fn error(value: impl std::fmt::Display) -> String {
    value.to_string()
}
impl ScanAdmission {
    pub fn prepare(config: &SquadConfig, snapshot: &ResolutionSnapshot) -> Result<Self, String> {
        std::fs::create_dir_all(&config.data_dir).map_err(error)?;
        let lock = squad_store::room_lock::RoomLock::acquire(&config.data_dir.join("main.lock"))
            .map_err(error)?;
        let path = config.data_dir.join("squad.db");
        let store = squad_store::Store::open(&path).map_err(error)?;
        let mut db = rusqlite::Connection::open(path).map_err(error)?;
        squad_store::schema::configure(&db).map_err(error)?;
        restore_admission(&mut db).map_err(|e| e.message().to_owned())?;
        let tx = db.transaction().map_err(error)?;
        for model in snapshot.catalog.models.values() {
            tx.execute("INSERT INTO catalog(slug,context_length,max_output,pricing_json,supported_params_json,fetched_at) VALUES(?,?,?,?,?,?) ON CONFLICT(slug) DO UPDATE SET context_length=excluded.context_length,max_output=excluded.max_output,pricing_json=excluded.pricing_json,supported_params_json=excluded.supported_params_json,fetched_at=excluded.fetched_at",rusqlite::params![model.id,model.context_length,model.output_limit,model.pricing.to_string(),serde_json::to_string(&model.supported_parameters).map_err(error)?,chrono::Utc::now().to_rfc3339()]).map_err(error)?;
        }
        tx.commit().map_err(error)?;
        let id = format!("setup-scan:{}", squad_protocol::EventId::new());
        let mut calls = vec![];
        for (seat_index, seat) in snapshot
            .members
            .iter()
            .chain(std::iter::once(&snapshot.judge))
            .enumerate()
        {
            let Some(model) = seat.model.as_ref() else {
                continue;
            };
            let effort = model.lowest_reasoning_effort();
            let ping_tokens =
                (if model.supports_reasoning() { 2048 } else { 16 }).min(model.output_limit);
            let requests = [
                ProbeRequest::ping(&model.id, ping_tokens, effort),
                ProbeRequest::contest(
                    &model.id,
                    squad_agents::readiness::Probe::Ballot.prompt(),
                    squad_agents::readiness::TOKENS.min(model.output_limit),
                    effort,
                ),
                ProbeRequest::contest(
                    &model.id,
                    &format!(
                        "Repair reminder: return only the exact JSON contract, no markdown. {}",
                        squad_agents::readiness::Probe::Ballot.prompt()
                    ),
                    squad_agents::readiness::TOKENS.min(model.output_limit),
                    effort,
                ),
            ];
            for (attempt, request) in requests.into_iter().enumerate() {
                calls.push(
                    DispatchContract::build_nonstream(
                        &db,
                        NonstreamSpec {
                            job_id: id.clone(),
                            scope: format!("seat:{seat_index}:attempt:{attempt}"),
                            request: request.map_err(error)?,
                        },
                    )
                    .map_err(|e| e.message().to_owned())?,
                );
            }
        }
        let job = JobContract::build(calls.clone()).map_err(|e| e.message().to_owned())?;
        let policy = AdmissionPolicy {
            daily_limit_micros: ceiling_from_usd(config.budget.daily_max_usd)
                .map_err(|e| e.message().to_owned())?,
            confirmation_threshold_micros: ceiling_from_usd(config.budget.debate_confirm_usd)
                .map_err(|e| e.message().to_owned())?,
            force_review: false,
        };
        let run = RunBudget::open(&mut db, &id, Some(policy.daily_limit_micros))
            .map_err(|e| e.message().to_owned())?;
        let mut scan = Self {
            db,
            store,
            run,
            id,
            job,
            calls,
            prepared: vec![],
            policy,
            review: None,
            ready: false,
            funded_quote: None,
            refusal: None,
            _lock: Some(lock),
            snapshot: snapshot.clone(),
            #[cfg(test)]
            fault: None,
        };
        scan.evaluate(None)?;
        Ok(scan)
    }
    fn evaluate(&mut self, approval: Option<ApprovalToken>) -> Result<(), String> {
        match decide_admission(
            &mut self.db,
            &mut self.run,
            AdmissionRequest::Job(self.job.clone()),
            &self.policy,
            approval,
        ) {
            AdmissionDecision::Run(permit) => {
                self.funded_quote = Some(permit.quote().clone());
                self.ready = true;
                self.review = None;
                Ok(())
            }
            AdmissionDecision::NeedsApproval { review, .. } => {
                self.ready = false;
                self.review = Some(review);
                Ok(())
            }
            AdmissionDecision::Refuse(reason) => {
                self.ready = false;
                self.refusal = Some(reason.message().to_owned());
                Ok(())
            }
        }
    }
    pub fn requires_approval(&self) -> bool {
        self.review.is_some() || self.refusal.is_some()
    }
    pub fn quote_text(&self) -> Result<String, String> {
        if let Some(reason) = &self.refusal {
            return Ok(format!("Paid scan refused: {reason}"));
        }
        let fallback;
        let quote = if let Some(review) = &self.review {
            review.quote()
        } else if let Some(quote) = &self.funded_quote {
            quote
        } else {
            fallback = quote_only(&self.db, &AdmissionRequest::Job(self.job.clone()))
                .map_err(|e| e.message().to_owned())?;
            &fallback
        };
        let micros = quote.upper_bound_micros();
        Ok(format!(
            "Exact scan maximum: ${}.{:06}. Includes each separately quoted ping and up to two ballot checks per role; unused checks are released. Session limit: ${:.2}.",
            micros / 1_000_000,
            micros % 1_000_000,
            self.policy.daily_limit_micros as f64 / 1_000_000.
        ))
    }
    pub(super) fn quote_identity(&self) -> Option<PaintedScan> {
        if self.refused() {
            return None;
        }
        if let Some(review) = &self.review {
            Some((
                review.quote().fingerprint().to_owned(),
                Some(review.receipt_id().to_owned()),
            ))
        } else {
            self.funded_quote
                .as_ref()
                .map(|quote| (quote.fingerprint().to_owned(), None))
        }
    }

    pub(super) fn painted_quote(
        &self,
        area: ratatui::layout::Rect,
        buffer: &ratatui::buffer::Buffer,
    ) -> Option<PaintedScan> {
        // Leave room for the choices, price, and way out as a usable group.
        if area.height < 8 {
            return None;
        }
        let text = self.quote_text().ok()?;
        let maximum = text.split_once(". Includes")?.0;
        let has = |label: &str| {
            (area.y..area.bottom()).any(|y| {
                let row: String = (area.x..area.right())
                    .map(|x| buffer[(x, y)].symbol())
                    .collect();
                row.contains(label)
            })
        };
        if has(maximum)
            && has("Free scan: $0.00")
            && (has("Approve this exact paid scan")
                || (has("Optional paid scan (billed)")
                    && has("Enter/f Check free models")
                    && has("recommended; no charge"))
                || has("Include paid models for this saved room (recommended)"))
        {
            self.quote_identity()
        } else {
            None
        }
    }

    pub fn refused(&self) -> bool {
        self.refusal.is_some()
    }
    pub fn render(
        &mut self,
        theme: &squad_tui::theme::Theme,
        area: ratatui::layout::Rect,
        buffer: &mut ratatui::buffer::Buffer,
        include_paid: bool,
    ) -> Result<(), String> {
        use ratatui::widgets::{Paragraph, Widget, Wrap};
        let quote = match self.quote_text() {
            Ok(quote) => quote,
            Err(reason) => {
                self.ready = false;
                self.refusal = Some(reason.clone());
                format!(
                    "Quote unavailable: {reason}. No checks will be sent; refresh prices or go Back."
                )
            }
        };
        if self.refusal.is_some() {
            let body = squad_tui::wizard::frame(
                theme,
                area,
                buffer,
                "Paid scan unavailable",
                if include_paid {
                    &[
                        ("Enter/Esc/q", "Back"),
                        ("f", "Free scan"),
                        ("F1/?", "Help"),
                    ]
                } else {
                    &[
                        ("Enter/f", "Free scan"),
                        ("Esc/q", "Back"),
                        ("F1/?", "Help"),
                    ]
                },
            );
            let choices = if include_paid {
                "> [Enter/Esc/q] Back (recommended)\n  [f] Free scan: $0.00"
            } else {
                "> [Enter/f] Free scan: $0.00 (recommended)\n  [Esc/q] Back"
            };
            Paragraph::new(format!("{choices}\n\n{quote}"))
                .wrap(Wrap { trim: false })
                .render(body, buffer);
        } else {
            render_review(theme, area, buffer, &quote);
        }
        Ok(())
    }
    pub fn start_key(&mut self, key: crossterm::event::KeyCode) -> Result<bool, String> {
        if self.refusal.is_some() {
            return Ok(false);
        }
        match key {
            crossterm::event::KeyCode::Enter if self.requires_approval() => Ok(false),
            crossterm::event::KeyCode::Enter => Ok(self.ready),
            crossterm::event::KeyCode::Char('a') => {
                if !self.ready {
                    self.approve()?;
                }
                Ok(self.ready)
            }
            _ => Ok(false),
        }
    }
    pub fn approve(&mut self) -> Result<(), String> {
        let token = self
            .review
            .take()
            .map(|review| review.accept(&self.db))
            .transpose()
            .map_err(|e| e.message().to_owned())?;
        self.evaluate(token)
    }
    pub(super) fn start_painted_event(
        &mut self,
        event: crossterm::event::KeyEvent,
        painted: Option<&PaintedScan>,
    ) -> Result<bool, String> {
        if painted.is_none() || self.quote_identity().as_ref() != painted {
            return Ok(false);
        }
        self.start_event(event)
    }
    pub fn start_event(&mut self, event: crossterm::event::KeyEvent) -> Result<bool, String> {
        if event.kind != crossterm::event::KeyEventKind::Press || !event.modifiers.is_empty() {
            return Ok(false);
        }
        self.start_key(event.code)
    }
    #[cfg(test)]
    fn checkpoint(&self, step: u8) -> Result<(), RoomError> {
        const INJECTED_FAULT: &str = "Injected setup fault";
        if self.fault == Some(step) {
            return Err(RoomError::new(ErrorCode::UNAVAILABLE, INJECTED_FAULT));
        }
        Ok(())
    }
    pub async fn run(
        &mut self,
        config: &SquadConfig,
        progress: &(dyn Fn(&PinnedModel) + Send + Sync),
    ) -> Result<PingReport, RoomError> {
        let fail = |text: String| RoomError::new(ErrorCode::UNAVAILABLE, text);
        if !self.ready {
            return Err(fail("Scan needs explicit approval; no checks sent.".into()));
        }
        let client = OpenRouterClient::from_config(config).map_err(|e| fail(e.to_string()))?;
        let owner = AdmissionOwner::new(self.store.clone(), self.policy.clone());
        let cache_root = config
            .data_dir
            .parent()
            .filter(|p| p.file_name().is_some_and(|n| n == "sessions"))
            .and_then(std::path::Path::parent)
            .unwrap_or(&config.data_dir);
        let cache = squad_store::model_ping::PingCache::open(&cache_root.join("model-ping.db"))
            .map_err(|e| fail(e.to_string()))?;
        let scope = squad_core::ping::cache_scope(config);
        let mut results = vec![];
        for (index, seat) in self
            .snapshot
            .members
            .iter()
            .chain(std::iter::once(&self.snapshot.judge))
            .enumerate()
        {
            let started = Instant::now();
            let mut result = PingResult {
                nick: seat.nick.clone(),
                model: seat
                    .model
                    .as_ref()
                    .map_or_else(|| seat.configured.clone(), |m| m.id.clone()),
                free: seat.free,
                price_known: seat.model.is_some(),
                ok: false,
                detail: seat.error.clone().unwrap_or_default(),
                response: None,
                latency_ms: 0,
                cached_age_seconds: None,
                readiness: None,
            };
            if seat.model.is_some() {
                let now = chrono::Utc::now().timestamp();
                let ping_cached = if !config.ping.force {
                    cache
                        .cached(&scope, &result.model)
                        .map_err(|e| fail(e.to_string()))?
                        .filter(|(at, _)| {
                            now.checked_sub(*at).is_some_and(|age| {
                                age >= 0 && (age as u64) < config.ping.cache_ttl_seconds
                            })
                        })
                } else {
                    None
                };
                let ready_cached = if !config.ping.force {
                    cache
                        .cached(
                            &format!("{scope}:{}", squad_agents::readiness::VERSION),
                            &result.model,
                        )
                        .map_err(|e| fail(e.to_string()))?
                        .and_then(|(at, raw)| {
                            if !(0..squad_agents::readiness::TTL_SECONDS).contains(&(now - at)) {
                                return None;
                            }
                            serde_json::from_str::<squad_agents::readiness::Check>(&raw)
                                .ok()
                                .filter(|check| {
                                    check.catalog_version == squad_agents::readiness::VERSION
                                })
                        })
                } else {
                    None
                };
                for attempt in 0..3 {
                    if attempt == 0
                        && let Some((at, response)) = &ping_cached
                    {
                        result.ok = true;
                        result.response = Some(response.clone());
                        result.cached_age_seconds = Some((now - at) as u64);
                        result.detail = "answered (cached)".into();
                        continue;
                    }
                    if attempt == 1
                        && let Some(check) = &ready_cached
                    {
                        result.readiness = Some(check.clone());
                        break;
                    }

                    if attempt == 0 && !config.ping.enabled {
                        result.ok = true;
                        result.detail = "check skipped".into();
                        continue;
                    }

                    let scope = format!("seat:{index}:attempt:{attempt}");
                    let contract = self
                        .calls
                        .iter()
                        .find(|c| c.scope() == scope)
                        .expect("quoted scan scope")
                        .clone();
                    let permit=match decide_admission(&mut self.db,&mut self.run,AdmissionRequest::Invocation(contract),&self.policy,None) {
                        AdmissionDecision::Run(permit)=>permit,
                        AdmissionDecision::NeedsApproval{..}=>return Err(fail("Scan changed; return and review a fresh quote. No further checks sent.".into())),
                        AdmissionDecision::Refuse(reason)=>return Err(fail(reason.message().into())),
                    };
                    if let Some(id) = permit.start_id() {
                        self.prepared.push(id.to_owned());
                    }
                    // Retain the identity before creating an unpolled future. Drop of
                    // the scan abandons every definitely-unsent start and unused hold.
                    #[cfg(test)]
                    self.checkpoint(1)?;
                    let response = permit
                        .start_nonstreaming(
                            &owner,
                            &client,
                            tokio_util::sync::CancellationToken::new(),
                            Duration::from_secs(config.ping.timeout_seconds),
                        )
                        .await;
                    #[cfg(test)]
                    self.checkpoint(2)?;
                    match response {
                        Err(e) => {
                            result.ok = false;
                            result.detail = probe_failure(&e);
                            break;
                        }
                        Ok(value) => {
                            let text = value["choices"][0]["message"]["content"]
                                .as_str()
                                .unwrap_or("");
                            if attempt == 0 {
                                result.ok = !text.trim().is_empty();
                                result.response = Some(config.openrouter_api_key.redact(text));
                                result.detail = if result.ok {
                                    "answered".into()
                                } else {
                                    "Empty ping reply".into()
                                };
                                if !result.ok {
                                    break;
                                }
                            } else {
                                use squad_agents::readiness::{Check, Probe, Readiness, VERSION};
                                let mut status = Probe::Ballot.classify(text);
                                if attempt == 2 && status != Readiness::NotReady {
                                    status = Readiness::Shaky;
                                }
                                result.readiness = Some(Check {
                                    status,
                                    reason: if status == Readiness::NotReady {
                                        "Ballot output failed schema or label validation".into()
                                    } else {
                                        "Strict ballot JSON and labels passed".into()
                                    },
                                    catalog_version: VERSION.into(),
                                    checked_at: chrono::Utc::now().timestamp(),
                                });
                                if status != Readiness::NotReady {
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            #[cfg(test)]
            self.checkpoint(3)?;
            let now = chrono::Utc::now().timestamp();
            if result.ok
                && result.cached_age_seconds.is_none()
                && let Some(response) = &result.response
            {
                cache
                    .save(&scope, &result.model, now, response)
                    .map_err(|e| fail(e.to_string()))?;
            }
            if let Some(check) = &result.readiness {
                cache
                    .save(
                        &format!("{scope}:{}", squad_agents::readiness::VERSION),
                        &result.model,
                        now,
                        &serde_json::to_string(check).map_err(|e| fail(e.to_string()))?,
                    )
                    .map_err(|e| fail(e.to_string()))?;
            }
            result.latency_ms = started.elapsed().as_millis().try_into().unwrap_or(u64::MAX);
            let mut completed = seat.clone();
            if !result.ok {
                completed.error = Some(result.detail.clone());
                completed.model = None;
            }
            progress(&completed);
            results.push(result);
        }
        #[cfg(test)]
        self.checkpoint(4)?;
        owner
            .flush_cleanup()
            .map_err(|e| fail(e.message().into()))?;
        // Preserve the same historical price-class facts as setup's existing
        // resolver. These are choices, never quote receipts or send authority.
        let mut snapshot = serde_json::to_value(&self.snapshot).map_err(|e| fail(e.to_string()))?;
        let choices=self.snapshot.members.iter().chain(std::iter::once(&self.snapshot.judge)).map(|seat| {
            (seat.nick.clone(),serde_json::json!({seat.configured.clone():seat.model.as_ref().is_some_and(|model|!model.is_free())}))
        }).collect::<serde_json::Map<_,_>>();
        snapshot["roomProbeChoices"] = choices.into();
        #[cfg(test)]
        self.checkpoint(5)?;
        self.db.execute_batch("CREATE TABLE IF NOT EXISTS startup_resolution (id INTEGER PRIMARY KEY CHECK(id=1), snapshot_json TEXT NOT NULL CHECK(json_valid(snapshot_json))) STRICT").map_err(|e|fail(e.to_string()))?;
        self.db
            .execute(
                "INSERT OR REPLACE INTO startup_resolution VALUES(1,?)",
                [snapshot.to_string()],
            )
            .map_err(|e| fail(e.to_string()))?;
        #[cfg(test)]
        self.checkpoint(6)?;
        abandon_job(&mut self.db, &self.id, &self.id).map_err(|e| fail(e.message().into()))?;
        self._lock.take();
        self.ready = false;
        Ok(PingReport {
            models: results,
            notice: None,
        })
    }
}
impl Drop for ScanAdmission {
    fn drop(&mut self) {
        for id in &self.prepared {
            let _ = abandon_prepared(&mut self.db, id);
        }
        let _ = abandon_job(&mut self.db, &self.id, &self.id);
    }
}

pub(super) fn render_free_consent(
    theme: &squad_tui::theme::Theme,
    area: ratatui::layout::Rect,
    buffer: &mut ratatui::buffer::Buffer,
) {
    use ratatui::widgets::{Paragraph, Widget};
    let body = squad_tui::wizard::frame(
        theme,
        area,
        buffer,
        "Squad setup · 2 of 3 · Scan models before choosing",
        &[
            ("Enter/f", "Free scan"),
            ("Esc/q", "Back"),
            ("F1/?", "Help"),
        ],
    );
    Paragraph::new("> [Enter/f] Free scan: $0.00 (recommended)\n  [Esc/q] Back\n\nNo paid models are available to check.")
        .render(body, buffer);
}

/// The controls painted when the paid quote does not fit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ClippedConsent {
    ResizeOnly,
    Compact,
    Full,
}

pub(super) fn render_resize_consent(
    area: ratatui::layout::Rect,
    buffer: &mut ratatui::buffer::Buffer,
    include_paid: bool,
) -> ClippedConsent {
    use ratatui::widgets::{Clear, Paragraph, Widget, Wrap};
    Clear.render(area, buffer);
    if area.width < 42 || area.height < 4 {
        let text = match (area.width, area.height, include_paid) {
            (20.., 2.., true) => "> Back (recommended)\n↵/Esc Back · Resize",
            (20.., 2.., false) => "> Free (recommended)\n↵ Esc Back · Resize",
            (17.., 0..=1, _) => "Resize · Esc Back",
            (_, 0..=1, _) => "Resize / Esc",
            _ => "Resize window\nEsc Back",
        };
        Paragraph::new(text).render(area, buffer);
        return if area.width >= 20 && area.height >= 2 {
            ClippedConsent::Compact
        } else {
            ClippedConsent::ResizeOnly
        };
    }
    let choices = if include_paid {
        "> [Enter/Esc/q] Back (recommended)
  [f] Free scan: $0.00"
    } else {
        "> [Enter/f] Free scan: $0.00 (recommended)
  [Esc/q] Back"
    };
    Paragraph::new(format!(
        "{choices}
Make the window taller or wider to read the paid scan maximum.
[F1/?] Help"
    ))
    .wrap(Wrap { trim: false })
    .render(area, buffer);
    ClippedConsent::Full
}

pub(super) fn render_review(
    theme: &squad_tui::theme::Theme,
    area: ratatui::layout::Rect,
    buffer: &mut ratatui::buffer::Buffer,
    quote: &str,
) {
    use ratatui::widgets::{Paragraph, Widget, Wrap};
    let body = squad_tui::wizard::frame(
        theme,
        area,
        buffer,
        "Paid scan needs approval",
        &[
            ("Enter/Esc/q", "Back"),
            ("a", "Approve exact scan"),
            ("f", "Free scan"),
            ("F1/?", "Help"),
        ],
    );
    Paragraph::new(format!("> [Enter/Esc/q] Back (recommended)\n  [a] Approve this exact paid scan\n  [f] Free scan: $0.00\n\n{quote}")).wrap(Wrap{trim:false}).render(body,buffer);
}

// Provider bodies can echo private text. Only fixed classifications and the
// recognized public daily-quota marker belong in setup's report.
fn probe_failure(error: &ProviderStartError) -> String {
    use squad_agents::openrouter::{ProviderFailureKind as Kind, TransportError};
    match error {
        ProviderStartError::Admission(reason) => reason.message().into(),
        ProviderStartError::Transport(TransportError::Failure { kind, .. }) => {
            let reason = if let ProviderStartError::Transport(error) = error {
                error.provider_reason()
            } else {
                None
            };
            match kind {
                Kind::RateLimited | Kind::FreeQuotaExhausted | Kind::InFlightBudget => {
                    let mut text = "rate limited".to_owned();
                    if reason.is_some_and(squad_protocol::free_quota::is_daily_identifier) {
                        text.push_str("; free-models-per-day account quota reached");
                        if let Some(reset) = reason
                            .and_then(|text| text.rsplit_once("[free-quota-reset-ms="))
                            .and_then(|(_, tail)| tail.split_once(']'))
                            .and_then(|(value, _)| value.parse::<i64>().ok())
                            .filter(|value| *value > 0)
                        {
                            text.push_str(&format!(" [free-quota-reset-ms={reset}]"));
                        }
                    }
                    text
                }
                Kind::BadKey => "no access; check the key".into(),
                Kind::NoCredits => "no access; needs credits".into(),
                Kind::Timeout => "timed out; retry scan".into(),
                Kind::ModelUnavailable => "not found; choose another model".into(),
                _ => "model check failed; retry scan or choose another model".into(),
            }
        }
        _ => "model check failed; retry scan or choose another model".into(),
    }
}

pub(super) fn has_targets(snapshot: &ResolutionSnapshot) -> bool {
    snapshot
        .members
        .iter()
        .chain(std::iter::once(&snapshot.judge))
        .any(|seat| seat.model.is_some())
}
pub(super) fn unavailable_report(
    snapshot: &ResolutionSnapshot,
    progress: &(dyn Fn(&PinnedModel) + Send + Sync),
) -> PingReport {
    let models = snapshot
        .members
        .iter()
        .chain(std::iter::once(&snapshot.judge))
        .map(|seat| {
            progress(seat);
            PingResult {
                nick: seat.nick.clone(),
                model: seat.configured.clone(),
                free: seat.free,
                price_known: false,
                ok: false,
                detail: seat
                    .error
                    .clone()
                    .unwrap_or_else(|| "No priced concrete model; no check was sent".into()),
                response: None,
                latency_ms: 0,
                cached_age_seconds: None,
                readiness: None,
            }
        })
        .collect();
    PingReport {
        models,
        notice: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_paid_targets_offer_only_free_scan_and_back() {
        let theme = super::super::setup_theme(None);
        for (width, height) in [(80, 24), (120, 36)] {
            let area = ratatui::layout::Rect::new(0, 0, width, height);
            let mut buffer = ratatui::buffer::Buffer::empty(area);
            render_free_consent(&theme, area, &mut buffer);
            let screen: String = buffer.content.iter().map(|cell| cell.symbol()).collect();
            assert!(screen.contains("> [Enter/f] Free scan: $0.00 (recommended)"));
            assert!(screen.contains("[Esc/q] Back"));
            assert_eq!(screen.matches("(recommended)").count(), 1);
            assert!(!screen.contains("[a]"));
        }
    }

    #[test]
    fn narrow_consent_keeps_its_default_and_exit_on_screen() {
        let area = ratatui::layout::Rect::new(0, 0, 20, 2);
        for (include_paid, selected) in [(false, "Free"), (true, "Back")] {
            let mut buffer = ratatui::buffer::Buffer::empty(area);
            assert_eq!(
                render_resize_consent(area, &mut buffer, include_paid),
                ClippedConsent::Compact
            );
            let row = |y| -> String { (0..area.width).map(|x| buffer[(x, y)].symbol()).collect() };
            assert!(
                row(0).starts_with(&format!("> {selected} (recommended)")),
                "{}",
                row(0)
            );
            assert!(row(1).contains("Esc Back"), "{}", row(1));
            assert!(row(1).contains("Resize"), "{}", row(1));
        }
    }

    #[test]
    fn resize_notice_keeps_escape_when_the_default_cannot_fit() {
        let area = ratatui::layout::Rect::new(0, 0, 18, 2);
        let mut buffer = ratatui::buffer::Buffer::empty(area);
        assert_eq!(
            render_resize_consent(area, &mut buffer, false),
            ClippedConsent::ResizeOnly
        );
        let screen: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
        assert!(screen.contains("Resize window"));
        assert!(screen.contains("Esc Back"));
    }

    #[test]
    fn daily_kind_requires_a_real_identifier() {
        use squad_agents::openrouter::{ProviderFailureKind, TransportError};
        for reason in [
            "",
            "free-models-per-min",
            "free-models-per-day-high-balance-preview",
        ] {
            let error = ProviderStartError::Transport(TransportError::Failure {
                kind: ProviderFailureKind::FreeQuotaExhausted,
                status: Some(429),
                message: reason.into(),
                raw: String::new(),
            });
            assert!(!probe_failure(&error).contains("free-models-per-day"));
        }
    }
}
