#![allow(dead_code)]
#[path = "support/fake_openrouter.rs"]
mod fake;
use squad_agents::{accounting::NativeGenerationSender, openrouter::*};
use squad_agents::{agents::member::MemberExecutor, context::MemberPrompt};
use squad_protocol::*;
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio_util::sync::CancellationToken;

struct Sender {
    seen: Mutex<Vec<(String, u32, Option<tokio::time::Instant>)>>,
}
impl NativeGenerationSender for Sender {
    fn supports(&self, _: &ExecutionGrant) -> bool {
        true
    }
    fn stream(
        &self,
        _: OpenRouterClient,
        request: ChatRequest,
        grant: ExecutionGrant,
        _: CancellationToken,
        deadline: Option<tokio::time::Instant>,
    ) -> EventStream {
        self.seen.lock().unwrap().push((
            request.messages[0].content.clone(),
            grant.work.attempt,
            deadline,
        ));
        Box::pin(futures::stream::iter(vec![StreamEvent::ResponseMetadata {
            fields: std::collections::BTreeMap::from([
                (
                    billing::NATIVE_SEND_START_ID_KEY.into(),
                    serde_json::json!("physical-start"),
                ),
                (
                    billing::NATIVE_SEND_ORDINAL_KEY.into(),
                    serde_json::json!(3),
                ),
            ]),
        }]))
    }
}
#[tokio::test]
async fn native_sender_receives_the_rendered_request_logical_identity_and_absolute_deadline() {
    use futures::StreamExt;
    let fake = fake::FakeOpenRouter::start().await;
    let sender = Arc::new(Sender {
        seen: Mutex::new(vec![]),
    });
    let work:Work=serde_json::from_value(serde_json::json!({"workId":WorkId::new(),"messageId":MessageId::new(),"inReplyToMessageId":MessageId::new(),"kind":"reply","target":"alice","contextId":"alice","triggerEventId":EventId::new(),"historyThrough":"1","attempt":1})).unwrap();
    let grant = ExecutionGrant {
        price_ceiling: None,
        binding: ExecutorBinding {
            model: Text::diagnostic(fake::MODEL),
            effort: squad_protocol::config::ReasoningEffort::Low,
        },
        work,
        owner: ExecutorKey::Member("alice".parse().unwrap()),
        fence: 1,
        epoch: 1,
        lease_until: "2099-01-01T00:00:00Z".parse().unwrap(),
        deadline: None,
    };
    let request = ChatRequest {
        model: fake::MODEL.into(),
        messages: vec![ChatMessage {
            role: "user".into(),
            name: None,
            content: "real rendered request".into(),
        }],
        visible_ceiling: 16,
        published_output_limit: 4096,
        supports_reasoning: false,
        supports_structured_output: false,
        reasoning_effort: squad_agents::openrouter::ReasoningEffort::Low,
        reasoning_explicit: false,
        response_format: None,
        policy: ExecutionPolicy::OrdinaryReply,
    };
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(30);
    let events = OpenRouterClient::new(&fake.base_url(), "fixture")
        .unwrap()
        .with_native_generation_sender(sender.clone())
        .stream_native_generation(request, grant, CancellationToken::new(), Some(deadline))
        .collect::<Vec<_>>()
        .await;
    assert_eq!(
        *sender.seen.lock().unwrap(),
        vec![("real rendered request".into(), 1, Some(deadline))]
    );
    assert!(
        matches!(events.as_slice(),[StreamEvent::ResponseMetadata{fields}] if fields[billing::NATIVE_SEND_ORDINAL_KEY]==3)
    );
    assert!(fake.captured_bodies().await.is_empty());
}

include!("support/agents_fixture.rs");

#[tokio::test]
async fn native_send_refusal_retains_its_message_and_receipt_backed_choices() {
    let fixture = Fixture::new("alice", "saved native question");
    let (context, _) = fixture.context();
    let grant = fixture.grant.lock().unwrap().clone();
    let error=TransportError::AdmissionRefused {code: squad_protocol::ErrorCode::COST_EXCEEDED_APPROVAL,message:"Four rate-limit rejections used this request's retry allowance. Review a new request or cancel.".into(),receipt_id:None};
    squad_agents::agents::failed_detail(
        &context,
        &grant,
        ErrorCode::PROVIDER_ERROR,
        Some(&error),
        None,
    )
    .await
    .unwrap();
    let requests = fixture.requests.lock().unwrap();
    let failure = requests
        .iter()
        .find_map(|request| match request {
            ExecutorRequest::Failed { error, .. } => Some(error),
            _ => None,
        })
        .unwrap();
    assert_eq!(failure.code, ErrorCode::COST_EXCEEDED_APPROVAL);
    assert_eq!(failure.text.as_str(), error.to_string());
    assert!(!failure.retryable);
    let recovery = failure.recovery.as_ref().unwrap();
    assert_eq!(
        recovery
            .options
            .iter()
            .map(|o| o.key.as_str())
            .collect::<Vec<_>>(),
        vec!["r", "m", "Esc"]
    );
    assert!(recovery.options[0].selected);
    assert!(recovery.options[1..].iter().all(|option| !option.selected));
    assert_eq!(recovery.details, serde_json::json!({}));
}

#[tokio::test]
async fn contest_overrun_reaches_work_failure_with_typed_code() {
    let fixture = Fixture::new("alice", "retained tournament reply");
    let (context, _) = fixture.context();
    let grant = fixture.grant.lock().unwrap().clone();
    let error = TransportError::ContestApprovalExceeded {
        message: "The provider charged more than this contest approved. [r] Review a new quote (recommended); [k] keep results and stop; [Esc] cancel.".into(),
    };
    squad_agents::agents::failed_detail(
        &context,
        &grant,
        ErrorCode::PROVIDER_ERROR,
        Some(&error),
        None,
    )
    .await
    .unwrap();
    let saved = fixture.requests.lock().unwrap();
    assert!(saved.iter().any(|request| matches!(request,
        ExecutorRequest::Failed { error: payload, .. }
        if payload.code == ErrorCode::COST_EXCEEDED_APPROVAL
            && payload.text.as_str() == error.to_string()
            && !payload.retryable
    )));
}

#[tokio::test]
async fn unconfirmed_deadline_keeps_timeout_code_and_blocks_retry() {
    let fixture = Fixture::new("alice", "retain the possible cost");
    let (context, _) = fixture.context();
    let grant = fixture.grant.lock().unwrap().clone();
    let error = TransportError::NativeFailure {
        disposition: squad_agents::openrouter::NativeFailureDisposition::OutcomeUnknown,
        cause: Box::new(TransportError::Deadline),
    };
    assert!(!error.retryable());
    squad_agents::agents::failed_detail(
        &context,
        &grant,
        ErrorCode::PROVIDER_ERROR,
        Some(&error),
        None,
    )
    .await
    .unwrap();
    let saved = fixture.requests.lock().unwrap();
    let payload = saved
        .iter()
        .find_map(|request| match request {
            ExecutorRequest::Failed { error, .. } => Some(error),
            _ => None,
        })
        .unwrap();
    assert_eq!(payload.code, ErrorCode::PROVIDER_TIMEOUT);
    assert!(!payload.retryable);
    assert!(payload.text.as_str().contains("possible charge is held"));
    let recovery = payload.recovery.as_ref().unwrap();
    assert!(recovery.options.iter().any(|option| option.selected));
    assert!(recovery.options.iter().any(|option| option.key == "Esc"));
}
