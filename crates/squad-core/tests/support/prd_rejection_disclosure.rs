//! Rejected transport bodies stay private while their location or save failure is visible.
use super::*;
const PRIVATE_REPLY: &str = "{\"milestones\":[\"PRIVATE-MERGE-REPLY";
struct MergeEof;
impl Respond for MergeEof {
    fn respond(&self, request: &HttpRequest) -> ResponseTemplate {
        let body: Value = serde_json::from_slice(&request.body).unwrap();
        if body["response_format"]["json_schema"]["schema"]["properties"]
            .get("milestones")
            .is_some()
        {
            return raw_sse(event(
                json!({"id":GENERATION,"model":MODEL,"choices":[{"index":0,"delta":{"content":PRIVATE_REPLY},"finish_reason":null}]}),
            ));
        }
        Answers.respond(request)
    }
}
#[prd_async_test]
async fn merge_eof_discloses_private_reply_path_before_any_document_exists() {
    merge_eof_disclosure(false).await;
}
#[cfg(unix)]
#[prd_async_test]
async fn merge_eof_names_private_archive_failure_on_supported_unix() {
    merge_eof_disclosure(true).await;
}
async fn merge_eof_disclosure(block_archive: bool) {
    let mut f = Fixture::with_answers(MergeEof).await;
    f.config.agents.truncate(3);
    let h = Harness::new(&f);
    h.send("@all $bass_ackwards_prd status page merge evidence disclosure");
    h.pump_until(Some(BassAckwardsPrdStatus::Merging)).await;
    h.advance_once();
    let contest = h.state().contest_id;
    let wid = *h.assigned_work().values().next().unwrap();
    if block_archive {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let directory = f.config.data_dir.join("rejections");
            std::fs::create_dir(&directory).unwrap();
            std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    assert!(
        matches!(
            h.execute_work_result(wid).await,
            Err(squad_agents::agents::ExecutionError::Reader(
                ReaderError::NotRunnable
            ))
        ),
        "an incomplete sent merge is unknown, never automatically repeated"
    );
    let live=h.store.call(move |db| {
        let mut q=db.prepare("SELECT json_extract(payload,'$.text') FROM events WHERE kind='system.notice' AND json_extract(payload,'$.workId')=? AND json_extract(payload,'$.code')='PROVIDER_RETRY'")?;
        Ok(q.query_map([wid.to_string()],|r|r.get::<_,String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?.join("\n"))
    }).unwrap();
    assert!(
        live.contains("reply ended before completion"),
        "the current retry's F7 notice must retain the full cause: {live}"
    );
    assert!(!live.contains("PRIVATE-MERGE-REPLY"));
    assert!(
        live.contains(if block_archive {
            "Private rejection evidence could not be saved"
        } else {
            "Full cause and reply:"
        }),
        "immediate notice names the saved path or archive failure: {live}"
    );
    h.advance_once();
    assert_eq!(
        h.state().state,
        BassAckwardsPrdStatus::Merging,
        "a stale callback must leave the unknown merge paused"
    );
    let errors=h.store.call(move |db| {
        assert!(squad_store::bass_ackwards_prd::optional::<Value>(db,contest,"document")?.is_none(),"no partial PRD can disclose this early failure for us");
        let mut q=db.prepare("SELECT payload FROM events WHERE kind='work.state' AND json_extract(payload,'$.contestId')=? AND json_extract(payload,'$.error') IS NOT NULL ORDER BY seq")?;
        let values=q.query_map([contest.to_string()],|r|r.get::<_,String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(values.into_iter().map(|raw|serde_json::from_str::<Value>(&raw).unwrap()["error"].clone()).collect::<Vec<_>>())
    }).unwrap();
    let error: ErrorPayload =
        serde_json::from_value(errors.last().expect("durable failure").clone()).unwrap();
    assert_eq!(error.code, ErrorCode::PROVIDER_NETWORK_ERROR);
    assert_eq!(
        error.recovery.as_ref().unwrap().details["resultUnknown"],
        true
    );
    let posts = f
        .fake
        .captured_bodies()
        .await
        .into_iter()
        .filter(|body| {
            body["response_format"]["json_schema"]["schema"]["properties"]
                .get("milestones")
                .is_some()
        })
        .count();
    assert_eq!(
        posts, 1,
        "an unknown merge cannot buy an alternate or repair POST"
    );
    assert!(
        !serde_json::to_string(&error)
            .unwrap()
            .contains("PRIVATE-MERGE-REPLY"),
        "raw replies cannot leak into errors/events/F7"
    );
    assert!(
        error
            .text
            .as_str()
            .contains("reply ended before completion"),
        "full transport cause must be visible: {}",
        error.text
    );
    let summary =
        &error.recovery.as_ref().expect("evidence summary").details["prdRejectionEvidence"];
    if block_archive {
        assert!(
            error
                .text
                .as_str()
                .contains("Private rejection evidence could not be saved"),
            "archive failure must be visible in live/F7 error text: {}",
            error.text
        );
        assert!(
            summary["archiveError"]
                .as_str()
                .unwrap()
                .contains("PermissionDenied")
        );
        assert!(summary["path"].is_null());
    } else {
        let path = summary["path"].as_str().expect("private evidence path");
        assert!(
            error.text.as_str().contains(path),
            "F7 error text must disclose the actual private path"
        );
        let record: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(record["body"], PRIVATE_REPLY);
        assert_eq!(record["layer"], "transport");
        assert!(record["finishReason"].is_null());
    }
    f.assert_ledger();
}
