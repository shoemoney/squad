//! Durable, explicitly priced headless planning chain.
use crate::{
    args::Plan,
    cost,
    deferred::DeferredRoom,
    output::Output,
    room_api::{Progress, RoomApi, RoomError},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use squad_core::room::RoomHandle;
use squad_protocol::*;
use std::{io::Write, path::Path};
fn failure(code: ErrorCode, message: &str) -> RoomError {
    cost::error(code, message)
}
fn io_error(e: std::io::Error) -> RoomError {
    cost::io_error(e)
}
const NAMES: [&str; 6] = [
    "tournament",
    "attack",
    "patch",
    "negative Nancy",
    "PRD",
    "final PRD",
];
const STAGE_TITLES: [&str; 6] = [
    "Tournament",
    "Blow it up",
    "Patch",
    "Negative Nancy",
    "PRD",
    "Final PRD",
];
/// Machine-readable stage keys, in chain order.
const STAGE_KEYS: [&str; 6] = [
    "tournament",
    "attack",
    "patch",
    "negative_nancy",
    "prd",
    "final_write",
];
/// The closing stage: one call on the judge that writes the clean final PRD.
const FINAL_STAGE: usize = 5;
#[derive(Serialize, Deserialize)]
struct Step {
    stage: usize,
    id: EventId,
    authorized: Option<f64>,
}
#[derive(Serialize, Deserialize)]
struct Job {
    version: u8,
    goal: String,
    max_usd: Option<f64>,
    forecast: Option<Vec<f64>>,
    signature: Value,
    steps: Vec<Step>,
}
fn save(path: &Path, job: &Job) -> Result<(), RoomError> {
    let tmp = path.with_extension(format!("{}.tmp", EventId::new()));
    let write = || -> std::io::Result<()> {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&tmp)?;
        file.write_all(&serde_json::to_vec(job)?)?;
        file.sync_all()?;
        std::fs::rename(&tmp, path)?;
        std::fs::File::open(path.parent().unwrap_or(Path::new(".")))?.sync_all()?;
        Ok(())
    };
    write().map_err(|e|{let _=std::fs::remove_file(&tmp);cost::error(ErrorCode::DATA_DIR_NOT_WRITABLE,format!("Cannot save plan cursor: {e}. Repair storage (recommended), then run squad run plan again. Cancel: leave saved results paused."))})
}
#[derive(Debug)]
pub struct PlanFailure {
    pub error: RoomError,
    pub public_cause: Option<crate::failure::PublicCause>,
}
impl From<RoomError> for PlanFailure {
    fn from(error: RoomError) -> Self {
        Self {
            error,
            public_cause: None,
        }
    }
}
impl std::ops::Deref for PlanFailure {
    type Target = RoomError;
    fn deref(&self) -> &Self::Target {
        &self.error
    }
}
impl std::fmt::Display for PlanFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.error.fmt(f)
    }
}

#[derive(Clone, Debug)]
pub(crate) struct StageReport {
    text: String,
    charge: crate::failure::Charge,
}
impl StageReport {
    pub(crate) fn text(&self) -> &str {
        &self.text
    }
    pub(crate) fn charge(&self) -> crate::failure::Charge {
        self.charge
    }
}

/// A failure that states its own labelled choices and its own charge truth.
fn labelled_text(sentence: &str, recommended: &str, second: &str) -> String {
    format!("{sentence}\n1. Recommended — {recommended}\n2. {second}\n3. Exit; keep saved results.")
}
fn labelled_failure(
    code: ErrorCode,
    sentence: &str,
    recommended: &str,
    second: &str,
    charge: crate::failure::Charge,
) -> PlanFailure {
    let error = failure(code, &labelled_text(sentence, recommended, second));
    let report = StageReport {
        text: squad_protocol::public_failure::redact_text(&error.message),
        charge,
    };
    PlanFailure {
        error,
        public_cause: Some(crate::failure::PublicCause::plan_stage(report)),
    }
}
const DAMAGED_PLAN_NEXT: (&str, &str) = (
    "Keep the saved results: squad export room",
    "Start a separate plan: squad run plan --start-over '<goal>'",
);
fn damaged_plan(detail: &str) -> PlanFailure {
    labelled_failure(
        ErrorCode::DATA_DIR_NOT_WRITABLE,
        &format!(
            "The saved plan file is damaged ({detail}), so it cannot be resumed. Your saved results are untouched."
        ),
        DAMAGED_PLAN_NEXT.0,
        DAMAGED_PLAN_NEXT.1,
        crate::failure::Charge::StageNotStarted,
    )
}

pub async fn run(
    room: &DeferredRoom,
    args: &Plan,
    output: &mut Output<'_>,
) -> Result<u8, PlanFailure> {
    run_until(room, args, output, None, crate::interruption::interrupted()).await
}
pub async fn run_until(
    room: &DeferredRoom,
    args: &Plan,
    output: &mut Output<'_>,
    session: Option<&str>,
    interrupt: impl std::future::Future<Output = std::io::Result<()>>,
) -> Result<u8, PlanFailure> {
    use std::io::IsTerminal;
    let interactive = std::io::stdin().is_terminal() && std::io::stderr().is_terminal();
    run_with_review(room, args, output, session, interactive, None, interrupt).await
}

pub async fn run_until_with_confirmation(
    room: &DeferredRoom,
    args: &Plan,
    output: &mut Output<'_>,
    session: Option<&str>,
    interactive: bool,
    mut confirm: impl FnMut() -> Option<bool>,
    interrupt: impl std::future::Future<Output = std::io::Result<()>>,
) -> Result<u8, PlanFailure> {
    run_with_review(
        room,
        args,
        output,
        session,
        interactive,
        Some(&mut confirm),
        interrupt,
    )
    .await
}

async fn run_with_review<'a>(
    room: &DeferredRoom,
    args: &'a Plan,
    output: &mut Output<'_>,
    session: Option<&'a str>,
    interactive: bool,
    confirm: Option<&'a mut dyn FnMut() -> Option<bool>>,
    interrupt: impl std::future::Future<Output = std::io::Result<()>>,
) -> Result<u8, PlanFailure> {
    let mut consent = PlanConsent {
        session,
        args,
        max_usd: args.max_usd,
        interactive,
        confirm,
    };
    let force = crate::interruption::ForceExit::new().map_err(io_error)?;
    let result = tokio::select! {result=execute(room,args,output,session,&mut consent)=>result,signal=interrupt=>signal.map(|()|130).map_err(|e| PlanFailure::from(io_error(e)))};
    // Shutdown pauses leased work. The journal authorizes recovery of only this job.
    if matches!(result, Ok(130)) {
        force.arm();
    }
    let summary = if !output.json || matches!(result, Ok(130) | Err(_)) {
        usage(room, output, matches!(result, Ok(130))).await
    } else {
        Ok(())
    };
    let shutdown = room.shutdown().await;
    summary?;
    if matches!(result, Ok(130)) && !output.json && !output.quiet {
        writeln!(output.stderr,"Plan paused. Resume (recommended): squad -r run plan with the same --data-dir. Check charges: squad -r export room --json; interrupted provider charges may arrive later. Start over: squad run plan --start-over '<goal>'.").map_err(io_error)?;
    }
    match result {
        Ok(code) => {
            shutdown?;
            Ok(code)
        }
        Err(e) => {
            let _ = shutdown;
            Err(e)
        }
    }
}
async fn usage(
    room: &DeferredRoom,
    output: &mut Output<'_>,
    interrupted: bool,
) -> Result<(), RoomError> {
    let path = room.config.data_dir.join("cli-plan.json");
    let job = std::fs::read(path)
        .ok()
        .and_then(|v| serde_json::from_slice::<Job>(&v).ok());
    let Some(job) = job else { return Ok(()) };
    let state = room.state().await;
    let mut related = std::collections::BTreeSet::new();
    for step in &job.steps {
        related.extend(crate::causal::related(&state.events, step.id));
    }
    let mut charges = std::collections::BTreeMap::new();
    for e in state.events.iter().filter(|e| related.contains(&e.base.id)) {
        match &e.content {
            EnvelopePayload::WorkState(w) if w.attempt > 0 => {
                charges.entry((w.work_id, w.attempt)).or_insert(None);
            }
            EnvelopePayload::UsageRecord(u) => {
                charges.insert(
                    (u.work_id, u.attempt),
                    u.usage.as_ref().and_then(|u| u.cost_usd),
                );
            }
            _ => {}
        }
    }
    resolve_final_records(
        state.events.iter().filter_map(|e| match &e.content {
            EnvelopePayload::UsageRecord(u) => Some((
                u.work_id,
                u.attempt,
                u.usage.as_ref().and_then(|u| u.cost_usd),
            )),
            _ => None,
        }),
        &mut charges,
    );
    let known = charges.values().flatten().copied().fold(0.0, |a, b| a + b);
    let unknown = charges.values().filter(|n| n.is_none()).count();
    if output.json && (interrupted || !charges.is_empty()) {
        let mut total = json!({
            "type": "usage.total",
            "calls": charges.len(),
            "knownCostUsd": known,
            "unknownCostCalls": unknown,
            "chargesFinal": !interrupted && unknown == 0,
            "checkCommand": "squad -r export room --json",
        });
        if interrupted {
            total["interrupted"] = json!(true);
            total["paused"] = json!(true);
            total["resumeCommand"] = json!("squad -r run plan");
        }
        output.record(total).map_err(io_error)?;
    } else if !output.json && !output.quiet && !charges.is_empty() {
        writeln!(output.stdout,"Usage: {} calls; known cost ${known:.6}; unknown/not-final calls: {unknown}. Check later (recommended): squad -r export room --json with the same session and --data-dir; late charges may still arrive.",charges.len()).map_err(io_error)?;
    }
    Ok(())
}
fn scoped(mut state: crate::adapter::State, id: EventId) -> crate::adapter::State {
    let keep = crate::causal::related(&state.events, id);
    state.events.retain(|e| keep.contains(&e.base.id));
    state
}
fn follow_request(
    roster: &[MemberNick],
    mode: FollowupMode,
    question: EventId,
    plan: EventId,
    findings: Vec<EventId>,
    id: EventId,
) -> Request {
    Request::FollowupStart {
        request_id: id,
        source: SavedFollowup {
            prd_staged: false,
            prd_free_roster: false,
            mode,
            question,
            plan: Some(plan),
            findings,
            final_entries: vec![],
            participants: roster.to_vec(),
            leader: roster.first().cloned(),
            summary: false,
        },
    }
}
async fn request(
    room: &RoomHandle,
    job: &Job,
    stage: usize,
    id: EventId,
) -> Result<Request, RoomError> {
    let context = RoomHandle::parse_context(&checked_state(room).await?);
    if stage == 0 {
        let meta = parser::SubmissionMeta::default();
        let parsed = parse(&format!("@all $tournament {}", job.goal), &meta, &context)
            .map_err(|e| failure(e.code, &e.message))?;
        return Request::from_parsed_with_context(id, parsed, &meta, &context, false)
            .map_err(|e| failure(e.code, &e.message));
    }
    let mut completed = Vec::new();
    for n in 0..stage {
        let step = job.steps.get(n).ok_or_else(cost::unknown)?;
        completed.push(scoped(checked_state(room).await?, step.id));
    }
    let question = latest(&completed[0], "user.message", None)?;
    let champion = completed[0]
        .events
        .iter()
        .rev()
        .find_map(|e| match &e.content {
            EnvelopePayload::TournamentChampion(c) => Some(&c.champion),
            _ => None,
        })
        .ok_or_else(cost::unknown)?;
    let plan = completed[0]
        .events
        .iter()
        .rev()
        .find(|e| {
            matches!(&e.base.sender,Actor::Member(n) if n==champion)
                && matches!(e.content, EnvelopePayload::TournamentEntry(_))
        })
        .map(|e| e.base.id)
        .ok_or_else(cost::unknown)?;
    if stage == 1 {
        return Ok(follow_request(
            &context.roster,
            FollowupMode::BlowItUp,
            question,
            plan,
            vec![],
            id,
        ));
    }
    let attack = latest(&completed[1], "contest.artifact", Some("blow_it_up.report"))?;
    if stage == 2 {
        return Ok(follow_request(
            &context.roster,
            FollowupMode::Patch,
            question,
            plan,
            vec![attack],
            id,
        ));
    }
    let patch = latest(&completed[2], "message.final", None)?;
    if stage == 3 {
        return Ok(follow_request(
            &context.roster,
            FollowupMode::NegativeNancy,
            question,
            patch,
            vec![attack, patch],
            id,
        ));
    }
    let nancy = latest(&completed[3], "negative_nancy.state", None)?;
    let report = latest(
        &completed[3],
        "contest.artifact",
        Some("negative_nancy.report"),
    )?;
    Ok(follow_request(
        &context.roster,
        if stage == FINAL_STAGE {
            FollowupMode::FinalWrite
        } else {
            FollowupMode::Prd
        },
        question,
        nancy,
        vec![attack, patch, report],
        id,
    ))
}
fn forecast(q: &Value) -> Option<Vec<f64>> {
    let stages = q.pointer("/settings/guidedChain/stages")?.as_array()?;
    if !matches!(stages.len(), 5 | 6) {
        return None;
    }
    stages
        .iter()
        .map(|s| {
            let n = s["reservedUsd"].as_f64()?;
            ((n == 0.0 || s["sourceCoverage"].is_null()) && n.is_finite() && n >= 0.0).then_some(n)
        })
        .collect()
}
/// The micro-dollars of one earlier stage that stay committed against the chain cap.
///
/// A stage keeps its whole approved ceiling until it is complete and every
/// attempt in it is settled with a final provider cost: no unknown outcome, no
/// unsettled reservation and nothing in flight. Then only its known final
/// charges stay committed. Any ambiguity keeps the greatest of the approved
/// ceiling, the known charges and the unsettled liability.
async fn liability(room: &DeferredRoom, step: &Step) -> Result<u64, RoomError> {
    let bound = step
        .authorized
        .map(squad_core::admission::upper_bound_from_usd)
        .transpose()
        .map_err(|_| cost::unknown())?
        .unwrap_or(0);
    let ids = room.gate.owned(&room.room, step.id).await?;
    let (attempts, unresolved) = room.gate.attempt_status(ids.clone())?;
    let unsettled = room.gate.unsettled_provider_micros(&ids)?;
    if attempts == 0 && unsettled.is_none() {
        return Ok(0);
    }
    let state = checked_state(&room.room).await?;
    let mut charges = std::collections::BTreeMap::new();
    for e in &state.events {
        match &e.content {
            EnvelopePayload::WorkState(w) if w.attempt > 0 && ids.contains(&w.work_id) => {
                charges.entry((w.work_id, w.attempt)).or_insert(None);
            }
            EnvelopePayload::UsageRecord(u) if ids.contains(&u.work_id) => {
                charges.insert(
                    (u.work_id, u.attempt),
                    u.usage.as_ref().and_then(|u| u.cost_usd),
                );
            }
            _ => {}
        }
    }
    let charges = charges
        .values()
        .map(|cost_usd| {
            cost_usd
                .map(squad_core::admission::upper_bound_from_usd)
                .transpose()
                .map_err(|_| cost::unknown())
        })
        .collect::<Result<Vec<_>, _>>()?;
    let in_flight = room
        .gate
        .unfinished()?
        .iter()
        .any(|work| ids.contains(work));
    Ok(StageLedger {
        ceiling: bound,
        complete: RoomHandle::progress(&state, step.id) == Progress::Succeeded
            && !crate::causal::related(&state.events, step.id).is_empty(),
        attempts,
        unresolved,
        unsettled,
        in_flight,
        charges,
    }
    .committed())
}

/// What the saved journal and ledger say about one earlier stage.
struct StageLedger {
    /// The approved worst case, in micro-dollars.
    ceiling: u64,
    complete: bool,
    attempts: i64,
    unresolved: i64,
    unsettled: Option<u64>,
    in_flight: bool,
    /// One entry per started attempt: its final provider cost, or None while unknown.
    charges: Vec<Option<u64>>,
}
impl StageLedger {
    fn known(&self) -> u64 {
        self.charges
            .iter()
            .flatten()
            .fold(0_u64, |sum, micros| sum.saturating_add(*micros))
    }
    fn settled(&self) -> bool {
        self.complete
            && self.unsettled.is_none()
            && self.unresolved == 0
            && !self.in_flight
            && !self.charges.is_empty()
            && self.charges.iter().all(Option::is_some)
            && usize::try_from(self.attempts).is_ok_and(|attempts| attempts <= self.charges.len())
    }
    fn committed(&self) -> u64 {
        if self.settled() {
            return self.known();
        }
        // A resumed plan keeps the admitted stage allowance committed. A smaller
        // provider receipt cannot authorize another stage under a lowered plan cap.
        self.ceiling
            .max(self.known())
            .max(self.unsettled.unwrap_or(0))
    }
}

/// The saved worst-case ceiling in micro-dollars. A missing ceiling is an error,
/// never $0: only a saved ceiling of exactly $0 may be called a free model.
fn saved_ceiling_micros(authorized: Option<f64>) -> Result<u64, RoomError> {
    let saved = authorized.ok_or_else(cost::unknown)?;
    squad_core::admission::upper_bound_from_usd(saved).map_err(|_| cost::unknown())
}
/// Reasoning notes are model-derived text: control characters never reach a terminal.
fn clean_reasoning_notes(settings: &serde_json::Value) -> Vec<String> {
    settings["reasoningNotes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|n| n.as_str())
        .map(squad_tui::markdown::sanitize)
        .collect()
}
async fn possible_charge(room: &DeferredRoom, step: &Step) -> Result<Option<u64>, RoomError> {
    let ids = room.gate.owned(&room.room, step.id).await?;
    let Some(held) = room.gate.unsettled_provider_micros(&ids)? else {
        return Ok(None);
    };
    if held > 0 {
        return Ok(Some(held));
    }
    // No settled hold and no saved ceiling: the amount is unknown, never $0.
    // Only a saved ceiling of exactly $0 may be reported as a free model.
    saved_ceiling_micros(step.authorized).map(Some)
}

fn unknown_charge_message(amount: u64) -> String {
    if amount == 0 {
        "Previous outcome unknown, but its worst-case ceiling was $0.000000 (free model), so no charge is possible."
            .into()
    } else {
        format!(
            "Previous outcome unknown. Possible charge up to ${}.{:06} for the previous stage.",
            amount / 1_000_000,
            amount % 1_000_000
        )
    }
}

fn show_charge_notice(
    output: &mut Output<'_>,
    stage: usize,
    amount: u64,
    notice: &str,
) -> Result<(), RoomError> {
    if output.json {
        output
            .record(json!({"type":"plan.possible_charge","stage":NAMES[stage],
            "possibleChargeUsd":amount as f64 / 1_000_000.0,"message":notice}))
            .map_err(io_error)?;
        output.stdout.flush().map_err(io_error)?;
    } else {
        writeln!(output.stderr, "{notice}").map_err(io_error)?;
        output.stderr.flush().map_err(io_error)?;
    }
    Ok(())
}

async fn remaining_question_budget(
    room: &DeferredRoom,
    job: &Job,
    index: usize,
    ceiling: Option<f64>,
) -> Result<Option<u64>, RoomError> {
    let Some(ceiling) = ceiling else {
        return Ok(None);
    };
    let mut remaining =
        squad_core::admission::ceiling_from_usd(ceiling).map_err(|_| cost::unknown())?;
    for (i, step) in job.steps.iter().enumerate() {
        if i != index {
            let used = liability(room, step).await?;
            remaining = remaining.saturating_sub(used);
        }
    }
    Ok(Some(remaining))
}

struct PlanConsent<'a> {
    session: Option<&'a str>,
    args: &'a Plan,
    max_usd: Option<f64>,
    interactive: bool,
    confirm: Option<&'a mut dyn FnMut() -> Option<bool>>,
}

async fn review_stage(
    consent: &mut PlanConsent<'_>,
    output: &mut Output<'_>,
    stage: &str,
    remaining: Option<u64>,
    maximum: u64,
) -> Result<(), RoomError> {
    let exact = format!("${}.{:06}", maximum / 1_000_000, maximum % 1_000_000);
    check_allowance(maximum, remaining)?;
    if maximum == 0 {
        return Ok(());
    }
    if consent.interactive && !output.json {
        writeln!(output.stderr, "Stage worst case: {exact} ({stage})").map_err(io_error)?;
        let answer = if let Some(confirm) = consent.confirm.as_mut() {
            write!(output.stderr, "Confirm paid stage? [y/N] ").map_err(io_error)?;
            output.stderr.flush().map_err(io_error)?;
            confirm()
        } else {
            crate::confirmation::read(&mut Output {
                quiet: false,
                json: false,
                stdout: output.stdout,
                stderr: output.stderr,
            })
            .await
            .map_err(io_error)?
        };
        if answer == Some(true) {
            return Ok(());
        }
        let (resume, reopen) = match consent.session {
            Some(id) => (format!("squad -r {id} run plan"), format!("squad -r {id}")),
            None => (
                "squad run plan".to_owned(),
                "squad -r <session-id>".to_owned(),
            ),
        };
        return Err(failure(
            ErrorCode::WORK_CANCELLED,
            &labelled_text(
                "You declined this paid stage. Nothing was sent to a provider, so there is no charge.",
                &format!("Continue later and approve it then: {resume} (resumes the saved plan)"),
                &format!("Reopen the saved room: {reopen}"),
            ),
        ));
    }
    if !(consent.args.yes && consent.args.max_usd.is_some() && remaining.is_some()) {
        let replay_cap = consent
            .max_usd
            .map(|cap| cap.to_string())
            .or_else(|| cost::replay_ceiling(maximum));
        let replay = replay_cap.map_or_else(
            || "Choose a cap that covers the shown maximum and run squad run plan --yes --max-usd <cap>.".to_owned(),
            |cap| replay_command(consent.args, &cap),
        );
        return Err(failure(
            ErrorCode::COST_EXCEEDED_APPROVAL,
            &format!(
                "Confirmation required: stage worst case {exact}. No new work started for this stage. [1] Review and replay with a bounded cap: {replay}; [2] Run in a terminal to confirm [y/N]; [3] Stop (default)."
            ),
        ));
    }
    Ok(())
}

fn check_allowance(maximum: u64, remaining: Option<u64>) -> Result<(), RoomError> {
    if remaining.is_some_and(|remaining| maximum > remaining) {
        let exact = format!("${}.{:06}", maximum / 1_000_000, maximum % 1_000_000);
        return Err(failure(
            ErrorCode::DAILY_MAX_REACHED,
            &labelled_text(
                &format!(
                    "Stage worst case {exact} exceeds the remaining --max-usd allowance. No new work started for this stage; nothing was sent."
                ),
                "Start over with a higher cap: squad run plan --start-over '<goal>' --yes --max-usd <cap> (a new plan runs every stage again, so stages already completed here are re-run and charged again)",
                "Keep what is saved: squad export room (a completed stage whose charges are all final counts only its known charges against the cap, while a stage with an unknown or unsettled charge counts its whole approved ceiling until it settles; a resume can raise the cap only while no stage has been approved or charged, and after that it keeps the lower of the saved and requested cap)",
            ),
        ));
    }
    Ok(())
}

fn shell_word(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\"'\"'"))
}
fn replay_command(args: &Plan, cap: &str) -> String {
    let invocation: Vec<String> = std::env::args().skip(1).collect();
    let mut globals = Vec::new();
    if let Some(run) = invocation
        .windows(2)
        .position(|pair| pair == ["run", "plan"])
    {
        globals.extend(
            invocation[..run]
                .iter()
                .filter(|word| word.as_str() != "--json")
                .cloned(),
        );
        let mut tail = invocation[run + 2..].iter().peekable();
        while let Some(flag) = tail.next() {
            let name = flag.split('=').next().unwrap_or(flag);
            if matches!(
                name,
                "--env-file" | "--data-dir" | "--theme" | "--bus-log" | "--resume" | "-r"
            ) {
                globals.push(flag.clone());
                if !flag.contains('=')
                    && (!matches!(name, "--resume" | "-r")
                        || tail.peek().is_some_and(|value| !value.starts_with('-')))
                    && let Some(value) = tail.next()
                {
                    globals.push(value.clone());
                }
            } else if matches!(
                name,
                "--no-ping"
                    | "--skip-ping"
                    | "--ping"
                    | "--force-ping"
                    | "--no-catalog-update"
                    | "--plain"
                    | "--quiet"
                    | "--expert"
                    | "--guided"
            ) {
                globals.push(flag.clone());
            } else if matches!(name, "--file" | "--output" | "-o" | "--max-usd")
                && !flag.contains('=')
            {
                let _ = tail.next();
            }
        }
    }
    let globals = globals
        .iter()
        .map(|word| shell_word(word))
        .collect::<Vec<_>>()
        .join(" ");
    let prefix = if globals.is_empty() {
        "squad".into()
    } else {
        format!("squad {globals}")
    };
    let mut command = format!(
        "{prefix} run plan {} --yes --max-usd {cap}",
        shell_word(&args.goal)
    );
    if let Some(path) = &args.output {
        command.push_str(&format!(
            " --output {}",
            shell_word(&path.to_string_lossy())
        ));
    }
    command
}
fn question_approval(fits: bool, approve: &mut bool) -> Result<(), crate::failure::PublicPhrase> {
    use crate::failure::PublicPhrase;
    if !fits {
        return Err(PublicPhrase::PlanQuestionCeiling);
    }
    if !std::mem::take(approve) {
        return Err(PublicPhrase::PlanQuestionReview);
    }
    Ok(())
}

async fn review_question(
    room: &DeferredRoom,
    output: &mut Output<'_>,
    review: &QuestionPreflight,
    approve: &mut bool,
    consent: &mut PlanConsent<'_>,
    remaining: Option<u64>,
    save_approval: impl FnOnce() -> Result<(), RoomError>,
) -> Result<Option<u8>, PlanFailure> {
    output
        .preflight(review.run_id, &PendingPreflight::Question(review.clone()))
        .map_err(io_error)?;
    output.stdout.flush().map_err(io_error)?;
    check_allowance(review.quote.upper_bound_micros, remaining)
        .map_err(|error| stage_unsent("PRD", error))?;
    let mut pending = review.clone();
    let fits = match remaining {
        Some(remaining) => room.gate.question_receipt_within(review, remaining)?,
        None => true,
    };
    let approval = if fits && consent.interactive && !output.json {
        review_stage(
            consent,
            output,
            "PRD",
            remaining,
            review.quote.upper_bound_micros,
        )
        .await
        .map_err(|error| stage_unsent("PRD", error))?;
        Ok(())
    } else if fits && review.quote.upper_bound_micros == 0 {
        Ok(())
    } else {
        question_approval(fits, approve)
    };
    if approval.is_ok() {
        save_approval()?;
        let result = room
            .room
            .submit(Request::QuestionConfirm {
                request_id: EventId::new(),
                run_id: review.run_id,
                confirm: true,
            })
            .await;
        match result {
            RequestResult::Accepted { .. } => {
                let ids = room.gate.owned(&room.room, review.run_id).await?;
                room.gate.allow(Some(&ids));
                return Ok(None);
            }
            RequestResult::PendingConfirmation {
                preflight: PendingPreflight::Question(next),
                ..
            } => {
                output
                    .preflight(next.run_id, &PendingPreflight::Question(next.clone()))
                    .map_err(io_error)?;
                check_allowance(next.quote.upper_bound_micros, remaining)
                    .map_err(|error| stage_unsent("PRD", error))?;
                pending = next;
            }
            other => {
                cost::accepted(&other)?;
            }
        }
    }
    let code = ErrorCode::COST_EXCEEDED_APPROVAL;
    let phrase = approval
        .err()
        .unwrap_or(crate::failure::PublicPhrase::PlanQuestionChanged);
    output
        .public_error(
            Some(pending.run_id),
            code,
            &crate::failure::PublicCause::fixed(phrase),
        )
        .map_err(io_error)?;
    Ok(Some(crate::explain::exit_code(code)))
}

async fn quote_followup(room: &DeferredRoom, source: &SavedFollowup) -> Result<f64, RoomError> {
    match room
        .room
        .submit(Request::FollowupCeiling {
            request_id: EventId::new(),
            source: source.clone(),
        })
        .await
    {
        RequestResult::Internal(InternalResult::FollowupQuote { estimate, .. }) => {
            Ok(estimate.reserved_usd)
        }
        RequestResult::Rejected { error, .. } => Err(failure(error.code, error.text.as_str())),
        _ => Err(cost::unknown()),
    }
}

/// What a checked PRD quote said about one candidate roster.
enum PrdQuote {
    Fits,
    /// The refusal's typed recovery, when the material exceeds a model's context.
    TooLarge(Box<ErrorPayload>),
    /// Any other refusal is left to the normal admission path to report.
    Other,
}

async fn prd_quote(room: &DeferredRoom, source: &SavedFollowup) -> PrdQuote {
    match room
        .room
        .submit(Request::FollowupCeiling {
            request_id: EventId::new(),
            source: source.clone(),
        })
        .await
    {
        RequestResult::Internal(InternalResult::FollowupQuote { .. }) => PrdQuote::Fits,
        RequestResult::Rejected { error, .. } if error.code == ErrorCode::CONTEXT_TOO_LARGE => {
            PrdQuote::TooLarge(Box::new(error))
        }
        _ => PrdQuote::Other,
    }
}

/// The checked continuation that keeps every source entry: the same material
/// with the smallest-context writers seated out. Summaries and staged documents
/// cover only part of the plan, so they come after it. Paid-to-free swaps and
/// replacement models are never chosen for the user.
fn prd_next_source(error: &ErrorPayload) -> Option<(SavedFollowup, &'static str)> {
    let recovery = error.recovery.as_ref()?;
    let kinds = recovery.details.get("prdProgression")?;
    let disabled = recovery.details.get("disabled");
    let usable = |kind: &str| {
        recovery
            .options
            .iter()
            .enumerate()
            .find_map(|(index, option)| {
                let index = index.to_string();
                (option.action == RecoveryAction::Submit
                    && kinds.get(&index).and_then(Value::as_str) == Some(kind)
                    && disabled.is_none_or(|rows| rows.get(&index).is_none()))
                .then(|| serde_json::from_str::<SavedFollowup>(option.draft.as_deref()?).ok())
                .flatten()
            })
    };
    ["members", "summary", "staged"]
        .into_iter()
        .find_map(|kind| usable(kind).map(|source| (source, kind)))
}

/// The refusal that names the model, the size and the limit for a PRD that no
/// roster of this room can hold.
fn prd_no_fit(error: &ErrorPayload) -> PlanFailure {
    let rows = error
        .recovery
        .as_ref()
        .and_then(|r| r.details.get("prdContextFailures"))
        .and_then(Value::as_array);
    let worst = rows.and_then(|rows| {
        rows.iter()
            .max_by_key(|row| row["overBy"].as_u64().unwrap_or(0))
    });
    let what = worst.map_or_else(
        || "a selected model's context is too small for the PRD material".to_owned(),
        |row| {
            let nick = row["member"].as_str().unwrap_or("a member");
            let model = row["model"].as_str().unwrap_or("its model");
            format!(
                "{nick} ({model}) cannot hold the PRD material: it needs up to {} tokens (conservative byte bound) but the model allows {} (over by {})",
                row["requiredUpperBound"], row["contextTokens"], row["overBy"]
            )
        },
    );
    labelled_failure(
        ErrorCode::CONTEXT_TOO_LARGE,
        &format!(
            "The PRD stage cannot start: {what}. The material is your own saved plan and findings, so nothing was cut or sent, and no roster, summary or staged PRD of this room fits either. Your completed stages are kept."
        ),
        "Open the saved session and run the PRD with a larger-context model (the PRD recovery offers it): squad -r",
        "Keep the saved plan and findings: squad -r export room. Or start a separate plan with larger-context models: squad run plan --start-over '<goal>'",
        crate::failure::Charge::StageNotStarted,
    )
}

/// Seat the PRD writers that can hold the material, as the stage's own quote
/// checks it. Returns the roster to run and plain notes about what changed.
async fn fit_prd_source(
    room: &DeferredRoom,
    mut source: SavedFollowup,
) -> Result<(SavedFollowup, Vec<String>), PlanFailure> {
    let mut notes = Vec::new();
    // At most one step per writer, then each summary form.
    for _ in 0..source.participants.len() + 3 {
        let error = match prd_quote(room, &source).await {
            PrdQuote::Fits | PrdQuote::Other => return Ok((source, notes)),
            PrdQuote::TooLarge(error) => error,
        };
        let Some((next, kind)) = prd_next_source(&error) else {
            return Err(prd_no_fit(&error));
        };
        let seated_out = source
            .participants
            .iter()
            .filter(|n| !next.participants.contains(n))
            .map(ToString::to_string)
            .collect::<Vec<_>>();
        let reason = error
            .recovery
            .as_ref()
            .and_then(|r| r.details.get("prdContextFailures"))
            .and_then(Value::as_array)
            .and_then(|rows| {
                rows.iter()
                    .find(|row| {
                        row["member"]
                            .as_str()
                            .is_some_and(|m| seated_out.iter().any(|n| n == m))
                    })
                    .or_else(|| rows.first())
            })
            .map(|row| {
                format!(
                    " ({}: needs up to {}, model allows {})",
                    row["model"].as_str().unwrap_or("model"),
                    row["requiredUpperBound"],
                    row["contextTokens"]
                )
            })
            .unwrap_or_default();
        notes.push(match kind {
            "members" => format!(
                "PRD roster: {} seated out, the material does not fit its context{reason}.",
                seated_out.join(", ")
            ),
            "summary" => format!(
                "PRD material: an extractive summary sized to the smallest context is used{reason}."
            ),
            _ => format!("PRD material: smaller PRD stages are used{reason}."),
        });
        source = next;
    }
    Ok((source, notes))
}

async fn checked_state(room: &RoomHandle) -> Result<crate::adapter::State, RoomError> {
    let state = RoomApi::state(room).await;
    verify_state(&state)?;
    Ok(state)
}

fn verify_state(state: &crate::adapter::State) -> Result<(), RoomError> {
    if state.read_failed {
        return Err(failure(
            ErrorCode::DATA_DIR_NOT_WRITABLE,
            &labelled_text(
                "Squad could not read the saved plan progress from the session database.",
                "Check the saved data, then resume: squad doctor",
                "Keep the saved results: squad export room",
            ),
        ));
    }
    Ok(())
}

/// A saved ceiling of exactly $0 means a free model: the call cannot be billed.
fn ceiling_charge(amount: Option<u64>) -> crate::failure::Charge {
    if amount == Some(0) {
        crate::failure::Charge::Free
    } else {
        crate::failure::Charge::Unknown
    }
}

fn stop_plan(stage: usize, error: RoomError, charge: crate::failure::Charge) -> PlanFailure {
    let material = match stage {
        0 => "@all $tournament paste the original brief",
        1 => "@all $blow_it_up paste the saved plan",
        2 => "@member revise the saved plan using the attack findings",
        3 => "@all $negative_nancy paste the revised plan",
        _ => "@all $bass_ackwards_prd paste the desired end result",
    };
    let hand = shell_word(material);
    let third = if stage == FINAL_STAGE {
        "[3] Keep the saved PRD template: it is complete, and the final write is never resent automatically, so there is no single-stage replay for it. Only a new plan buys the final write again."
            .to_owned()
    } else {
        format!(
            "[3] In a terminal, run only this stage with a fresh quote: squad -r send {hand} --max-usd '<USD cap>'. Use the same data directory and replace the sample material, member and USD cap with your reviewed inputs."
        )
    };
    stage_failure_charged(
        STAGE_TITLES[stage],
        failure(
            error.code,
            &format!(
                "{} [1] Inspect the saved results and charges (recommended): squad -r export room --json. [2] Start a separate plan: squad run plan --start-over '<goal>'. {third} [4] Stop and keep saved results.",
                error.message
            ),
        ),
        charge,
    )
}

async fn finish_stage(
    room: &DeferredRoom,
    output: &mut Output<'_>,
    step: &Step,
) -> Result<(), PlanFailure> {
    let result = wait(&room.room, step.id).await;
    if result
        .as_ref()
        .is_err_and(|error| error.code == ErrorCode::DATA_DIR_NOT_WRITABLE)
    {
        return result
            .map(|_| ())
            .map_err(|error| stage_failure(STAGE_TITLES[step.stage], error));
    }
    let possible = possible_charge(room, step).await?;
    match (result, possible) {
        (Ok(_), Some(amount)) => show_completed_charge(output, step, amount).map_err(Into::into),
        (Ok(_), None) => Ok(()),
        (Err(_), Some(amount)) => Err(stop_plan(
            step.stage,
            failure(
                ErrorCode::COST_EXCEEDED_APPROVAL,
                &unknown_charge_message(amount),
            ),
            ceiling_charge(Some(amount)),
        )),
        (Err(error), None) => {
            let charge = settled_charge(&checked_state(&room.room).await?);
            Err(stage_failure_charged(
                STAGE_TITLES[step.stage],
                error,
                charge,
            ))
        }
    }
}

/// A call's final usage record can sit outside the causal chain of the step that
/// opened it, leaving only its earlier "unknown" record in view. For every call
/// already counted, the latest record in the room wins, as in the ledger.
fn resolve_final_records(
    records: impl IntoIterator<Item = (WorkId, u32, Option<f64>)>,
    charges: &mut std::collections::BTreeMap<(WorkId, u32), Option<f64>>,
) {
    for (work, attempt, cost) in records {
        if let Some(slot) = charges.get_mut(&(work, attempt)) {
            *slot = cost;
        }
    }
}
/// The charge truth for a stopped stage: when every started call has a final
/// cost, say so with the known total; the unknown-charge paragraph is only for
/// calls that have no final cost (or when nothing is recorded to say otherwise).
fn settled_charge(state: &crate::adapter::State) -> crate::failure::Charge {
    let mut charges = std::collections::BTreeMap::new();
    for event in &state.events {
        match &event.content {
            EnvelopePayload::WorkState(w) if w.attempt > 0 => {
                charges.entry((w.work_id, w.attempt)).or_insert(None);
            }
            EnvelopePayload::UsageRecord(u) => {
                charges.insert(
                    (u.work_id, u.attempt),
                    u.usage.as_ref().and_then(|u| u.cost_usd),
                );
            }
            _ => {}
        }
    }
    if charges.is_empty() || charges.values().any(Option::is_none) {
        return crate::failure::Charge::Unknown;
    }
    crate::failure::Charge::Known(charges.values().flatten().sum())
}

fn show_completed_charge(
    output: &mut Output<'_>,
    step: &Step,
    amount: u64,
) -> Result<(), RoomError> {
    let message = format!(
        "{} The completed {} stage was retained.",
        unknown_charge_message(amount),
        STAGE_TITLES[step.stage]
    );
    show_charge_notice(output, step.stage, amount, &message)
}

async fn execute(
    room: &DeferredRoom,
    args: &Plan,
    output: &mut Output<'_>,
    session: Option<&str>,
    consent: &mut PlanConsent<'_>,
) -> Result<u8, PlanFailure> {
    let path = room.config.data_dir.join("cli-plan.json");
    let state = checked_state(&room.room)
        .await
        .map_err(|error| stage_unsent("saved plan", error))?;
    let pack=squad_core::prompts::PromptPack::from_override_dir(room.config.prompts.directory.as_deref()).map_err(|e|failure(ErrorCode::CONFIG_INVALID,&format!("Cannot load planning prompts: {e}. Repair prompts (recommended), or cancel without dispatch.")))?;
    let templates = pack
        .manifest()
        .templates
        .iter()
        .map(|spec| {
            pack.template(&spec.id)
                .map(|text| (spec.id.clone(), text.to_owned()))
        })
        .collect::<Result<std::collections::BTreeMap<_, _>, _>>()
        .map_err(|_| cost::unknown())?;
    let signature = plan_signature(room, &state, &templates, false);
    let legacy_signature = plan_signature(room, &state, &templates, true);
    let mut job = match std::fs::read(&path) {
        Ok(bytes) => serde_json::from_slice::<Job>(&bytes)
            .map_err(|_| damaged_plan("it cannot be decoded"))?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            if args.goal.trim().is_empty() {
                return Err(labelled_failure(
                    ErrorCode::INVALID_COMMAND,
                    "There is no plan to resume.",
                    "Start one with a goal: squad run plan '<goal>'",
                    "Read the plan options: squad run plan --help",
                    crate::failure::Charge::StageNotStarted,
                ));
            }
            Job {
                version: 1,
                goal: args.goal.clone(),
                max_usd: args.max_usd,
                forecast: None,
                signature: signature.clone(),
                steps: vec![],
            }
        }
        Err(_) => {
            return Err(labelled_failure(
                ErrorCode::DATA_DIR_NOT_WRITABLE,
                "Squad could not read the saved plan file (cli-plan.json); file permissions or the disk may be the cause.",
                "Repair access to the saved-data folder, then run squad run plan again",
                DAMAGED_PLAN_NEXT.0,
                crate::failure::Charge::StageNotStarted,
            ));
        }
    };
    let valid = job.max_usd.is_none_or(|n| n.is_finite() && n >= 0.0)
        && job.forecast.as_ref().is_none_or(|v| {
            matches!(v.len(), 5 | 6) && v.iter().all(|n| n.is_finite() && *n >= 0.0)
        })
        && job.steps.iter().all(|s| {
            s.stage < NAMES.len() && s.authorized.is_none_or(|n| n.is_finite() && n >= 0.0)
        });
    if !valid || job.version != 1 {
        return Err(damaged_plan("its stages or prices are invalid"));
    }
    if job.signature != signature && job.signature != legacy_signature {
        return Err(labelled_failure(
            ErrorCode::CONFIG_INVALID,
            "The saved plan's prices, model mapping or settings changed since it was saved. Nothing was sent.",
            "Keep the saved results: squad export room",
            "Start over with the reviewed settings: squad run plan --start-over '<goal>'",
            crate::failure::Charge::StageNotStarted,
        ));
    }
    if !args.goal.is_empty() && args.goal != job.goal {
        return Err(labelled_failure(
            ErrorCode::INVALID_COMMAND,
            "A different plan is already saved in this session. Nothing was sent.",
            "Resume the saved plan: squad run plan (no goal)",
            "Start over with the new goal: squad run plan --start-over '<new goal>'",
            crate::failure::Charge::StageNotStarted,
        ));
    }
    // Inspect every saved cursor before changing the journal or opening the
    // dispatch gate. This includes predecessors written by older builds.
    for step in &job.steps {
        // The closing write has its own outcome handling: its unknown outcome
        // is reported and never resent, and never costs the user the template PRD.
        if step.stage == FINAL_STAGE {
            continue;
        }
        if let Some(amount) = possible_charge(room, step).await? {
            if RoomHandle::progress(&state, step.id) == Progress::Succeeded
                && !crate::causal::related(&state.events, step.id).is_empty()
            {
                show_completed_charge(output, step, amount)?;
                continue;
            }
            return Err(stop_plan(
                step.stage,
                failure(
                    ErrorCode::COST_EXCEEDED_APPROVAL,
                    &unknown_charge_message(amount),
                ),
                ceiling_charge(Some(amount)),
            ));
        }
    }
    if job
        .steps
        .iter()
        .enumerate()
        .any(|(stage, step)| step.stage != stage)
    {
        return Err(damaged_plan("it has a repeated or out-of-order stage"));
    }
    // A cap saved by a refused first run authorized nothing; the replay's own
    // explicit cap replaces it. Once any stage was approved or charged, only a lower cap applies.
    let nothing_charged = !checked_state(&room.room)
        .await?
        .events
        .iter()
        .any(|event| matches!(event.content, EnvelopePayload::UsageRecord(_)));
    let nothing_approved =
        nothing_charged && job.steps.iter().all(|step| step.authorized.is_none());
    job.max_usd = match (job.max_usd, args.max_usd) {
        (Some(_), Some(requested)) if nothing_approved => Some(requested),
        (Some(saved), Some(requested)) => Some(saved.min(requested)),
        (saved, requested) => saved.or(requested),
    };
    consent.max_usd = job.max_usd;
    let mut question_approval = args.yes && args.max_usd.is_some();
    let mut stage = 0;
    while stage < 5 {
        room.gate.hold();
        let existing = job.steps.get(stage).map(|_| stage);
        let state = checked_state(&room.room)
            .await
            .map_err(|error| stage_unsent(STAGE_TITLES[stage], error))?;
        let stage_cap = job.max_usd;
        if let Some(i) = existing {
            let id = job.steps[i].id;
            let progress = RoomHandle::progress(&state, id);
            let has_saved_events = !crate::causal::related(&state.events, id).is_empty();
            if progress == Progress::Succeeded && has_saved_events {
                stage += 1;
                continue;
            }
            if progress == Progress::Failed {
                let ceiling = possible_charge(room, &job.steps[i]).await.ok().flatten();
                return Err(stop_plan(
                    stage,
                    step_failure(&state, id),
                    ceiling_charge(ceiling),
                ));
            }
            if let Some(review) =
                state
                    .room
                    .pending_preflights
                    .iter()
                    .find_map(|pending| match pending {
                        PendingPreflight::Question(review) if review.run_id == id => Some(review),
                        _ => None,
                    })
            {
                let remaining = remaining_question_budget(room, &job, i, stage_cap).await?;
                if let Some(code) = review_question(
                    room,
                    output,
                    review,
                    &mut question_approval,
                    consent,
                    remaining,
                    || {
                        job.max_usd = stage_cap;
                        job.steps[i].authorized =
                            Some(review.quote.upper_bound_micros as f64 / 1_000_000.0);
                        save(&path, &job)
                    },
                )
                .await?
                {
                    return Ok(code);
                }
                finish_stage(room, output, &job.steps[i]).await?;
                stage += 1;
                continue;
            }
        }
        let mut all_owned = Vec::new();
        for step in &job.steps {
            all_owned.extend(room.gate.owned(&room.room, step.id).await?)
        }
        let unfinished = room.gate.unfinished()?;
        if unfinished.iter().any(|id| !all_owned.contains(id)) {
            return Err(labelled_failure(
                ErrorCode::INVALID_STATE_TRANSITION,
                "Another request in this session has unfinished work. Nothing new was sent.",
                "Finish or stop it: squad send /stop (add -r <session-id> to pick this session)",
                "Start a separate plan: squad run plan --start-over '<goal>'",
                crate::failure::Charge::StageNotStarted,
            ));
        }
        let index = if let Some(i) = existing {
            i
        } else {
            job.steps.push(Step {
                stage,
                id: EventId::new(),
                authorized: None,
            });
            save(&path, &job)?;
            job.steps.len() - 1
        };
        let id = job.steps[index].id;
        if output.json {
            output.record(json!({"type":"plan.stage","stage":NAMES[stage],"key":STAGE_KEYS[stage],"resuming":existing.is_some(),"startOver":"squad run plan --start-over '<goal>'"})).map_err(io_error)?;
        } else if !output.quiet {
            writeln!(output.stderr,"{} {}. Resume (recommended): squad -r run plan. Start over: squad run plan --start-over '<goal>'.",if existing.is_some(){"Resuming"}else{"Planning:"},NAMES[stage]).map_err(io_error)?;
        }
        let remaining = remaining_question_budget(room, &job, index, stage_cap).await?;
        // A journal amount alone is not consent: it is saved before
        // confirmation. Only a committed Tournament confirmation with its
        // original pool can reopen dispatch. Headless runs must also supply
        // consent and a covering cap on this invocation.
        if stage == 0
            && let Some(authorized) = job.steps[index].authorized
            && let Some(confirmed) = crate::adapter::invocation_events(&state, id)
                .rev()
                .find_map(|event| match &event.content {
                    EnvelopePayload::ContestPreflightResult(result)
                        if result.status == PreflightStatus::Confirmed
                            && result.confirmation == Some(Confirmation::Explicit) =>
                    {
                        Some(result)
                    }
                    _ => None,
                })
        {
            let maximum = squad_core::admission::upper_bound_from_usd(authorized)
                .map_err(|_| cost::unknown())?;
            let decision = if consent.interactive && !output.json {
                check_allowance(maximum, remaining)
            } else {
                let shown = maximum as f64 / 1_000_000.0;
                cost::show(output, STAGE_TITLES[stage], shown, shown, stage_cap)?;
                output.stdout.flush().map_err(io_error)?;
                review_stage(consent, output, STAGE_TITLES[stage], remaining, maximum).await
            };
            decision.map_err(|error| stage_unsent(STAGE_TITLES[stage], error))?;
            let queued = room
                .gate
                .owned(&room.room, id)
                .await?
                .into_iter()
                .filter(|id| unfinished.contains(id))
                .collect::<Vec<_>>();
            room.room
                .resume_tournament_engine(confirmed.contest_id, confirmed.plan_id, maximum)
                .await
                .map_err(crate::adapter::error)
                .map_err(|error| stage_failure(STAGE_TITLES[stage], error))?;
            room.gate.allow(Some(&queued));
            finish_stage(room, output, &job.steps[index]).await?;
            stage += 1;
            continue;
        }
        let before = checked_state(&room.room)
            .await
            .map_err(|error| stage_failure(STAGE_TITLES[stage], error))?;
        let mut id = id;
        let mut has_events = !crate::causal::related(&before.events, id).is_empty();
        // A refusal can be replayed long after the quote expired. An expired
        // Tournament cannot be confirmed, so adopting it would ask consent for a
        // stale quote and then strand the stage. Cancel it and start the stage
        // again under a fresh cursor with a new quote and new consent.
        if stage == 0
            && has_events
            && job.steps[index].authorized.is_none()
            && let Ok(quoted) = cost::quote(&room.room, id).await
            && quoted["expiresAt"]
                .as_str()
                .and_then(|at| at.parse::<chrono::DateTime<chrono::Utc>>().ok())
                .is_some_and(|at| at <= chrono::Utc::now())
        {
            // The expired Tournament may still be the room's active contest;
            // cancel it by its quoted ids so a fresh one can start.
            if let (Ok(contest_id), Ok(plan_id)) = (
                serde_json::from_value(quoted["contestId"].clone()),
                serde_json::from_value(quoted["planId"].clone()),
            ) {
                let _ = room
                    .room
                    .submit(Request::ContestCancel {
                        request_id: EventId::new(),
                        contest_id,
                        plan_id,
                    })
                    .await;
            }
            job.steps[index] = Step {
                stage,
                id: EventId::new(),
                authorized: None,
            };
            save(&path, &job)?;
            id = job.steps[index].id;
            has_events = false;
        }
        let request = if stage == 0 && has_events {
            None
        } else {
            Some(
                request(&room.room, &job, stage, id)
                    .await
                    .map_err(|error| stage_failure(STAGE_TITLES[stage], error))?,
            )
        };
        let mut request = request;
        if stage == 4
            && !has_events
            && let Some(Request::FollowupStart { source, .. }) = request.as_mut()
        {
            let (fitted, notes) = fit_prd_source(room, source.clone())
                .await
                .map_err(|error| PlanFailure {
                    error: error.error,
                    public_cause: error.public_cause,
                })?;
            *source = fitted;
            for note in notes {
                if output.json {
                    output
                        .record(json!({"type":"plan.prd_fit","stage":NAMES[stage],"note":note}))
                        .map_err(io_error)?;
                } else if !output.quiet {
                    writeln!(output.stderr, "Note: {note}").map_err(io_error)?;
                }
            }
        }
        let patch_source = match request.as_ref() {
            Some(Request::FollowupStart { source, .. }) if !has_events && stage == 2 => {
                Some(source)
            }
            _ => None,
        };
        let patch_bound = if let Some(source) = patch_source {
            Some(quote_followup(room, source).await?)
        } else {
            None
        };

        // Inspect a new contest without committing its room record. The
        // committed preflight is still checked before any dispatch can start.
        if !has_events
            && matches!(stage, 1 | 3)
            && remaining.is_some()
            && let Some(Request::FollowupStart { source, .. }) = request.as_ref()
        {
            let usd = quote_followup(room, source)
                .await
                .map_err(|error| stage_failure(STAGE_TITLES[stage], error))?;
            let maximum =
                squad_core::admission::upper_bound_from_usd(usd).map_err(|_| cost::unknown())?;
            if let Err(error) = check_allowance(maximum, remaining) {
                let shown = maximum as f64 / 1_000_000.0;
                cost::show(output, STAGE_TITLES[stage], shown, shown, stage_cap)?;
                return Err(stage_failure(STAGE_TITLES[stage], error));
            }
        }

        let result = match request.clone() {
            Some(request) if !has_events && stage != 2 => Some(room.room.submit(request).await),
            _ => None,
        };
        if let Some(RequestResult::PendingConfirmation {
            preflight: PendingPreflight::Question(review),
            ..
        }) = &result
        {
            if let Some(code) = review_question(
                room,
                output,
                review,
                &mut question_approval,
                consent,
                remaining,
                || {
                    job.max_usd = stage_cap;
                    job.steps[index].authorized =
                        Some(review.quote.upper_bound_micros as f64 / 1_000_000.0);
                    save(&path, &job)
                },
            )
            .await?
            {
                return Ok(code);
            }
            finish_stage(room, output, &job.steps[index]).await?;
            stage += 1;
            continue;
        }
        if let Some(result) = &result {
            cost::accepted(result)?;
        }
        let quote = if stage == 2 {
            None
        } else {
            Some(cost::quote(&room.room, id).await?)
        };
        let usd = patch_bound
            .or(job.steps[index].authorized)
            .or_else(|| quote.as_ref().and_then(|q| cost::bound(q).ok()))
            .ok_or_else(cost::unknown)?;
        if stage == 0 && job.forecast.is_none() {
            job.forecast = quote.as_ref().and_then(forecast);
            save(&path, &job)?;
        }
        let p = cost::pending(&room.room, id).await;
        if let Some(PendingPreflight::Contest(preflight)) = &p {
            let notes = clean_reasoning_notes(&preflight.settings);
            if output.json {
                for note in &notes {
                    output
                        .record(
                            json!({"type":"plan.reasoning_note","stage":NAMES[stage],"note":note}),
                        )
                        .map_err(io_error)?;
                }
            } else if !output.quiet {
                writeln!(
                    output.stderr,
                    "Participants: {}",
                    preflight
                        .participants
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                )
                .map_err(io_error)?;
                for note in &notes {
                    writeln!(output.stderr, "Note: {note}").map_err(io_error)?;
                }
            }
        }
        let maximum =
            squad_core::admission::upper_bound_from_usd(usd).map_err(|_| cost::unknown())?;
        let shown = maximum as f64 / 1_000_000.0;
        cost::show(output, STAGE_TITLES[stage], shown, shown, stage_cap)?;
        output.stdout.flush().map_err(io_error)?;
        let decision = review_stage(consent, output, STAGE_TITLES[stage], remaining, maximum).await;
        // Keep an unapproved preflight attached to this cursor. Canceling
        // it would require creating a new stage just to review the same work.
        decision.map_err(|error| stage_unsent(STAGE_TITLES[stage], error))?;
        if let Some(source) = patch_source
            && quote_followup(room, source).await? != usd
        {
            return Err(stage_unsent(
                STAGE_TITLES[stage],
                failure(
                    ErrorCode::COST_EXCEEDED_APPROVAL,
                    "Patch worst case changed during review. No new work started for this stage. Review the new quote before continuing.",
                ),
            ));
        }
        job.max_usd = stage_cap;
        job.steps[index].authorized = Some(usd);
        save(&path, &job)?;
        if let Some(p) = p {
            // The approved amount stays saved only if the confirmation lands.
            if let Err(error) = cost::accepted(&cost::resolve(&room.room, &p, true).await) {
                job.steps[index].authorized = None;
                save(&path, &job)?;
                return Err(stage_unsent(STAGE_TITLES[stage], error));
            }
        } else if !has_events
            && stage == 2
            && let Some(request) = request
        {
            cost::accepted(&room.room.submit(request).await)?;
        }
        let ids = room.gate.owned(&room.room, id).await?;
        room.gate.allow(Some(&ids));
        finish_stage(room, output, &job.steps[index]).await?;
        stage += 1;
    }
    let id = job.steps.get(4).ok_or_else(cost::unknown)?.id;
    let state = scoped(checked_state(&room.room).await?, id);
    let id = latest(&state, "contest.artifact", Some("bass_ackwards_prd.report"))?;
    let body = state
        .events
        .iter()
        .find_map(|e| match &e.content {
            EnvelopePayload::ContestArtifact(a) if e.base.id == id => a.body.as_ref(),
            _ => None,
        })
        .ok_or_else(|| failure(ErrorCode::NOT_READY, "PRD report missing"))?;
    let saved = body["path"]
        .as_str()
        .ok_or_else(|| failure(ErrorCode::NOT_READY, "PRD path missing"))?;
    let template = body["markdown"]
        .as_str()
        .ok_or_else(|| failure(ErrorCode::NOT_READY, "PRD content missing"))?;
    // One closing call on the judge writes the clean final PRD. Whatever happens
    // to it, the template PRD above is already saved and is never lost.
    let mut stopped = None;
    let mut final_text = None;
    match final_write_stage(room, output, consent, &mut job, &path).await {
        Ok(FinalWrite::Written(text)) => final_text = Some(text),
        Ok(FinalWrite::Template(reason)) => note_final_write_skipped(output, &reason)?,
        Err(error) => {
            note_final_write_skipped(output, &error.error.message)?;
            stopped = Some(error);
        }
    }
    if output.json {
        usage(room, output, false).await?;
    }
    let contest_id = state
        .events
        .iter()
        .rev()
        .find_map(|event| match &event.content {
            EnvelopePayload::ContestArtifact(artifact)
                if artifact.artifact_kind.as_str() == "bass_ackwards_prd.report" =>
            {
                Some(artifact.contest_id)
            }
            _ => None,
        });
    let code = save_prd(
        output,
        session,
        args.output.as_deref(),
        Path::new(saved),
        template,
        final_text.as_deref(),
        contest_id,
    )?;
    match stopped {
        Some(error) => Err(error),
        None => Ok(code),
    }
}

/// The closing stage's result: the clean PRD, or why the template PRD stands in.
enum FinalWrite {
    Written(String),
    Template(String),
}

fn note_final_write_skipped(output: &mut Output<'_>, reason: &str) -> Result<(), RoomError> {
    if output.json {
        output
            .record(json!({"type":"plan.final_write_skipped","stage":STAGE_KEYS[FINAL_STAGE],"reason":reason}))
            .map_err(io_error)
    } else if !output.quiet {
        writeln!(
            output.stderr,
            "The final PRD was not written, so the PRD template with all its evidence is your result. Why: {}",
            squad_tui::markdown::sanitize(reason)
        )
        .map_err(io_error)
    } else {
        Ok(())
    }
}

/// `<stem>.evidence.md` beside the requested file.
fn evidence_path(path: &Path) -> std::path::PathBuf {
    let stem = path
        .file_stem()
        .map_or_else(|| "prd".into(), |stem| stem.to_string_lossy().into_owned());
    path.with_file_name(format!("{stem}.evidence.md"))
}

/// Write the user's result: the final PRD (or the template when there is none)
/// to `-o`, the template with all evidence beside it, and say where both are.
fn save_prd(
    output: &mut Output<'_>,
    session: Option<&str>,
    destination: Option<&Path>,
    saved_template: &Path,
    template: &str,
    final_text: Option<&str>,
    contest_id: Option<ContestId>,
) -> Result<u8, PlanFailure> {
    // The final PRD is retained in the data folder first, so a failed copy never loses it.
    let retained = match final_text {
        Some(text) => {
            // Our own retained copy: a resume rewrites it instead of piling up numbered copies.
            let name = saved_template.with_extension("final.md");
            squad_store::document::export_markdown(
                &name,
                text,
                squad_store::document::ExportChoice::Replace,
            )
            .map_err(io_error)?
        }
        None => saved_template.to_path_buf(),
    };
    let markdown = final_text.unwrap_or(template);
    let mut evidence = final_text.map(|_| saved_template.to_string_lossy().into_owned());
    let path = if let Some(path) = destination {
        let announce = !output.json && !output.quiet;
        let saved_path =
            match crate::export::write_private_choosing(path, markdown, announce, announce) {
                Ok(Some(saved_path)) => saved_path,
                Ok(None) => {
                    writeln!(output.stdout, "Export cancelled.").map_err(io_error)?;
                    return Ok(0);
                }
                Err(error) => {
                    let contest_id = contest_id
                        .ok_or_else(|| failure(ErrorCode::NOT_READY, "PRD contest missing"))?;
                    output
                        .plan_copy_failure(session, &retained, path, contest_id, &error)
                        .map_err(io_error)?;
                    return Ok(4);
                }
            };
        if final_text.is_some() {
            // The template, with every source excerpt, run detail and the models line.
            match crate::export::write_private_choosing(
                &evidence_path(&saved_path),
                template,
                false,
                announce,
            ) {
                Ok(Some(written)) => evidence = Some(written.to_string_lossy().into_owned()),
                _ => {
                    let _ = writeln!(
                        output.stderr,
                        "The evidence copy could not be written beside the PRD; it is saved at {}.",
                        saved_template.display()
                    );
                }
            }
        }
        saved_path.to_string_lossy().into_owned()
    } else {
        retained.to_string_lossy().into_owned()
    };
    if output.json {
        output
            .record(json!({"type":"plan.saved","path":path,"evidencePath":evidence,"finalWrite":final_text.is_some(),"markdown":squad_store::document::escape_markdown(markdown)}))
            .map_err(io_error)?;
    } else if !output.quiet {
        writeln!(
            output.stdout,
            "Completed.\nSaved PRD: {}",
            squad_tui::markdown::sanitize(&path)
        )
        .map_err(io_error)?;
        if let Some(evidence) = &evidence {
            writeln!(
                output.stdout,
                "Evidence (sources, run details, models): {}",
                squad_tui::markdown::sanitize(evidence)
            )
            .map_err(io_error)?;
        }
    }
    Ok(0)
}

/// The one closing call: the judge's model writes the final PRD from the plan and
/// the review findings. It is priced, approved and journaled like every stage, a
/// finished write is never bought again, and an unknown outcome is never resent.
async fn final_write_stage(
    room: &DeferredRoom,
    output: &mut Output<'_>,
    consent: &mut PlanConsent<'_>,
    job: &mut Job,
    path: &Path,
) -> Result<FinalWrite, PlanFailure> {
    let title = STAGE_TITLES[FINAL_STAGE];
    room.gate.hold();
    let state = checked_state(&room.room)
        .await
        .map_err(|error| stage_unsent(title, error))?;
    let stage_cap = job.max_usd;
    if let Some(step) = job.steps.get(FINAL_STAGE) {
        let progress = RoomHandle::progress(&state, step.id);
        let possible = possible_charge(room, step)
            .await
            .map_err(|e| stage_failure(title, e))?;
        if progress == Progress::Succeeded
            && !crate::causal::related(&state.events, step.id).is_empty()
        {
            if let Some(amount) = possible {
                show_completed_charge(output, step, amount).map_err(|e| stage_failure(title, e))?;
            }
            let plan = final_plan_text(room, job, step.id, &state).await;
            return read_final_write(&state, step.id, plan.as_deref());
        }
        // An unknown outcome is never resent and never reported as "nothing could
        // have been charged": say what may have been charged, keep the template
        // PRD, and stop with the same code as every other stage.
        if let Some(amount) = possible {
            return Err(unknown_final_write(output, amount)?);
        }
        if progress == Progress::Failed {
            return Ok(FinalWrite::Template(step_failure(&state, step.id).message));
        }
    }
    let existing = job.steps.get(FINAL_STAGE).is_some();
    if !existing {
        let unfinished = room.gate.unfinished().map_err(|e| stage_unsent(title, e))?;
        let mut owned = Vec::new();
        for step in &job.steps {
            owned.extend(
                room.gate
                    .owned(&room.room, step.id)
                    .await
                    .map_err(|e| stage_unsent(title, e))?,
            );
        }
        if unfinished.iter().any(|id| !owned.contains(id)) {
            return Ok(FinalWrite::Template(
                "Another request in this session has unfinished work, so nothing new was sent."
                    .into(),
            ));
        }
        job.steps.push(Step {
            stage: FINAL_STAGE,
            id: EventId::new(),
            authorized: None,
        });
        save(path, job).map_err(|e| stage_unsent(title, e))?;
    }
    let index = job.steps.len() - 1;
    let id = job.steps[index].id;
    if output.json {
        output.record(json!({"type":"plan.stage","stage":NAMES[FINAL_STAGE],"key":STAGE_KEYS[FINAL_STAGE],"resuming":existing,"startOver":"squad run plan --start-over '<goal>'"})).map_err(io_error)?;
    } else if !output.quiet {
        writeln!(output.stderr, "{} {}. Resume (recommended): squad -r run plan. Start over: squad run plan --start-over '<goal>'.", if existing { "Resuming" } else { "Planning:" }, NAMES[FINAL_STAGE]).map_err(io_error)?;
    }
    let remaining = remaining_question_budget(room, job, index, stage_cap)
        .await
        .map_err(|e| stage_unsent(title, e))?;
    let request = request(&room.room, job, FINAL_STAGE, id)
        .await
        .map_err(|e| stage_unsent(title, e))?;
    let Request::FollowupStart { source, .. } = &request else {
        return Err(stage_unsent(title, cost::unknown()));
    };
    let plan = plan_text(source, &state);
    let has_events = !crate::causal::related(&state.events, id).is_empty();
    let usd = match quote_followup(room, source).await {
        Ok(usd) => usd,
        // The judge cannot fund a complete PRD: no paid call, the template stands.
        Err(error) if error.code == ErrorCode::MODEL_PARAMETER_UNSUPPORTED => {
            return Ok(FinalWrite::Template(error.message));
        }
        Err(error) => return Err(stage_unsent(title, error)),
    };
    let maximum = squad_core::admission::upper_bound_from_usd(usd)
        .map_err(|_| stage_unsent(title, cost::unknown()))?;
    let shown = maximum as f64 / 1_000_000.0;
    cost::show(output, title, shown, shown, stage_cap).map_err(|e| stage_unsent(title, e))?;
    output.stdout.flush().map_err(io_error)?;
    match review_stage(consent, output, title, remaining, maximum).await {
        Ok(()) => {}
        // A cap that cannot fund the closing write can never be raised by resuming
        // (a resume keeps the lower cap), so it must not stop a finished plan: the
        // template PRD is the result, with the exact way to buy the write.
        Err(error) if error.code == ErrorCode::DAILY_MAX_REACHED => {
            return Ok(FinalWrite::Template(format!(
                "The final write's worst case is ${}.{:06}, more than the {} of the --max-usd allowance left. Nothing was sent. To buy it, start a new plan with a higher cap: squad run plan --start-over '<goal>' --yes --max-usd <cap> (every stage runs and is charged again).",
                maximum / 1_000_000,
                maximum % 1_000_000,
                remaining.map_or_else(
                    || "none".to_owned(),
                    |left| format!("${}.{:06}", left / 1_000_000, left % 1_000_000)
                ),
            )));
        }
        Err(error) => return Err(stage_unsent(title, error)),
    }
    if quote_followup(room, source)
        .await
        .map_err(|e| stage_unsent(title, e))?
        != usd
    {
        return Err(stage_unsent(
            title,
            failure(
                ErrorCode::COST_EXCEEDED_APPROVAL,
                "The final PRD worst case changed during review. No new work started for this stage. Review the new quote before continuing.",
            ),
        ));
    }
    job.max_usd = stage_cap;
    job.steps[index].authorized = Some(usd);
    save(path, job).map_err(|e| stage_unsent(title, e))?;
    if !has_events {
        let accepted = room.room.submit(request).await;
        if let Err(error) = cost::accepted(&accepted) {
            return Ok(FinalWrite::Template(error.message));
        }
    }
    let ids = room
        .gate
        .owned(&room.room, id)
        .await
        .map_err(|e| stage_unsent(title, e))?;
    room.gate.allow(Some(&ids));
    if let Err(error) = finish_stage(room, output, &job.steps[index]).await {
        // A failure that may have been charged stops the plan (template saved, same
        // code as other stages); one known to be unbilled leaves the template PRD.
        return match possible_charge(room, &job.steps[index]).await {
            Ok(None) => Ok(FinalWrite::Template(error.error.message)),
            Ok(Some(amount)) => {
                show_charge_notice(output, FINAL_STAGE, amount, &unknown_charge_message(amount))
                    .map_err(|e| stage_failure(title, e))?;
                Err(error)
            }
            Err(_) => Err(error),
        };
    }
    let state = checked_state(&room.room)
        .await
        .map_err(|e| stage_failure(title, e))?;
    read_final_write(&state, id, plan.as_deref())
}

/// The unknown-outcome stop of the closing write: report the possible charge, say
/// it is never resent, and fail with the code every other stage uses.
fn unknown_final_write(output: &mut Output<'_>, amount: u64) -> Result<PlanFailure, PlanFailure> {
    let message = format!(
        "{} The final write is never resent automatically; the PRD template is your result.",
        unknown_charge_message(amount)
    );
    show_charge_notice(output, FINAL_STAGE, amount, &message)
        .map_err(|e| stage_failure(STAGE_TITLES[FINAL_STAGE], e))?;
    Ok(stop_plan(
        FINAL_STAGE,
        failure(ErrorCode::COST_EXCEEDED_APPROVAL, &message),
        ceiling_charge(Some(amount)),
    ))
}

/// The plan the final write was asked to carry, from the saved material.
fn plan_text(source: &SavedFollowup, state: &crate::adapter::State) -> Option<String> {
    squad_protocol::followup::resolve_saved_followup(source, |id| {
        state
            .events
            .iter()
            .find(|event| event.base.id == id)
            .map(|event| event.content.clone())
    })
    .ok()
    .map(|content| content.plan)
}

async fn final_plan_text(
    room: &DeferredRoom,
    job: &Job,
    id: EventId,
    state: &crate::adapter::State,
) -> Option<String> {
    match request(&room.room, job, FINAL_STAGE, id).await.ok()? {
        Request::FollowupStart { source, .. } => plan_text(&source, state),
        _ => None,
    }
}

/// The completed write's text, or a reason it cannot stand as the final PRD.
fn read_final_write(
    state: &crate::adapter::State,
    id: EventId,
    plan: Option<&str>,
) -> Result<FinalWrite, PlanFailure> {
    let keep = crate::causal::related(&state.events, id);
    let reply = state
        .events
        .iter()
        .rev()
        .filter(|event| keep.contains(&event.base.id))
        .find_map(|event| match &event.content {
            EnvelopePayload::MessageFinal(reply) => Some(reply),
            _ => None,
        });
    Ok(match reply {
        Some(reply) => {
            judge_final_write(&reply.completed.finish_reason, reply.content.as_str(), plan)
        }
        None => FinalWrite::Template("The final PRD came back empty.".into()),
    })
}

/// Whether a finished write may stand as the final PRD: it must have stopped on
/// its own, say something, and still carry the plan. Anything else is a cut-off,
/// a filter or refusal, or a summary, and the template PRD stands instead.
fn judge_final_write(finish: &FinishReason, content: &str, plan: Option<&str>) -> FinalWrite {
    match *finish {
        FinishReason::Length => {
            return FinalWrite::Template("The final PRD was cut off by its output limit.".into());
        }
        FinishReason::ContentFilter => {
            return FinalWrite::Template(
                "The final PRD was stopped by the model's content filter.".into(),
            );
        }
        FinishReason::Stop => {}
    }
    if content.trim().is_empty() {
        return FinalWrite::Template("The final PRD came back empty.".into());
    }
    if plan.is_some_and(|plan| !squad_protocol::followup::final_write_covers_plan(content, plan)) {
        return FinalWrite::Template(
            "The final PRD came back too short to carry the plan (a refusal or a summary), so it was not used."
                .into(),
        );
    }
    FinalWrite::Written(content.to_owned())
}

/// Fingerprint of everything that prices or routes a saved plan. Only the models
/// this room can call (members, judge and their free variants) are pinned; an
/// unrelated catalog addition or price change must not strand a finished or
/// paused plan. `whole_catalog` reproduces the older, broader fingerprint so
/// plans saved before this change still resume.
fn plan_signature(
    room: &DeferredRoom,
    state: &crate::adapter::State,
    templates: &std::collections::BTreeMap<String, String>,
    whole_catalog: bool,
) -> Value {
    let snapshot = room.gate.snapshot();
    let models: std::collections::BTreeMap<_, _> = if whole_catalog {
        snapshot.catalog.models.clone()
    } else {
        let mut relevant = std::collections::BTreeSet::new();
        for pinned in snapshot
            .members
            .iter()
            .chain(std::iter::once(&snapshot.judge))
        {
            for id in [
                Some(pinned.configured.as_str()),
                pinned.model.as_ref().map(|m| m.id.as_str()),
            ]
            .into_iter()
            .flatten()
            {
                let base = id.strip_suffix(":free").unwrap_or(id);
                relevant.extend([id.to_owned(), base.to_owned(), format!("{base}:free")]);
            }
        }
        snapshot
            .catalog
            .models
            .iter()
            .filter(|(id, _)| relevant.contains(*id))
            .map(|(id, model)| (id.clone(), model.clone()))
            .collect()
    };
    json!({"templates":templates,"models":models,"provider":room.config.openrouter_base_url,"threshold":room.threshold,"agents":format!("{:?}",room.config.agents),"judge":format!("{:?}",room.config.judge),"user":room.config.user.name,"prompts":format!("{:?}",room.config.prompts),"vars":state.room.vars})
}

fn stage_failure(stage: &str, error: RoomError) -> PlanFailure {
    stage_failure_charged(stage, error, crate::failure::Charge::Unknown)
}
/// A stage stopped before any request was sent: nothing can have been charged.
fn stage_unsent(stage: &str, error: RoomError) -> PlanFailure {
    stage_failure_charged(stage, error, crate::failure::Charge::StageNotStarted)
}
fn stage_failure_charged(
    stage: &str,
    mut error: RoomError,
    charge: crate::failure::Charge,
) -> PlanFailure {
    let own_choices = error.message.contains("\n1. Recommended");
    error.message = if own_choices {
        format!(
            "Planning stopped during {stage} [{:?}]. {}",
            error.code, error.message
        )
    } else {
        format!(
            "Planning stopped during {stage} [{:?}]. {}\nRun squad export room --resume to inspect the saved session, or squad --resume to open it.",
            error.code, error.message
        )
    };
    let report = StageReport {
        text: squad_protocol::public_failure::redact_text(&error.message),
        charge,
    };
    PlanFailure {
        error,
        public_cause: Some(crate::failure::PublicCause::plan_stage(report)),
    }
}

fn is_tournament_recovery(error: &ErrorPayload) -> bool {
    error
        .recovery
        .as_ref()
        .is_some_and(|decision| decision.details["tournamentRecovery"] == true)
}

fn step_failure(state: &crate::adapter::State, request: EventId) -> RoomError {
    let events: Vec<_> = crate::adapter::invocation_events(state, request).collect();
    let mut errors = events
        .iter()
        .rev()
        .filter_map(|event| match &event.content {
            EnvelopePayload::Error(error) => Some(error),
            EnvelopePayload::WorkState(work) => work.error.as_ref(),
            _ => None,
        });
    let latest = errors.next();
    // A Tournament recovery offer can follow the underlying provider or budget error.
    let error = latest
        .filter(|error| !is_tournament_recovery(error))
        .or_else(|| errors.find(|error| !is_tournament_recovery(error)))
        .or(latest);
    if events.iter().any(|event| {
        matches!(&event.content,
        EnvelopePayload::TournamentState(tournament)
        if tournament.state == TournamentStatus::Failed
            && tournament.terminal_reason.as_deref() == Some("No usable entrant answers"))
    }) {
        return failure(
            error.map_or(ErrorCode::INVALID_STATE_TRANSITION, |error| error.code),
            "No usable entrant answers",
        );
    }
    if let Some(error) = error {
        return failure(
            error.code,
            squad_protocol::public_failure::cause(error.code, error.provider_status, ""),
        );
    }
    if let Some(tournament) = events.iter().rev().find_map(|event| match &event.content {
        EnvelopePayload::TournamentState(tournament) if tournament.state.is_terminal() => {
            Some(tournament)
        }
        _ => None,
    }) {
        return match tournament.state {
            TournamentStatus::Stopped => failure(ErrorCode::WORK_CANCELLED, "Tournament stopped."),
            _ => failure(
                ErrorCode::PROVIDER_ERROR,
                "Tournament ended without an accepted champion.",
            ),
        };
    }
    failure(
        ErrorCode::NOT_READY,
        "The saved stage ended without a usable result or an error detail.",
    )
}

async fn wait(room: &RoomHandle, id: EventId) -> Result<crate::adapter::State, RoomError> {
    let mut feed = room.subscribe();
    loop {
        let state = checked_state(room).await?;
        match RoomHandle::progress(&state, id) {
            Progress::Succeeded => return Ok(state),
            Progress::Failed => return Err(step_failure(&state, id)),
            Progress::AwaitingHuman => {
                return Err(failure(
                    ErrorCode::INVALID_STATE_TRANSITION,
                    "Planning needs human input; resume the saved session",
                ));
            }
            Progress::Running => {}
        }
        tokio::select! { _ = feed.recv() => {}, _ = tokio::time::sleep(std::time::Duration::from_millis(100)) => {} }
    }
}
fn latest(
    state: &crate::adapter::State,
    kind: &str,
    artifact: Option<&str>,
) -> Result<EventId, RoomError> {
    state.events.iter().rev().find(|e| serde_json::to_value(e).is_ok_and(|v| v["kind"] == kind) && artifact.is_none_or(|name| matches!(&e.content, EnvelopePayload::ContestArtifact(a) if a.artifact_kind.as_str() == name)))
        .map(|e| e.base.id).ok_or_else(|| failure(ErrorCode::NOT_READY, "Planning step produced no saved material"))
}

#[cfg(test)]
mod question_review_tests {
    use super::question_approval;
    use crate::failure::PublicPhrase;

    #[test]
    fn question_quote_over_remaining_allowance_is_a_budget_exit() {
        let error = super::check_allowance(600_000, Some(599_999)).unwrap_err();
        assert_eq!(error.code, squad_protocol::ErrorCode::DAILY_MAX_REACHED);
        assert_eq!(crate::explain::exit_code(error.code), 6);
        assert!(super::check_allowance(600_000, Some(600_000)).is_ok());
    }

    #[test]
    fn oversized_question_pauses_even_with_yes_and_preserves_consent() {
        let mut yes = true;
        assert!(matches!(
            question_approval(false, &mut yes),
            Err(PublicPhrase::PlanQuestionCeiling)
        ));
        assert!(yes);
        assert!(question_approval(true, &mut yes).is_ok());
        assert!(matches!(
            question_approval(true, &mut yes),
            Err(PublicPhrase::PlanQuestionReview)
        ));
    }
}

#[cfg(test)]
mod charge_truth {
    use super::*;

    fn shown(amount: Option<u64>) -> String {
        let failure = stop_plan(
            0,
            failure(
                ErrorCode::RATE_LIMITED,
                "The provider is rate limiting this request.",
            ),
            ceiling_charge(amount),
        );
        crate::failure::render_public(failure.error.code, failure.public_cause.as_ref().unwrap())
    }

    #[test]
    fn a_zero_ceiling_is_a_free_call_that_cannot_be_billed() {
        let text = shown(Some(0));
        assert!(text.contains("Free model, no charge possible"), "{text}");
        assert!(!text.contains("Cost unknown"), "{text}");
        assert!(!text.contains("may remain billable"), "{text}");
    }

    #[test]
    fn a_real_or_unproven_ceiling_keeps_the_unknown_charge_warning() {
        for amount in [Some(1), Some(250_000), None] {
            let text = shown(amount);
            assert!(text.contains("Cost unknown"), "{amount:?}: {text}");
            assert!(!text.contains("Free model"), "{amount:?}: {text}");
        }
    }
}

#[cfg(test)]
mod money_wording_tests {
    use super::*;
    #[test]
    fn a_missing_saved_ceiling_is_unknown_never_free() {
        assert!(saved_ceiling_micros(None).is_err());
        assert_eq!(saved_ceiling_micros(Some(0.0)).unwrap(), 0);
        assert!(saved_ceiling_micros(Some(0.5)).unwrap() > 0);
        assert!(matches!(
            ceiling_charge(None),
            crate::failure::Charge::Unknown
        ));
        assert!(matches!(
            ceiling_charge(Some(0)),
            crate::failure::Charge::Free
        ));
        assert!(matches!(
            ceiling_charge(Some(7)),
            crate::failure::Charge::Unknown
        ));
    }
    #[test]
    fn reasoning_notes_drop_terminal_control_sequences() {
        let settings = json!({"reasoningNotes": ["@a thinks at low effort\u{1b}[2J\u{7}", 5]});
        let notes = clean_reasoning_notes(&settings);
        assert_eq!(notes.len(), 1);
        assert!(
            !notes[0].contains('\u{1b}') && !notes[0].contains('\u{7}'),
            "{notes:?}"
        );
        assert!(notes[0].contains("thinks at low effort"));
    }
    #[test]
    fn stage_refusals_never_say_no_work_started_after_earlier_stages() {
        let text = crate::failure::charge_text(crate::failure::Charge::StageNotStarted);
        assert!(
            text.contains("No new work started for this stage"),
            "{text}"
        );
        assert!(!text.contains("No work started"), "{text}");
        assert!(
            text.contains("keep their saved results and charges"),
            "{text}"
        );
    }
}

#[cfg(test)]
mod commitment_tests {
    use super::StageLedger;

    fn settled() -> StageLedger {
        StageLedger {
            ceiling: 71_077_216,
            complete: true,
            attempts: 3,
            unresolved: 0,
            unsettled: None,
            in_flight: false,
            charges: vec![Some(2_100_000), Some(150_000), Some(1_000_001)],
        }
    }

    #[test]
    fn settled_complete_stage_commits_only_its_known_final_charges() {
        assert_eq!(settled().committed(), 3_250_001);
    }

    #[test]
    fn unknown_unsettled_or_unfinished_stage_keeps_the_whole_ceiling() {
        let ceiling = settled().ceiling;
        type Change = fn(&mut StageLedger);
        let cases: [(&str, Change); 7] = [
            ("unknown outcome", |l| l.charges.push(None)),
            ("unsettled reservation", |l| l.unsettled = Some(5)),
            ("unresolved attempt", |l| l.unresolved = 1),
            ("in flight", |l| l.in_flight = true),
            ("not complete", |l| l.complete = false),
            ("attempt without a final cost", |l| l.attempts = 4),
            ("no charge records", |l| l.charges.clear()),
        ];
        for (name, change) in cases {
            let mut ledger = settled();
            change(&mut ledger);
            assert_eq!(ledger.committed(), ceiling, "{name}");
        }
    }

    #[test]
    fn an_unsettled_liability_above_the_ceiling_still_wins() {
        let mut ledger = settled();
        ledger.unsettled = Some(80_000_000);
        assert_eq!(ledger.committed(), 80_000_000);
        let mut over = settled();
        over.complete = false;
        over.charges = vec![Some(90_000_000)];
        assert_eq!(over.committed(), 90_000_000);
    }
}

#[cfg(test)]
mod prd_fit_tests {
    use super::*;

    fn source(participants: &[&str], summary: bool) -> SavedFollowup {
        let nicks: Vec<MemberNick> = participants.iter().map(|n| n.parse().unwrap()).collect();
        SavedFollowup {
            mode: FollowupMode::Prd,
            question: EventId::new(),
            plan: None,
            final_entries: vec![],
            findings: vec![],
            leader: nicks.first().cloned(),
            participants: nicks,
            summary,
            prd_staged: false,
            prd_free_roster: false,
        }
    }

    fn refusal(
        options: &[(&str, &SavedFollowup)],
        disabled: Value,
        failures: Value,
    ) -> ErrorPayload {
        let kinds: serde_json::Map<String, Value> = options
            .iter()
            .enumerate()
            .map(|(i, (kind, _))| (i.to_string(), json!(kind)))
            .collect();
        serde_json::from_value(json!({
            "code": "CONTEXT_TOO_LARGE",
            "text": "The full PRD does not fit the selected models.",
            "retryable": false,
            "recovery": {
                "options": options.iter().enumerate().map(|(i, (_, source))| json!({
                    "key": (i + 1).to_string(), "label": "option", "selected": false,
                    "action": "submit", "draft": serde_json::to_string(source).unwrap(),
                })).collect::<Vec<_>>(),
                "details": {"prdProgression": kinds, "disabled": disabled, "prdContextFailures": failures},
            },
        }))
        .unwrap()
    }

    fn row(member: &str, model: &str, needs: u64, window: u64) -> Value {
        json!({"member": member, "model": model, "requiredUpperBound": needs,
               "contextTokens": window, "overBy": needs - window})
    }

    #[test]
    fn full_material_with_a_smaller_roster_beats_a_summary() {
        let full = source(&["member0", "member1", "member2"], false);
        let without = source(&["member0", "member1"], false);
        let summary = source(&["member0", "member1", "member2"], true);
        let error = refusal(
            &[("summary", &summary), ("members", &without)],
            json!({}),
            json!([row("member2", "fixture/small", 280_142, 256_000)]),
        );
        let (next, kind) = prd_next_source(&error).unwrap();
        assert_eq!(kind, "members");
        assert!(!next.summary);
        assert_eq!(next.participants.len(), 2);
        assert!(full.participants.len() > next.participants.len());
    }

    #[test]
    fn unavailable_choices_and_paid_to_free_swaps_are_never_taken() {
        let summary = source(&["member0", "member1", "member2"], true);
        let without = source(&["member0", "member1"], false);
        let free = source(&["member3", "member4", "member5"], false);
        let error = refusal(
            &[
                ("members", &without),
                ("free_proven_roster", &free),
                ("summary", &summary),
            ],
            json!({"0": "member1's context is too small"}),
            json!([]),
        );
        let (next, kind) = prd_next_source(&error).unwrap();
        assert_eq!(kind, "summary");
        assert!(next.summary);
        let none = refusal(
            &[("members", &without), ("free_proven_roster", &free)],
            json!({"0": "too small"}),
            json!([]),
        );
        assert!(prd_next_source(&none).is_none());
    }

    #[test]
    fn nothing_fitting_names_the_model_the_size_and_the_limit() {
        let error = refusal(
            &[],
            json!({}),
            json!([
                row(
                    "member2",
                    "nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free",
                    280_142,
                    256_000
                ),
                row("member4", "google/gemma-4-31b-it:free", 480_450, 262_144),
            ]),
        );
        let failure = prd_no_fit(&error);
        let text = &failure.error.message;
        assert_eq!(failure.error.code, ErrorCode::CONTEXT_TOO_LARGE);
        assert!(text.contains("google/gemma-4-31b-it:free"), "{text}");
        assert!(text.contains("480450") && text.contains("262144"), "{text}");
        assert!(text.contains("squad -r"), "{text}");
        assert!(!text.contains("Shorten the material"), "{text}");
        assert!(!text.contains("squad --help"), "{text}");
    }
}
#[cfg(test)]
mod final_record_resolution {
    use super::*;
    #[test]
    fn an_unknown_record_with_a_later_final_one_counts_no_unknown() {
        let (done, lost) = (WorkId::new(), WorkId::new());
        let mut charges = std::collections::BTreeMap::from([((done, 1), None), ((lost, 1), None)]);
        resolve_final_records(
            [(done, 1, Some(0.5)), (WorkId::new(), 1, Some(9.0))],
            &mut charges,
        );
        assert_eq!(charges[&(done, 1)], Some(0.5));
        assert_eq!(charges.values().filter(|n| n.is_none()).count(), 1);
    }
}

#[cfg(test)]
mod final_write_tests {
    use super::*;

    fn long_plan() -> String {
        let mut plan = String::new();
        for m in 1..=4 {
            plan.push_str(&format!(
                "## Milestone {m}\n{}\n",
                "work item with a testable done criterion ".repeat(30)
            ));
        }
        plan
    }

    fn template_reason(outcome: FinalWrite) -> String {
        match outcome {
            FinalWrite::Template(reason) => reason,
            FinalWrite::Written(_) => panic!("the write must not stand as the final PRD"),
        }
    }

    #[test]
    fn a_filtered_refused_or_summary_write_falls_back_to_the_template() {
        let plan = long_plan();
        let full = format!("# PRD\n{plan}\nWith extra requirements.");
        assert!(matches!(
            judge_final_write(&FinishReason::Stop, &full, Some(&plan)),
            FinalWrite::Written(_)
        ));
        assert!(
            template_reason(judge_final_write(
                &FinishReason::ContentFilter,
                &full,
                Some(&plan)
            ))
            .contains("content filter")
        );
        assert!(
            template_reason(judge_final_write(&FinishReason::Length, &full, Some(&plan)))
                .contains("cut off")
        );
        assert!(
            template_reason(judge_final_write(
                &FinishReason::Stop,
                "I can't help with writing that document.",
                Some(&plan)
            ))
            .contains("too short")
        );
        assert!(
            template_reason(judge_final_write(
                &FinishReason::Stop,
                "# PRD\n## Milestone 1\nBuild it.\n## Milestone 2\nShip it.",
                Some(&plan)
            ))
            .contains("too short")
        );
        assert!(
            template_reason(judge_final_write(&FinishReason::Stop, "  \n", Some(&plan)))
                .contains("empty")
        );
        // Without the plan to compare against, a complete answer still stands.
        assert!(matches!(
            judge_final_write(&FinishReason::Stop, "# PRD", None),
            FinalWrite::Written(_)
        ));
    }
}
