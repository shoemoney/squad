//! Manual process-RSS measurement, isolated from other test harnesses.
#![cfg(target_os = "linux")]
use ratatui::{buffer::Buffer, layout::Rect};
use squad_protocol::MessageId;
use squad_tui::{
    fx::{ColorTier, Palette},
    widgets::transcript::{TranscriptMessage, TranscriptView, render},
};

#[test]
#[ignore = "manual memory measurement: run this test alone with --ignored --nocapture"]
fn five_hundred_displayed_messages_process_rss() {
    let mut view = TranscriptView::new(140);
    let body = "A realistic **answer** with a code example.\n\n```rust\nlet result = 42;\n```\n\n"
        .repeat(12);
    for n in 1..=500 {
        let id: MessageId = format!("01900000-0000-7000-8000-{n:012x}").parse().unwrap();
        view.upsert(TranscriptMessage::new(id, "claude", &body));
    }
    let area = Rect::new(0, 0, 140, 42);
    let mut buffer = Buffer::empty(area);
    let palette = Palette::new(ColorTier::TrueColor);
    // Visit every viewport so row layout and rendered markdown caches are populated.
    for top in (0..view.total_rows()).step_by(42) {
        render(&view, top, area, &mut buffer, &palette);
    }
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let rss: u64 = status
        .lines()
        .find_map(|line| line.strip_prefix("VmRSS:"))
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap();
    println!(
        "M6 transcript messages=500 width=140 height=42 body_bytes={} process_rss_kib={rss}",
        body.len()
    );
    assert!(rss <= 256 * 1024, "500-message process RSS exceeds 256 MiB");
}

// A private child isolates allocator high-water state from unrelated tests.
#[test]
fn retained_growth_per_message_is_bounded() {
    if std::env::var_os("SQUAD_MEMORY_CHILD").is_none() {
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "retained_growth_per_message_is_bounded",
                "--nocapture",
            ])
            .env("SQUAD_MEMORY_CHILD", "1")
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        return;
    }
    fn rss() -> u64 {
        std::fs::read_to_string("/proc/self/status")
            .unwrap()
            .lines()
            .find_map(|s| s.strip_prefix("VmRSS:"))
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap()
            .parse()
            .unwrap()
    }
    let mut view = TranscriptView::new(140);
    let body = "A realistic **answer** with a code example.\n\n```rust\nlet result = 42;\n```\n\n"
        .repeat(40);
    let area = Rect::new(0, 0, 140, 42);
    let mut buffer = Buffer::empty(area);
    let palette = Palette::new(ColorTier::TrueColor);
    // Warm beyond the 512-layout cap before measuring the next 1,000 messages.
    let mut warm = 0;
    for n in 1..=1600 {
        let id: MessageId = format!("01900000-0000-7000-8000-{n:012x}").parse().unwrap();
        view.upsert(TranscriptMessage::new(id, "claude", &body));
        render(
            &view,
            view.total_rows().saturating_sub(42),
            area,
            &mut buffer,
            &palette,
        );
        if n == 600 {
            warm = rss();
        }
    }
    // Includes canonical text, heights and anchors. Before the fix the derived
    // grapheme spans alone exceeded 200 KiB/message on this corpus.
    let growth = rss().saturating_sub(warm);
    println!("retained growth: {growth} KiB / 1000 messages (budget 24 KiB/message)");
    assert!(
        growth <= 24 * 1000,
        "retained growth exceeded 24 KiB/message: {growth}"
    );
}
