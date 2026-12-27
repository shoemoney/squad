//! `squad doctor`: what Squad would use, and (online) whether each model can be priced.
use crate::{
    config::{self, Config, LoadOptions},
    modes::Mode,
    money::{fmt_usd, usd_up},
    openrouter, price_words,
};
use std::collections::BTreeMap;

pub async fn run(
    options: &LoadOptions,
    env: &BTreeMap<String, String>,
    online: bool,
) -> (String, u8) {
    run_with_seats(options, env, online, false).await
}

pub async fn run_with_seats(
    options: &LoadOptions,
    env: &BTreeMap<String, String>,
    online: bool,
    seats: bool,
) -> (String, u8) {
    let loaded = config::load(options, env);
    report(options, env, online, seats, loaded).await
}

/// The doctor text for an already loaded configuration.
async fn report(
    options: &LoadOptions,
    env: &BTreeMap<String, String>,
    online: bool,
    seats: bool,
    loaded: Result<Config, Vec<config::ConfigError>>,
) -> (String, u8) {
    let mut text = String::from("Squad doctor\n");
    let mut failed = false;
    let mut line = |label: &str, ok: Option<bool>, detail: String| {
        let tag = match ok {
            Some(true) => "OK  ",
            Some(false) => "FAIL",
            None => "info",
        };
        text.push_str(&format!("{tag} {label}: {detail}\n"));
        if ok == Some(false) {
            failed = true;
        }
    };
    let file = config::select_file(options, env);
    match &file {
        Ok(Some(path)) => line("Env file", Some(true), path.display().to_string()),
        Ok(None) => line(
            "Env file",
            None,
            "none found (using the process environment and defaults); `squad setup` creates one"
                .into(),
        ),
        Err(error) => line("Env file", Some(false), error.to_string()),
    }
    if seats && let Some(path) = config::seats_file(env) {
        line("Seat configuration file", None, path.display().to_string());
    }
    let mut next = "Fix the failure (recommended): squad setup".to_owned();
    let cfg = match &loaded {
        Ok(cfg) => Some(cfg),
        Err(errors) => {
            for error in errors {
                let seat_error = error.seat_key().is_some()
                    || matches!(error,
                    config::ConfigError::EnvFileUnreadable(p)
                    | config::ConfigError::EnvFileNotFound(p)
                    | config::ConfigError::EnvFileSyntax { path: p, .. }
                    if Some(p) == config::seats_file(env).as_ref());
                if seats && seat_error {
                    let source = error.seat_source().map(str::to_owned).unwrap_or_else(|| {
                        config::seats_file(env).map_or_else(
                            || "process environment".into(),
                            |p| p.display().to_string(),
                        )
                    });
                    next = if source == "process environment" {
                        "Fix seat configuration (recommended): correct or unset the reported variable in the process environment".into()
                    } else {
                        format!(
                            "Fix seat configuration (recommended): edit {source} and correct the reported line"
                        )
                    };
                }
                line("Configuration", Some(false), error.to_string());
            }
            None
        }
    };
    // Seats change what a plain doctor says. `--seats` reports them in full further down.
    let routed = cfg.filter(|c| !seats && !c.seats.is_empty());
    if let Some(cfg) = cfg {
        line(
            "OPENROUTER_API_KEY",
            Some(true),
            format!("set ({} characters)", cfg.api_key.expose().chars().count()),
        );
        for member in &cfg.members {
            let detail = if routed.is_some() {
                let seat = crate::cli_seats::member_seat(&member.nick);
                route(cfg, &seat, &member.model)
            } else {
                member.model.clone()
            };
            line(&format!("Member {}", member.nick), None, detail);
        }
        let (leader, repair) = if routed.is_some() {
            (
                route(cfg, crate::cli_seats::LEADER, &cfg.leader),
                repair_route(cfg),
            )
        } else {
            (cfg.leader.clone(), cfg.format_model.clone())
        };
        line("Squad Leader", None, leader);
        line("Format repair model", None, repair);
        line(
            "Fallback models",
            None,
            if cfg.fallback_models.is_empty() {
                "none (SQUAD_FALLBACK_MODELS)".to_owned()
            } else {
                cfg.fallback_models.join(", ")
            },
        );
        line(
            "Daily cap",
            None,
            format!(
                "{} (SQUAD_DAILY_MAX_USD)",
                fmt_usd(usd_up(cfg.daily_max_usd))
            ),
        );
        line("Data directory", None, cfg.data_dir.display().to_string());
    }
    let mut seat_step = false;
    if seats
        && let Some(cfg) = cfg
        && let Some(action) = seat_checks(cfg, env, &mut line).await
    {
        next = action;
        seat_step = true;
    }
    if let Some(cfg) = routed {
        if !cfg.cli.off
            && let Some(action) = calls_line(cfg, &mut line).await
        {
            next = action;
        }
        line("Seat checks", None, "not run (use --seats)".into());
    }
    let presentation = squad_ui::accessibility::Presentation::detect();
    line(
        "Terminal",
        None,
        if presentation.fullscreen {
            "interactive; the full-screen UI will open".into()
        } else {
            "not an interactive terminal; run squad in a terminal window".into()
        },
    );
    if online {
        match cfg {
            None => line(
                "Online checks",
                Some(false),
                "skipped: fix the configuration first".into(),
            ),
            Some(cfg) => online_checks(cfg, &mut line).await,
        }
    } else {
        line("Online checks", None, "not run (use --online)".into());
    }
    text.push_str(if failed {
        "Overall: FAIL\n"
    } else {
        "Overall: PASS\n"
    });
    if seats {
        let action = if failed || seat_step {
            next
        } else {
            cfg.and_then(plans_ready_action)
                .unwrap_or_else(|| "Keep OpenRouter (recommended): run squad".into())
        };
        text.push_str(&format!("Next: {action}. Inspect again: squad doctor --seats. Exit: this command has finished.\n"));
    } else if let Some(cfg) = routed {
        let action = if failed { next } else { plain_step(cfg) };
        text.push_str(&format!("Next: {action}.\n"));
    }
    (text, u8::from(failed))
}

/// What one member or the Squad Leader runs on, from the settings alone: nothing is started.
fn route(cfg: &Config, seat: &str, model: &str) -> String {
    use crate::cli_seats::{self, CliKind};
    let Some(&kind) = cfg.seats.get(seat) else {
        return format!("OpenRouter, {model}");
    };
    let plan = kind.seat_name();
    if cfg.cli.off {
        return format!(
            "OpenRouter, {model} ({plan} plan seat is switched off by SQUAD_SEATS_OFF)"
        );
    }
    let paid = paid_takeover(cfg);
    let asks = if paid {
        ""
    } else {
        "; Squad asks before using it"
    };
    let leader = seat == cli_seats::LEADER;
    if leader && !cli_seats::can_lead(&cfg.cli, kind) {
        return format!(
            "OpenRouter, {model} ({plan} plan seat is not offered as Squad Leader{asks})"
        );
    }
    let fallback = if paid {
        format!("; if the plan call fails: OpenRouter {model}")
    } else {
        String::new()
    };
    if !kind.admitted() {
        return format!(
            "{plan} plan seat ({}), not admitted here, so it cannot run{fallback}",
            kind.bin_name()
        );
    }
    let (chosen, _) = cli_seats::seat_effort(&cfg.cli, Mode::Plan, seat, kind);
    let name = chosen.as_deref().unwrap_or(match kind {
        CliKind::Antigravity => cli_seats::antigravity::DEFAULT_MODEL,
        CliKind::Codex => cli_seats::codex::DEFAULT_MODEL,
        _ => "CLI default model",
    });
    let effort = cli_seats::effort_label(&cfg.cli, Mode::Plan, seat, kind);
    let mut text = price_words::seat_words(kind, name, &effort);
    if let (_, Some(review)) = cli_seats::seat_effort(&cfg.cli, Mode::Review, seat, kind)
        && review.as_str() != effort
    {
        text.push_str(&format!(" (Code Review: {})", review.as_str()));
    }
    if !cfg.cli.pins.contains_key(&kind) {
        text.push_str("; no CLI path confirmed yet, so it cannot run");
    }
    if cli_seats::writer_only(kind) {
        text.push_str(&format!(
            "; writes only, attacks use OpenRouter {model}{asks}"
        ));
    }
    text + &fallback
}

/// Where an incomplete answer is reformatted: the Squad Leader's plan when it leads on one.
/// Like the engine, pays OpenRouter for such a leader only when it may take over unasked.
fn repair_route(cfg: &Config) -> String {
    use crate::cli_seats;
    let model = &cfg.format_model;
    let Some(&kind) = cfg
        .seats
        .get(cli_seats::LEADER)
        .filter(|k| !cfg.cli.off && cli_seats::can_lead(&cfg.cli, **k))
    else {
        return format!("OpenRouter, {model}");
    };
    let plan = kind.seat_name();
    let paid = paid_takeover(cfg);
    if !kind.admitted() {
        return if paid {
            format!("OpenRouter, {model} (the Squad Leader's {plan} seat is not admitted here)")
        } else {
            format!("cannot run: the Squad Leader's {plan} seat is not admitted here")
        };
    }
    if !cfg.cli.pins.contains_key(&kind) {
        return if paid {
            format!("OpenRouter, {model} (the Squad Leader's {plan} CLI path is not confirmed)")
        } else {
            format!("cannot run until the Squad Leader's {plan} CLI path is confirmed")
        };
    }
    let mut text = format!("{plan} plan (the Squad Leader's), low effort, $0");
    if paid {
        text.push_str(&format!("; if that fails: OpenRouter {model}"));
    }
    text
}

/// The last line of a plain doctor when seats are configured.
fn plain_step(cfg: &Config) -> String {
    if cfg.cli.off {
        "run squad (recommended): every seat uses OpenRouter. To use your plans, unset SQUAD_SEATS_OFF".into()
    } else {
        "run squad doctor --seats (recommended) to check your plan seats, then run squad".into()
    }
}

/// Whether OpenRouter takes over a failed plan call without asking first.
fn paid_takeover(cfg: &Config) -> bool {
    matches!(
        cfg.cli.on_failure,
        crate::cli_seats::FailurePolicy::OpenRouter | crate::cli_seats::FailurePolicy::Fallbacks
    )
}

/// Today's plan calls against the daily limit. Returns the fix when the record is unreadable.
async fn calls_line(
    cfg: &Config,
    line: &mut impl FnMut(&str, Option<bool>, String),
) -> Option<String> {
    use crate::cli_seats::calls::CallCounter;
    match CallCounter::open(&cfg.data_dir)
        .today(&tokio_util::sync::CancellationToken::new())
        .await
    {
        Ok(n) => {
            line(
                "CLI calls today",
                None,
                format!(
                    "{n} of {} (SQUAD_CLI_DAILY_MAX_CALLS)",
                    cfg.cli.daily_max_calls
                ),
            );
            None
        }
        Err(_) => {
            let path = cfg.data_dir.join("cli-calls.json");
            let action = format!(
                "Reset today's CLI count (recommended): delete {}",
                path.display()
            );
            line(
                "CLI calls today",
                Some(false),
                format!(
                    "record unreadable; CLI work is refused. {action}; keep OpenRouter; or exit."
                ),
            );
            Some(action)
        }
    }
}

/// Seats that run on a plan when healthy. A Squad Leader of another kind stays on OpenRouter.
fn plan_seats(cfg: &Config) -> usize {
    use crate::cli_seats::CliKind;
    if cfg.cli.off {
        return 0;
    }
    let members = cfg.members.iter().filter(|m| {
        cfg.seats
            .get(&format!("member:{}", m.nick))
            .is_some_and(|k| k.admitted())
    });
    let leader = cfg
        .seats
        .get("leader")
        .is_some_and(|k| matches!(k, CliKind::Claude | CliKind::Muse) && k.admitted());
    members.count() + usize::from(leader)
}

/// Every member and the Squad Leader on a plan, with no stage left on OpenRouter.
fn all_on_plans(cfg: &Config) -> bool {
    plan_seats(cfg) == cfg.members.len() + 1 && !gemini_member(cfg)
}

/// Whether a member of this roster sits on a Gemini CLI seat. Other seat lines do not count.
fn gemini_member(cfg: &Config) -> bool {
    cfg.members.iter().any(|m| {
        cfg.seats.get(&format!("member:{}", m.nick)) == Some(&crate::cli_seats::CliKind::Gemini)
    })
}

/// What to do next when nothing failed and at least one plan seat is ready.
fn plans_ready_action(cfg: &Config) -> Option<String> {
    let seats = match plan_seats(cfg) {
        0 => return None,
        1 => "1 plan seat is".to_owned(),
        n => format!("{n} plan seats are"),
    };
    let rest = if all_on_plans(cfg) && paid_takeover(cfg) {
        "$0 on OpenRouter unless a plan call fails and OpenRouter takes over; that price is shown before you approve"
    } else if all_on_plans(cfg) {
        "$0 on OpenRouter"
    } else {
        "the rest uses OpenRouter, priced before anything is sent"
    };
    Some(format!(
        "run squad (recommended). Your {seats} ready; {rest}"
    ))
}

fn checks_text(flags_ok: bool, auth: &str, detail: &str) -> String {
    let flags = if flags_ok { "verified" } else { "not verified" };
    let mut text = format!("flags {flags}; auth {auth}");
    if !detail.is_empty() {
        text = format!("{text}; {detail}");
    }
    text
}

fn ready_seat_step(cfg: &Config) -> &'static str {
    if all_on_plans(cfg) {
        "no action needed; this plan seat is ready"
    } else {
        "start Squad to price the mixed roster"
    }
}

fn leader_on_plan(cfg: &Config) -> bool {
    use crate::cli_seats::CliKind;
    !cfg.cli.off
        && cfg
            .seats
            .get("leader")
            .is_some_and(|k| matches!(k, CliKind::Claude | CliKind::Muse) && k.admitted())
}

fn antigravity_stages(cfg: &Config) -> &'static str {
    if leader_on_plan(cfg) && !gemini_member(cfg) {
        "Antigravity (agy) seats write PRDs and attack in Blow it up. The Squad Leader's plan does the combine and ruling."
    } else {
        crate::cli_seats::antigravity::STAGE_POLICY
    }
}

fn codex_stages(cfg: &Config) -> &'static str {
    if leader_on_plan(cfg) {
        "Codex is a member seat: it writes PRDs and attacks in Blow it up. The Squad Leader's plan does the combine and ruling. Debate and design use OpenRouter, with prices shown."
    } else {
        crate::cli_seats::codex::STAGE_POLICY
    }
}

async fn online_checks(cfg: &Config, line: &mut impl FnMut(&str, Option<bool>, String)) {
    let http = match openrouter::http_client() {
        Ok(http) => http,
        Err(e) => return line("Online checks", Some(false), e),
    };
    let catalog = match openrouter::fetch_catalog(&http, cfg).await {
        Ok(catalog) => catalog,
        Err(e) => return line("Model list", Some(false), e),
    };
    line(
        "Model list",
        Some(true),
        format!("{} priced models", catalog.0.len()),
    );
    let wanted = cfg
        .members
        .iter()
        .map(|m| (m.nick.as_str(), m.model.as_str()))
        .chain([
            ("leader", cfg.leader.as_str()),
            ("format", cfg.format_model.as_str()),
        ])
        .chain(cfg.fallback_models.iter().map(|m| ("fallback", m.as_str())));
    for (label, model) in wanted {
        match catalog.priced(model) {
            Ok(info) => line(
                &format!("Price of {label}"),
                Some(true),
                format!(
                    "{model}: ${:.2}/M in, ${:.2}/M out",
                    info.prompt * 1e6,
                    info.output_rate() * 1e6
                ),
            ),
            Err(error) => line(&format!("Price of {label}"), Some(false), error),
        }
    }
}

fn codex_action(cfg: &Config, outcome: &crate::cli_seats::health::CliOutcome) -> Option<String> {
    use crate::cli_seats::health::CliOutcome as O;
    let unlisted_model = cfg
        .cli
        .models
        .get(&crate::cli_seats::CliKind::Codex)
        .is_some_and(|m| !crate::cli_seats::codex::MODELS.contains(&m.as_str()));
    Some(match outcome {
        O::ApiBilling | O::AuthUnknown => {
            "Run codex login with your ChatGPT plan, then squad doctor --seats".into()
        }
        O::LoggedOut => "Run codex once yourself (or codex login) to refresh the plan login, then squad doctor --seats".into(),
        O::Quota => "Wait for the plan's usage limit to reset, then run squad doctor --seats".into(),
        O::Overflow | O::TooBig => {
            "Trim the request or included files to the 160,000-token prompt cap before retrying".into()
        }
        O::Cancelled => "Run squad doctor --seats again when ready".into(),
        O::CallCap => {
            "Wait for the local midnight call-count reset, then run squad doctor --seats".into()
        }
        O::CallsOff => "Set SQUAD_CLI_DAILY_MAX_CALLS above zero, restart Squad, then run squad doctor --seats".into(),
        O::LocalFailure => {
            "Check private-directory permissions and free disk space, then run squad doctor --seats".into()
        }
        O::BadFlags if unlisted_model => format!(
            "Set SQUAD_CLI_CODEX_MODEL to one of {} or remove it, then run squad doctor --seats",
            crate::cli_seats::codex::MODELS.join(", ")
        ),
        O::Missing | O::Unconfirmed | O::Unproven | O::BadFlags => {
            "Confirm the exact Linux Codex CLI 0.180.0 release folder from docs/cli-seats.md, then run squad doctor --seats".into()
        }
        _ => return None,
    })
}

fn seat_recovery(
    cfg: &Config,
    seat: &str,
    kind: &crate::cli_seats::CliKind,
    pin: &str,
    ready: bool,
    health: Option<&crate::cli_seats::health::Health>,
) -> String {
    use crate::cli_seats::{CliKind, health, recovery};
    if *kind == CliKind::Claude {
        if !cfg!(target_os = "linux") {
            return recovery::cli_detail(&health::CliOutcome::NotAdmitted, false);
        }
        if let Some(outcome) = health.and_then(|h| h.outcome.as_ref())
            && recovery::specialized(outcome, true)
        {
            return recovery::cli_detail(outcome, true);
        }
    }
    if *kind == CliKind::Antigravity
        && let Some(h) = health
        && let Some(outcome) = &h.outcome
    {
        let login_action = format!("Run {}, then squad doctor --seats", kind.login_command());
        let action = match outcome {
            health::CliOutcome::ApiBilling => {
                "Remove modelProvider and API-key fields from $SQUAD_AGY_HOME/.gemini/antigravity-cli/settings.json (or $HOME/.gemini/antigravity-cli/settings.json when unset), then run squad doctor --seats"
            }
            health::CliOutcome::Capacity | health::CliOutcome::Timeout => {
                "Wait and retry with squad doctor --seats"
            }
            health::CliOutcome::Quota => {
                "Wait for the selected model's quota reset, then run squad doctor --seats"
            }
            health::CliOutcome::UnsupportedAccount
            | health::CliOutcome::LoggedOut
            | health::CliOutcome::AuthUnknown => login_action.as_str(),
            health::CliOutcome::Missing
            | health::CliOutcome::Unconfirmed
            | health::CliOutcome::Unproven
            | health::CliOutcome::NotAdmitted => {
                "Install and confirm the exact Linux agy 1.5.30 pin from docs/cli-seats.md, then run squad doctor --seats"
            }
            health::CliOutcome::BadFlags => {
                "Choose a model listed by agy models in SQUAD_CLI_AGY_MODEL and confirm the qualified binary, then run squad doctor --seats"
            }
            health::CliOutcome::Safety { .. } | health::CliOutcome::ManagedSettings => {
                "Inspect the reported tool-policy or settings.json safety refusal; replace symlinked settings with a regular file, then run squad doctor --seats"
            }
            health::CliOutcome::UnsafeRoot => {
                "Remove the named ancestor customization marker yourself or choose a clean runtime directory, then run squad doctor --seats"
            }
            health::CliOutcome::Protocol
            | health::CliOutcome::Failed(_)
            | health::CliOutcome::NoText
            | health::CliOutcome::OutputLimit => {
                "Reinstall and confirm the exact agy 1.5.30 pin; keep OpenRouter if its stream still fails, then run squad doctor --seats"
            }
            health::CliOutcome::Overflow | health::CliOutcome::TooBig => {
                "Trim the request or included files to the configured prompt limit before retrying"
            }
            health::CliOutcome::CallCap => {
                "Wait for the daily CLI call counter to reset or raise SQUAD_CLI_DAILY_MAX_CALLS, then run squad doctor --seats"
            }
            health::CliOutcome::CallsOff => {
                "Remove SQUAD_SEATS_OFF=1 from the environment starting Squad, restart Squad, then run squad doctor --seats"
            }
            health::CliOutcome::Cancelled => {
                "Run squad doctor --seats again when ready to resume the cancelled check"
            }
            health::CliOutcome::LocalFailure => {
                "Check the reported private-directory permissions and free disk space, then run squad doctor --seats"
            }
            health::CliOutcome::DoctorUnknown => {
                "Run squad doctor --seats again to refresh the inconclusive account check"
            }
        };
        return format!(
            "{}: {}\n1. Keep OpenRouter (recommended; remove the seat line, price shown before sending).\n2. {action}.\n3. Exit doctor.",
            outcome.label(),
            h.detail
        );
    }
    // Only the causes with a Codex-specific answer; the rest use the shared advice.
    if *kind == CliKind::Codex
        && let Some(h) = health
        && let Some(outcome) = &h.outcome
        && let Some(action) = codex_action(cfg, outcome)
    {
        return format!(
            "{}: {}\n1. Keep OpenRouter (recommended; remove the seat line, price shown before sending).\n2. {action}.\n3. Exit doctor.",
            outcome.label(),
            h.detail
        );
    }
    if *kind == CliKind::Gemini
        && let Some(h) = health
        && h.outcome == Some(health::CliOutcome::UnsupportedAccount)
    {
        return format!(
            "{}\n1. Keep OpenRouter (recommended; price shown before sending): remove the seat line.\n2. Sign in with a Gemini Code Assist Standard/Enterprise (Workspace) login using gemini, then run doctor again.\n3. Exit doctor.",
            h.detail
        );
    }
    if !cfg.cli.pins.contains_key(kind) || pin.starts_with("unconfirmed") {
        format!(
            "Confirm the {} CLI path first (recommended), or remove the seat line to use OpenRouter",
            kind.bin_name()
        )
    } else if health.is_some_and(|h| {
        matches!(
            h.outcome,
            Some(
                health::CliOutcome::LoggedOut
                    | health::CliOutcome::AuthUnknown
                    | health::CliOutcome::ApiBilling
            )
        )
    }) {
        format!(
            "{} Then run doctor again (recommended), or remove the seat line to use OpenRouter; exit doctor when finished.",
            kind.login_guidance()
        )
    } else if let Some(h) = health
        && matches!(
            h.outcome,
            Some(health::CliOutcome::UnsafeRoot | health::CliOutcome::BadFlags)
        )
    {
        match h.outcome {
                Some(health::CliOutcome::UnsafeRoot) => "Remove the file or fix the unsafe workspace named above (recommended), then run doctor again; or remove the seat line to use OpenRouter".into(),
                _ => format!(
                    "Confirm another {} binary with the required safety flags (recommended), then run doctor again; or remove the seat line to use OpenRouter",
                    kind.bin_name()
                ),
            }
    } else if *kind == CliKind::Muse
        && !ready
        && cfg
            .cli
            .pins
            .get(kind)
            .is_some_and(|pin| !crate::cli_seats::prove::version_is_proven(*kind, pin, &cfg.cli))
    {
        crate::cli_seats::prove::muse_refusal(cfg.cli.pins.get(kind))
    } else if matches!(*kind, CliKind::Claude | CliKind::Muse)
        && let Some(outcome) = health.and_then(|h| h.outcome.as_ref())
    {
        let action = match outcome {
            health::CliOutcome::Quota => {
                "Wait for the plan quota reset, then run squad doctor --seats again"
            }
            health::CliOutcome::Timeout
            | health::CliOutcome::Protocol
            | health::CliOutcome::NoText
            | health::CliOutcome::OutputLimit
            | health::CliOutcome::Failed(_) => "Try the CLI again: squad doctor --seats",
            health::CliOutcome::TooBig | health::CliOutcome::Overflow => {
                "Reduce the prompt or use fewer writers, then run squad doctor --seats again"
            }
            health::CliOutcome::CallsOff => {
                "Set SQUAD_CLI_DAILY_MAX_CALLS above zero in the environment that starts Squad, then restart"
            }
            health::CliOutcome::CallCap => {
                "Wait for the local midnight call-count reset, then run squad doctor --seats again"
            }
            health::CliOutcome::LocalFailure => {
                "Check private-directory permissions and free disk space, then run squad doctor --seats again"
            }
            _ => "Repair the reported cause and run squad doctor --seats again",
        };
        format!(
            "{}: 1. Remove the seat line to use OpenRouter (recommended; price before approval); 2. {action}; 3. Exit doctor",
            outcome.label()
        )
    } else if ready
        && seat == "leader"
        && !{
            let sample = "x".repeat(crate::cli_seats::plan::expected_writer_chars(
                crate::modes::Mode::Plan,
            ));
            let plans = vec![sample.as_str(); cfg.members.len()];
            let system = crate::prompts::system_message_for(crate::modes::Mode::Plan);
            let user =
                crate::prompts::leader_user_message_for(crate::modes::Mode::Plan, "", &plans, None);
            let tokens = crate::money::input_tokens(system.chars().count() + user.chars().count());
            crate::cli_seats::plan::combine_fits(
                *kind,
                tokens,
                crate::cli_seats::run::body_bytes(None, &system, &user),
                cfg.cli.token_limit(*kind, false),
                cfg.cli.max_prompt_bytes,
            )
        }
    {
        format!(
            "Warning: this Squad Leader cap cannot fit an expected default combine for an idea. 1. Remove the SQUAD_LEADER_SEAT line from {} or change it to SQUAD_LEADER_SEAT=openrouter to route the Squad Leader and ruling to OpenRouter (recommended; price before approval); 2. Reduce the member roster in settings, then run squad doctor --seats again; 3. Keep the settings and exit doctor",
            cfg.seats_file
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "the configured seats file".into())
        )
    } else if ready {
        "No action needed; keep this plan seat, or remove the seat line to use OpenRouter".into()
    } else {
        "1. Keep OpenRouter (recommended; remove the seat line); 2. Repair the reported cause and run squad doctor --seats; 3. Exit doctor".into()
    }
}

/// Code Review swaps an agy model's effort suffix, so the model it will really
/// use is checked too, for the member seats that run it.
async fn review_model_checks(
    cfg: &Config,
    env: &BTreeMap<String, String>,
    health_by_kind: &BTreeMap<crate::cli_seats::CliKind, crate::cli_seats::health::Health>,
    cache: &crate::cli_seats::detect::HashCache,
    cancel: &tokio_util::sync::CancellationToken,
    line: &mut impl FnMut(&str, Option<bool>, String),
) -> Option<String> {
    use crate::cli_seats::{self, CliKind, health};
    let kind = CliKind::Antigravity;
    let seat = cfg
        .seats
        .iter()
        .find(|(seat, k)| seat.starts_with("member:") && **k == kind)
        .map(|(seat, _)| seat)?;
    // An unhealthy configured seat is already reported.
    if cfg.cli.off || health_by_kind.get(&kind)?.outcome.is_some() {
        return None;
    }
    let (model, _) = cli_seats::seat_effort(&cfg.cli, crate::modes::Mode::Review, seat, kind);
    if model.as_ref() == cfg.cli.models.get(&kind) {
        return None;
    }
    let model = model?;
    let mut swapped = cfg.cli.clone();
    swapped.models.insert(kind, model.clone());
    let pin = cfg.cli.pins.get(&kind)?;
    let h = health::check_cached(kind, pin, env, &swapped, cancel, cache).await;
    let outcome = h.outcome?;
    let step = "Set SQUAD_CLI_REVIEW_EFFORT to an effort agy lists for this model (recommended), change SQUAD_CLI_AGY_MODEL, or remove the review effort line";
    line(
        "Code Review model",
        Some(false),
        format!(
            "{model} is what Code Review would use, and it is not ready: {}: {}\n    Next: {step}",
            outcome.label(),
            h.detail
        ),
    );
    Some(step.into())
}

async fn seat_checks(
    cfg: &Config,
    env: &BTreeMap<String, String>,
    line: &mut impl FnMut(&str, Option<bool>, String),
) -> Option<String> {
    use crate::cli_seats::{detect, health};
    for note in &cfg.seat_notes {
        line("Seat configuration", None, note.clone());
    }
    if cfg.seats.is_empty() {
        line(
            "CLI seats",
            Some(true),
            "none configured; all seats on OpenRouter".into(),
        );
        return None;
    }
    line(
        "CLI seats",
        None,
        "optional member and leader seats; OpenRouter stays the default".into(),
    );
    if cfg
        .seats
        .values()
        .any(|k| *k == crate::cli_seats::CliKind::Antigravity)
    {
        line("Antigravity stages", None, antigravity_stages(cfg).into());
        line("Antigravity quota", None, "Needs weekly and five-hour paid quota. Tested with a personal Ultra account; other account types have not been tested. AI credits off.".into());
    }
    if cfg
        .seats
        .values()
        .any(|k| *k == crate::cli_seats::CliKind::Codex)
    {
        line("Codex stages", None, codex_stages(cfg).into());
    }
    if cfg
        .seats
        .values()
        .any(|k| *k == crate::cli_seats::CliKind::Gemini)
    {
        line(
            "Gemini stages",
            None,
            crate::cli_seats::GEMINI_ATTACK_POLICY.into(),
        );
        line(
            "Gemini login scope",
            None,
            crate::cli_seats::GEMINI_ACCOUNT_SCOPE.into(),
        );
    }
    if cfg.cli.off {
        line("Seat gate", None, "off because SQUAD_SEATS_OFF is effective; no probe or write allowed; next: unset the switch to inspect seats, or keep OpenRouter".into());
    }
    let mut next_step = None;
    let cache = detect::HashCache::default();
    let cancel = tokio_util::sync::CancellationToken::new();
    let mut health_by_kind = BTreeMap::new();
    for (seat, kind) in &cfg.seats {
        if !cfg.cli.off && (seat.starts_with("member:") || seat == "leader") && !kind.admitted() {
            next_step = Some("Remove the unadmitted seat line to use OpenRouter (recommended), or wait for admission".into());
        }
        let (pin, version, checks) = match cfg.cli.pins.get(kind) {
            Some(p) => {
                if let std::collections::btree_map::Entry::Vacant(entry) =
                    health_by_kind.entry(*kind)
                {
                    let h = health::check_cached(*kind, p, env, &cfg.cli, &cancel, &cache).await;
                    entry.insert(h);
                }
                let h = &health_by_kind[kind];
                let pin = if matches!(
                    h.outcome,
                    Some(health::CliOutcome::Unconfirmed | health::CliOutcome::Missing)
                ) {
                    "unconfirmed: a required pin field or installed file is missing, changed or unreadable; confirm again"
                } else if cfg.cli.off {
                    "not checked: seats are off"
                } else {
                    "confirmed"
                };
                let detail = if *kind == crate::cli_seats::CliKind::Claude {
                    crate::cli_seats::recovery::cli_text(&h.detail)
                } else {
                    h.detail.clone()
                };
                (
                    pin,
                    p.version.as_str(),
                    checks_text(
                        h.flags_ok,
                        match h.auth {
                            health::Auth::Plan => "plan login",
                            health::Auth::ApiKey => "API key",
                            health::Auth::LoggedOut => "logged out",
                            health::Auth::Unknown => "unknown",
                        },
                        match h.outcome {
                            Some(
                                health::CliOutcome::NotAdmitted
                                | health::CliOutcome::Unconfirmed
                                | health::CliOutcome::Missing,
                            ) => "no probes run",
                            _ => &detail,
                        },
                    ),
                )
            }
            None => (
                "unconfirmed: no complete saved pin; confirm the binary, runtime and interpreter",
                "not pinned",
                if kind.admitted() {
                    "no probes run; confirm a CLI path first".into()
                } else {
                    "no probes run; this kind requires qualification before configuration".into()
                },
            ),
        };
        let ready = cfg.cli.pins.get(kind).is_some_and(|p| {
            crate::cli_seats::prove::version_is_proven(*kind, p, &cfg.cli)
                && health_by_kind
                    .get(kind)
                    .is_some_and(|h| h.outcome.is_none())
        });
        let recovery = seat_recovery(cfg, seat, kind, pin, ready, health_by_kind.get(kind));
        if !cfg.cli.off
            && (seat.starts_with("member:") || seat == "leader")
            && kind.admitted()
            && (!ready || recovery.starts_with("Warning:"))
        {
            next_step = Some(recovery.clone());
        }
        line(
            &format!(
                "CLI seat for {}",
                seat.strip_prefix("member:")
                    .map(|n| format!("Member {n}"))
                    .unwrap_or_else(|| crate::cli_seats::seat_display_name(seat).into())
            ),
            if !cfg.cli.off
                && (seat.starts_with("member:") || seat == "leader")
                && (!kind.admitted() || !ready)
            {
                Some(false)
            } else {
                None
            },
            if !cfg.cli.off && (seat.starts_with("member:") || seat == "leader") && !kind.admitted()
            {
                format!(
                    "{} (configured); effective backend blocked; nothing sent\n    Pin: {pin}; version: {version}\n    Checks: {checks}\n    Admission: not admitted: {}\n    Seat next step: remove the seat line to use OpenRouter (recommended), or wait for admission; exit",
                    kind.bin_name(),
                    kind.missing_proof()
                )
            } else if kind.admitted()
                && !cfg.cli.off
                && seat == "leader"
                && matches!(
                    kind,
                    crate::cli_seats::CliKind::Gemini
                        | crate::cli_seats::CliKind::Antigravity
                        | crate::cli_seats::CliKind::Codex
                )
            {
                format!(
                    "{} (configured); effective backend OpenRouter under the seat failure policy: {} is not offered as Squad Leader\n    Pin: {pin}; version: {version}\n    Checks: {checks}\n    Admission: admitted kind; member seats only\n    Seat next step: keep the Squad Leader on OpenRouter (recommended); remove its seat line",
                    kind.bin_name(),
                    kind.bin_name()
                )
            } else if kind.admitted()
                && !cfg.cli.off
                && (seat.starts_with("member:") || seat == "leader")
            {
                format!(
                    "{} (configured); effective backend {}\n    Pin: {pin}; version: {version}\n    Checks: {checks}\n    Effort: {}{}\n    Admission: admitted kind; {}\n    Seat next step: {}",
                    kind.bin_name(),
                    if ready {
                        format!("{} plan quota", kind.bin_name())
                    } else {
                        "blocked; nothing sent".into()
                    },
                    crate::cli_seats::effort_label(&cfg.cli, crate::modes::Mode::Plan, seat, *kind),
                    crate::cli_seats::review_stages(&cfg.cli, seat, *kind)
                        .map(|stages| format!("; Code Review: {stages}"))
                        .unwrap_or_default(),
                    if ready {
                        "version proven"
                    } else {
                        "confirm pins, plan health and version proof before use"
                    },
                    if ready && !recovery.starts_with("Warning:") {
                        ready_seat_step(cfg)
                    } else {
                        &recovery
                    }
                )
            } else {
                format!(
                    "{} (configured); effective backend OpenRouter\n    Pin: {pin}; version: {version}\n    Checks: {checks}\n    Admission: {}\n    Seat next step: keep this seat on OpenRouter until admission proof is available for this role",
                    kind.bin_name(),
                    if kind.admitted() {
                        "writer backend admitted; seat disabled or role deferred".into()
                    } else {
                        format!("not admitted: {}", kind.missing_proof())
                    }
                )
            },
        );
    }
    if let Some(step) = review_model_checks(cfg, env, &health_by_kind, &cache, &cancel, line).await
    {
        next_step = Some(step);
    }
    calls_line(cfg, line).await.or(next_step)
}

/// Explicit, consented re-proof using the complete shared D7 suite.
pub async fn run_with_proof(
    options: &LoadOptions,
    env: &BTreeMap<String, String>,
    online: bool,
    seats: bool,
    prove: Option<&str>,
) -> (String, u8) {
    let Some(name) = prove else {
        return run_with_seats(options, env, online, seats).await;
    };
    let message = match config::load(options, env) {
        Err(errors) => errors.iter().map(ToString::to_string).collect::<Vec<_>>().join("; "),
        Ok(cfg) if cfg.cli.off => "CLI seats are off; no proof, spawn or configuration write is allowed. Options: 1. Keep OpenRouter (recommended); 2. Enable seats in settings; 3. Exit doctor.".into(),
        Ok(cfg) => match crate::cli_seats::CliKind::parse(name) {
            Some(crate::cli_seats::CliKind::Muse) if cfg.cli.pins.get(&crate::cli_seats::CliKind::Muse).is_some_and(|pin| crate::cli_seats::prove::version_is_proven(crate::cli_seats::CliKind::Muse, pin, &cfg.cli)) => {
                let message = crate::cli_seats::prove::muse_refusal(cfg.cli.pins.get(&crate::cli_seats::CliKind::Muse));
                return (format!("Squad doctor\nPASS CLI admission (proof not needed): {message}\n"), 0);
            },
            Some(crate::cli_seats::CliKind::Muse) => crate::cli_seats::prove::muse_refusal(cfg.cli.pins.get(&crate::cli_seats::CliKind::Muse)),
            Some(crate::cli_seats::CliKind::Claude) => "No complete prover for Claude. Options: 1. Keep OpenRouter (recommended): run squad normally. 2. Read docs/cli-seats.md for qualification requirements. 3. Exit doctor: this command has finished.".into(),
            Some(_) => "No local proof can change this kind's recorded admission. Options: 1. Keep OpenRouter (recommended); 2. Read docs/cli-seats.md for qualification requirements; 3. Exit doctor.".into(),
            None => format!("Unknown CLI kind: {name}. Options: 1. Keep OpenRouter (recommended); 2. Read docs/cli-seats.md for supported kinds; 3. Exit doctor."),
        }
    };
    (format!("Squad doctor\nFAIL CLI proof: {message}\n"), 1)
}

#[cfg(test)]
mod seat_tests {
    use super::*;
    // These seats run only on Linux, so their rosters are tested there.
    #[cfg(target_os = "linux")]
    fn seated(seats: &[(&str, crate::cli_seats::CliKind)]) -> Config {
        let env = BTreeMap::from([
            ("HOME".into(), "/nonexistent".into()),
            ("OPENROUTER_API_KEY".into(), "synthetic".into()),
        ]);
        let mut cfg = config::from_entries(&[], &env, None).unwrap();
        cfg.members.truncate(3);
        for (member, nick) in cfg.members.iter_mut().zip(["opus", "gemini", "gpt"]) {
            member.nick = nick.into();
        }
        cfg.seats = seats.iter().map(|(s, k)| ((*s).into(), *k)).collect();
        cfg
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn next_line_points_to_the_plans_when_seats_are_ready() {
        use crate::cli_seats::CliKind;
        let mut cfg = seated(&[
            ("member:opus", CliKind::Claude),
            ("member:gemini", CliKind::Antigravity),
            ("member:gpt", CliKind::Codex),
            ("leader", CliKind::Claude),
        ]);
        assert_eq!(
            plans_ready_action(&cfg).unwrap(),
            "run squad (recommended). Your 4 plan seats are ready; $0 on OpenRouter"
        );
        cfg.seats.remove("leader");
        assert_eq!(
            plans_ready_action(&cfg).unwrap(),
            "run squad (recommended). Your 3 plan seats are ready; the rest uses OpenRouter, priced before anything is sent"
        );
        cfg.seats.clear();
        assert_eq!(plans_ready_action(&cfg), None);
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn a_roster_wholly_on_plans_is_not_called_mixed() {
        use crate::cli_seats::CliKind;
        let mut cfg = seated(&[
            ("member:opus", CliKind::Claude),
            ("member:gemini", CliKind::Antigravity),
            ("member:gpt", CliKind::Codex),
            ("leader", CliKind::Claude),
        ]);
        assert_eq!(
            ready_seat_step(&cfg),
            "no action needed; this plan seat is ready"
        );
        cfg.seats.remove("member:gpt");
        assert_eq!(
            ready_seat_step(&cfg),
            "start Squad to price the mixed roster"
        );
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn next_line_does_not_promise_zero_when_openrouter_may_take_over() {
        use crate::cli_seats::{CliKind, FailurePolicy};
        let mut cfg = seated(&[
            ("member:opus", CliKind::Claude),
            ("member:gemini", CliKind::Antigravity),
            ("member:gpt", CliKind::Codex),
            ("leader", CliKind::Claude),
        ]);
        for policy in [FailurePolicy::OpenRouter, FailurePolicy::Fallbacks] {
            cfg.cli.on_failure = policy;
            assert!(plans_ready_action(&cfg).unwrap().ends_with(
                "$0 on OpenRouter unless a plan call fails and OpenRouter takes over; that price is shown before you approve"
            ));
        }
        for policy in [FailurePolicy::Ask, FailurePolicy::Fail] {
            cfg.cli.on_failure = policy;
            assert!(
                plans_ready_action(&cfg)
                    .unwrap()
                    .ends_with("ready; $0 on OpenRouter")
            );
        }
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn a_gemini_seat_outside_the_roster_does_not_make_it_mixed() {
        use crate::cli_seats::CliKind;
        let mut cfg = seated(&[
            ("member:opus", CliKind::Claude),
            ("member:gemini", CliKind::Antigravity),
            ("member:gpt", CliKind::Codex),
            ("leader", CliKind::Claude),
            ("member:old", CliKind::Gemini),
            ("debate:a", CliKind::Gemini),
        ]);
        assert!(all_on_plans(&cfg));
        assert!(antigravity_stages(&cfg).contains("Squad Leader's plan"));
        cfg.seats.insert("member:gemini".into(), CliKind::Gemini);
        assert!(!all_on_plans(&cfg));
    }
    /// A roster on seats with a CLI path saved for each. The plain doctor starts none of them.
    fn plain_config(env: &BTreeMap<String, String>, seats: &[(&str, &str)]) -> Config {
        let mut cfg = config::from_entries(&[], env, None).unwrap();
        cfg.fallback_models.clear();
        cfg.members.truncate(3);
        for (member, nick) in cfg.members.iter_mut().zip(["opus", "gemini", "gpt"]) {
            member.nick = nick.into();
            member.model = format!("vendor/{nick}");
        }
        cfg.leader = "vendor/leader".into();
        cfg.format_model = "vendor/format".into();
        cfg.seats = seats
            .iter()
            .map(|(s, k)| ((*s).into(), crate::cli_seats::CliKind::parse(k).unwrap()))
            .collect();
        for kind in cfg.seats.values() {
            cfg.cli.pins.insert(
                *kind,
                crate::cli_seats::Pin {
                    bin: "/must-not-execute".into(),
                    sha256: String::new(),
                    version: "test".into(),
                    runtime_sha256: None,
                    interp: None,
                    interp_sha256: None,
                },
            );
        }
        cfg
    }
    async fn plain(t: &std::path::Path, env: &BTreeMap<String, String>, cfg: Config) -> String {
        let options = LoadOptions {
            working_dir: t.into(),
            env_file: None,
        };
        report(&options, env, false, false, Ok(cfg)).await.0
    }
    fn plain_env(t: &std::path::Path) -> BTreeMap<String, String> {
        BTreeMap::from([
            ("HOME".into(), t.join("home").display().to_string()),
            (
                "SQUAD_DATA_DIR".into(),
                t.join("data").display().to_string(),
            ),
            ("OPENROUTER_API_KEY".into(), "synthetic".into()),
        ])
    }
    fn has_line(text: &str, line: &str) {
        assert!(text.lines().any(|l| l == line), "missing: {line}\n{text}");
    }
    #[tokio::test]
    async fn plain_doctor_without_seats_is_unchanged() {
        let t = tempfile::tempdir().unwrap();
        let env = plain_env(t.path());
        let text = plain(t.path(), &env, plain_config(&env, &[])).await;
        let terminal = text.lines().find(|l| l.contains("Terminal:")).unwrap();
        let data = t.path().join("data");
        assert_eq!(
            text,
            format!(
                "Squad doctor\n\
                 info Env file: none found (using the process environment and defaults); `squad setup` creates one\n\
                 OK   OPENROUTER_API_KEY: set (9 characters)\n\
                 info Member opus: vendor/opus\n\
                 info Member gemini: vendor/gemini\n\
                 info Member gpt: vendor/gpt\n\
                 info Squad Leader: vendor/leader\n\
                 info Format repair model: vendor/format\n\
                 info Fallback models: none (SQUAD_FALLBACK_MODELS)\n\
                 info Daily cap: $150.00 (SQUAD_DAILY_MAX_USD)\n\
                 info Data directory: {}\n\
                 {terminal}\n\
                 info Online checks: not run (use --online)\n\
                 Overall: PASS\n",
                data.display()
            )
        );
    }
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn plain_doctor_says_what_each_plan_seat_runs() {
        let t = tempfile::tempdir().unwrap();
        let env = plain_env(t.path());
        let mut cfg = plain_config(
            &env,
            &[
                ("member:opus", "claude"),
                ("member:gemini", "agy"),
                ("member:gpt", "codex"),
                ("leader", "claude"),
            ],
        );
        cfg.cli
            .models
            .insert(crate::cli_seats::CliKind::Claude, "claude-opus-5-6".into());
        cfg.cli.review_effort = Some(crate::cli_seats::Effort::High);
        cfg.cli.review_leader_effort = Some(crate::cli_seats::Effort::High);
        cfg.cli.daily_max_calls = 7;
        let text = plain(t.path(), &env, cfg).await;
        for line in [
            "info Member opus: Claude plan, claude-opus-5-6, low effort (Code Review: high)",
            "info Member gemini: Gemini plan, gemini-4-neon-medium, medium effort (Code Review: high)",
            "info Member gpt: ChatGPT plan, gpt-6.3-astra, low effort (Code Review: high)",
            "info Squad Leader: Claude plan, claude-opus-5-6, low effort (Code Review: high)",
            "info Format repair model: Claude plan (the Squad Leader's), low effort, $0",
            "info CLI calls today: 0 of 7 (SQUAD_CLI_DAILY_MAX_CALLS)",
            "info Seat checks: not run (use --seats)",
        ] {
            has_line(&text, line);
        }
        assert!(!text.contains("vendor/"), "{text}");
        assert_eq!(
            text.lines().last().unwrap(),
            "Next: run squad doctor --seats (recommended) to check your plan seats, then run squad."
        );
        assert!(!t.path().join("data").exists(), "doctor wrote something");
    }
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn plain_doctor_names_openrouter_where_it_is_the_route_or_the_fallback() {
        use crate::cli_seats::FailurePolicy;
        let t = tempfile::tempdir().unwrap();
        let env = plain_env(t.path());
        let mut cfg = plain_config(
            &env,
            &[
                ("member:opus", "claude"),
                ("member:gemini", "gemini"),
                ("leader", "agy"),
            ],
        );
        let text = plain(t.path(), &env, cfg.clone()).await;
        for line in [
            "info Member opus: Claude plan, CLI default model, low effort",
            "info Member gemini: Gemini plan, CLI default model, effort CLI default; writes only, attacks use OpenRouter vendor/gemini; Squad asks before using it",
            "info Member gpt: OpenRouter, vendor/gpt",
            "info Squad Leader: OpenRouter, vendor/leader (Gemini plan seat is not offered as Squad Leader; Squad asks before using it)",
            "info Format repair model: OpenRouter, vendor/format",
        ] {
            has_line(&text, line);
        }
        cfg.cli.on_failure = FailurePolicy::OpenRouter;
        cfg.cli.pins.remove(&crate::cli_seats::CliKind::Claude);
        let text = plain(t.path(), &env, cfg.clone()).await;
        has_line(
            &text,
            "info Member opus: Claude plan, CLI default model, low effort; no CLI path confirmed yet, so it cannot run; if the plan call fails: OpenRouter vendor/opus",
        );
        let mut led = plain_config(&env, &[("leader", "claude")]);
        led.cli.on_failure = FailurePolicy::Fallbacks;
        let text = plain(t.path(), &env, led).await;
        has_line(
            &text,
            "info Format repair model: Claude plan (the Squad Leader's), low effort, $0; if that fails: OpenRouter vendor/format",
        );
    }
    #[tokio::test]
    async fn plain_doctor_does_not_pass_off_a_seat_that_cannot_run() {
        let t = tempfile::tempdir().unwrap();
        let env = plain_env(t.path());
        let cfg = plain_config(&env, &[("member:gpt", "grok")]);
        let text = plain(t.path(), &env, cfg).await;
        has_line(
            &text,
            "info Member gpt: Grok plan seat (grok), not admitted here, so it cannot run",
        );
        has_line(&text, "info Member opus: OpenRouter, vendor/opus");
        let mut off = plain_config(&env, &[("member:opus", "claude"), ("leader", "claude")]);
        off.cli.off = true;
        let text = plain(t.path(), &env, off).await;
        for line in [
            "info Member opus: OpenRouter, vendor/opus (Claude plan seat is switched off by SQUAD_SEATS_OFF)",
            "info Squad Leader: OpenRouter, vendor/leader (Claude plan seat is switched off by SQUAD_SEATS_OFF)",
            "info Format repair model: OpenRouter, vendor/format",
            "info Seat checks: not run (use --seats)",
            "Next: run squad (recommended): every seat uses OpenRouter. To use your plans, unset SQUAD_SEATS_OFF.",
        ] {
            has_line(&text, line);
        }
        assert!(!text.contains("CLI calls today"), "{text}");
    }
    #[tokio::test]
    async fn plain_doctor_keeps_a_leader_the_engine_keeps() {
        use crate::cli_seats::FailurePolicy;
        let t = tempfile::tempdir().unwrap();
        let env = plain_env(t.path());
        let mut cfg = plain_config(&env, &[("leader", "grok")]);
        let text = plain(t.path(), &env, cfg.clone()).await;
        has_line(
            &text,
            "info Squad Leader: Grok plan seat (grok), not admitted here, so it cannot run",
        );
        cfg.cli.on_failure = FailurePolicy::OpenRouter;
        let text = plain(t.path(), &env, cfg).await;
        has_line(
            &text,
            "info Squad Leader: Grok plan seat (grok), not admitted here, so it cannot run; if the plan call fails: OpenRouter vendor/leader",
        );
        // A kind that only writes and attacks is sent to OpenRouter.
        let mut codex = plain_config(&env, &[("leader", "codex")]);
        codex.cli.fake_real_codex = true;
        let text = plain(t.path(), &env, codex).await;
        for line in [
            "info Squad Leader: OpenRouter, vendor/leader (ChatGPT plan seat is not offered as Squad Leader; Squad asks before using it)",
            "info Format repair model: OpenRouter, vendor/format",
        ] {
            has_line(&text, line);
        }
    }
    #[tokio::test]
    async fn plain_doctor_names_no_repair_for_a_leader_that_is_not_admitted() {
        use crate::cli_seats::FailurePolicy;
        let t = tempfile::tempdir().unwrap();
        let env = plain_env(t.path());
        let mut cfg = plain_config(&env, &[("leader", "grok")]);
        let text = plain(t.path(), &env, cfg.clone()).await;
        has_line(
            &text,
            "info Format repair model: cannot run: the Squad Leader's Grok seat is not admitted here",
        );
        cfg.cli.on_failure = FailurePolicy::OpenRouter;
        let text = plain(t.path(), &env, cfg).await;
        has_line(
            &text,
            "info Format repair model: OpenRouter, vendor/format (the Squad Leader's Grok seat is not admitted here)",
        );
    }
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn plain_doctor_does_not_promise_a_repair_the_engine_will_not_pay_for() {
        use crate::cli_seats::FailurePolicy;
        let t = tempfile::tempdir().unwrap();
        let env = plain_env(t.path());
        let mut cfg = plain_config(&env, &[("leader", "claude")]);
        cfg.cli.pins.clear();
        for policy in [FailurePolicy::Ask, FailurePolicy::Fail] {
            cfg.cli.on_failure = policy;
            let text = plain(t.path(), &env, cfg.clone()).await;
            has_line(
                &text,
                "info Format repair model: cannot run until the Squad Leader's Claude CLI path is confirmed",
            );
        }
        for policy in [FailurePolicy::OpenRouter, FailurePolicy::Fallbacks] {
            cfg.cli.on_failure = policy;
            let text = plain(t.path(), &env, cfg.clone()).await;
            has_line(
                &text,
                "info Format repair model: OpenRouter, vendor/format (the Squad Leader's Claude CLI path is not confirmed)",
            );
        }
    }
    #[tokio::test]
    async fn plain_doctor_reports_an_unreadable_call_count_and_seats_report_is_not_doubled() {
        let t = tempfile::tempdir().unwrap();
        let env = plain_env(t.path());
        std::fs::create_dir_all(t.path().join("data")).unwrap();
        std::fs::write(t.path().join("data/cli-calls.json"), "bad").unwrap();
        let cfg = plain_config(&env, &[("member:gpt", "grok")]);
        let text = plain(t.path(), &env, cfg.clone()).await;
        assert!(
            text.contains("FAIL CLI calls today: record unreadable"),
            "{text}"
        );
        assert!(
            text.contains("Overall: FAIL\nNext: Reset today's CLI count (recommended): delete "),
            "{text}"
        );
        let options = LoadOptions {
            working_dir: t.path().into(),
            env_file: None,
        };
        let (text, _) = report(&options, &env, false, true, Ok(cfg)).await;
        assert_eq!(text.matches("CLI calls today").count(), 1, "{text}");
        assert!(!text.contains("Seat checks"), "{text}");
        has_line(&text, "info Member gpt: vendor/gpt");
    }
    #[test]
    fn checks_line_never_ends_with_an_empty_detail() {
        assert_eq!(
            checks_text(true, "plan login", ""),
            "flags verified; auth plan login"
        );
        assert_eq!(
            checks_text(false, "unknown", "why"),
            "flags not verified; auth unknown; why"
        );
    }
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn next_line_shows_a_ready_leader_warning() {
        use crate::cli_seats::{CliKind, Pin, detect, fakecli};
        let t = crate::cli_seats::workspace::test_dir();
        let mut env = fakecli::env(t.path());
        env.insert("OPENROUTER_API_KEY".into(), "synthetic-key".into());
        env.insert(
            "SQUAD_DATA_DIR".into(),
            t.path().join("data").display().to_string(),
        );
        env.insert(
            "CLAUDE_CODE_OAUTH_TOKEN".into(),
            "synthetic-plan-token".into(),
        );
        let bin = fakecli::write(&t.path().join("fixture"), "claude-ok");
        let interp = fakecli::interpreter();
        let mut cfg = config::from_entries(&[], &env, None).unwrap();
        cfg.members.truncate(1);
        cfg.members[0].nick = "opus".into();
        cfg.seats.insert("member:opus".into(), CliKind::Claude);
        cfg.seats.insert("leader".into(), CliKind::Claude);
        cfg.cli.fake = true;
        cfg.cli.fake_env = env.clone();
        cfg.cli.pins.insert(
            CliKind::Claude,
            Pin {
                sha256: detect::hash(&bin).unwrap(),
                runtime_sha256: detect::runtime_hash(CliKind::Muse, &bin),
                bin,
                version: "2.1.346 (Claude Code)".into(),
                interp_sha256: detect::hash(&interp),
                interp: Some(interp),
            },
        );
        let options = LoadOptions {
            working_dir: t.path().into(),
            env_file: None,
        };
        for (limit, next) in [
            (
                1_000_000,
                "Next: run squad (recommended). Your 2 plan seats are ready; $0 on OpenRouter.",
            ),
            (1, "Next: Warning: this Squad Leader cap cannot fit"),
        ] {
            let mut cfg = cfg.clone();
            cfg.cli.token_limits.insert(CliKind::Claude, limit);
            let (text, code) = report(&options, &env, false, true, Ok(cfg)).await;
            assert_eq!(code, 0, "{text}");
            assert!(text.contains(next), "{text}");
        }
    }
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn stage_lines_follow_a_leader_on_a_plan() {
        let t = tempfile::tempdir().unwrap();
        let mut env: BTreeMap<String, String> = [
            ("HOME".into(), t.path().join("home").display().to_string()),
            (
                "XDG_CONFIG_HOME".into(),
                t.path().join("config").display().to_string(),
            ),
            (
                "SQUAD_DATA_DIR".into(),
                t.path().join("data").display().to_string(),
            ),
            ("OPENROUTER_API_KEY".into(), "synthetic".into()),
            ("SQUAD_SEAT_GEMINI".into(), "agy".into()),
            ("SQUAD_SEAT_GPT".into(), "codex".into()),
            ("SQUAD_LEADER_SEAT".into(), "claude".into()),
        ]
        .into();
        let options = LoadOptions {
            working_dir: t.path().into(),
            env_file: None,
        };
        let (text, _) = run_with_seats(&options, &env, false, true).await;
        let stages: Vec<_> = text.lines().filter(|l| l.contains(" stages: ")).collect();
        assert_eq!(stages.len(), 2, "{text}");
        for line in stages {
            assert!(
                line.contains("Squad Leader's plan does the combine"),
                "{line}"
            );
            assert!(!line.contains("Gemini CLI"), "{line}");
        }
        env.remove("SQUAD_LEADER_SEAT");
        let (text, _) = run_with_seats(&options, &env, false, true).await;
        assert!(
            text.contains("use the configured OpenRouter models"),
            "{text}"
        );
    }
    #[test]
    #[cfg(target_os = "linux")]
    fn admitted_muse_nonready_health_keeps_real_cause_and_recovery() {
        use crate::cli_seats::{
            CliKind, Pin,
            health::{self, Auth, CliOutcome, Health},
        };
        let t = tempfile::tempdir().unwrap();
        let env = BTreeMap::from([
            ("HOME".into(), t.path().display().to_string()),
            ("OPENROUTER_API_KEY".into(), "synthetic".into()),
        ]);
        let mut cfg = config::from_entries(&[], &env, None).unwrap();
        let r: serde_json::Value = serde_json::from_str(include_str!(
            "cli_seats/admission/muse-1.4.28-reverification.json"
        ))
        .unwrap();
        cfg.cli.pins.insert(
            CliKind::Muse,
            Pin {
                bin: "/must-not-execute".into(),
                version: r["version"].as_str().unwrap().into(),
                sha256: r["binary_sha256"].as_str().unwrap().into(),
                runtime_sha256: Some(r["runtime_sha256"].as_str().unwrap().into()),
                interp: Some(r["interp"].as_str().unwrap().into()),
                interp_sha256: Some(r["interp_sha256"].as_str().unwrap().into()),
            },
        );
        for outcome in health::all_test_outcomes() {
            let h = Health {
                version: "1.4.28".into(),
                flags_ok: true,
                missing_flags: vec![],
                auth: Auth::Plan,
                detail: "health cause".into(),
                outcome: Some(outcome.clone()),
            };
            let text = seat_recovery(
                &cfg,
                "member:gpt",
                &CliKind::Muse,
                "confirmed",
                false,
                Some(&h),
            );
            assert!(!text.contains("admission failed"), "{outcome:?}: {text}");
            assert!(!text.contains("bash/OS is not covered"), "{text}");
            let expected = match outcome {
                CliOutcome::Quota => "plan quota reset",
                CliOutcome::Timeout
                | CliOutcome::Protocol
                | CliOutcome::Failed(_)
                | CliOutcome::NoText
                | CliOutcome::OutputLimit => "Try the CLI again",
                CliOutcome::CallCap => "local midnight",
                CliOutcome::LocalFailure => "free disk space",
                CliOutcome::LoggedOut | CliOutcome::AuthUnknown | CliOutcome::ApiBilling => {
                    "Then run doctor again"
                }
                CliOutcome::UnsafeRoot => "fix the unsafe workspace",
                CliOutcome::BadFlags => "required safety flags",
                _ => outcome.label(),
            };
            assert!(
                text.contains(expected),
                "{outcome:?}: expected {expected}: {text}"
            );
        }
    }
    #[test]
    fn codex_recovery_names_the_real_cause() {
        use crate::cli_seats::{
            CliKind,
            health::{Auth, CliOutcome, Health},
        };
        let t = tempfile::tempdir().unwrap();
        let env = BTreeMap::from([
            ("HOME".into(), t.path().display().to_string()),
            ("OPENROUTER_API_KEY".into(), "synthetic".into()),
        ]);
        let mut cfg = config::from_entries(&[], &env, None).unwrap();
        cfg.cli.pins.insert(
            CliKind::Codex,
            crate::cli_seats::Pin {
                bin: "/must-not-execute".into(),
                version: "codex-cli 0.180.0".into(),
                sha256: String::new(),
                runtime_sha256: None,
                interp: None,
                interp_sha256: None,
            },
        );
        for (outcome, expected, reinstall) in [
            (CliOutcome::Overflow, "160,000-token", false),
            (CliOutcome::TooBig, "160,000-token", false),
            (CliOutcome::Cancelled, "again when ready", false),
            (CliOutcome::CallCap, "midnight", false),
            (CliOutcome::Unconfirmed, "release folder", true),
            (CliOutcome::Missing, "release folder", true),
            (CliOutcome::Unproven, "release folder", true),
        ] {
            let h = Health {
                version: "codex-cli 0.180.0".into(),
                flags_ok: true,
                missing_flags: vec![],
                auth: Auth::Plan,
                detail: "health cause".into(),
                outcome: Some(outcome.clone()),
            };
            let text = seat_recovery(
                &cfg,
                "member:gpt",
                &CliKind::Codex,
                "confirmed",
                false,
                Some(&h),
            );
            assert!(text.contains(expected), "{outcome:?}: {text}");
            assert_eq!(text.contains("release folder"), reinstall, "{text}");
        }
    }
    #[tokio::test]
    async fn muse_doctor_proof_reports_admitted_pin_without_spawning() {
        use crate::cli_seats::{CliKind, Pin, detect};
        let t = tempfile::tempdir().unwrap();
        let record: serde_json::Value = serde_json::from_str(include_str!(
            "cli_seats/admission/muse-1.4.28-reverification.json"
        ))
        .unwrap();
        let pin = Pin {
            bin: t.path().join("must-not-execute"),
            version: record["version"].as_str().unwrap().into(),
            sha256: record["binary_sha256"].as_str().unwrap().into(),
            runtime_sha256: Some(record["runtime_sha256"].as_str().unwrap().into()),
            interp: Some("/usr/bin/bash".into()),
            interp_sha256: Some(record["interp_sha256"].as_str().unwrap().into()),
        };
        let mut env = BTreeMap::from([
            ("HOME".into(), t.path().display().to_string()),
            ("OPENROUTER_API_KEY".into(), "synthetic".into()),
        ]);
        env.extend(detect::pin_lines(CliKind::Muse, &pin));
        let (text, status) = run_with_proof(
            &LoadOptions {
                working_dir: t.path().into(),
                env_file: None,
            },
            &env,
            false,
            true,
            Some("muse"),
        )
        .await;
        assert_eq!(status, if cfg!(target_os = "linux") { 0 } else { 1 });
        if cfg!(target_os = "linux") {
            assert!(
                text.contains("already admitted by the shipped record; nothing to prove"),
                "{text}"
            );
            assert!(!text.contains("admission failed"), "{text}");
            assert!(
                text.contains("PASS CLI admission (proof not needed)"),
                "{text}"
            );
            assert!(!text.contains("PASS CLI proof"), "{text}");
        } else {
            assert!(text.contains("failed: OS"), "{text}");
        }
        assert!(!text.contains("interactive consent"));
        assert!(!crate::config::seats_file(&env).unwrap().exists());
    }
    #[tokio::test]
    async fn claude_proof_refusal_has_labelled_executable_choices() {
        let t = tempfile::tempdir().unwrap();
        let env = BTreeMap::from([
            ("HOME".into(), t.path().display().to_string()),
            ("OPENROUTER_API_KEY".into(), "synthetic".into()),
        ]);
        let options = LoadOptions {
            working_dir: t.path().into(),
            env_file: None,
        };
        let (text, code) = run_with_proof(&options, &env, false, true, Some("claude")).await;
        assert_eq!(code, 1);
        assert!(
            text.contains("1. Keep OpenRouter (recommended): run squad normally."),
            "{text}"
        );
        assert!(text.contains("2. Read docs/cli-seats.md"));
        assert!(text.contains("3. Exit doctor: this command has finished."));
        assert!(!text.contains("or Back"));
    }
    #[test]
    fn gemini_personal_account_doctor_keeps_cause_and_three_recovery_paths() {
        use crate::cli_seats::{
            CliKind,
            health::{Auth, CliOutcome, Health},
        };
        let t = tempfile::tempdir().unwrap();
        let mut env = std::collections::BTreeMap::from([(
            "OPENROUTER_API_KEY".into(),
            "synthetic-key".into(),
        )]);
        env.insert("HOME".into(), t.path().to_string_lossy().into_owned());
        let cfg = config::from_entries(&[], &env, None).unwrap();
        let h = Health {
            version: "0.73.0".into(),
            flags_ok: true,
            missing_flags: vec![],
            auth: Auth::Plan,
            detail: crate::cli_seats::GEMINI_PERSONAL_ACCOUNT_RECOVERY.into(),
            outcome: Some(CliOutcome::UnsupportedAccount),
        };
        let text = seat_recovery(
            &cfg,
            "member:gemini",
            &CliKind::Gemini,
            "confirmed",
            false,
            Some(&h),
        );
        for expected in [
            "1. Keep OpenRouter (recommended",
            "Standard/Enterprise (Workspace)",
            "Antigravity CLI (agy)",
            "3. Exit doctor",
        ] {
            assert!(text.contains(expected));
        }
    }
    #[test]
    fn agy_doctor_recovery_has_working_choices_for_every_failure() {
        use crate::cli_seats::{
            CliKind,
            health::{Auth, CliOutcome, Health},
        };
        let t = tempfile::tempdir().unwrap();
        let env = BTreeMap::from([
            ("OPENROUTER_API_KEY".into(), "synthetic".into()),
            ("HOME".into(), t.path().display().to_string()),
        ]);
        let cfg = config::from_entries(&[], &env, None).unwrap();
        for outcome in crate::cli_seats::health::all_test_outcomes() {
            let h = Health {
                version: "1.5.30".into(),
                flags_ok: true,
                missing_flags: vec![],
                auth: Auth::Plan,
                detail: String::new(),
                outcome: Some(outcome.clone()),
            };
            let text = seat_recovery(
                &cfg,
                "member:fake",
                &CliKind::Antigravity,
                "confirmed",
                false,
                Some(&h),
            );
            assert!(!text.contains("--prove"));
            assert!(!text.contains("Repair the reported cause"));
            for label in ["1. Keep OpenRouter (recommended", "2. ", "3. Exit doctor"] {
                assert!(text.contains(label), "{text}");
            }
            if outcome == CliOutcome::ApiBilling {
                assert!(text.contains("Remove modelProvider") && text.contains("settings.json"));
            }
        }
    }
    #[test]
    fn claude_doctor_routes_causes_and_ready_low_cap() {
        use crate::cli_seats::{
            CliKind, Pin,
            health::{Auth, CliOutcome, Health},
        };
        let t = tempfile::tempdir().unwrap();
        let env = BTreeMap::from([
            ("OPENROUTER_API_KEY".into(), "synthetic".into()),
            (
                "SQUAD_DATA_DIR".into(),
                t.path().join("data").display().to_string(),
            ),
        ]);
        let mut cfg = config::load(
            &LoadOptions {
                working_dir: t.path().into(),
                env_file: None,
            },
            &env,
        )
        .unwrap();
        let kind = CliKind::Claude;
        cfg.cli.pins.insert(
            kind,
            Pin {
                bin: "/synthetic/claude".into(),
                version: "2.1.346".into(),
                sha256: "0".repeat(64),
                runtime_sha256: None,
                interp: None,
                interp_sha256: None,
            },
        );
        for (outcome, expected) in [
            (CliOutcome::LoggedOut, "CLAUDE_CODE_OAUTH_TOKEN"),
            (CliOutcome::Missing, "binary is missing"),
            (CliOutcome::Unconfirmed, "auto-updated"),
            (CliOutcome::Timeout, "timed out"),
            (CliOutcome::UnsafeRoot, "fix the unsafe workspace"),
            (CliOutcome::ManagedSettings, "admin-managed settings"),
            (CliOutcome::DoctorUnknown, "Team/Enterprise"),
            (CliOutcome::BadFlags, "required safety flags"),
            (CliOutcome::Quota, "quota unavailable"),
        ] {
            let h = Health {
                version: "2.1.346".into(),
                flags_ok: true,
                missing_flags: vec![],
                auth: Auth::Plan,
                detail: String::new(),
                outcome: Some(outcome),
            };
            let text = seat_recovery(&cfg, "leader", &kind, "confirmed", false, Some(&h));
            if cfg!(target_os = "linux") {
                assert!(text.contains(expected), "{text}");
            } else {
                assert!(text.contains("this OS"));
            }
            assert!(
                !text.contains("Back")
                    && !text.contains("show the guide")
                    && !text.contains("--prove claude"),
                "{text}"
            );
        }
        cfg.cli.token_limits.insert(kind, 8192);
        let text = seat_recovery(&cfg, "leader", &kind, "confirmed", true, None);
        if cfg!(target_os = "linux") {
            for expected in [
                "Warning:",
                "OpenRouter (recommended",
                "Reduce the member roster",
                "exit doctor",
            ] {
                assert!(text.contains(expected), "{text}");
            }
        }
    }
    #[tokio::test]
    async fn no_seats_passes_and_fake_config_is_dark() {
        let t = tempfile::tempdir().unwrap();
        let mut env: BTreeMap<String, String> = [
            ("HOME".into(), t.path().join("home").display().to_string()),
            (
                "XDG_CONFIG_HOME".into(),
                t.path().join("config").display().to_string(),
            ),
            (
                "SQUAD_DATA_DIR".into(),
                t.path().join("data").display().to_string(),
            ),
            ("OPENROUTER_API_KEY".into(), "fixture-abcdefgh".into()),
        ]
        .into();
        let opts = LoadOptions {
            working_dir: t.path().into(),
            env_file: None,
        };
        let (text, code) = run_with_seats(&opts, &env, false, true).await;
        assert_eq!(code, 0);
        assert!(text.contains("CLI seats: none configured; all seats on OpenRouter"));
        assert!(!t.path().join("data").exists());
        let path = config::seats_file(&env).unwrap();
        config::save_seat_lines(&path, &[("SQUAD_SEAT_GPT".into(), "grok".into())]).unwrap();
        config::save_seat_lines(&path, &[("SQUAD_LEADER_SEAT".into(), "kimi".into())]).unwrap();
        env.insert("SQUAD_SEATS_OFF".into(), "1".into());
        let (text, code) = run_with_seats(&opts, &env, false, true).await;
        assert_eq!(code, 0);
        assert!(text.contains("CLI seat for Member gpt: grok"));
        assert!(text.contains("not admitted:"));
        assert!(
            text.contains("no probes run; this kind requires qualification before configuration")
        );
        assert!(!text.contains("no probes run; confirm a CLI path first"));
        assert!(text.contains("unconfirmed: no complete saved pin"));
        assert!(text.contains("off because SQUAD_SEATS_OFF is effective"));
        assert!(text.contains("0 of 200"));
        assert!(text.contains("CLI seat for Squad Leader: kimi"));
        assert_eq!(text.matches("Next:").count(), 1);
        assert_eq!(text.matches("Exit:").count(), 1);
        assert_eq!(
            text.lines().filter(|l| l.contains("Member gpt:")).count(),
            2
        );
        assert_eq!(text.matches("Seat next step:").count(), 2);
        assert!(!t.path().join("data").exists());
    }
    #[tokio::test]
    async fn seat_failures_recommend_the_file_or_counter_reset() {
        let t = tempfile::tempdir().unwrap();
        let env = [
            ("HOME".into(), t.path().join("home").display().to_string()),
            (
                "XDG_CONFIG_HOME".into(),
                t.path().join("config").display().to_string(),
            ),
            (
                "SQUAD_DATA_DIR".into(),
                t.path().join("data").display().to_string(),
            ),
            ("OPENROUTER_API_KEY".into(), "fixture-abcdefgh".into()),
        ]
        .into();
        let options = LoadOptions {
            env_file: None,
            working_dir: t.path().into(),
        };
        let path = config::seats_file(&env).unwrap();
        config::save_seat_lines(&path, &[("SQUAD_CLI_CODX_BIN".into(), "/opt/fake".into())])
            .unwrap();
        let (text, code) = run_with_seats(&options, &env, false, true).await;
        assert_eq!(code, 1);
        assert!(
            text.contains(&format!(
                "Next: Fix seat configuration (recommended): edit {}",
                path.display()
            )),
            "{text}"
        );
        assert!(!text.contains("Next: Fix the failure (recommended): squad setup"));
        std::fs::write(&path, "malformed line").unwrap();
        let (text, code) = run_with_seats(&options, &env, false, true).await;
        assert_eq!(code, 1);
        assert!(text.contains(&format!(
            "Next: Fix seat configuration (recommended): edit {}",
            path.display()
        )));
        std::fs::write(&path, "SQUAD_SEAT_GPT=grok\n").unwrap();
        std::fs::create_dir_all(t.path().join("data")).unwrap();
        let counter = t.path().join("data/cli-calls.json");
        std::fs::write(&counter, "corrupt").unwrap();
        let (text, code) = run_with_seats(&options, &env, false, true).await;
        assert_eq!(code, 1);
        assert!(
            text.contains(&format!(
                "Next: Reset today's CLI count (recommended): delete {}",
                counter.display()
            )),
            "{text}"
        );
        assert!(
            text.contains("Seat next step: remove the seat line to use OpenRouter (recommended)")
        );
        assert!(text.contains("\n    Pin:"));
        assert_eq!(std::fs::read_to_string(counter).unwrap(), "corrupt");
    }
    #[tokio::test]
    async fn repair_footer_tracks_selected_file_seats_file_and_process_sources() {
        let t = tempfile::tempdir().unwrap();
        let mut env: BTreeMap<String, String> = [
            ("HOME".into(), t.path().join("home").display().to_string()),
            (
                "XDG_CONFIG_HOME".into(),
                t.path().join("config").display().to_string(),
            ),
            ("OPENROUTER_API_KEY".into(), "fixture-abcdefgh".into()),
        ]
        .into();
        let selected = t.path().join("explicit-settings");
        std::fs::write(&selected, "SQUAD_SEAT_NOBODY=codex\n").unwrap();
        let options = LoadOptions {
            env_file: Some(selected.clone()),
            working_dir: t.path().into(),
        };
        let (text, code) = run_with_seats(&options, &env, false, true).await;
        assert_eq!(code, 1);
        assert!(
            text.contains(&format!(
                "Next: Fix seat configuration (recommended): edit {}",
                selected.display()
            )),
            "{text}"
        );
        assert!(text.contains("valid member names:") && text.contains("gpt"));
        let seats = config::seats_file(&env).unwrap();
        config::save_seat_lines(&seats, &[("SQUAD_SEAT_NOBODY".into(), "invalid".into())]).unwrap();
        let (text, code) = run_with_seats(&options, &env, false, true).await;
        assert_eq!(code, 1);
        assert!(text.contains(&format!(
            "Next: Fix seat configuration (recommended): edit {}",
            seats.display()
        )));
        env.insert("SQUAD_SEAT_NOBODY".into(), "wrong".into());
        let (text, code) = run_with_seats(&options, &env, false, true).await;
        assert_eq!(code, 1);
        assert!(text.contains("Next: Fix seat configuration (recommended): correct or unset the reported variable in the process environment"));
    }
    #[cfg(unix)]
    #[tokio::test]
    async fn doctor_uses_production_health_once_for_shared_unadmitted_pin_without_spawning() {
        use crate::cli_seats::{CliKind, Pin, detect};
        use std::{fs, os::unix::fs::PermissionsExt};
        let t = tempfile::tempdir().unwrap();
        let trace = t.path().join("ran");
        let bin = t.path().join("native");
        // This executable leaves evidence if accidentally probed.
        fs::write(
            &bin,
            format!("#!/bin/sh\nprintf spawned > '{}'\n", trace.display()),
        )
        .unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
        let env = [
            ("HOME".into(), t.path().join("home").display().to_string()),
            ("OPENROUTER_API_KEY".into(), "fixture-abcdefgh".into()),
            (
                "SQUAD_DATA_DIR".into(),
                t.path().join("data").display().to_string(),
            ),
        ]
        .into();
        let mut cfg = config::from_entries(&[], &env, None).unwrap();
        cfg.seats.insert("leader".into(), CliKind::Grok);
        cfg.seats.insert("member:gpt".into(), CliKind::Grok);
        let pin = Pin {
            sha256: detect::hash(&bin).unwrap(),
            bin: bin.clone(),
            version: "1".into(),
            runtime_sha256: None,
            interp: Some(fs::canonicalize("/bin/sh").unwrap()),
            interp_sha256: Some(detect::hash(&fs::canonicalize("/bin/sh").unwrap()).unwrap()),
        };
        cfg.cli.pins.insert(CliKind::Grok, pin);
        detect::HASH_READS
            .lock()
            .unwrap()
            .insert(fs::canonicalize(&bin).unwrap(), 0);
        let mut output = String::new();
        seat_checks(&cfg, &env, &mut |_, _, detail| {
            output.push_str(&detail);
            output.push('\n');
        })
        .await;
        assert_eq!(
            detect::HASH_READS.lock().unwrap()[&fs::canonicalize(&bin).unwrap()],
            1
        );
        assert_eq!(output.matches("Pin: confirmed").count(), 2);
        assert_eq!(output.matches("auth unknown; no probes run").count(), 2);
        assert_eq!(output.matches("not admitted:").count(), 2);
        assert!(!output.contains("Next:"));
        cfg.cli.pins.get_mut(&CliKind::Grok).unwrap().sha256 = "0".repeat(64);
        let mut unconfirmed = String::new();
        seat_checks(&cfg, &env, &mut |_, _, detail| {
            unconfirmed.push_str(&detail);
            unconfirmed.push('\n');
        })
        .await;
        assert_eq!(unconfirmed.matches("Pin: unconfirmed:").count(), 2);
        assert_eq!(unconfirmed.matches("not admitted:").count(), 2);
        assert!(!unconfirmed.contains("Next:"));
        assert!(!trace.exists());
        assert!(!t.path().join("data").exists());
        assert!(!t.path().join("home").exists());
        // Positive control: the same fixture really can trip the assertion.
        assert!(std::process::Command::new(&bin).status().unwrap().success());
        assert_eq!(fs::read_to_string(&trace).unwrap(), "spawned");
    }
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn doctor_reports_a_swapped_agy_model_that_is_not_offered() {
        use crate::cli_seats::{CliKind, Effort, Pin, detect, fakecli};
        let t = crate::cli_seats::workspace::test_dir();
        let mut env = fakecli::env(t.path());
        env.insert(
            "SQUAD_DATA_DIR".into(),
            t.path().join("data").display().to_string(),
        );
        env.insert("OPENROUTER_API_KEY".into(), "synthetic-key".into());
        env.insert("SQUAD_MODEL_A".into(), "vendor/a".into());
        let login = std::path::PathBuf::from(&env["HOME"]).join(".gemini/antigravity-cli");
        std::fs::create_dir_all(&login).unwrap();
        crate::config::write_private(
            &login.join("antigravity-oauth-token-unified"),
            r#"{"token":{"access_token":"synthetic-agy-private-token"}}"#,
        )
        .unwrap();
        let bin = fakecli::write(&t.path().join("fixture"), "agy-ok");
        // An agy that offers Neon at high but not at low.
        let script = std::fs::read_to_string(&bin)
            .unwrap()
            .replace("gemini-4-neon-low", "gemini-4-neon-gone");
        std::fs::write(&bin, script).unwrap();
        let interp = fakecli::interpreter();
        let mut cfg = crate::config::from_entries(&[], &env, None).unwrap();
        cfg.seats.insert("member:a".into(), CliKind::Antigravity);
        cfg.cli.fake = true;
        cfg.cli.fake_env = env.clone();
        cfg.cli.pins.insert(
            CliKind::Antigravity,
            Pin {
                sha256: detect::hash(&bin).unwrap(),
                runtime_sha256: detect::runtime_hash(CliKind::Muse, &bin),
                bin,
                version: "1.5.30".into(),
                interp_sha256: detect::hash(&interp),
                interp: Some(interp),
            },
        );
        cfg.cli
            .models
            .insert(CliKind::Antigravity, "gemini-4-neon-high".into());
        for (effort, reported) in [(Effort::High, false), (Effort::Low, true)] {
            cfg.cli.review_effort = Some(effort);
            let mut output = String::new();
            seat_checks(&cfg, &env, &mut |name, _, detail| {
                output.push_str(&format!("{name}: {detail}\n"));
            })
            .await;
            assert_eq!(
                output.contains("Code Review model: gemini-4-neon-low"),
                reported,
                "{output}"
            );
        }
    }
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn doctor_shows_a_review_effort_only_for_stages_the_seat_can_run() {
        let t = crate::cli_seats::workspace::test_dir();
        let mut env: BTreeMap<String, String> = [
            ("OPENROUTER_API_KEY", "synthetic-key"),
            ("SQUAD_MODEL_A", "vendor/a"),
            ("SQUAD_SEAT_A", "agy"),
            ("SQUAD_LEADER_SEAT", "agy"),
            ("SQUAD_CLI_REVIEW_EFFORT", "high"),
            ("SQUAD_CLI_REVIEW_LEADER_EFFORT", "high"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect();
        for (key, dir) in [("HOME", "home"), ("SQUAD_DATA_DIR", "data")] {
            env.insert(key.into(), t.path().join(dir).display().to_string());
        }
        let cfg = crate::config::from_entries(&[], &env, None).unwrap();
        let mut output = String::new();
        seat_checks(&cfg, &env, &mut |_, _, detail| {
            output.push_str(&detail);
            output.push('\n');
        })
        .await;
        for want in [
            "Code Review: high (writer and attacks)",
            "agy is not offered as Squad Leader",
        ] {
            assert!(output.contains(want), "{output}");
        }
        assert_eq!(output.matches("Code Review: high").count(), 1, "{output}");
    }
    #[tokio::test]
    async fn doctor_without_a_pin_recommends_confirmation_and_has_no_back() {
        let t = crate::cli_seats::workspace::test_dir();
        let mut env = crate::cli_seats::fakecli::env(t.path());
        env.insert(
            "SQUAD_DATA_DIR".into(),
            t.path().join("data").display().to_string(),
        );
        env.insert("OPENROUTER_API_KEY".into(), "synthetic-key".into());
        env.insert("SQUAD_SEAT_GPT".into(), "muse".into());
        let options = LoadOptions {
            working_dir: t.path().into(),
            env_file: None,
        };
        let (text, code) = run_with_seats(&options, &env, false, true).await;
        assert_eq!(code, 1);
        assert!(
            text.contains("Next: Confirm the muse CLI path first (recommended)"),
            "{text}"
        );
        assert!(
            !text.contains("--prove") && !text.contains("Back"),
            "{text}"
        );
        assert!(!t.path().join("data").exists());
    }
    #[cfg(unix)]
    #[tokio::test]
    async fn doctor_uses_admission_and_local_full_pin_proof_for_both_version_cases() {
        use crate::cli_seats::{CliKind, Pin, detect, fakecli, prove, workspace};
        for version in [
            CliKind::Muse.admitted_versions()[0],
            "unadmitted-test-version",
        ] {
            let t = workspace::test_dir();
            let mut env = fakecli::env(t.path());
            env.insert(
                "SQUAD_DATA_DIR".into(),
                t.path().join("data").display().to_string(),
            );
            env.insert("OPENROUTER_API_KEY".into(), "synthetic-key".into());
            env.insert("SQUAD_SEAT_GPT".into(), "muse".into());
            let bin = fakecli::write(&t.path().join("fixture"), "muse-success");
            let script = std::fs::read_to_string(&bin)
                .unwrap()
                .replace("synthetic-1", version);
            std::fs::write(&bin, script).unwrap();
            let interp = fakecli::interpreter();
            let pin = Pin {
                bin: bin.clone(),
                sha256: detect::hash(&bin).unwrap(),
                version: version.into(),
                runtime_sha256: detect::runtime_hash(CliKind::Muse, &bin),
                interp_sha256: detect::hash(&interp),
                interp: Some(interp),
            };
            env.extend(detect::pin_lines(CliKind::Muse, &pin));
            let home = std::path::PathBuf::from(&env["HOME"]);
            std::fs::create_dir_all(home.join(".config/muse")).unwrap();
            std::fs::write(
                home.join(".config/muse/auth.json"),
                r#"{"providers":{"meta":{"mechanism":"oauth"}}}"#,
            )
            .unwrap();
            let options = LoadOptions {
                working_dir: t.path().into(),
                env_file: None,
            };
            for proof in [
                None,
                Some(prove::binding(&pin)),
                Some(prove::binding(&Pin {
                    sha256: "0".repeat(64),
                    ..pin.clone()
                })),
            ] {
                env.remove("SQUAD_CLI_MUSE_PROVEN");
                if let Some(value) = &proof {
                    env.insert("SQUAD_CLI_MUSE_PROVEN".into(), value.clone());
                }
                let (text, code) = run_with_seats(&options, &env, false, true).await;
                // A synthetic digest cannot match the shipped Muse record,
                // even with the exact local proof binding.
                assert_eq!(code, 1, "{text}");
                assert!(!text.contains("version proven"), "{text}");
                assert!(
                    text.contains("effective backend blocked; nothing sent"),
                    "{text}"
                );
            }
            assert!(!t.path().join("fixture/spawns").exists());
        }
    }
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_member_only_kind_is_never_reported_as_the_leader_backend() {
        use crate::cli_seats::CliKind;
        let t = tempfile::tempdir().unwrap();
        let env = [
            ("HOME".into(), t.path().join("home").display().to_string()),
            ("OPENROUTER_API_KEY".into(), "fixture-abcdefgh".into()),
            (
                "SQUAD_DATA_DIR".into(),
                t.path().join("data").display().to_string(),
            ),
        ]
        .into();
        let mut cfg = config::from_entries(&[], &env, None).unwrap();
        cfg.seats.insert("leader".into(), CliKind::Codex);
        let mut output = String::new();
        seat_checks(&cfg, &env, &mut |_, _, detail| {
            output.push_str(&detail);
            output.push('\n');
        })
        .await;
        assert!(
            output.contains("is not offered as Squad Leader"),
            "{output}"
        );
        assert!(!output.contains("codex plan quota"), "{output}");
    }
    #[tokio::test]
    async fn unadmitted_writer_is_blocked_with_concrete_fix() {
        let t = tempfile::tempdir().unwrap();
        let env = [
            ("HOME".into(), t.path().join("home").display().to_string()),
            ("OPENROUTER_API_KEY".into(), "synthetic-key".into()),
            (
                "SQUAD_DATA_DIR".into(),
                t.path().join("data").display().to_string(),
            ),
            ("SQUAD_SEAT_GPT".into(), "grok".into()),
        ]
        .into();
        let (text, code) = run_with_seats(
            &LoadOptions {
                working_dir: t.path().into(),
                env_file: None,
            },
            &env,
            false,
            true,
        )
        .await;
        assert_eq!(code, 1, "{text}");
        assert!(
            text.contains("effective backend blocked; nothing sent"),
            "{text}"
        );
        assert!(
            text.contains(
                "remove the seat line to use OpenRouter (recommended), or wait for admission"
            ),
            "{text}"
        );
        assert!(
            !text.contains("Overall: PASS")
                && !text.contains("Next: Keep OpenRouter (recommended): run squad"),
            "{text}"
        );
    }
    #[tokio::test]
    async fn ignored_launch_attempts_to_raise_limits_are_named() {
        let t = tempfile::tempdir().unwrap();
        std::fs::write(
            t.path().join(".env"),
            "SQUAD_CLI_DAILY_MAX_CALLS=9999\nSQUAD_SEATS_OFF=0\n",
        )
        .unwrap();
        let env = [
            ("HOME".into(), t.path().join("home").display().to_string()),
            ("OPENROUTER_API_KEY".into(), "fixture-abcdefgh".into()),
        ]
        .into();
        let (text, code) = run_with_seats(
            &LoadOptions {
                env_file: None,
                working_dir: t.path().into(),
            },
            &env,
            false,
            true,
        )
        .await;
        assert_eq!(code, 0);
        assert!(text.contains("Ignored SQUAD_CLI_DAILY_MAX_CALLS=9999"));
        assert!(text.contains("Ignored SQUAD_SEATS_OFF=0"));
    }
    #[tokio::test]
    async fn failure_recommends_setup_and_names_real_seat_path() {
        let t = tempfile::tempdir().unwrap();
        let env = [("HOME".into(), t.path().display().to_string())].into();
        let (text, code) = run_with_seats(
            &LoadOptions {
                working_dir: t.path().into(),
                env_file: None,
            },
            &env,
            false,
            true,
        )
        .await;
        assert_eq!(code, 1);
        assert!(text.contains("Next: Fix the failure (recommended): squad setup."));
        assert!(text.contains(config::seats_file(&env).unwrap().to_str().unwrap()));
        assert!(text.contains("Exit:"));
    }
    #[cfg(unix)]
    #[tokio::test]
    async fn phase3_doctor_recommends_workspace_and_flags_fixes_for_proven_seats() {
        use crate::cli_seats::{CliKind, Pin, detect, fakecli, prove, workspace};
        for unsafe_root in [false, true] {
            for seat_key in ["SQUAD_SEAT_GPT", "SQUAD_LEADER_SEAT"] {
                for version in [
                    CliKind::Muse.admitted_versions()[0],
                    "locally-proven-version",
                ] {
                    let t = workspace::test_dir();
                    let mut env = fakecli::env(t.path());
                    env.insert(
                        "SQUAD_DATA_DIR".into(),
                        t.path().join("data").display().to_string(),
                    );
                    env.insert("OPENROUTER_API_KEY".into(), "synthetic-key".into());
                    env.insert(seat_key.into(), "muse".into());
                    let bin = fakecli::write(&t.path().join("fixture"), "muse-success");
                    let mut text = std::fs::read_to_string(&bin)
                        .unwrap()
                        .replace("synthetic-1", version);
                    if !unsafe_root {
                        text = text.replace("--disable-shell", "--removed-shell");
                    }
                    std::fs::write(&bin, text).unwrap();
                    let interp = fakecli::interpreter();
                    let pin = Pin {
                        bin: bin.clone(),
                        sha256: detect::hash(&bin).unwrap(),
                        version: version.into(),
                        runtime_sha256: detect::runtime_hash(CliKind::Muse, &bin),
                        interp_sha256: detect::hash(&interp),
                        interp: Some(interp),
                    };
                    env.extend(detect::pin_lines(CliKind::Muse, &pin));
                    env.insert("SQUAD_CLI_MUSE_PROVEN".into(), prove::binding(&pin));
                    let home = std::path::PathBuf::from(&env["HOME"]);
                    std::fs::create_dir_all(home.join(".config/muse")).unwrap();
                    std::fs::write(
                        home.join(".config/muse/auth.json"),
                        r#"{"providers":{"meta":{"mechanism":"oauth"}}}"#,
                    )
                    .unwrap();
                    if unsafe_root {
                        std::fs::write(t.path().join("AGENTS.md"), "synthetic unsafe ancestor")
                            .unwrap();
                    }
                    let (text, code) = run_with_seats(
                        &LoadOptions {
                            working_dir: t.path().into(),
                            env_file: None,
                        },
                        &env,
                        false,
                        true,
                    )
                    .await;
                    assert_eq!(code, 1, "{text}");
                    assert!(!text.contains("--prove"), "{text}");
                    assert!(
                        text.contains(if unsafe_root {
                            "Remove the file or fix the unsafe workspace"
                        } else {
                            "Confirm another muse binary with the required safety flags"
                        }),
                        "{text}"
                    );
                    assert!(!t.path().join("fixture/spawns").exists());
                }
            }
        }
    }
    #[test]
    fn phase3_doctor_warns_when_ready_leader_cap_cannot_fit_default_combine() {
        use crate::cli_seats::CliKind;
        let t = tempfile::tempdir().unwrap();
        let env = BTreeMap::from([
            ("HOME".into(), t.path().display().to_string()),
            ("OPENROUTER_API_KEY".into(), "synthetic".into()),
        ]);
        let mut cfg = config::load(
            &LoadOptions {
                working_dir: t.path().into(),
                env_file: None,
            },
            &env,
        )
        .unwrap();
        cfg.cli.pins.insert(
            CliKind::Muse,
            crate::cli_seats::Pin {
                bin: "/synthetic".into(),
                sha256: String::new(),
                version: "test".into(),
                runtime_sha256: None,
                interp: None,
                interp_sha256: None,
            },
        );
        cfg.cli.token_limits.insert(CliKind::Muse, 1);
        let advice = seat_recovery(&cfg, "leader", &CliKind::Muse, "fixture", true, None);
        assert!(advice.contains("Squad Leader cap cannot fit"), "{advice}");
        for text in [
            "Remove the SQUAD_LEADER_SEAT line from",
            "SQUAD_LEADER_SEAT=openrouter",
            "Reduce the member roster",
            "Keep the settings and exit doctor",
            "recommended",
        ] {
            assert!(advice.contains(text), "{advice}");
        }
        assert!(!advice.contains("Cancel the run"));
        assert!(!advice.contains("No action needed"));
        let path = t.path().join("seats.env");
        cfg.seats_file = Some(path.clone());
        assert!(
            seat_recovery(&cfg, "leader", &CliKind::Muse, "fixture", true, None)
                .contains(&format!("SQUAD_LEADER_SEAT line from {}", path.display()))
        );
    }
    #[tokio::test]
    async fn doctor_rejects_unqualified_muse_leader_digest_before_capacity_advice() {
        use crate::cli_seats::{CliKind, Pin, detect, fakecli, prove, workspace};
        let t = workspace::test_dir();
        let mut env = fakecli::env(t.path());
        env.insert(
            "SQUAD_DATA_DIR".into(),
            t.path().join("data").display().to_string(),
        );
        env.insert("OPENROUTER_API_KEY".into(), "synthetic-key".into());
        env.insert("SQUAD_LEADER_SEAT".into(), "muse".into());
        env.insert("SQUAD_CLI_MUSE_MAX_PROMPT_TOKENS".into(), "8192".into());
        let version = CliKind::Muse.admitted_versions()[0];
        let bin = fakecli::write(&t.path().join("fixture"), "muse-success");
        let script = std::fs::read_to_string(&bin)
            .unwrap()
            .replace("synthetic-1", version);
        std::fs::write(&bin, script).unwrap();
        let interp = fakecli::interpreter();
        let pin = Pin {
            bin: bin.clone(),
            sha256: detect::hash(&bin).unwrap(),
            version: version.into(),
            runtime_sha256: detect::runtime_hash(CliKind::Muse, &bin),
            interp_sha256: detect::hash(&interp),
            interp: Some(interp),
        };
        env.extend(detect::pin_lines(CliKind::Muse, &pin));
        env.insert("SQUAD_CLI_MUSE_PROVEN".into(), prove::binding(&pin));
        let home = std::path::PathBuf::from(&env["HOME"]);
        std::fs::create_dir_all(home.join(".config/muse")).unwrap();
        std::fs::write(
            home.join(".config/muse/auth.json"),
            r#"{"providers":{"meta":{"mechanism":"oauth"}}}"#,
        )
        .unwrap();
        // Cover both the ordinary platform path and a nondefault XDG root.
        for custom_root in [false, true] {
            env.remove("XDG_CONFIG_HOME");
            if custom_root {
                env.insert(
                    "XDG_CONFIG_HOME".into(),
                    t.path().join("xdg").display().to_string(),
                );
            }
            if custom_root {
                // Muse's synthetic login follows the same XDG root as Squad.
                let auth_dir = t.path().join("xdg/muse");
                std::fs::create_dir_all(&auth_dir).unwrap();
                std::fs::copy(
                    home.join(".config/muse/auth.json"),
                    auth_dir.join("auth.json"),
                )
                .unwrap();
            }
            let expected = crate::config::seats_file(&env).unwrap();
            if cfg!(target_os = "macos") {
                assert_eq!(
                    expected,
                    home.join("Library/Application Support/squad/seats.env")
                );
            } else if custom_root {
                assert_eq!(expected, t.path().join("xdg/squad/seats.env"));
            } else {
                assert_eq!(expected, home.join(".config/squad/seats.env"));
            }
            let (text, _) = run_with_seats(
                &LoadOptions {
                    working_dir: t.path().into(),
                    env_file: None,
                },
                &env,
                false,
                true,
            )
            .await;
            assert!(
                text.contains("effective backend blocked; nothing sent"),
                "{text}"
            );
            assert!(!text.contains("Squad Leader cap cannot fit"), "{text}");
            assert!(!t.path().join("fixture/spawns").exists());
        }
    }
}
