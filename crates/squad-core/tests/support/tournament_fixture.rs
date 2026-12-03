//! Shared real-router tournament fixture; no provider traffic leaves loopback.
use super::*;

pub(super) struct Fixture {
    pub(super) _dir: tempfile::TempDir,
    pub(super) config: SquadConfig,
    pub(super) fake: FakeOpenRouter,
}
impl Fixture {
    pub(super) async fn new() -> Self {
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
        config.agents = (0..6)
            .map(|i| config::AgentConfig {
                nick: nick(&format!("member{i}")),
                model: format!("fixture/member{i}"),
                persona: format!("PERSONA_{i}"),
                reasoning_effort: None,
            })
            .collect();
        config.judge.model = "fixture/judge".into();
        config.budget.daily_max_usd = 20.;
        config.budget.debate_confirm_usd = 10.;
        let fake = FakeOpenRouter::start().await;
        let models=config.agents.iter().map(|a|a.model.clone()).chain(std::iter::once(config.judge.model.clone())).map(|id|serde_json::json!({"id":id,"context_length":1000000,"top_provider":{"max_completion_tokens":65536},"supported_parameters":["reasoning"],"pricing":{"prompt":"0.000001","completion":"0.000002"}})).collect::<Vec<_>>();
        fake.catalog(serde_json::json!({"data":models})).await;
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .respond_with(Answers)
            .mount(&fake.server)
            .await;
        Self {
            _dir: dir,
            config,
            fake,
        }
    }
    pub(super) async fn open(&self, mode: OpenMode) -> RoomHandle {
        RoomHandle::open_with_client(
            self.config.clone(),
            "main",
            mode,
            OpenRouterClient::new(&self.fake.base_url(), "fake-key").unwrap(),
        )
        .await
        .unwrap()
    }
    pub(super) fn db(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.config.data_dir.join("squad.db")).unwrap()
    }
    pub(super) fn count(&self, kind: &str) -> i64 {
        self.db()
            .query_row("SELECT COUNT(*) FROM events WHERE kind=?", [kind], |r| {
                r.get(0)
            })
            .unwrap()
    }
    pub(super) fn assert_ledger(&self) {
        Self::assert_ledger_on(&self.db());
    }
    pub(super) fn assert_ledger_on(db: &rusqlite::Connection) {
        // One statement observes the same snapshot for all six totals. Reusing
        // this prepared read avoids schema/connection churn in parallel polling.
        let (spent, reserved, unknown, actual, held, pending): (i64, i64, i64, i64, i64, i64) = db
            .prepare_cached(
                "SELECT spent,reserved,unknown,actual,held,pending FROM
                 (SELECT COALESCE(SUM(spent_micros),0) spent,
                  COALESCE(SUM(reserved_micros),0) reserved,
                  COALESCE(SUM(unknown_calls),0) unknown FROM spend_daily) CROSS JOIN
                 (SELECT COALESCE(SUM(reported_cost_micros),0) actual,
                  COUNT(*) FILTER (WHERE unresolved=1) pending FROM attempts) CROSS JOIN
                 (SELECT COALESCE(SUM(amount_micros),0) held FROM reservations)",
            )
            .unwrap()
            .query_row([], |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                ))
            })
            .unwrap();
        assert_eq!((spent, reserved, unknown), (actual, held, pending));
        assert!(spent >= 0 && reserved >= 0);
    }
    pub(super) async fn wait(&self, check: impl Fn() -> bool) {
        let ledger = self.db();
        async {
            let budget = Duration::from_secs(15);
            let mut deadline = squad_test_support::Deadline::new(
                budget,
                "tournament_workflows.rs::wait committed progress",
            );
            // Lease renewals write SQLite without advancing the workflow.
            // Only a durable event may renew this inactivity guard.
            let mut version: i64 = ledger
                .query_row("SELECT COALESCE(MAX(seq),0) FROM events", [], |row| {
                    row.get(0)
                })
                .unwrap();
            while !check() {
                Self::assert_ledger_on(&ledger);
                let observed: i64 = ledger
                    .query_row("SELECT COALESCE(MAX(seq),0) FROM events", [], |row| {
                        row.get(0)
                    })
                    .unwrap();
                if observed != version {
                    version = observed;
                    deadline = squad_test_support::Deadline::new(
                        budget,
                        "tournament_workflows.rs::wait committed progress",
                    );
                } else if deadline.expired() {
                    return Err(deadline.error().clone());
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            Ok(())
        }
        .await
        .unwrap_or_else(|timeout| {
            let db = self.db();
            let mut q = db
                .prepare("SELECT kind,status,attempt,error_json FROM work")
                .unwrap();
            let rows = q
                .query_map([], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, Option<String>>(3)?,
                    ))
                })
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            panic!("{timeout}; last observed work: {rows:?}")
        });
    }
}
pub(super) fn nick(s: &str) -> MemberNick {
    s.parse().unwrap()
}
pub(super) fn request(config: &SquadConfig, text: &str) -> squad_protocol::Request {
    let ctx = parser::ParseContext {
        roster: config.agents.iter().map(|a| a.nick.clone()).collect(),
        ..Default::default()
    };
    let meta = parser::SubmissionMeta::default();
    squad_protocol::Request::from_parsed(
        EventId::new(),
        parse(text, &meta, &ctx).unwrap(),
        &meta,
        false,
    )
    .unwrap()
}

#[derive(Clone)]
pub(super) struct Answers;
impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        if body["messages"][0]["content"]
            .as_str()
            .unwrap()
            .contains("summoned judge")
        {
            let user = body["messages"][1]["content"].as_str().unwrap();
            let data = user
                .split("Tournament prompt and anonymized answers, supplied as evidence:\n")
                .nth(1)
                .unwrap()
                .trim_start();
            let mut de = serde_json::Deserializer::from_str(data);
            let data: serde_json::Value = serde::Deserialize::deserialize(&mut de).unwrap();
            structured_judge(
                serde_json::json!({"ranking":data["entries"].as_array().unwrap().iter().map(|e|serde_json::json!({"label":e["label"],"score":8,"critique":"Supported proposal"})).collect::<Vec<_>>()}),
            )
        } else {
            streaming(
                &format!(
                    "ANSWER_{}: I am MEMBER0 from fixture/member0. PERSONA_0",
                    (0..6)
                        .find(|i| body["messages"][0]["content"]
                            .as_str()
                            .unwrap()
                            .contains(&format!("PERSONA_{i}")))
                        .unwrap()
                ),
                "stop",
            )
        }
    }
}

impl Fixture {
    pub(super) fn terminal(&self, status: &str) -> bool {
        self.db().query_row("SELECT EXISTS(SELECT 1 FROM contests WHERE kind='tournament' AND json_extract(state_json,'$.state')=?)",[status],|r|r.get(0)).unwrap()
    }
}
