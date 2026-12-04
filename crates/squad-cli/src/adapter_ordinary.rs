//! A failed ordinary reply returns to its own recovery screen after host repair.
use super::*;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
    Terminal,
    widgets::{Paragraph, Widget, Wrap},
};
use squad_tui::{recovery::OrdinaryRepair, wizard::setup_theme};
use std::time::Duration;

async fn input(guard: &mut squad_tui::terminal::TerminalGuard) -> Result<Event, String> {
    loop {
        if event::poll(Duration::ZERO).map_err(|_| "Cannot read recovery input.")?
            && let Some(event) = guard
                .filter_event(event::read().map_err(|_| "Cannot read recovery input.")?)
                .into_iter()
                .next()
        {
            return Ok(event);
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
}
fn leave(event: &Event) -> bool {
    matches!(event, Event::Key(k) if k.kind != KeyEventKind::Release && (k.code == KeyCode::Esc || (k.code == KeyCode::Char('c') && k.modifiers.contains(KeyModifiers::CONTROL))))
}

/// Key changes apply to this run. No file, roster, judge or budget is rewritten.
pub async fn run(
    config: &SquadConfig,
    options: &config::LoadOptions,
    environment: &BTreeMap<String, String>,
    repair: &OrdinaryRepair,
) -> Result<Option<SquadConfig>, String> {
    let mut guard = squad_tui::terminal::TerminalGuard::enter_startup()
        .map_err(|_| "Cannot open recovery terminal.")?;
    let mut terminal = Terminal::new(squad_tui::terminal::FrameBackend::new(
        squad_tui::terminal::TerminalOutput::default(),
    ))
    .map_err(|_| "Cannot open recovery screen.")?;
    guard.detect_background();
    if repair.change_key {
        let mut help: Option<squad_tui::widgets::help::HelpState> = None;
        let mut key = String::new();
        let mut status = "Replace the key for this run. Enter: Check key (recommended). Esc: return to the same failed reply. Nothing is saved to a file.".to_owned();
        loop {
            let theme = setup_theme(guard.capabilities().background);
            terminal
                .draw(|frame| {
                    squad_tui::recovery::key_repair::render(
                        &theme,
                        frame.area(),
                        frame.buffer_mut(),
                        key.chars().count(),
                        &status,
                        false,
                    );
                    if let Some(help) = &help {
                        squad_tui::widgets::help::render_themed(
                            help,
                            frame.area(),
                            frame.buffer_mut(),
                            &theme,
                        );
                    }
                })
                .map_err(|_| "Cannot draw key recovery.")?;
            let event = input(&mut guard).await?;
            if let Some(open) = &mut help {
                if let Event::Key(k) = &event
                    && open.key(k)
                {
                    help = None;
                }
                continue;
            }
            if let Event::Key(k) = &event
                && k.kind != KeyEventKind::Release
                && k.code == KeyCode::F(1)
            {
                let mut open = squad_tui::widgets::help::HelpState::read_only(
                    squad_tui::help::HelpContext::ReplyKey,
                );
                open.notice=Some("Replace only the key for this run. Enter checks it with OpenRouter; Esc returns to the same failed reply. Your input, partial output and receipts are kept. A later explicit Retry still passes the spending limit. This key is not saved to a file.".into());
                help = Some(open);
                continue;
            }
            if leave(&event) {
                return Ok(None);
            }
            match event {
                Event::Paste(text) => key.extend(text.chars().filter(|c| !c.is_control())),
                Event::Key(k) if k.kind != KeyEventKind::Release => match k.code {
                    KeyCode::Char('o') if k.modifiers.contains(KeyModifiers::ALT) => {
                        status = crate::wizard::open_key_page();
                    }
                    KeyCode::Backspace => {
                        key.pop();
                    }
                    KeyCode::Char(c)
                        if !k
                            .modifiers
                            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
                    {
                        key.push(c)
                    }
                    KeyCode::Enter => {
                        terminal.draw(|frame| squad_tui::recovery::key_repair::render(&theme, frame.area(), frame.buffer_mut(), key.chars().count(), "Checking replacement key; Esc returns to the failed reply. No generation is sent.", true)).map_err(|_| "Cannot draw key check.")?;
                        let validation = validate_replacement(config, options, environment, &key);
                        tokio::pin!(validation);
                        let checked = loop {
                            tokio::select! {
                                result = &mut validation => break Some(result),
                                event = input(&mut guard) => if leave(&event?) { break None; },
                            }
                        };
                        match checked {
                            None => return Ok(None),
                            Some(Err(message)) => {
                                status = format!(
                                    "{message} Enter: Check key (recommended). Esc: return; failed work kept."
                                )
                            }
                            Some(Ok(next)) => return Ok(Some(next)),
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }
    // Fetch only inventory metadata. Selection never performs a generation or changes class.
    let client = squad_agents::openrouter::OpenRouterClient::from_config(config)
        .map_err(|_| "Cannot configure model inventory.")?;
    let loading = client.fetch_catalog();
    tokio::pin!(loading);
    terminal.draw(|frame| Paragraph::new(format!("Choose another model for @{}\nLoading model list; no generation is sent. Esc: back (recommended).", repair.member)).wrap(Wrap { trim: false }).render(frame.area(), frame.buffer_mut())).map_err(|_| "Cannot draw model recovery.")?;
    let catalog = loop {
        tokio::select! {
            result = &mut loading => break result.ok().and_then(|v| squad_agents::resolver::normalize_catalog(v).ok()),
            event = input(&mut guard) => if leave(&event?) { return Ok(None); },
        }
    };
    let current = config
        .agents
        .iter()
        .find(|a| a.nick == repair.member)
        .map(|a| a.model.as_str())
        .unwrap_or("");
    let models: Vec<_> = catalog
        .into_iter()
        .flat_map(|c| c.into_values())
        .filter(|m| repair.free.is_some() && price_class(m) == repair.free && m.id != current)
        .collect();
    let mut row = 0usize;
    loop {
        let class = match repair.free {
            Some(true) => "FREE",
            Some(false) => "PAID",
            None => "unknown; selection disabled until the current price is known",
        };
        let start = row.saturating_sub(6);
        terminal.draw(|frame| {
            let mut lines = vec![format!("Choose another model for @{} · {class}", repair.member), "Only this seat changes. No generation is sent. Enter never changes price class.".into(), format!("{} Back (recommended)", if row == 0 { ">" } else { " " })];
            if models.is_empty() { lines.push("No verified alternative in this price class. Esc returns to the failed work.".into()); }
            lines.extend(models.iter().enumerate().skip(start).take(usize::from(frame.area().height.saturating_sub(6))).map(|(i,m)| format!("{} {} · {class}", if row == i+1 { ">" } else { " " },m.id)));
            lines.push("Up/Down: move · Enter: choose · Esc: back".into());
            Paragraph::new(lines.join("\n")).wrap(Wrap { trim:false }).render(frame.area(),frame.buffer_mut());
        }).map_err(|_| "Cannot draw seat picker.")?;
        let event = input(&mut guard).await?;
        if leave(&event) {
            return Ok(None);
        }
        if let Event::Key(k) = event
            && k.kind != KeyEventKind::Release
        {
            match k.code {
                KeyCode::Up => row = row.saturating_sub(1),
                KeyCode::Down => row = (row + 1).min(models.len()),
                KeyCode::Enter if row == 0 => return Ok(None),
                KeyCode::Enter => {
                    let mut next = config.clone();
                    if let Some(seat) = next.agents.iter_mut().find(|a| a.nick == repair.member) {
                        seat.model = models[row - 1].id.clone();
                    }
                    return Ok(Some(next));
                }
                _ => {}
            }
        }
    }
}

pub(super) fn seat_draft(repair: &OrdinaryRepair) -> String {
    use squad_protocol::parser::lexer::{TokenKind, tokenize};
    let mut input = repair.input.clone();
    if let Ok(tokens) = tokenize(&input) {
        for token in tokens.iter().rev() {
            if matches!(token.kind, TokenKind::Mention(_) | TokenKind::Exclusion(_)) {
                input.replace_range(token.span.start..token.span.end, "");
            }
        }
    }
    format!("@{} {}", repair.member, input.trim())
}

async fn validate_replacement(
    config: &SquadConfig,
    options: &config::LoadOptions,
    environment: &BTreeMap<String, String>,
    key: &str,
) -> Result<SquadConfig, String> {
    if key.trim() != key || key.is_empty() || key.chars().any(char::is_control) {
        return Err("Paste a replacement key without whitespace, then choose Check key.".into());
    }
    let mut env = environment.clone();
    env.insert("OPENROUTER_API_KEY".into(), key.into());
    let loaded = SquadConfig::load_with_env(options, &env)
        .map_err(|_| "Cannot apply replacement key; previous settings kept.")?;
    if loaded.openrouter_api_key == config.openrouter_api_key {
        return Err(
            "That is the same key. Paste a different key; Esc returns to the failed reply.".into(),
        );
    }
    crate::wizard::validate_key(&config.openrouter_base_url, key).await?;
    let mut next = config.clone();
    next.openrouter_api_key = loaded.openrouter_api_key;
    Ok(next)
}

fn price_class(model: &squad_agents::resolver::Model) -> Option<bool> {
    let values = model.pricing.as_object()?;
    if !values.contains_key("prompt") || !values.contains_key("completion") {
        return None;
    }
    if !values.values().all(|v| {
        v.as_str()
            .and_then(|s| s.parse::<f64>().ok())
            .or_else(|| v.as_f64())
            .is_some_and(|n| n.is_finite() && n >= 0.0)
    }) {
        return None;
    }
    Some(model.is_free())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seat_repair_preserves_source_and_rejects_unknown_price_class() {
        let repair: OrdinaryRepair = OrdinaryRepair {
            error: serde_json::from_value(
                serde_json::json!({"code":"PROVIDER_ERROR","text":"fixture","retryable":false}),
            )
            .unwrap(),
            member: Nick::new("claude").unwrap(),
            free: Some(true),
            input: "@all compare `@openai` with @openai".into(),
            quotes: Default::default(),
            visible_reply: None,
            change_key: false,
            applied: false,
        };
        assert_eq!(seat_draft(&repair), "@claude compare `@openai` with");
        for (pricing, expected) in [
            (
                serde_json::json!({"prompt":"0","completion":"0"}),
                Some(true),
            ),
            (
                serde_json::json!({"prompt":"0.1","completion":"0.2"}),
                Some(false),
            ),
            (serde_json::json!({}), None),
            (
                serde_json::json!({"prompt":"unknown","completion":"0"}),
                None,
            ),
        ] {
            let model = squad_agents::resolver::Model {
                id: "fixture/model".into(),
                context_length: 8192,
                output_limit: 1024,
                supported_parameters: Vec::new(),
                reasoning_efforts: Vec::new(),
                pricing,
            };
            assert_eq!(price_class(&model), expected);
        }
    }
    #[tokio::test]
    async fn checked_replacement_changes_only_the_key_and_never_generates() {
        use wiremock::{
            Mock, MockServer, ResponseTemplate,
            matchers::{header, method, path},
        };
        let root = tempfile::tempdir().unwrap();
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/key"))
            .and(header(
                "authorization",
                "Bearer fixture-replacement-credential",
            ))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({"data":{"is_free_tier":false}})),
            )
            .expect(1)
            .mount(&server)
            .await;
        let options = config::LoadOptions {
            working_dir: root.path().into(),
            env_file: None,
            data_dir: Some(root.path().join("data")),
            config_dir: None,
            default_data_dir: root.path().join("data"),
        };
        let environment = BTreeMap::from([
            ("OPENROUTER_API_KEY".into(), "fixture-old-credential".into()),
            ("OPENROUTER_BASE_URL".into(), format!("{}/", server.uri())),
        ]);
        let original = SquadConfig::load_with_env(&options, &environment).unwrap();
        assert!(
            validate_replacement(&original, &options, &environment, "")
                .await
                .unwrap_err()
                .contains("Paste a replacement key")
        );
        assert!(
            validate_replacement(&original, &options, &environment, "fixture-old-credential")
                .await
                .is_err()
        );
        let changed = validate_replacement(
            &original,
            &options,
            &environment,
            "fixture-replacement-credential",
        )
        .await
        .unwrap();
        assert_ne!(changed.openrouter_api_key, original.openrouter_api_key);
        let mut compare = changed;
        compare.openrouter_api_key = original.openrouter_api_key.clone();
        assert_eq!(
            compare, original,
            "roster, judge, budgets and price class must survive key replacement"
        );
        let requests = server.received_requests().await.unwrap();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].url.path(), "/key");
        assert!(
            !root.path().join(".env").exists(),
            "temporary replacement does not write a key file"
        );
    }
}
