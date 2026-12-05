//! Exhaustively generate offline failure menus and execute their Enter default.
use squad_core::router::Router;
use squad_protocol::*;
use std::collections::BTreeMap;

pub fn fixture(
    context: i64,
    members: usize,
    budget: i64,
    large: bool,
) -> (Router, SavedFollowup, tempfile::TempDir) {
    let root = tempfile::tempdir().unwrap();
    let config = SquadConfig::load_with_env(
        &config::LoadOptions {
            env_file: None,
            data_dir: Some(root.path().join("data")),
            working_dir: root.path().into(),
            config_dir: Some(root.path().join("config")),
            default_data_dir: root.path().join("data"),
        },
        &BTreeMap::from([
            ("OPENROUTER_API_KEY".into(), "fixture-key".into()),
            (
                "SQUAD_DAILY_MAX_USD".into(),
                (budget as f64 / 1e6).to_string(),
            ),
        ]),
    )
    .unwrap();
    let store = squad_store::Store::open(":memory:").unwrap();
    let roster: Vec<MemberNick> = (0..members)
        .map(|i| format!("member{i}").parse().unwrap())
        .collect();
    let bindings: BTreeMap<_, _> = roster
        .iter()
        .map(|n| {
            (
                n.to_string(),
                ExecutorBinding {
                    model: Text::new(format!("fixture/{n}")).unwrap(),
                    effort: ReasoningEffort::Low,
                },
            )
        })
        .chain(std::iter::once((
            "judge".into(),
            ExecutorBinding {
                model: Text::new("fixture/judge").unwrap(),
                effort: ReasoningEffort::Low,
            },
        )))
        .collect();
    let models = bindings.clone();
    let (question,plan)=store.call(move |db| {
        let tx=db.transaction()?;
        let mut g=squad_store::commit::CommitGroup::speculative(&tx)?;
        let mut question=squad_core::router::envelope(EventId::new(),Actor::Me,vec![Recipient::Me],EnvelopePayload::UserMessage(UserMessage{input:UserMessageInput{message_id:MessageId::new(),text:Text::new("Synthetic offline service").unwrap(),quote:None,reply_to:None,tournament_entry_tokens:None},body:"Synthetic offline service".into(),resolved_quotes:vec![],contest_id:Some(ContestId::new()),case_id:None,debate_id:None}));
        if let EnvelopePayload::UserMessage(m)=&question.content { question.base.id=m.input.message_id.to_string().parse().unwrap(); }
        let q=question.base.id;
        g.push(&tx,question)?;
        let plan=squad_core::router::envelope(EventId::new(),Actor::System,vec![Recipient::Me],EnvelopePayload::ContestReport(ContestReport{contest_id:ContestId::new(),step_id:StepId::new(),artifact_event_ids:vec![],skipped_work_ids:vec![],data:serde_json::json!({"body":if large {"Bound demand. ".repeat(40_000)} else {"Bound demand. ".into()}})}));
        let p=plan.base.id;
        g.push(&tx,plan)?;
        for (nick,binding) in models {
            let length=if nick=="member0" {context} else {2_000_000};
            tx.execute("INSERT INTO catalog VALUES (?, ?,65536,'{\"prompt\":\"0.0000000001\",\"completion\":\"0.0000000001\"}','[]',?)",[binding.model.to_string(), length.to_string(), "2026-12-04T00:00:00Z".to_string()])?;
        }
        tx.execute("UPDATE room_meta SET next_event_seq=3",[])?;
        tx.execute("UPDATE events SET commit_size=2",[])?;
        tx.commit()?;
        Ok((q,p))
    }).unwrap();
    let mut router = Router::new(store, roster.clone(), bindings, budget).unwrap();
    router.engine_config = Some(config);
    (
        router,
        SavedFollowup {
            prd_staged: false,
            prd_free_roster: false,
            mode: FollowupMode::Prd,
            question,
            plan: Some(plan),
            final_entries: vec![],
            findings: vec![],
            participants: roster,
            leader: None,
            summary: false,
        },
        root,
    )
}

/// The recovery producer's frozen checked quote, rather than an earlier preview.
pub fn recovery_quote(error: &ErrorPayload) -> DebateEstimate {
    let details = &error.recovery.as_ref().expect("checked recovery").details;
    if details["prd"] == true {
        serde_json::from_value(details["quotedFailure"]["originalQuote"].clone()).unwrap()
    } else {
        DebateEstimate {
            estimated_usd: details["likelyUsd"].as_f64().unwrap(),
            reserved_usd: details["reservedUsd"].as_f64().unwrap(),
            remaining_usd: details["remainingUsd"].as_f64().unwrap(),
            model_calls: 0,
        }
    }
}

/// Money tokens from human text, without using the production formatter as an oracle.
pub fn money_tokens(text: &str) -> Vec<&str> {
    text.match_indices('$')
        .filter_map(|(index, _)| {
            let number = &text[index + 1..];
            let length = number
                .bytes()
                .take_while(|b| b.is_ascii_digit() || *b == b'.')
                .count();
            (length > 0).then(|| text[index..index + 1 + length].trim_end_matches('.'))
        })
        .collect()
}

/// Check the product's conservative human quote independently of its formatter.
#[allow(dead_code)] // This shared fixture is also compiled by the TUI-only renderer test.
pub fn assert_up_price(token: &str, frozen: f64) {
    let shown: f64 = token.strip_prefix('$').unwrap().parse().unwrap();
    assert!(frozen.is_finite() && frozen > 0.0, "{frozen}");
    let tolerance = 8.0 * f64::EPSILON * frozen.abs().max(shown.abs());
    assert!(
        shown + tolerance >= frozen,
        "{token} understates frozen quote {frozen}"
    );
    let fraction = token.split_once('.').expect("decimal dollar price").1;
    if shown >= 0.01 {
        assert_eq!(fraction.len(), 2, "normal prices use cents: {token}");
        assert!(
            shown - frozen < 0.01 + tolerance,
            "excessive ceiling: {token} versus {frozen}"
        );
        if frozen < 0.01 {
            assert_eq!(token, "$0.01");
            assert!(
                frozen >= 0.0099,
                "sub-cent quote cannot be rounded wholesale to a cent: {token} versus {frozen}"
            );
        }
    } else {
        assert!(shown > 0.0, "positive quote disappeared: {token}");
        let significant = fraction.trim_start_matches('0');
        assert!(
            significant.len() == 2 || (fraction.len() == 6 && significant.len() == 1),
            "two significant digits, bounded by exact microdollars: {token}"
        );
        let quantum = 10_f64.powi(-(fraction.len() as i32));
        assert!(
            shown - frozen < quantum + tolerance,
            "excessive fine ceiling: {token} versus {frozen}"
        );
    }
}

/// A raised whole-cent authorization is checked with integer arithmetic only.
#[allow(dead_code)] // The TUI harness checks option identities rather than repricing them.
pub fn assert_raised_limit(label: &str, micros: i64) {
    assert!(micros > 0);
    let cents = (micros + 9_999) / 10_000;
    let expected = format!("${}.{:02}", cents / 100, cents % 100);
    assert!(
        money_tokens(label).contains(&expected.as_str()),
        "{label} must disclose the complete cent price {expected}"
    );
}

/// Read the fixture's real current ledger and effective limit, including overrides.
#[allow(dead_code)] // The core-only price harness does not construct an App projection.
pub fn ledger(router: &Router, configured_max: i64) -> (squad_store::accounting::DailySpend, i64) {
    router
        .store
        .call(move |db| {
            let day: String = db.query_row("SELECT date('now','localtime')", [], |r| r.get(0))?;
            Ok((
                squad_store::accounting::daily(db, &day)?,
                squad_store::accounting::effective_daily_max(db, &day, configured_max)?,
            ))
        })
        .unwrap()
}

pub fn assert_no_provider_calls(router: &Router) {
    let attempts: i64 = router
        .store
        .call(|db| Ok(db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get(0))?))
        .unwrap();
    assert_eq!(
        attempts, 0,
        "offline quotes and refused admission must not start a provider call"
    );
}
