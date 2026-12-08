use ratatui::style::Color;
use squad_tui::fx::particles::{Burst, CAPACITY, ParticlePool, Point};
use std::time::Duration;
fn burst(count: usize) -> Burst<'static> {
    Burst {
        count,
        origin: Point { x: 12.0, y: 3.0 },
        velocity: Point { x: 0.0, y: -4.0 },
        spread: Point { x: 9.0, y: 3.0 },
        colors: &[Color::Yellow, Color::Cyan],
        glyphs: &['*', '·', '+'],
        lifetime: (Duration::from_secs(1), Duration::from_secs(2)),
    }
}
#[test]
fn seeded_pool_is_bounded_and_reusable() {
    let mut a = ParticlePool::new(42, 30.0);
    let mut b = ParticlePool::new(42, 30.0);
    assert_eq!(a.spawn(burst(300)), CAPACITY);
    b.spawn(burst(300));
    assert_eq!(a.spawn(burst(1)), 0);
    for _ in 0..20 {
        a.step(Duration::from_millis(16));
        b.step(Duration::from_millis(16));
        assert_eq!(
            a.active().collect::<Vec<_>>(),
            b.active().collect::<Vec<_>>()
        );
    }
    let mut c = ParticlePool::new(43, 30.0);
    c.spawn(burst(256));
    assert_ne!(a.active().next(), c.active().next());
    a.step(Duration::from_secs(3));
    assert!(a.is_done());
    assert_eq!(a.spawn(burst(160)), 160);
    a.clear();
    assert!(a.is_done());
}
