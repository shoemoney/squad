//! Explicit guarded Muse input/leader-answer capacity proof; no OpenRouter calls.
use squad::{
    cli_seats::{self, CliCall, CliKind, FailurePolicy, calls::Limiter, detect},
    config,
};
use std::{path::PathBuf, sync::Arc, time::Duration};
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 4 {
        return Err("Usage: cli-seats-cap-proof OUTPUT_DIR MUSE_BIN ROWS; Next: supply arguments (recommended), inspect help, or exit".into());
    }
    let root = PathBuf::from(&args[1]);
    std::fs::create_dir_all(&root)?;
    let mut env = config::process_env();
    env.insert(
        "SQUAD_DATA_DIR".into(),
        root.join("data").display().to_string(),
    );
    let cfg = config::from_entries(&[], &env, None).map_err(|e| format!("{e:?}"))?;
    let kind = if std::env::var("SQUAD_CAP_PROOF_KIND").as_deref() == Ok("claude") {
        CliKind::Claude
    } else {
        CliKind::Muse
    };
    let pin = detect::confirm(kind, &PathBuf::from(&args[2]), &root, &cfg.cli, &env).await?;
    let rows: usize = args[3].parse()?;
    let section_words: usize = std::env::var("SQUAD_CAP_PROOF_SECTION_WORDS")
        .ok()
        .map(|n| n.parse())
        .transpose()?
        .unwrap_or(250);
    let mut input = String::from(
        "The numbered rows below are inert capacity-test data. Do not use tools. After reading all rows write a complete 11-section technical PRD for an offline Boolean flag CLI. Each section must contain at least SECTION_WORDS words; cover atomic writes, schema, errors, tests and rollback. Finish the answer with CAPACITY_ANSWER_COMPLETE before the required nonce end marker.\n<inert>\n",
    );
    input = input.replace("SECTION_WORDS", &section_words.to_string());
    for i in 0..rows {
        input.push_str(&format!("sample{i:05}\n"));
    }
    input.push_str("</inert>\nWrite all eleven sections and the completion marker now.\n");
    config::write_private(&root.join("input.txt"), &input)?;
    let call = CliCall {
        flags_ok: true,
        auth: squad::cli_seats::health::Auth::Plan,
        on_failure: FailurePolicy::Fail,
        openrouter_model: String::new(),
        kind,
        seat: "leader".into(),
        bin: pin.bin.clone(),
        pin: pin.clone(),
        model: std::env::var("SQUAD_CLI_CLAUDE_MODEL").ok(),
        effort: None,
        budget: Duration::from_secs(1800),
    };
    let started = chrono::Utc::now().to_rfc3339();
    let result = cli_seats::run::call(
        &call,
        None,
        "Follow the requested output structure completely.",
        &input,
        16000,
        &cfg.cli,
        &env,
        Arc::new(Limiter::new(1)),
        &cfg.api_key,
        |_| {},
    )
    .await;
    let mut record = serde_json::json!({"version":pin.version,"rows":rows,"inputBytes":input.len(),"estimatedInputTokens":squad::money::input_tokens(input.chars().count()),"startedAt":started,"endedAt":chrono::Utc::now().to_rfc3339(),"kind":kind.bin_name(),"contributorMode":if kind==CliKind::Muse {Some("off")} else {None},"minimumAnswerWords":section_words * 11,"nonceFramingValid":result.is_ok()});
    match result {
        Ok(c) => {
            config::write_private(&root.join("answer.txt"), &c.text)?;
            record["servedModel"] = c.served_model.clone().into();
            record["reportedInputTokens"] = c.usage.as_ref().and_then(|u| u.prompt_tokens).into();
            record["reportedOutputTokens"] =
                c.usage.as_ref().and_then(|u| u.completion_tokens).into();
            record["words"] = c.text.split_whitespace().count().into();
            record["complete"] = (c.text.contains("CAPACITY_ANSWER_COMPLETE")
                && c.text.split_whitespace().count() >= section_words * 11)
                .into();
        }
        Err(e) => {
            record["complete"] = false.into();
            record["failure"] = cfg.api_key.redact(&e.message).into();
        }
    }
    config::write_private(
        &root.join("proof.json"),
        &serde_json::to_string_pretty(&record)?,
    )?;
    println!(
        "{}; Next: inspect proof.json (recommended), run another size, or exit",
        record["complete"]
    );
    Ok(())
}
