use squad_protocol::*;

pub(super) fn exact_confirmation(
    preview: RequestResult,
    threshold: f64,
    work_rows: i64,
    provider_posts: usize,
) -> Request {
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(quote),
        ..
    } = preview
    else {
        panic!("expected Tournament review for the full bound: {preview:?}");
    };
    assert_eq!(quote.kind, ContestKind::Tournament);
    assert!(quote.settings["worstCaseUsd"].as_f64().unwrap() > threshold);
    assert_eq!(work_rows, 0);
    assert_eq!(provider_posts, 0);
    Request::ContestConfirm {
        request_id: EventId::new(),
        contest_id: quote.contest_id,
        plan_id: quote.plan_id,
    }
}
