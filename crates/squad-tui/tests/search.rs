use squad_protocol::MessageId;
use squad_tui::search::{SearchDocument, SearchState};
#[test]
fn literal_unicode_search_reveals_and_tracks_history_coverage() {
    let id = MessageId::new();
    let documents = vec![SearchDocument {
        id,
        source: "a👩‍💻e\u{301} literal.* literal.*".into(),
        durable: true,
        collapsed: true,
    }];
    let mut search = SearchState {
        query: "literal.*".into(),
        ..Default::default()
    };
    search.refresh(&documents, true, None);
    assert_eq!(search.matches.len(), 2);
    assert!(search.needs_page());
    assert_eq!(search.matches[0].graphemes, 4..13);
    assert_eq!(
        &documents[0].source[search.matches[0].bytes.clone()],
        "literal.*"
    );
    assert!(search.navigate(false).unwrap().reveal);
    let current = search.current;
    search.refresh(&documents, false, None);
    assert_eq!(search.current, current);
    assert!(!search.needs_page());
    search.query.clear();
    search.refresh(&documents, false, None);
    assert!(search.matches.is_empty());
}

#[test]
fn cached_search_matches_fresh_search_after_source_and_window_changes() {
    let a = MessageId::new();
    let b = MessageId::new();
    let mut cached = SearchState::default();
    for (source, durable, collapsed, keep_first) in [
        ("a👩‍💻e\u{301} evidence\x1b[31m世界", true, false, true),
        ("a👩‍💻e\u{301} evidence\x1b[31m世界", true, true, true),
        ("edited 世界 evidence evidence", true, false, true),
        ("edited 世界 evidence evidence", false, false, true),
        ("", true, false, false),
    ] {
        let mut docs = vec![SearchDocument {
            id: b,
            source: "世界 evidence".into(),
            durable: true,
            collapsed: true,
        }];
        if keep_first {
            docs.insert(
                0,
                SearchDocument {
                    id: a,
                    source: source.into(),
                    durable,
                    collapsed,
                },
            );
        }
        for query in ["evidence", "世界", "e\u{301}", "absent", ""] {
            cached.query = query.into();
            cached.refresh(&docs, false, None);
            let mut fresh = SearchState {
                query: query.into(),
                ..Default::default()
            };
            fresh.refresh(&docs, false, None);
            assert_eq!(cached.matches, fresh.matches);
        }
    }
}
