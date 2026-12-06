//! Contest plan reservations are sized from what each step can receive, not from
//! the model's context window. Uses the default six-member roster and realistic
//! catalog prices; no provider call is made by any preflight.
#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;
use fake_openrouter::*;
use squad_agents::openrouter::OpenRouterClient;
use squad_core::room::RoomHandle;
use squad_protocol::*;
use std::{collections::BTreeMap, time::Duration};
use wiremock::{
    Mock, Request as HttpRequest, Respond, ResponseTemplate,
    matchers::{method, path},
};

const ROSTER: [(&str, &str, u64, &str, &str); 6] = [
    (
        "claude",
        "anthropic/claude-opus-5-5",
        1_000_000,
        "0.000015",
        "0.000075",
    ),
    (
        "fable",
        "anthropic/claude-fable-5-2",
        1_000_000,
        "0.000015",
        "0.000075",
    ),
    (
        "openai",
        "openai/gpt-sol-6-1",
        400_000,
        "0.00001",
        "0.00004",
    ),
    (
        "gemini",
        "google/gemini-4-neon",
        1_000_000,
        "0.000002",
        "0.000012",
    ),
    ("grok", "x-ai/grok-5", 256_000, "0.000003", "0.000015"),
    ("muse", "meta/muse-wonder", 262_144, "0.00000125", "0.00001"),
];
#[derive(Debug, Clone, Copy)]
struct Quote {
    estimated: f64,
    reserved: f64,
    worst_case: f64,
    largest_attempt: f64,
    calls: u32,
}
struct Fixture {
    _dir: tempfile::TempDir,
    config: SquadConfig,
    fake: FakeOpenRouter,
}
impl Fixture {
    async fn new(daily_max: f64) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let options = config::LoadOptions {
            env_file: None,
            data_dir: Some(dir.path().join("data")),
            working_dir: dir.path().into(),
            config_dir: None,
            default_data_dir: dir.path().join("data"),
        };
        let mut config = SquadConfig::load_with_env(
            &options,
            &BTreeMap::from([("OPENROUTER_API_KEY".into(), "fake-key".into())]),
        )
        .unwrap();
        config.agents = ROSTER
            .iter()
            .map(|(n, slug, ..)| config::AgentConfig {
                nick: n.parse().unwrap(),
                model: (*slug).into(),
                persona: String::new(),
                reasoning_effort: None,
            })
            .collect();
        config.judge.model = ROSTER[0].1.into();
        config.budget.daily_max_usd = daily_max;
        // Always stop at confirmation: the preflight is all these tests read.
        config.budget.debate_confirm_usd = 0.0;
        let fake = FakeOpenRouter::start().await;
        let models = ROSTER
            .iter()
            .map(|(_, id, ctx, p, c)| serde_json::json!({"id":id,"context_length":ctx,"top_provider":{"max_completion_tokens":65536},"supported_parameters":["reasoning"],"pricing":{"prompt":p,"completion":c}}))
            .collect::<Vec<_>>();
        fake.catalog(serde_json::json!({"data":models})).await;
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .respond_with(streaming("ordinary response", "stop"))
            .mount(&fake.server)
            .await;
        Self {
            _dir: dir,
            config,
            fake,
        }
    }
    async fn open(&self) -> RoomHandle {
        RoomHandle::open_with_client(
            self.config.clone(),
            "main",
            OpenMode::Interactive,
            OpenRouterClient::new(&self.fake.base_url(), "fake-key").unwrap(),
        )
        .await
        .unwrap()
    }
    fn db(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.config.data_dir.join("squad.db")).unwrap()
    }
    async fn request(&self, room: &RoomHandle, text: &str) -> Request {
        let state = room.state().await;
        let mut ctx = parser::ParseContext {
            roster: self.config.agents.iter().map(|a| a.nick.clone()).collect(),
            active_contest: state.active_contest.clone(),
            ..Default::default()
        };
        for e in room.page_events(None, 500).await.unwrap() {
            let (message_id, body, reply) = match &e.content {
                EnvelopePayload::UserMessage(m) => (Some(m.input.message_id), m.body.clone(), None),
                EnvelopePayload::MessageFinal(m) => (
                    Some(m.completed.generation.message_id),
                    m.content.clone(),
                    Some(m.in_reply_to_message_id),
                ),
                _ => (None, String::new(), None),
            };
            ctx.records.push(parser::RecordSummary {
                event_id: e.base.id,
                seq: e.commit.seq,
                message_id,
                author: e.base.sender,
                recipients: e.base.recipients,
                kind: Text::new(if reply.is_some() {
                    "message.final"
                } else {
                    "user.message"
                })
                .unwrap(),
                content: body,
                in_reply_to_message_id: reply,
                eligible: true,
                superseded: false,
                cell_ids: vec![],
                contest_id: None,
                case_id: None,
                plan_event_id: None,
                grid_event_id: None,
                state_version: None,
            });
        }
        let meta = parser::SubmissionMeta::default();
        Request::from_parsed(
            EventId::new(),
            parse(text, &meta, &ctx).unwrap_or_else(|e| panic!("{text}: {e:?}")),
            &meta,
            false,
        )
        .unwrap()
    }
    async fn ordinary(&self, room: &RoomHandle, text: &str, replies: i64) {
        let r = room.submit(self.request(room, text).await).await;
        assert!(matches!(r, RequestResult::Accepted { .. }), "{r:?}");
        squad_test_support::timeout(
            Duration::from_secs(15),
            "contest_reservations.rs::ordinary",
            async {
                while self
                    .db()
                    .query_row(
                        "SELECT COUNT(*) FROM events WHERE kind='message.final'",
                        [],
                        |r| r.get::<_, i64>(0),
                    )
                    .unwrap()
                    < replies
                {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
            },
        )
        .await
        .unwrap_or_else(|timeout| {
            let durable: String = self.db().query_row(
                "SELECT json_object(
                    'finals',(SELECT count(*) FROM events WHERE kind='message.final'),
                    'work',(SELECT json_group_array(json_array(status,json_extract(error_json,'$.code'),json_extract(error_json,'$.text'))) FROM work WHERE contest_id IS NULL),
                    'wireSends',(SELECT count(*) FROM admission_starts WHERE sent_at IS NOT NULL),
                    'reviews',(SELECT count(*) FROM admission_approvals WHERE accepted=0))",
                [], |row| row.get(0),
            ).unwrap();
            panic!("ordinary replies: {timeout}; {durable}");
        });
    }
    /// Submit `command` after `seed` ordinary exchanges and read the frozen preflight.
    async fn quote(
        &self,
        seed: &[(&str, i64)],
        command: &str,
    ) -> Result<Quote, (ErrorCode, String)> {
        let room = self.open().await;
        for (text, replies) in seed {
            self.ordinary(&room, text, *replies).await;
        }
        let r = room.submit(self.request(&room, command).await).await;
        let preflight = match r {
            RequestResult::PendingConfirmation { preflight, .. } => {
                serde_json::to_value(preflight).unwrap()
            }
            RequestResult::Rejected { error, .. } => {
                room.shutdown().await.unwrap();
                return Err((error.code, error.text.to_string()));
            }
            RequestResult::Accepted { .. } => squad_test_support::timeout(Duration::from_secs(15), "contest_reservations.rs::quote", async {
                loop {
                    let raw: Option<String> = self
                        .db()
                        .query_row(
                            "SELECT payload FROM events WHERE kind IN ('debate.preflight','contest.preflight') ORDER BY seq DESC LIMIT 1",
                            [],
                            |r| r.get(0),
                        )
                        .ok();
                    if let Some(raw) = raw {
                        break serde_json::from_str::<serde_json::Value>(&raw).unwrap();
                    }
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
            })
            .await
            .expect("preflight event"),
            other => panic!("{command}: {other:?}"),
        };
        let estimate = find_estimate(&preflight).unwrap_or_else(|| panic!("{preflight}"));
        let quote = Quote {
            estimated: estimate["estimatedUsd"].as_f64().unwrap(),
            reserved: estimate["reservedUsd"].as_f64().unwrap(),
            worst_case: find_setting(&preflight, "worstCaseUsd")
                .and_then(serde_json::Value::as_f64)
                .unwrap_or_else(|| estimate["reservedUsd"].as_f64().unwrap()),
            largest_attempt: find_setting(&preflight, "attemptShares")
                .and_then(serde_json::Value::as_object)
                .into_iter()
                .flat_map(|shares| shares.values())
                .filter_map(serde_json::Value::as_i64)
                .max()
                .unwrap_or(0) as f64
                / 1e6,
            calls: estimate["modelCalls"].as_u64().unwrap() as u32,
        };
        room.shutdown().await.unwrap();
        Ok(quote)
    }
}
fn find_estimate(value: &serde_json::Value) -> Option<&serde_json::Value> {
    match value {
        serde_json::Value::Object(map) => map
            .get("estimate")
            .or_else(|| map.values().find_map(find_estimate)),
        _ => None,
    }
}
fn find_setting<'a>(value: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
    match value {
        serde_json::Value::Object(map) => map
            .get("settings")
            .and_then(|s| s.get(key))
            .or_else(|| map.values().find_map(|v| find_setting(v, key))),
        _ => None,
    }
}
/// The small contests of the default roster: its three cheapest members (an
/// Opus-class judge, as configured by default, runs every structured step).
/// Mode, seed exchanges (text, replies expected), command.
type Scenario = (&'static str, &'static [(&'static str, i64)], &'static str);
const MODES: [Scenario; 7] = [
    (
        "debate",
        &[("@gemini @grok Which approach?", 2)],
        "@gemini @grok $debate Which approach?",
    ),
    (
        "tournament",
        &[],
        "@gemini @grok @muse $tournament Design a bridge",
    ),
    (
        "grill",
        &[("@gemini Draft a rollout plan", 1)],
        "@gemini @grok @muse $grill",
    ),
    (
        "census",
        &[],
        "@gemini @grok @muse $census Build a database service.",
    ),
    (
        "crosscheck",
        &[],
        "@gemini @grok @muse $crosscheck Maintain service.\n--\nKeep service available.",
    ),
    (
        "survey",
        &[],
        "@gemini @grok @muse $survey Which checks improve reliability?",
    ),
    (
        "probe",
        &[],
        "@gemini @grok @muse @openai $probe Requests stall after deploy; inspect logs and metrics.",
    ),
];
/// (mode, expected full-plan upper bound USD, tolerance). Probe is checked separately for
/// every possible role split rather than against a sampled random range.
const EXPECTED: [(&str, f64, f64); 6] = [
    ("debate", 7.785260, 0.01),
    // Includes 8,192-token entries and full answers carried into later rounds.
    ("tournament", 26.035432, 0.01),
    ("grill", 4.204720, 0.01),
    ("census", 20.302284, 0.01),
    ("crosscheck", 13.800432, 0.01),
    ("survey", 16.186566, 0.01),
];
#[tokio::test]
async fn default_roster_contests_reserve_from_step_bounds_not_context_windows() {
    for ((mode, seed, command), (name, expected, tolerance)) in MODES
        .into_iter()
        .filter(|(mode, ..)| *mode != "probe")
        .zip(EXPECTED)
    {
        assert_eq!(mode, name);
        let f = Fixture::new(1000.).await;
        let q = f
            .quote(seed, command)
            .await
            .unwrap_or_else(|e| panic!("{mode}: {e:?}"));
        assert!(
            (q.worst_case - expected).abs() <= expected * tolerance,
            "{mode}: worst case {} vs {expected}",
            q.worst_case
        );
        assert!(
            q.estimated > 0. && q.estimated < q.reserved,
            "{mode}: {q:?}"
        );
        if mode == "tournament" {
            let buffered = (q.estimated * 1.5 * 1e6).ceil() / 1e6;
            let initial = buffered.max(q.largest_attempt).min(q.worst_case);
            assert!((q.reserved - initial).abs() < 1e-6, "{q:?}");
            assert!(
                q.reserved < q.worst_case,
                "rolling pool must differ from all-retry bound: {q:?}"
            );
        } else {
            assert_eq!(
                q.reserved, q.worst_case,
                "unchanged full-plan policy: {mode}"
            );
        }
    }
}
#[tokio::test]
async fn probe_reservations_cover_every_role_split() {
    let (_, seed, command) = MODES.iter().find(|(mode, ..)| *mode == "probe").unwrap();
    let f = Fixture::new(1000.).await;
    let quote = f.quote(seed, command).await.unwrap();
    let db = f.db();
    let raw: String = db
        .query_row(
            "SELECT plan_json FROM contests WHERE kind='probe'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let mut plan: ProbePreflight = serde_json::from_str(&raw).unwrap();
    let bindings: BTreeMap<String, ExecutorBinding> =
        serde_json::from_value(plan.base.settings["bindings"].clone()).unwrap();
    let pack = squad_core::prompts::PromptPack::from_override_dir(None).unwrap();
    let limits = &f.config.prompts.limits;
    let members = plan.setup.participants.clone();
    assert_eq!(members.len(), 4);
    assert_eq!(quote.calls, 7);
    assert!(quote.estimated > 0. && quote.estimated < quote.reserved);
    let admitted_explainers = plan.setup.explainers.clone();
    let mut checked_admitted_split = false;
    // All six partitions of the four differently priced participants. Each
    // snapshot is role-specific, so random admission cannot change the limit.
    for (names, expected) in [
        (["gemini", "grok"], 9.075054),
        (["gemini", "muse"], 8.690582),
        (["gemini", "openai"], 10.801538),
        (["grok", "muse"], 9.075054),
        (["grok", "openai"], 10.649654),
        (["muse", "openai"], 10.801538),
    ] {
        plan.setup.explainers = names.iter().map(|n| n.parse().unwrap()).collect();
        plan.setup.checkers = members
            .iter()
            .filter(|n| !plan.setup.explainers.contains(n))
            .cloned()
            .collect();
        plan.setup.validate().unwrap();
        let steps = squad_core::router::probe::steps(
            &pack,
            &plan.setup,
            (limits.room_words, limits.plan_words),
        )
        .unwrap();
        let priced = squad_core::router::bounds::price(&db, &bindings, &steps).unwrap();
        assert!(
            (priced.reserved_usd() - expected).abs() <= expected * 0.01,
            "explainers {names:?}: reserved {} vs {expected}",
            priced.reserved_usd(),
        );
        assert_eq!(priced.calls, quote.calls);
        assert!(priced.estimated_usd > 0. && priced.estimated_usd < priced.reserved_usd());
        if names
            .iter()
            .all(|name| admitted_explainers.iter().any(|n| n.as_str() == *name))
        {
            assert!(
                (quote.reserved - expected).abs() <= expected * 0.01,
                "admitted explainers {names:?}: reserved {} vs {expected}",
                quote.reserved,
            );
            checked_admitted_split = true;
        }
    }
    assert!(checked_admitted_split);
}
#[tokio::test]
async fn default_daily_cap_admits_fitting_contests_and_refuses_complete_census_bound() {
    // Census now includes the separately emitted schema allowance and exceeds
    // $20. Other initial plans fit; the tournament's all-retry upper bound is
    // still larger than $20, but every actual attempt must pass the hard gate.
    for (mode, seed, command) in MODES {
        let f = Fixture::new(20.).await;
        if mode == "census" {
            let room = f.open().await;
            let result = room.submit(f.request(&room, command).await).await;
            let RequestResult::Rejected { error, .. } = result else {
                panic!("complete Census bound must stop before starting: {result:?}")
            };
            assert_eq!(error.code, ErrorCode::DAILY_MAX_REACHED);
            assert!(error.text.as_str().contains("$20.31"), "{error:?}");
            assert!(error.text.as_str().contains("$20.00"), "{error:?}");
            assert!(
                error.text.as_str().contains("choose cheaper models"),
                "{error:?}"
            );
            let recovery = error
                .recovery
                .expect("daily refusal supplies concrete continuation choices");
            assert!(recovery.options.iter().any(|o| o.selected));
            assert!(
                recovery
                    .options
                    .iter()
                    .all(|o| !o.key.is_empty() && !o.label.is_empty())
            );
            assert!(
                recovery
                    .options
                    .iter()
                    .any(|o| matches!(o.action, RecoveryAction::Cancel))
            );
            assert_eq!(
                f.db()
                    .query_row("SELECT count(*) FROM contests WHERE active=1", [], |r| r
                        .get::<_, i64>(0))
                    .unwrap(),
                0
            );
            assert!(
                f.fake.captured_bodies().await.is_empty(),
                "over-cap Census sends no request"
            );
            room.shutdown().await.unwrap();
            continue;
        }
        let result = f.quote(seed, command).await;
        let q = result.unwrap_or_else(|e| panic!("{mode}: {e:?}"));
        assert!(q.reserved < 20., "{mode}: {q:?}");
        if mode == "tournament" {
            assert!(
                q.worst_case > 20.,
                "full retry bound must remain visible: {q:?}"
            );
            let lower = Fixture::new(q.reserved - 0.000001).await;
            assert_eq!(
                lower.quote(seed, command).await.unwrap_err().0,
                ErrorCode::DAILY_MAX_REACHED
            );
            assert!(
                lower.fake.captured_bodies().await.is_empty(),
                "refused before provider start"
            );
        }
    }
}
#[tokio::test]
async fn grill_no_longer_refused_for_context_with_the_full_roster() {
    // Before: a six-member grill was rejected with CONTEXT_TOO_LARGE on the
    // 256k-context members because every floor was assumed to hold 32 KiB per turn.
    let f = Fixture::new(1000.).await;
    let q = f
        .quote(
            &[("@claude Draft a rollout plan", 1)],
            "@claude $grill Focus on cost",
        )
        .await
        .expect("six-member grill preflight");
    assert!(q.estimated < q.reserved && q.calls == 22, "{q:?}");
}

#[derive(Clone)]
struct CensusAnswers;
impl Respond for CensusAnswers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        let text = body["messages"][1]["content"].as_str().unwrap();
        // Anthropic models go out prompt-only, so identify census calls by their prompt.
        if kind_of(text) == "other" {
            return streaming("ordinary response", "stop");
        }
        let material = mode_data(text);
        let output = if text.contains("Hunt independently") {
            serde_json::json!({"gaps":[{"localId":"one","omission":"No backup process","consequence":"Data may be lost"}]})
        } else if text.contains("Merge the independent findings") {
            serde_json::json!({"ledger":[{"id":"gap","omission":"No backup process","consequence":"Data may be lost","lenses":["failure modes"],"sourceFindIds":material["sourceIds"]}]})
        } else if text.contains("Independently rate") {
            serde_json::json!({"ratings":material["ledger"].as_array().unwrap().iter().map(|g|serde_json::json!({"gapId":g["id"],"rating":"real","reason":"Evidence","citation":serde_json::Value::Null})).collect::<Vec<_>>(),"additions":[]})
        } else if text.contains("Finalize the ledger") {
            let outcomes = material["outcomes"].as_array().unwrap();
            serde_json::json!({"confirmed":outcomes.iter().map(|g|serde_json::json!({"gapId":g["gap"]["id"],"priority":"Prevent permanent loss"})).collect::<Vec<_>>(),"covered":[],"trivial":[],"additions":[]})
        } else {
            return streaming("ordinary response", "stop");
        };
        streaming(&output.to_string(), "stop")
    }
}
fn mode_data(text: &str) -> serde_json::Value {
    for (i, c) in text.char_indices() {
        if c == '{' {
            let mut stream =
                serde_json::Deserializer::from_str(&text[i..]).into_iter::<serde_json::Value>();
            if let Some(Ok(v)) = stream.next()
                && v.get("plan").is_some()
            {
                return v;
            }
        }
    }
    panic!("No mode data in prompt: {text}")
}
fn kind_of(text: &str) -> &'static str {
    if text.contains("Hunt independently") {
        "census.hunt"
    } else if text.contains("Merge the independent findings") {
        "census.merge"
    } else if text.contains("Independently rate") {
        "census.rate"
    } else if text.contains("Finalize the ledger") {
        "census.final"
    } else {
        "other"
    }
}
impl Fixture {
    async fn census_run(&self) -> RoomHandle {
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .respond_with(CensusAnswers)
            .with_priority(1)
            .mount(&self.fake.server)
            .await;
        self.open().await
    }
    fn plan(&self) -> serde_json::Value {
        let raw: String = self
            .db()
            .query_row(
                "SELECT plan_json FROM contests ORDER BY rowid DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        serde_json::from_str(&raw).unwrap()
    }
    async fn wait_for(&self, check: impl Fn() -> bool) {
        squad_test_support::timeout(
            Duration::from_secs(20),
            "contest_reservations.rs::wait_for",
            async {
                while !check() {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
            },
        )
        .await
        .expect("condition");
    }
    fn reports(&self) -> i64 {
        self.db()
            .query_row(
                "SELECT COUNT(*) FROM events WHERE kind='census.report'",
                [],
                |r| r.get(0),
            )
            .unwrap()
    }
}
fn estimate_bytes(body: &serde_json::Value) -> u64 {
    body["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| {
            m["content"].as_str().unwrap().len() as u64
                + m["name"].as_str().map_or(0, |n| n.len() as u64)
                + 16
        })
        .sum()
}
#[tokio::test]
async fn no_started_request_exceeds_its_frozen_bound_or_attempt_share() {
    let mut f = Fixture::new(200.).await;
    f.config.budget.debate_confirm_usd = 100.;
    let room = f.census_run().await;
    let r = room
        .submit(
            f.request(
                &room,
                "@gemini @grok @muse $census Build a database service.",
            )
            .await,
        )
        .await;
    assert!(matches!(r, RequestResult::Accepted { .. }), "{r:?}");
    f.wait_for(|| f.reports() == 1).await;
    let plan = f.plan();
    let (shares, bounds) = (
        &plan["settings"]["attemptShares"],
        &plan["settings"]["stepInputBounds"],
    );
    let prices: BTreeMap<_, _> = ROSTER
        .iter()
        .map(|(_, slug, _, p, c)| {
            (
                *slug,
                (p.parse::<f64>().unwrap(), c.parse::<f64>().unwrap()),
            )
        })
        .collect();
    let mut seen = BTreeMap::<&str, u32>::new();
    for body in f.fake.captured_bodies().await {
        let kind = kind_of(body["messages"][1]["content"].as_str().unwrap());
        if kind == "other" {
            continue;
        }
        let input = estimate_bytes(&body);
        let (prompt, completion) = prices[body["model"].as_str().unwrap()];
        let worst =
            input as f64 * prompt + body["max_tokens"].as_u64().unwrap() as f64 * completion;
        let share = shares[kind].as_i64().unwrap();
        assert!(
            input <= bounds[kind].as_u64().unwrap(),
            "{kind}: {input} > bound {}",
            bounds[kind]
        );
        assert!(
            worst * 1e6 <= share as f64,
            "{kind}: request worst ${worst} > share {share}"
        );
        *seen.entry(kind).or_default() += 1;
    }
    assert_eq!(
        seen,
        BTreeMap::from([
            ("census.final", 1),
            ("census.hunt", 3),
            ("census.merge", 1),
            ("census.rate", 3)
        ])
    );
    // The plan holds exactly the permitted attempts at their frozen shares.
    let attempts = [
        ("census.hunt", 3 * 2 * 2),
        ("census.rate", 3 * 2 * 2),
        ("census.merge", 2 * 3),
        ("census.final", 2 * 3),
    ];
    let total: i64 = attempts
        .iter()
        .map(|(k, n)| shares[*k].as_i64().unwrap() * n)
        .sum();
    assert_eq!(
        (plan["estimate"]["reservedUsd"].as_f64().unwrap() * 1e6).round() as i64,
        total
    );
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn growing_the_plan_between_passes_requires_a_revised_preflight() {
    let mut f = Fixture::new(200.).await;
    f.config.budget.debate_confirm_usd = 100.;
    let room = f.census_run().await;
    room.submit(
        f.request(
            &room,
            "@gemini @grok @muse $census Build a database service.",
        )
        .await,
    )
    .await;
    f.wait_for(|| f.reports() == 1).await;
    let before = f.plan();
    let (contest, version): (String, u64) = f
        .db()
        .query_row(
            "SELECT contest_id,state_version FROM contests WHERE active=1",
            [],
            |r| Ok((r.get(0)?, r.get::<_, i64>(1)? as u64)),
        )
        .unwrap();
    // A shorter-or-equal replacement stays inside the frozen bounds: same plan id.
    let continue_with = |text: Option<String>, version: u64| Request::CensusContinue {
        request_id: EventId::new(),
        contest_id: contest.parse().unwrap(),
        expected_state_version: version,
        plan_event_id: None,
        replacement_text: text.map(|t| Text::new(t).unwrap()),
    };
    let grown = "Build a database service with backups, failover and audits. ".repeat(300);
    let r = room
        .submit(continue_with(Some(grown.clone()), version))
        .await;
    assert!(matches!(r, RequestResult::Accepted { .. }), "{r:?}");
    f.wait_for(|| f.reports() == 2).await;
    let after = f.plan();
    assert_ne!(before["planId"], after["planId"]);
    assert!(after["settings"]["planBytes"].as_u64().unwrap() as usize >= grown.len());
    assert!(
        after["settings"]["stepInputBounds"]["census.hunt"]
            .as_u64()
            .unwrap()
            > before["settings"]["stepInputBounds"]["census.hunt"]
                .as_u64()
                .unwrap()
                + grown.len() as u64
    );
    // One pass remains: its reservation covers the bigger plan at one pass's attempts.
    assert_eq!(after["settings"]["passes"], 1);
    assert_eq!(after["settings"]["reservedCalls"], 3 * 4 + 6);
    // Every request of the revised pass fits the revised frozen bounds.
    let bounds = &after["settings"]["stepInputBounds"];
    for body in f.fake.captured_bodies().await {
        let kind = kind_of(body["messages"][1]["content"].as_str().unwrap());
        if kind == "other" {
            continue;
        }
        assert!(
            estimate_bytes(&body) <= bounds[kind].as_u64().unwrap(),
            "{kind}"
        );
    }
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn five_live_style_flagships_admit_with_search_off_and_worst_text_tiers() {
    async fn quote(with_optional_prices: bool) -> Quote {
        let mut f = Fixture::new(50.0).await;
        f.config.agents.remove(1); // Five providers, with no second Anthropic seat.
        f.config.agents.last_mut().unwrap().model = "deepseek/deepseek-v3.2".into();
        let rows: Vec<_> = f.config.agents.iter().enumerate().map(|(i, a)| {
            let search = ["0.01", "0.01", "0.014", "0.005", "0.01"][i];
            // The oracle catalog spells out the effective worst text prices.
            // The other catalog reaches them via reasoning and a prompt tier.
            let pricing = if with_optional_prices {
                serde_json::json!({"prompt":"0.000001", "completion":"0.000002",
                    "internal_reasoning":"0.000004", "request":"0.001",
                    "web_search":search, "image":"0.02", "audio":"0.03",
                    "input_cache_read":"0.0000001", "overrides":[
                        {"min_prompt_tokens":1,"prompt":"0.000003","completion":"0.000003"}
                    ]})
            } else {
                serde_json::json!({"prompt":"0.000003","completion":"0.000004","request":"0.001"})
            };
            serde_json::json!({"id":a.model,"context_length":1_000_000,
                "top_provider":{"max_completion_tokens":65536},
                "supported_parameters":["reasoning","web_search_options"], "pricing":pricing})
        }).collect();
        Mock::given(method("GET"))
            .and(path("/api/v1/models"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":rows})),
            )
            .with_priority(1)
            .mount(&f.fake.server)
            .await;
        let q = f
            .quote(
                &[],
                "@claude @openai @gemini @grok @muse $tournament Design a bridge",
            )
            .await
            .unwrap();
        assert!(
            f.fake.captured_bodies().await.is_empty(),
            "preflight must not call providers"
        );
        q
    }
    let oracle = quote(false).await;
    let actual = quote(true).await;
    assert_eq!(actual.reserved, oracle.reserved);
    assert_eq!(actual.worst_case, oracle.worst_case);
    assert_eq!(actual.largest_attempt, oracle.largest_attempt);
    assert_eq!(actual.calls, oracle.calls);
    assert!(
        actual.reserved > 0.0 && actual.reserved < 50.0,
        "{actual:?}"
    );
    assert!(actual.worst_case >= actual.reserved, "{actual:?}");
}

#[tokio::test]
async fn run08_prices_admit_blow_it_up_under_six_dollars_or_explain_remaining_budget() {
    let mut f = Fixture::new(6.0).await;
    let roster = [
        (
            "haiku",
            "anthropic/claude-haiku-5.5",
            "0.0000001",
            "0.0000005",
        ),
        ("sol", "openai/gpt-6.1-sol", "0.000002", "0.00001"),
        ("neon", "google/gemini-4-neon", "0.000003", "0.000015"),
        ("grok", "x-ai/grok-4.3", "0.00000125", "0.0000025"),
        (
            "flash",
            "deepseek/deepseek-v4.1-flash",
            "0.000000051",
            "0.000000567",
        ),
    ];
    f.config.agents = roster
        .iter()
        .map(|(n, id, _, _)| config::AgentConfig {
            nick: n.parse().unwrap(),
            model: (*id).into(),
            persona: String::new(),
            reasoning_effort: None,
        })
        .collect();
    f.config.judge.model = roster[0].1.into();
    let rows: Vec<_> = roster.iter().map(|(_,id,p,c)| serde_json::json!({"id":id,"context_length":1_000_000,"top_provider":{"max_completion_tokens":65536},"supported_parameters":["reasoning"],"pricing":{"prompt":p,"completion":c}})).collect();
    Mock::given(method("GET"))
        .and(path("/api/v1/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":rows})))
        .with_priority(1)
        .mount(&f.fake.server)
        .await;
    let room = f.open().await;
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    // The quoted remaining budget is a fixture input on both valid local days.
    let next = chrono::NaiveDate::parse_from_str(&day, "%Y-%m-%d")
        .unwrap()
        .succ_opt()
        .unwrap()
        .to_string();
    for seeded_day in [&day, &next] {
        f.db().execute("INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES (?,546855,0,0) ON CONFLICT(day) DO UPDATE SET spent_micros=546855", [seeded_day]).unwrap();
    }
    let command = format!(
        "@haiku @sol @neon @grok @flash $blow_it_up {}",
        "Bound every queue and authenticate each write. ".repeat(100)
    );
    let result = room.submit(f.request(&room, &command).await).await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(plan),
        ..
    } = result
    else {
        panic!("{result:?}");
    };
    assert!(plan.estimate.reserved_usd < 5.453145, "{:?}", plan.estimate);
    assert!(plan.estimate.reserved_usd >= plan.estimate.estimated_usd);
    eprintln!(
        "run08 roster: likely ${:.6}, reserved ${:.6}",
        plan.estimate.estimated_usd, plan.estimate.reserved_usd
    );
    assert!(
        f.fake.captured_bodies().await.is_empty(),
        "preflight is offline and starts no generation"
    );
    room.shutdown().await.unwrap();
    let db = f.db();
    let refusal = squad_store::accounting::admit(&db, &day, 5_453_146, 6_000_000)
        .unwrap_err()
        .to_string();
    assert!(
        refusal.contains(
            "This step may cost up to $5.46; $5.45 is left of this session limit of $6.00"
        ),
        "{refusal}"
    );
    assert!(
        refusal.contains("Applies to this session only; resets each local calendar day. New sessions have separate ledgers."),
        "{refusal}"
    );
    assert!(!refusal.contains("Daily max"));
}

#[tokio::test]
async fn run09_nancy_prices_offer_a_computed_version_within_six_dollars() {
    let mut f = Fixture::new(6.0).await;
    let roster = [
        (
            "haiku",
            "anthropic/claude-haiku-5.5",
            "0.0000001",
            "0.0000005",
        ),
        ("sol", "openai/gpt-6.1-sol", "0.000002", "0.00001"),
        ("neon", "google/gemini-4-neon", "0.000003", "0.000015"),
        ("grok", "x-ai/grok-4.3", "0.00000125", "0.0000025"),
        (
            "flash",
            "deepseek/deepseek-v4.1-flash",
            "0.000000051",
            "0.000000567",
        ),
    ];
    f.config.agents = roster
        .iter()
        .map(|(n, id, _, _)| config::AgentConfig {
            nick: n.parse().unwrap(),
            model: (*id).into(),
            persona: String::new(),
            reasoning_effort: None,
        })
        .collect();
    f.config.judge.model = roster[0].1.into();
    let rows: Vec<_> = roster.iter().map(|(_,id,p,c)| serde_json::json!({"id":id,"context_length":1_000_000,"top_provider":{"max_completion_tokens":65536},"supported_parameters":["reasoning"],"pricing":{"prompt":p,"completion":c}})).collect();
    Mock::given(method("GET"))
        .and(path("/api/v1/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":rows})))
        .with_priority(1)
        .mount(&f.fake.server)
        .await;

    let room = f.open().await;
    let invented = "Authenticate each write and bound every queue. ".repeat(626);
    f.ordinary(&room, &format!("@haiku {invented}"), 1).await;
    let db = f.db();
    let question: String = db
        .query_row(
            "SELECT id FROM events WHERE kind='user.message' ORDER BY seq DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let plan: String = db
        .query_row(
            "SELECT id FROM events WHERE kind='message.final' ORDER BY seq DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    // Retain the ordinary loopback answer as the saved plan, and mark its source
    // as an archived contest question, as recorded chain sources require.
    db.execute(
        "UPDATE events SET payload=json_set(payload,'$.contestId',?) WHERE id=?",
        rusqlite::params![ContestId::new().to_string(), question],
    )
    .unwrap();
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let next = chrono::NaiveDate::parse_from_str(&day, "%Y-%m-%d")
        .unwrap()
        .succ_opt()
        .unwrap()
        .to_string();
    for seeded_day in [&day, &next] {
        db.execute(
            "INSERT INTO spend_daily VALUES (?,1178257,0,0) ON CONFLICT(day) DO UPDATE SET spent_micros=1178257",
            [seeded_day],
        ).unwrap();
    }
    let source = SavedFollowup {
        prd_staged: false,
        prd_free_roster: false,
        mode: FollowupMode::NegativeNancy,
        question: question.parse().unwrap(),
        plan: Some(plan.parse().unwrap()),
        final_entries: vec![],
        findings: vec![],
        participants: roster.iter().map(|(n, ..)| n.parse().unwrap()).collect(),
        leader: Some("flash".parse().unwrap()),
        summary: false,
    };
    let quote = room
        .submit(Request::FollowupQuote {
            request_id: EventId::new(),
            source: source.clone(),
        })
        .await;
    let RequestResult::Internal(InternalResult::FollowupQuote {
        estimate,
        approval: Some(_),
    }) = quote
    else {
        panic!("{quote:?}")
    };
    eprintln!(
        "run09 Nancy invented 4382-word material: likely ${:.6}, maximum ${:.6}, remaining ${:.6}",
        estimate.estimated_usd, estimate.reserved_usd, estimate.remaining_usd
    );
    assert!(estimate.estimated_usd <= estimate.reserved_usd);
    if estimate.reserved_usd > estimate.remaining_usd {
        let result = room
            .submit(Request::FollowupStart {
                request_id: EventId::new(),
                source,
            })
            .await;
        let RequestResult::Rejected { error, .. } = result else {
            panic!("{result:?}")
        };
        let recovery = error.recovery.unwrap();
        let selected = recovery.options.iter().find(|o| o.selected).unwrap();
        assert_eq!(selected.action, RecoveryAction::Submit, "{selected:?}");
        let source: SavedFollowup =
            serde_json::from_str(selected.draft.as_deref().unwrap()).unwrap();
        assert!(source.participants.len() < roster.len());
        let quote = room
            .submit(Request::FollowupQuote {
                request_id: EventId::new(),
                source,
            })
            .await;
        let RequestResult::Internal(InternalResult::FollowupQuote {
            estimate,
            approval: Some(_),
        }) = quote
        else {
            panic!("{quote:?}")
        };
        eprintln!(
            "run09 fitting Nancy: likely ${:.6}, maximum ${:.6}",
            estimate.estimated_usd, estimate.reserved_usd
        );
        assert!(
            estimate.reserved_usd <= estimate.remaining_usd,
            "{estimate:?}"
        );
        assert!(
            recovery
                .options
                .iter()
                .any(|o| o.action == RecoveryAction::Cancel)
        );
    }
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn ordinary_reply_above_default_review_limit_never_prepares_a_wire_send() {
    let mut f = Fixture::new(1000.).await;
    f.config.ping.enabled = false;
    let room = f.open().await;
    f.db()
        .execute(
            "UPDATE catalog SET pricing_json=? WHERE slug=?",
            [r#"{"prompt":"0.005","completion":"0.005"}"#, ROSTER[0].1],
        )
        .unwrap();
    let result = room
        .submit(f.request(&room, "@claude Review this design").await)
        .await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Question(review),
        ..
    } = result
    else {
        panic!("expected the exact ordinary quote to require explicit review: {result:?}");
    };
    assert_eq!(review.reason, QuestionReviewReason::AboveThreshold);
    assert!(
        review.quote.upper_bound_micros
            > squad_core::admission::ceiling_from_usd(constants::DEFAULT_DEBATE_CONFIRM_USD)
                .unwrap()
    );
    assert!(review.work_ids.is_empty());
    assert!(!review.receipt_id.is_empty());
    let counts = f
        .db()
        .query_row(
            "SELECT (SELECT count(*) FROM work), (SELECT count(*) FROM attempts),
                (SELECT count(*) FROM admission_starts),
                (SELECT count(*) FROM events WHERE kind='message.final')",
            [],
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                ))
            },
        )
        .unwrap();
    assert_eq!(counts, (0, 0, 0, 0));
    assert!(f.fake.captured_bodies().await.is_empty());
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn initial_tournament_reviews_the_worst_case_even_when_the_forecast_fits() {
    let command = "@claude @openai @gemini $tournament Design a bridge";
    let forecast_fixture = Fixture::new(150.0).await;
    let quote = forecast_fixture.quote(&[], command).await.unwrap();
    let lower = quote.estimated.max(quote.largest_attempt);
    let threshold = (lower + quote.worst_case) / 2.0;
    assert!(
        lower < threshold && threshold < quote.worst_case,
        "{quote:?}"
    );

    let mut fixture = Fixture::new(150.0).await;
    fixture.config.budget.debate_confirm_usd = threshold;
    let room = fixture.open().await;
    let request = fixture.request(&room, command).await;
    let outcome = room.submit(request).await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(preflight),
        ..
    } = outcome
    else {
        panic!("worst-case Tournament quote requires review: {outcome:?}");
    };
    assert_eq!(preflight.kind, ContestKind::Tournament);
    assert!(preflight.estimate.estimated_usd < threshold);
    assert!(preflight.settings["worstCaseUsd"].as_f64().unwrap() > threshold);
    let (work, reserved): (i64, i64) = fixture.db().query_row(
        "SELECT (SELECT COUNT(*) FROM work), (SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily)",
        [], |row| Ok((row.get(0)?,row.get(1)?)),
    ).unwrap();
    assert_eq!((work, reserved), (0, 0));
    assert!(fixture.fake.captured_bodies().await.is_empty());
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_caller_flag_cannot_approve_a_rolling_tournament() {
    let command = "@claude @openai @gemini $tournament Design a bridge";
    let forecast_fixture = Fixture::new(150.0).await;
    let quote = forecast_fixture.quote(&[], command).await.unwrap();
    let lower = quote.estimated.max(quote.largest_attempt);
    let threshold = (lower + quote.worst_case) / 2.0;
    assert!(
        lower < threshold && threshold < quote.worst_case,
        "{quote:?}"
    );
    let mut fixture = Fixture::new(150.0).await;
    fixture.config.budget.debate_confirm_usd = threshold;
    let room = fixture.open().await;
    let mut request = fixture.request(&room, command).await;
    let Request::UserMessage { preconfirmed, .. } = &mut request else {
        panic!("expected the public Tournament request");
    };
    *preconfirmed = true;
    let outcome = room.submit(request).await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(preflight),
        ..
    } = outcome
    else {
        panic!("worst-case Tournament quote requires review: {outcome:?}");
    };
    assert_eq!(preflight.kind, ContestKind::Tournament);
    assert!(preflight.estimate.estimated_usd < threshold);
    assert!(preflight.settings["worstCaseUsd"].as_f64().unwrap() > threshold);
    let (work, reserved): (i64, i64) = fixture.db().query_row(
        "SELECT (SELECT COUNT(*) FROM work), (SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily)",
        [], |row| Ok((row.get(0)?,row.get(1)?)),
    ).unwrap();
    assert_eq!((work, reserved), (0, 0));
    assert!(fixture.fake.captured_bodies().await.is_empty());
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn twelve_paid_entrants_compare_default_and_single_judge_ceilings() {
    async fn fixture() -> Fixture {
        let mut fixture = Fixture::new(10_000.).await;
        let agent = fixture.config.agents[0].clone();
        fixture.config.agents = (0..12)
            .map(|i| config::AgentConfig {
                nick: format!("member{i}").parse().unwrap(),
                ..agent.clone()
            })
            .collect();
        fixture
    }
    let single = fixture()
        .await
        .quote(&[], "@all $tournament Design a bridge @judge")
        .await
        .unwrap();
    let f = fixture().await;
    let peers = f
        .quote(&[], "@all $tournament Design a bridge")
        .await
        .unwrap();
    println!(
        "12 paid entrants: single judge ${:.6}; participants judging ${:.6}",
        single.worst_case, peers.worst_case
    );
    assert_eq!(single.calls, 88);
    assert_eq!(peers.calls, 209);
    // Peers answer without a whole-round replay (two attempts, not four) and each
    // ballot seat is priced at its own share, so neither mode is dearer by rule.
    assert!(peers.worst_case > 0.0 && single.worst_case > 0.0);
    assert!(f.fake.captured_bodies().await.is_empty());
}

#[tokio::test]
async fn implicit_tournament_quotes_the_selected_roster() {
    let fixture = Fixture::new(1000.).await;
    let room = fixture.open().await;
    let command = "$tournament Design a bridge";
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(plan),
        ..
    } = room.submit(fixture.request(&room, command).await).await
    else {
        panic!("expected a tournament preview");
    };
    assert_eq!(
        plan.participants
            .iter()
            .map(MemberNick::as_str)
            .collect::<Vec<_>>(),
        ["claude", "fable", "openai", "gemini"]
    );
    assert_eq!(
        plan.settings["defaultField"],
        serde_json::json!({"selected":4,"available":6})
    );
    assert_eq!(plan.settings["votingCalls"], 12);
    assert_eq!(plan.estimate.model_calls, 21);
    assert!(fixture.fake.captured_bodies().await.is_empty());
}
