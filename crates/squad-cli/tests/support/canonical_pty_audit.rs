use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use wiremock::{
    Mock, Request as HttpRequest, Respond, ResponseTemplate,
    matchers::{method, path},
};

#[derive(Clone)]
struct Answers {
    calls: Arc<AtomicUsize>,
    hangups: Arc<AtomicUsize>,
    stops: Arc<AtomicUsize>,
}
impl Respond for Answers {
    fn respond(&self, request: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = request.body_json().unwrap();
        let model = body["model"].as_str().unwrap();
        if body["stream"] != true {
            return fake_openrouter::alias_probe(model);
        }
        let call = self.calls.fetch_add(1, Ordering::SeqCst);
        if model == MODEL {
            if body["max_tokens"].as_u64() == Some(1536) {
                return fake_openrouter::round_score(serde_json::json!({"scores":{
                    "a":{"score":8,"reason":"Strong evidence"},
                    "b":{"score":7,"reason":"Useful alternative"}
                }}));
            }
            let scores = ["a", "b"].map(|nick| {
                let criteria = ["fit", "feasibility", "originality", "survivedAttacks"].map(|id| {
                    serde_json::json!({"criterionId":id,"score":if nick=="a" {8} else {7},"reasoning":"Supported"})
                });
                serde_json::json!({"nick":nick,"criteria":criteria})
            });
            return fake_openrouter::structured_judge(serde_json::json!({
                "winner":"a","scores":scores,"reasoning":"AUDIT_VERDICT supported by the supplied turns.",
                "whatToStealFromLoser":["Keep the alternative"],"tallyOverrideReason":null}));
        }
        let last = body["messages"]
            .as_array()
            .unwrap()
            .iter()
            .rev()
            .find(|message| message["role"] == "user")
            .unwrap()["content"]
            .as_str()
            .unwrap();
        let hangup = last.contains("AUDIT_HANGUP");
        if last.contains("AUDIT_STOP") {
            self.stops.fetch_add(1, Ordering::SeqCst);
        }
        if hangup {
            self.hangups.fetch_add(1, Ordering::SeqCst);
        }
        let delayed = hangup || last.contains("AUDIT_STOP");
        let text = format!("AUDIT_ANSWER_{call} independent proposal");
        let stream = fake_openrouter::stream_body(&text, "stop").replace(
            &format!("\"model\":\"{MODEL}\""),
            &format!("\"model\":\"{model}\""),
        );
        let response = fake_openrouter::raw_sse(stream);
        if delayed {
            response.set_delay(Duration::from_secs(120))
        } else {
            response
        }
    }
}
fn scalar(root: &Path, sql: &str) -> i64 {
    rusqlite::Connection::open(super::session_dir(root).join("squad.db"))
        .unwrap()
        .query_row(sql, [], |row| row.get(0))
        .unwrap()
}
pub(super) fn submit(pty: &Pty, channel: &Path, text: &str) {
    // The draft clears optimistically; a durable database event can also
    // precede the TUI response. Use structural review telemetry to synchronize
    // the acknowledgement, without exposing input material in the channel.
    pty.wait_for("previous request acknowledged", |_| {
        review_latest(channel)["awaiting_ack"] == false
    });
    pty.send(b"\x01\x7f");
    pty.send(text.as_bytes());
    pty.wait_for("the complete composer draft", |screen| {
        screen
            .lines()
            .any(|line| line.starts_with('>') && line.contains(text))
            && review_latest(channel)["input_length"] == text.chars().count()
    });
    // A trailing space closes recipient/command completion before submission.
    pty.send(b" \r");
    pty.wait_for("submission acknowledged or export dialog opened", |_| {
        let state = review_latest(channel);
        state["awaiting_ack"] == false
            && (state["input_length"] == 0
                || state["export_open"] == true
                || state["id"] == "cost.confirmation")
    });
}
fn resize(pty: &Pty, cols: u16, rows: u16) {
    pty.master
        .as_ref()
        .unwrap()
        .resize(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        })
        .unwrap();
    pty.screen.lock().unwrap().screen_mut().set_size(
        std::num::NonZeroU16::new(rows).unwrap(),
        std::num::NonZeroU16::new(cols).unwrap(),
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn canonical_flow_commands_quotes_recall_search_regeneration_export_stop_and_recovery() {
    if pty_deadline::run_test(
        "canonical_pty_audit::canonical_flow_commands_quotes_recall_search_regeneration_export_stop_and_recovery",
    ) {
        return;
    }
    let server = FakeOpenRouter::start().await;
    server.catalog(serde_json::json!({"data":[
        {"id":MODEL,"context_length":1000000,"top_provider":{"max_completion_tokens":65536},"supported_parameters":["reasoning","response_format","structured_outputs"],"pricing":{"prompt":"0.000001","completion":"0.000002"}},
        {"id":"fixture/plain-v1","context_length":1000000,"top_provider":{"max_completion_tokens":65536},"supported_parameters":[],"pricing":{"prompt":"0.000001","completion":"0.000002"}}
    ]})).await;
    let stops = Arc::new(AtomicUsize::new(0));
    let hangups = Arc::new(AtomicUsize::new(0));
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(Answers {
            calls: Arc::new(AtomicUsize::new(0)),
            hangups: hangups.clone(),
            stops: stops.clone(),
        })
        .mount(&server.server)
        .await;
    let root = tempfile::tempdir().unwrap();
    let channel = root.path().join("canonical-review.jsonl");
    let extra = [
        ("SQUAD_REVIEW_STATE", channel.to_str().unwrap()),
        ("SQUAD_MODEL_A", "fixture/plain-v1"),
        ("SQUAD_MODEL_B", "fixture/plain-v1"),
        ("SQUAD_ROUNDS", "1"),
        ("SQUAD_DEBATE_CONFIRM_USD", "0"),
        ("SQUAD_FX", "off"),
    ];
    let mut pty = Pty::spawn(root.path(), Some(&server), &extra);
    pty.wait_for("startup", ready_screen);
    submit(
        &pty,
        &channel,
        "@all $debate AUDIT_CANONICAL_QUESTION @judge",
    );
    pty.wait_for("question-first pick", |screen| {
        screen.contains("CHOOSE") || screen.contains("Pick exactly")
    });
    submit(&pty, &channel, "@a @b");
    pty.wait_for("cost preview", |screen| {
        screen.contains("Confirm") || screen.contains("confirm")
    });
    pty.send(b"y");
    pty.wait_for("canonical verdict", |_| {
        scalar(
            root.path(),
            "SELECT COUNT(*) FROM events WHERE kind='verdict'",
        ) == 1
    });
    pty.wait_for("released contest", |_| {
        scalar(root.path(), "SELECT COUNT(*) FROM contests WHERE active=1") == 0
    });

    // Durable completion precedes delivery to the TUI. Dismiss the rendered
    // follow-up before testing composer shortcuts, so it cannot appear later
    // and consume the recall key after the settings acknowledgement closes.
    pty.wait_for("canonical follow-up rendered", |screen| {
        screen.contains("Now what?")
    });
    pty.send(b"\x1b");
    pty.wait_for("canonical follow-up dismissed", |screen| {
        !screen.contains("Now what?")
            && (screen.contains("What are you here to do?") || screen.contains("─ Input ·"))
    });
    if pty.contents().contains("What are you here to do?") {
        pty.send(b"\x1b");
    }
    pty.wait_for("composer available after the follow-up", |screen| {
        !screen.contains("What are you here to do?") && screen.contains("─ Input ·")
    });

    // Commands and recipient recall reach the parser through real terminal input.
    submit(&pty, &channel, "/set ROUNDS 2");
    pty.wait_for("settings acknowledgement", |screen| {
        screen.contains("ROUNDS: 1 → 2 · applies to the next contest")
    });
    assert_eq!(
        scalar(root.path(), "SELECT value FROM vars WHERE name='ROUNDS'"),
        2
    );

    pty.send(b"\x1b");
    pty.wait_for("settings acknowledgement dismissed", |screen| {
        !screen.contains("ROUNDS: 1 → 2 · applies to the next contest")
    });
    pty.send(b"\x12");
    pty.wait_for("recipient recall", |screen| {
        screen.contains("> @a") || screen.contains("> @all")
    });
    pty.send(b" AUDIT_RECALLED\r");
    pty.wait_for("recalled-recipient answers", |_| {
        scalar(
            root.path(),
            "SELECT COUNT(*) FROM events WHERE kind='message.final'",
        ) >= 4
    });
    assert_eq!(
        scalar(
            root.path(),
            "SELECT json_array_length(recipients) FROM events WHERE kind='user.message' AND json_extract(payload,'$.body') LIKE '%AUDIT_RECALLED%'"
        ),
        2
    );
    pty.send(b"\x06");
    pty.wait_for("search", |screen| screen.contains("Enter/Down Next"));
    pty.send(b"AUDIT_ANSWER");
    pty.wait_for("search matches", |screen| {
        screen.contains("Find: AUDIT_ANSWER") && !screen.contains("· 0/0")
    });
    pty.send(b"\r\x1b");
    pty.wait_for("search closed", |screen| {
        !screen.contains("Enter/Down Next")
    });

    pty.send(b"\x1b[4~");
    pty.wait_for("back to live", |screen| !screen.contains("back to live"));

    resize(&pty, 60, 15);
    pty.wait_for("resize notice", |screen| {
        screen.contains("Terminal too small")
    });
    resize(&pty, 100, 40);
    pty.wait_for("restored viewport", ready_screen);
    submit(&pty, &channel, "@a AUDIT_ORDINARY");
    pty.wait_for("ordinary answer", |_| {
        scalar(
            root.path(),
            "SELECT COUNT(*) FROM events WHERE kind='message.final'",
        ) >= 5
    });
    let latest: String = rusqlite::Connection::open(super::session_dir(root.path()).join("squad.db")).unwrap()
        .query_row("SELECT json_extract(payload,'$.content') FROM events WHERE kind='message.final' ORDER BY seq DESC LIMIT 1", [], |row| row.get(0)).unwrap();
    pty.wait_for("ordinary reply rendered complete", |screen| {
        let lines = screen.lines().collect::<Vec<_>>();
        lines.iter().enumerate().any(|(index, header)| {
            header.contains("a · complete")
                && lines
                    .iter()
                    .skip(index + 1)
                    .take(4)
                    .any(|line| line.contains("Models: fixture/plain-v1"))
                && lines
                    .iter()
                    .skip(index + 1)
                    .take(4)
                    .any(|line| line.contains(&latest))
        })
    });
    // F6 preserves a previous selection or leaves it for navigation. Clamp
    // forward to the completed member reply, rather than assuming an offset
    // from the earlier search. Exercise queued navigation before quoting.
    // Every eligible focus record comes from a durable event. Use the event
    // count as an upper bound so new case/report cards cannot shorten the clamp.
    let records = scalar(root.path(), "SELECT COUNT(*) FROM events");
    let mut focus_latest = b"\x1b[17~".to_vec();
    for _ in 0..records {
        focus_latest.extend_from_slice(b"\x1b[B");
    }
    pty.send(&focus_latest);
    pty.wait_for("ordinary member reply focused before quoting", |screen| {
        screen
            .lines()
            .any(|line| line.contains(&latest) && line.contains("r Regen"))
    });
    // Space selects the verified member reply; Enter opens then quotes.
    pty.send(b" \r");
    pty.wait_for("quote action menu", |screen| {
        screen.contains("Actions") && screen.contains("Quote")
    });
    pty.send(b"\r");
    pty.wait_for("attached quote", |screen| {
        screen.contains("Quoted 1") || screen.contains("1 quoted reply")
    });
    pty.wait_for("quote focuses composer", |screen| {
        screen.contains("INPUT ·") && screen.contains("type your follow-up")
    });
    submit(&pty, &channel, "@b AUDIT_QUOTED");
    pty.wait_for("quoted answer", |_| {
        scalar(
            root.path(),
            "SELECT COUNT(*) FROM events WHERE kind='message.final'",
        ) >= 6
    });
    assert_eq!(
        scalar(
            root.path(),
            "SELECT json_array_length(json_extract(payload,'$.resolvedQuotes')) FROM events WHERE kind='user.message' AND json_extract(payload,'$.body') LIKE '%AUDIT_QUOTED%'"
        ),
        1
    );
    let quoted_reply: String = rusqlite::Connection::open(super::session_dir(root.path()).join("squad.db"))
        .unwrap()
        .query_row(
            "SELECT json_extract(payload,'$.content') FROM events WHERE kind='message.final' ORDER BY seq DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    // SQLite commits precede delivery to the TUI. Queued navigation keys take
    // priority over the feed, so two Downs can clamp at the user message if the
    // reply has not been reduced yet. A completed rendered row proves delivery.
    pty.wait_for("quoted reply rendered complete", |screen| {
        let lines = screen.lines().collect::<Vec<_>>();
        lines.iter().enumerate().any(|(index, header)| {
            header.contains("b · complete")
                && lines
                    .iter()
                    .skip(index + 1)
                    .take(4)
                    .any(|line| line.contains("Models: fixture/plain-v1"))
                && lines
                    .iter()
                    .skip(index + 1)
                    .take(4)
                    .any(|line| line.contains(&quoted_reply))
        })
    });
    pty.send(b"\x1b[17~\x1b[B\x1b[B");
    pty.wait_for("quoted member reply focused", |screen| {
        screen
            .lines()
            .any(|line| line.contains(&quoted_reply) && line.contains("r Regen"))
    });
    pty.send(b"r");
    pty.wait_for("regeneration", |_| {
        scalar(root.path(), "SELECT COUNT(*) FROM superseded") == 1
    });
    let superseded_reply: String = rusqlite::Connection::open(super::session_dir(root.path()).join("squad.db"))
        .unwrap()
        .query_row(
            "SELECT json_extract(e.payload,'$.content') FROM superseded s JOIN events e ON e.id=s.superseded_event_id",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(superseded_reply, quoted_reply);
    pty.wait_for("regenerated answer", |_| {
        scalar(
            root.path(),
            "SELECT COUNT(*) FROM events WHERE kind='message.final'",
        ) >= 7
    });
    pty.send(b"\x1b[17~");
    submit(&pty, &channel, "@a AUDIT_STOP");
    pty.wait_for("generation before stop", |_| {
        stops.load(Ordering::SeqCst) >= 1
    });
    submit(&pty, &channel, "/stop");
    pty.wait_for("stopped work", |_| {
        scalar(
            root.path(),
            "SELECT COUNT(*) FROM work WHERE status='cancelled'",
        ) >= 1
    });

    submit(&pty, &channel, "/export room");
    pty.wait_for("export path", |screen| screen.contains("squad-export.md"));
    pty.send(b"\r");
    pty.wait_for("export flushed", |_| {
        root.path().join("squad-export.md").is_file()
            && review_latest(&channel)["awaiting_ack"] == false
    });
    let export = std::fs::read_to_string(root.path().join("squad-export.md")).unwrap();
    assert!(export.contains("AUDIT_CANONICAL_QUESTION") && export.contains("AUDIT_VERDICT"));
    assert!(!export.contains("PRIVATE REASONING") && !export.contains("fixture-key"));

    submit(&pty, &channel, "@b AUDIT_HANGUP");
    pty.wait_for("in-flight work at hangup", |_| {
        hangups.load(Ordering::SeqCst) >= 1
    });
    let total_posts = || async {
        server
            .server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .filter(|request| {
                request.method == "POST" && request.url.path() == "/api/v1/chat/completions"
            })
            .count()
    };
    let posts_at_hangup = total_posts().await;
    let unknown_before_hangup = cancelled_unknown_usage(root.path());
    pty.signal("HUP");
    assert_eq!(pty.wait_exit().exit_code(), 129);
    assert_eq!(
        cancelled_unknown_usage(root.path()),
        unknown_before_hangup + 1
    );
    drop(pty);
    assert!(integrity_ok(root.path()));
    let mut recovered = Pty::spawn(root.path(), Some(&server), &extra);
    recovered.wait_for("interrupted work and its recovery choices", |screen| {
        screen.contains("AUDIT_HANGUP")
            && screen.contains("Cost unknown")
            && screen.contains("may remain billable")
            && screen.contains("Output stopped")
    });
    assert!(!recovered.contents().contains("Now what?"));
    recovered.wait_for("recovered work committed and idle", |screen| {
        scalar(
            root.path(),
            "SELECT COUNT(*) FROM work WHERE status IN ('queued','running')",
        ) == 0
            && screen.contains("Ctrl+C quit")
            && !screen.contains("Ctrl+C stop")
    });
    assert_eq!(
        total_posts().await,
        posts_at_hangup,
        "no POSTs while reopening"
    );
    recovered.send(b"\x03");
    assert_eq!(recovered.wait_exit().exit_code(), 0);
    assert_restored(&recovered);
    assert_eq!(hangups.load(Ordering::SeqCst), 1);
    assert_eq!(
        total_posts().await,
        posts_at_hangup,
        "no new generation POSTs after hangup through recovery and shutdown"
    );
    assert!(integrity_ok(root.path()));
}
