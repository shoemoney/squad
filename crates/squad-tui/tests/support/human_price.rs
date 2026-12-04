//! Bounds human-price assertions so shorter expected output cannot match a prefix.
pub fn count(text: &str, expected: &str) -> usize {
    text.match_indices(expected)
        .filter(|(index, _)| {
            let mut suffix = text[*index + expected.len()..].chars();
            match suffix.next() {
                Some(next) if next.is_ascii_digit() => false,
                Some('.') => !suffix.next().is_some_and(|next| next.is_ascii_digit()),
                _ => true,
            }
        })
        .count()
}
pub fn contains(text: &str, expected: &str) -> bool {
    count(text, expected) != 0
}
