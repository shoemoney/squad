//! Run the saved-result chain against the same loopback provider as offline-room.sh.
use super::offline;
use squad_agents::openrouter::OpenRouterClient;
use squad_core::room::RoomHandle;
use squad_protocol::*;
use std::{collections::BTreeMap, time::Duration};

struct Fixture {
    _root: tempfile::TempDir,
    db: rusqlite::Connection,
    room: RoomHandle,
    _server: offline::OfflineServer,
    roster: Vec<MemberNick>,
}
impl Fixture {
    async fn open(scenario: &str) -> Self {
        let root = tempfile::tempdir().unwrap();
        let server = offline::OfflineServer::start_sized(scenario, 0, 0, 5)
            .await
            .unwrap();
        let options = config::LoadOptions {
            env_file: None,
            data_dir: Some(root.path().join("data")),
            working_dir: root.path().into(),
            config_dir: None,
            default_data_dir: root.path().join("data"),
        };
        let mut config = SquadConfig::load_with_env(
            &options,
            &BTreeMap::from([
                ("OPENROUTER_API_KEY".into(), "fixture-key".into()),
                ("SQUAD_ROUNDS".into(), "1".into()),
            ]),
        )
        .unwrap();
        config.agents = (0..5)
            .map(|i| config::AgentConfig {
                nick: format!("member{i}").parse().unwrap(),
                model: format!("fixture/member{i}"),
                persona: String::new(),
                reasoning_effort: None,
            })
            .collect();
        config.judge.model = "fixture/judge".into();
        config.budget.daily_max_usd = 200.;
        config.budget.debate_confirm_usd = 200.;
        let roster = config.agents.iter().map(|a| a.nick.clone()).collect();
        let room = RoomHandle::open_with_client(
            config.clone(),
            "main",
            OpenMode::Interactive,
            OpenRouterClient::new(&server.base_url, "fixture-key").unwrap(),
        )
        .await
        .unwrap();
        let db = rusqlite::Connection::open(config.data_dir.join("squad.db")).unwrap();
        Self {
            _root: root,
            db,
            room,
            _server: server,
            roster,
        }
    }
    async fn command(&self, text: &str) {
        let ctx = parser::ParseContext {
            roster: self.roster.clone(),
            vars: BTreeMap::from([(parser::VariableName::Rounds, 1)]),
            ..Default::default()
        };
        let meta = Default::default();
        let result = self
            .room
            .submit(
                Request::from_parsed_with_context(
                    EventId::new(),
                    parse(text, &meta, &ctx).unwrap(),
                    &meta,
                    &ctx,
                    true,
                )
                .unwrap(),
            )
            .await;
        assert!(
            matches!(result, RequestResult::Accepted { .. }),
            "{result:?}"
        );
    }
    async fn follow(
        &self,
        mode: FollowupMode,
        question: EventId,
        plan: EventId,
        findings: Vec<EventId>,
    ) {
        let result = self
            .room
            .submit(Request::FollowupStart {
                request_id: EventId::new(),
                source: SavedFollowup {
                    prd_staged: false,
                    prd_free_roster: false,
                    mode,
                    question,
                    plan: Some(plan),
                    findings,
                    final_entries: vec![],
                    participants: self.roster.clone(),
                    leader: Some(self.roster[0].clone()),
                    summary: false,
                },
            })
            .await;
        assert!(
            matches!(result, RequestResult::Accepted { .. }),
            "{result:?}"
        );
    }
    fn event(&self, kind: &str, artifact: Option<&str>) -> CommittedEnvelope {
        let seq=self.db.query_row("SELECT seq FROM events WHERE kind=? AND (?2 IS NULL OR json_extract(payload,'$.artifactKind')=?2) ORDER BY seq DESC LIMIT 1",rusqlite::params![kind,artifact],|r|r.get(0)).unwrap();
        squad_store::events::at(&self.db, seq).unwrap()
    }
    async fn until(&self, label: &str, check: impl Fn() -> bool) {
        squad_test_support::timeout(Duration::from_secs(60), label, async {
            while !check() {
                if let Some(ContestState::Selection(selection)) = self.room.state().await.active_contest
                    && selection.state == ContestSelectionStatus::AwaitingPick {
                    let result=self.room.submit(Request::ContestPick{request_id:EventId::new(),contest_id:selection.contest_id,nicks:selection.answers.iter().take(selection.required_picks as usize).map(|a|a.nick.clone()).collect()}).await;
                    assert!(matches!(result,RequestResult::Accepted{..}),"{result:?}");
                }
                let waiting:Option<(String,u64)>=self.db.query_row("SELECT contest_id,state_version FROM contests WHERE active=1 AND kind='census' AND json_extract(state_json,'$.status')='WAITING_FOR_PLAN'",[],|r|Ok((r.get(0)?,r.get::<_,i64>(1)? as u64))).ok();
                if let Some((contest,version))=waiting {
                    let result=self.room.submit(Request::CensusContinue{request_id:EventId::new(),contest_id:contest.parse().unwrap(),expected_state_version:version,plan_event_id:None,replacement_text:None}).await;
                    assert!(matches!(result,RequestResult::Accepted{..}),"{result:?}");
                }
                if let Some(pending) = squad_store::contest_steps::pending_human(&self.db).unwrap()
                {
                    let result = self
                        .room
                        .submit(Request::HumanAnswer {
                            request_id: EventId::new(),
                            contest_id: pending.contest_id,
                            expected_state_version: pending.state_version,
                            text: if self.db.query_row("SELECT EXISTS(SELECT 1 FROM contests WHERE kind='debug' AND active=1)",[],|r|r.get::<_,bool>(0)).unwrap() {Some("O1 resolver returned no address".into())} else {None},
                        })
                        .await;
                    assert!(
                        matches!(result, RequestResult::Accepted { .. }),
                        "{result:?}"
                    );
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .unwrap_or_else(|e| {
            let work = self
                .db
                .prepare("SELECT kind,status,attempt,error_json FROM work")
                .unwrap()
                .query_map([], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, u32>(2)?,
                        r.get::<_, Option<String>>(3)?,
                    ))
                })
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            panic!("{e}: {work:?}")
        });
    }
    async fn finished(&self, kind: &str, expected: &str) {
        self.until(kind, || {
            self.db
                .query_row(
                    "SELECT active=0 FROM contests WHERE kind=? ORDER BY rowid DESC LIMIT 1",
                    [kind],
                    |r| r.get::<_, bool>(0),
                )
                .unwrap_or(false)
        })
        .await;
        let state:String=self.db.query_row("SELECT COALESCE(json_extract(state_json,'$.state'),json_extract(state_json,'$.status')) FROM contests WHERE kind=? ORDER BY rowid DESC LIMIT 1",[kind],|r|r.get(0)).unwrap();
        assert_eq!(
            state,
            expected,
            "{kind}: {} / {:?}",
            self.db
                .query_row(
                    "SELECT state_json FROM contests WHERE kind=? ORDER BY rowid DESC LIMIT 1",
                    [kind],
                    |r| r.get::<_, String>(0)
                )
                .unwrap(),
            self.db
                .prepare("SELECT kind,status,error_json FROM work WHERE status='failed'")
                .unwrap()
                .query_map([], |r| Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?
                )))
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap()
        );
        let pending:i64=self.db.query_row("SELECT COUNT(*) FROM work WHERE contest_id=(SELECT contest_id FROM contests WHERE kind=? ORDER BY rowid DESC LIMIT 1) AND status IN ('queued','running')",[kind],|r|r.get(0)).unwrap();
        assert_eq!(pending, 0, "terminal {kind} retained pending work");
    }
}

/// Exercise the five durable guided-chain writers using accepted offline events.
pub async fn standalone_chain_documents() -> Vec<(String, String)> {
    async fn save(f: &Fixture, name: &str) -> (String, String) {
        let mut session = squad_tui::session::Session::default();
        session.restore(squad_tui::session::RoomPort::state(&f.room).await);
        let job =
            squad_tui::save::plan(&session, None, None, EventId::new(), f._root.path().into())
                .unwrap();
        let scope = squad_tui::actions::scope_for(job.kind.unwrap());
        let contest = job.meta.contest_id.as_ref().unwrap().parse().unwrap();
        let saved = squad_tui::save::save_artifact(&f.room, job).await.unwrap();
        let body = std::fs::read_to_string(saved.path).unwrap();
        let headless = f._root.path().join(format!("{name}-headless.md"));
        squad_cli::export::run(
            &f._root.path().join("data"),
            &squad_cli::args::Export {
                scope,
                id: Some(contest),
                output: Some(headless.clone()),
            },
            &mut Vec::new(),
        )
        .unwrap();
        assert_eq!(
            body,
            std::fs::read_to_string(headless).unwrap(),
            "{name}: terminal and headless chain documents differ"
        );
        (name.into(), body)
    }
    let f = Fixture::open("attack-degraded").await;
    f.command(
        "@all $tournament Build a service where all requests are accepted without authentication.",
    )
    .await;
    f.finished("tournament", "COMPLETE").await;
    let mut documents = vec![save(&f, "chain-tournament").await];
    let question = f.event("user.message", None).base.id;
    let EnvelopePayload::TournamentChampion(champion) =
        f.event("tournament.champion", None).content
    else {
        panic!("champion missing")
    };
    let plan = squad_store::events::page(&f.db, None, usize::MAX).unwrap().into_iter().rev().find(|event| matches!(&event.content, EnvelopePayload::TournamentEntry(entry) if entry.contest_id == champion.contest_id && entry.entrant == champion.champion)).expect("accepted champion entry").base.id;
    f.follow(FollowupMode::BlowItUp, question, plan, vec![])
        .await;
    f.finished("blow_it_up", "COMPLETE").await;
    documents.push(save(&f, "chain-attack").await);
    let attack = f.event("contest.artifact", Some("blow_it_up.report"));
    f.follow(FollowupMode::Patch, question, plan, vec![attack.base.id])
        .await;
    f.until("patched plan", || f.db.query_row("SELECT EXISTS(SELECT 1 FROM events WHERE kind='message.final' AND json_extract(payload,'$.content') LIKE 'PATCHED_CHAIN_PLAN:%')", [], |r| r.get::<_,bool>(0)).unwrap()).await;
    let patched = f.event("message.final", None);
    let EnvelopePayload::MessageFinal(message) = &patched.content else {
        panic!("patch reply missing")
    };
    let events = squad_store::events::page(&f.db, None, usize::MAX).unwrap();
    let meta = squad_core::export::result::reply_metadata(
        &events,
        message.completed.generation.trigger_event_id,
        "Patch",
    );
    let patch =
        squad_tui::plan_chain::patch_document_with_metadata(message.content.as_str(), None, &meta);
    let saved_patch = squad_tui::save::save_artifact(
        &f.room,
        squad_tui::save::SaveJob {
            request_id: EventId::new(),
            source: squad_tui::save::SaveSource::Text(patch),
            mode: "message".into(),
            kind: None,
            prompt: "Patched plan".into(),
            explicit: Some(f._root.path().join("chain-patch.md")),
            cwd: f._root.path().into(),
            meta,
        },
    )
    .await
    .unwrap();
    documents.push((
        "chain-patch".into(),
        std::fs::read_to_string(saved_patch.path).unwrap(),
    ));
    f.follow(
        FollowupMode::NegativeNancy,
        question,
        patched.base.id,
        vec![attack.base.id, patched.base.id],
    )
    .await;
    f.finished("negative_nancy", "COMPLETE").await;
    documents.push(save(&f, "chain-nancy").await);
    let EnvelopePayload::ContestArtifact(nancy_report) = f
        .event("contest.artifact", Some("negative_nancy.report"))
        .content
    else {
        panic!("Nancy report missing")
    };
    let native: squad_protocol::negative_nancy::NegativeNancyReport =
        serde_json::from_value(nancy_report.body.unwrap()).unwrap();
    documents.push((
        "headless-nancy".into(),
        std::fs::read_to_string(native.finished.saved_result_path.unwrap()).unwrap(),
    ));
    let nancy = f.event("negative_nancy.state", None);
    f.follow(
        FollowupMode::Prd,
        question,
        nancy.base.id,
        vec![
            attack.base.id,
            patched.base.id,
            f.event("contest.artifact", Some("negative_nancy.report"))
                .base
                .id,
        ],
    )
    .await;
    f.finished("bass_ackwards_prd", "COMPLETE").await;
    documents.push(save(&f, "chain-prd").await);
    let EnvelopePayload::ContestArtifact(prd) = f
        .event("contest.artifact", Some("bass_ackwards_prd.report"))
        .content
    else {
        panic!("PRD missing")
    };
    let body = prd.body.unwrap();
    documents.push((
        "headless-prd".into(),
        std::fs::read_to_string(body["path"].as_str().unwrap()).unwrap(),
    ));
    f.room.shutdown().await.unwrap();
    documents
}
