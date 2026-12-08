use squad_tui::fx::status::TokenRate;
use std::time::Duration;
#[test]
fn real_rate_uses_rolling_half_second() {
    let mut rate = TokenRate::default();
    assert_eq!(rate.per_second(Duration::ZERO), None);
    rate.record(Duration::ZERO, 10);
    rate.record(Duration::from_millis(250), 20);
    assert_eq!(rate.per_second(Duration::from_millis(499)), Some(60.0));
    assert_eq!(rate.per_second(Duration::from_millis(500)), Some(40.0));
    assert_eq!(rate.per_second(Duration::from_millis(750)), Some(0.0));
    rate.record(Duration::from_millis(1), 3);
    assert_eq!(rate.per_second(Duration::from_millis(1)), Some(6.0));
    assert_eq!(rate.per_second(Duration::ZERO), None);
}
