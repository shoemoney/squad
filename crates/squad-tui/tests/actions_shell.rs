use squad_protocol::*;
use squad_tui::quotes::Quotes;
#[test]
fn quote_selection_is_ordered_bounded_and_unavailable_is_explicit() {
    let mut quotes = Quotes::default();
    let first = EventId::new();
    quotes.toggle(first);
    for _ in 0..20 {
        quotes.toggle(EventId::new());
    }
    assert_eq!(quotes.ids.len(), 12);
    assert_eq!(quotes.metadata().quote[0], first);
    assert!(!quotes.previews(&Default::default())[0].available);
    quotes.toggle(first);
    assert_eq!(quotes.ids.len(), 11);
}
