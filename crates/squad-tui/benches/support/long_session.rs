// Shared by the existing Criterion target; no alternate rendering path.
use criterion::Criterion;
use ratatui::{buffer::Buffer, layout::Rect};
use squad_protocol::MessageId;
use squad_tui::{
    fx::{ColorTier, Palette},
    search::{SearchDocument, SearchState},
    widgets::transcript::{TranscriptMessage, TranscriptView, render},
};
use std::hint::black_box;

pub fn benchmark(c: &mut Criterion) {
    let documents: Vec<_> = (1..=500).map(|n| SearchDocument {
        id: format!("01900000-0000-7000-8000-{n:012x}").parse::<MessageId>().unwrap(),
        source: "A realistic **answer** with evidence, 世界, e\u{301} and 👨‍👩‍👧‍👦.\n\n```rust\nlet result = 42;\n```\n\n".repeat(12),
        durable: true, collapsed: false,
    }).collect();
    for query in ["evidence", "absent"] {
        let mut search = SearchState {
            query: query.into(),
            ..Default::default()
        };
        c.bench_function(&format!("long_session/search_500/{query}"), |b| {
            b.iter(|| {
                search.refresh(black_box(&documents), false, None);
                black_box(&search.matches);
            })
        });
    }
    for (width, height) in [(80, 24), (140, 42)] {
        let mut view = TranscriptView::new(width);
        for doc in &documents {
            view.upsert(TranscriptMessage::new(doc.id, "claude", &doc.source));
        }
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        let palette = Palette::new(ColorTier::TrueColor);
        let mut top = 0;
        c.bench_function(&format!("long_session/page_500/{width}x{height}"), |b| {
            b.iter(|| {
                top = (top + usize::from(height)) % view.total_rows();
                buffer.reset();
                render(&view, top, area, &mut buffer, &palette);
                black_box(&buffer);
            })
        });
        c.bench_function(&format!("long_session/end_500/{width}x{height}"), |b| {
            b.iter(|| {
                buffer.reset();
                render(
                    &view,
                    view.total_rows().saturating_sub(usize::from(height)),
                    area,
                    &mut buffer,
                    &palette,
                );
                black_box(&buffer);
            })
        });
    }
}
