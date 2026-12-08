use super::*;
use squad_agents::openrouter::DeadlineClass;
use std::time::Duration;
use tokio::time::Instant;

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
