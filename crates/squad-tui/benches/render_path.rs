//! Offline render-path fixture, run prebuilt through scripts/ux-speed.sh.
use ratatui::{buffer::Buffer, layout::Rect};
use squad_protocol::MessageId;
use squad_tui::{
    fx::{ColorTier, Palette},
    widgets::transcript::{TranscriptMessage, TranscriptView, render},
};
use stats_alloc::{INSTRUMENTED_SYSTEM, Region, StatsAlloc};
use std::{alloc::System, hint::black_box, time::Instant};
#[global_allocator]
static ALLOCATOR: &StatsAlloc<System> = &INSTRUMENTED_SYSTEM;
fn profile_control(command: &str) {
    if let Ok(path) = std::env::var("RENDER_PERF_CONTROL") {
        use std::io::Write;
        let mut control = std::fs::OpenOptions::new().write(true).open(path).unwrap();
        writeln!(control, "{command}").unwrap();
    }
}
fn id(n: usize) -> MessageId {
    format!("01900000-0000-7000-8000-{n:012x}").parse().unwrap()
}
fn fixture(n: usize, bytes: usize, width: u16) -> TranscriptView {
    let paragraph = "## Tournament plan\n\nA **careful** plan with evidence, 世界 and e\u{301}. Review the [design](https://example.invalid) before proceeding.\n\n- Measure the existing implementation\n- Preserve all visible behavior\n\n```rust\nfn answer() -> u32 { 42 }\n```\n\n> Verify each result with offline fixtures.\n\n";
    let source = paragraph.repeat((bytes / n).div_ceil(paragraph.len()));
    let mut view = TranscriptView::new(width);
    for index in 1..=n {
        view.upsert(TranscriptMessage::new(id(index), "claude", &source));
    }
    view
}
fn run(n: usize, bytes: usize, width: u16, height: u16, iterations: usize) {
    let area = Rect::new(0, 0, width, height);
    let mut view = fixture(n, bytes, width);
    let palettes = [
        Palette::new(ColorTier::TrueColor),
        squad_tui::theme::Theme::named(
            ColorTier::TrueColor,
            "dracula",
            std::path::Path::new("/dev/null"),
        )
        .unwrap()
        .palette,
        squad_tui::theme::Theme::named(
            ColorTier::TrueColor,
            "github-light",
            std::path::Path::new("/dev/null"),
        )
        .unwrap()
        .palette,
    ];
    let mut buffer = Buffer::empty(area);
    let actual_bytes: usize = (1..=n)
        .map(|i| view.message(id(i)).unwrap().source.len())
        .sum();
    for scenario in ["unchanged", "line", "page", "stream", "theme"] {
        if std::env::var("RENDER_SCENARIO").is_ok_and(|s| s != scenario) {
            continue;
        }
        let mut top = view.total_rows().saturating_sub(height as usize);
        let mut stream = view.message(id(n)).unwrap().clone();
        if scenario == "stream" {
            stream.complete = false;
            view.upsert(stream.clone());
        }
        render(&view, top, area, &mut buffer, &palettes[0]);
        let before: usize = (1..=n)
            .map(|i| view.cache_stats(id(i)).unwrap().parse_passes)
            .sum();
        let mut samples = Vec::with_capacity(iterations);
        profile_control("enable");
        let region = Region::new(ALLOCATOR);
        for frame in 0..iterations {
            let start = Instant::now();
            match scenario {
                "line" => top = top.saturating_sub(1),
                "page" => top = top.saturating_sub(height as usize),
                "stream" => {
                    stream
                        .source
                        .push_str([" token", " **evidence**", "\n\n"][frame % 3]);
                    view.upsert(stream.clone());
                    top = view.total_rows().saturating_sub(height as usize);
                }
                _ => {}
            }
            buffer.reset();
            black_box(render(
                &view,
                top,
                area,
                &mut buffer,
                &palettes[if scenario == "theme" {
                    1 + frame % 2
                } else {
                    0
                }],
            ));
            samples.push(start.elapsed().as_nanos() as u64);
        }
        let counts = region.change();
        profile_control("disable");
        let parses: usize = (1..=n)
            .map(|i| view.cache_stats(id(i)).unwrap().parse_passes)
            .sum::<usize>()
            - before;
        samples.sort_unstable();
        let mean = samples.iter().sum::<u64>() as f64 / iterations as f64 / 1000.;
        let p95 = samples[(iterations * 95 / 100).min(iterations - 1)] as f64 / 1000.;
        println!(
            "messages={n} bytes={actual_bytes} viewport={width}x{height} scenario={scenario} frames={iterations} mean_us={mean:.3} p95_us={p95:.3} allocs_frame={:.1} reallocs_frame={:.1} bytes_frame={:.1} parses={parses}",
            counts.allocations as f64 / iterations as f64,
            counts.reallocations as f64 / iterations as f64,
            counts.bytes_allocated as f64 / iterations as f64
        );
        if std::env::var_os("RENDER_ENFORCE").is_some() {
            assert!(p95 < 8000., "render path exceeds 8ms p95");
            assert_eq!(parses, if scenario == "stream" { iterations } else { 0 });
            if scenario == "unchanged" {
                assert!(
                    counts.allocations + counts.reallocations <= iterations * 32,
                    "unchanged frame allocation budget"
                );
            }
        }
    }
}
fn main() {
    let iterations = std::env::var("RENDER_FRAMES").map_or(200, |s| s.parse().unwrap());
    for (n, bytes) in [(5, 50_000), (50, 500_000), (400, 2_000_000)] {
        if std::env::var("RENDER_MESSAGES").is_ok_and(|s| s != n.to_string()) {
            continue;
        }
        for (width, height) in [(80, 24), (140, 42)] {
            run(n, bytes, width, height, iterations);
        }
    }
}
