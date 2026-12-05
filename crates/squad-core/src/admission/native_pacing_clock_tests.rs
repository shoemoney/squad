use super::*;
use squad_agents::openrouter::DeadlineClass;
use std::time::Duration;
use tokio::time::Instant;

#[tokio::test(start_paused = true)]
async fn next_scope_carries_only_actual_wait_and_does_not_restart_generation_time() {
    let base = Instant::now() + Duration::from_secs(60);
    let mut pacing = NativePacing::new(
        DeadlineClass::TournamentEntry {
            visible_tokens: 4096,
        },
        base,
        None,
    );
    let first = pacing.begin_scope(1);
    assert_eq!(first.deadline, base);
    assert_eq!(pacing.observe_wait(1000), 1000);
    assert_eq!(
        pacing.observe_wait(1000),
        1000,
        "duplicate progress cannot add credit"
    );
    // HTTP/generation/scheduling latency is not a cooldown observation.
    tokio::time::advance(Duration::from_secs(5)).await;
    let second = pacing.begin_scope(2);
    assert_eq!(second.deadline, base + Duration::from_secs(1));
    assert_eq!(
        second.wait_credit_ms,
        squad_protocol::constants::TOURNAMENT_WAIT_CREDIT_MS - 1000
    );
    assert_eq!(second.send_ordinal, 2);
    assert_eq!(pacing.observe_wait(1500), 2500);
    assert_eq!(
        pacing.observe_wait(500),
        2500,
        "older progress cannot add credit"
    );
    assert_eq!(
        pacing.begin_scope(3).deadline,
        base + Duration::from_millis(2500)
    );
}

#[test]
fn all_physical_scopes_share_one_wait_credit_cap() {
    let base = Instant::now() + Duration::from_secs(60);
    let mut pacing = NativePacing::new(
        DeadlineClass::TournamentEntry {
            visible_tokens: 4096,
        },
        base,
        None,
    );
    pacing.begin_scope(1);
    assert_eq!(pacing.observe_wait(120_000), 120_000);
    assert_eq!(pacing.begin_scope(2).wait_credit_ms, 60_000);
    assert_eq!(pacing.observe_wait(70_000), 180_000);
    let third = pacing.begin_scope(3);
    assert_eq!(third.wait_credit_ms, 0);
    assert_eq!(
        third.deadline,
        base + Duration::from_millis(squad_protocol::constants::TOURNAMENT_WAIT_CREDIT_MS)
    );
    assert_eq!(pacing.observe_wait(1000), 180_000);
    assert_eq!(pacing.begin_scope(4).wait_credit_ms, 0);
}

#[test]
fn ordinary_and_strict_caller_deadlines_receive_no_wait_extension() {
    let base = Instant::now() + Duration::from_secs(60);
    let strict = base - Duration::from_secs(10);
    for (class, caller) in [
        (DeadlineClass::Ordinary, None),
        (
            DeadlineClass::TournamentEntry {
                visible_tokens: 4096,
            },
            Some(strict),
        ),
    ] {
        let mut pacing = NativePacing::new(class, base, caller);
        assert_eq!(pacing.begin_scope(1).wait_credit_ms, 0);
        assert_eq!(pacing.observe_wait(30_000), 0);
        let next = pacing.begin_scope(2);
        assert_eq!(next.deadline, base);
        assert_eq!(next.strict_deadline, caller);
    }
}
