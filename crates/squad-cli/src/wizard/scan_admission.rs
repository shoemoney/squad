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
    refusal: Option<String>,
    _lock: Option<squad_store::room_lock::RoomLock>,
    snapshot: ResolutionSnapshot,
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
            refusal: None,
            _lock: Some(lock),
            snapshot: snapshot.clone(),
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
            AdmissionDecision::Run(_) => {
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
        let quote = quote_only(&self.db, &AdmissionRequest::Job(self.job.clone()))
            .map_err(|e| e.message().to_owned())?;
        Ok(format!(
            "{}Exact scan maximum: ${:.6}. Includes each separately quoted ping and up to two ballot checks per role; unused checks are released.",
            self.refusal
                .as_ref()
                .map(|reason| format!("Paid scan refused: {reason}\n"))
                .unwrap_or_default(),
            quote.upper_bound_micros() as f64 / 1_000_000.
        ))
    }
    pub fn render(
        &self,
        theme: &squad_tui::theme::Theme,
        area: ratatui::layout::Rect,
        buffer: &mut ratatui::buffer::Buffer,
    ) -> Result<(), String> {
        use ratatui::widgets::{Paragraph, Widget, Wrap};
        let quote = self.quote_text()?;
        if self.refusal.is_some() {
            let body = squad_tui::wizard::frame(
                theme,
                area,
                buffer,
                "Paid scan unavailable",
                &[
                    ("Enter/Esc/q", "Back"),
                    ("f", "Free scan"),
                    ("F1/?", "Help"),
                ],
            );
            Paragraph::new(format!(
                "> [Enter/Esc/q] Back (recommended)\n  [f] Free scan: $0.00\n\n{quote}"
            ))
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
            crossterm::event::KeyCode::Enter => {
                self.evaluate(None)?;
                Ok(self.ready)
            }
            crossterm::event::KeyCode::Char('a') => {
                self.approve()?;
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
                for attempt in 0..3 {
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
                    let response = permit
                        .start_nonstreaming(
                            &owner,
                            &client,
                            tokio_util::sync::CancellationToken::new(),
                            Duration::from_secs(config.ping.timeout_seconds),
                        )
                        .await;
                    match response {
                        Err(e) => {
                            result.ok = false;
                            result.detail = config.openrouter_api_key.redact(&e.to_string());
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
            let now = chrono::Utc::now().timestamp();
            if result.ok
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
        owner
            .flush_cleanup()
            .map_err(|e| fail(e.message().into()))?;
        abandon_job(&mut self.db, &self.id, &self.id).map_err(|e| fail(e.message().into()))?;
        self._lock.take();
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
