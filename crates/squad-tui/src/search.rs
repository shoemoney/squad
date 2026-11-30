//! Literal search in durable source, with explicit incomplete-history coverage.
use crate::markdown::sanitize;
use squad_protocol::{Cursor, MessageId};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Debug)]
pub struct SearchDocument {
    pub id: MessageId,
    pub source: String,
    pub durable: bool,
    pub collapsed: bool,
}
/// A borrowed durable source for callers that already own the loaded text.
#[derive(Clone, Copy, Debug)]
pub struct SearchDocumentRef<'a> {
    pub id: MessageId,
    pub source: &'a str,
    pub durable: bool,
    pub collapsed: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchMatch {
    pub id: MessageId,
    pub bytes: Range<usize>,
    pub graphemes: Range<usize>,
    pub reveal: bool,
}
/// Source preparation is independent of the query and terminal width.
#[derive(Clone, Debug, Default)]
pub struct SearchIndex(std::collections::BTreeMap<MessageId, PreparedDocument>);
#[derive(Clone, Debug)]
struct PreparedDocument {
    raw: String,
    source: String,
    boundaries: Vec<usize>,
}
#[derive(Clone, Debug, Default)]
pub struct SearchState {
    pub query: String,
    #[doc(hidden)]
    pub index: SearchIndex,
    pub matches: Vec<SearchMatch>,
    pub current: Option<usize>,
    pub older_unsearched: bool,
    pub before: Option<Cursor>,
}
impl SearchState {
    /// Replaces matches for a refreshed loaded window; repeated pages never duplicate hits.
    pub fn refresh(
        &mut self,
        documents: &[SearchDocument],
        older_unsearched: bool,
        before: Option<Cursor>,
    ) {
        let borrowed: Vec<_> = documents
            .iter()
            .map(|doc| SearchDocumentRef {
                id: doc.id,
                source: &doc.source,
                durable: doc.durable,
                collapsed: doc.collapsed,
            })
            .collect();
        self.refresh_borrowed(&borrowed, older_unsearched, before);
    }
    pub fn refresh_borrowed(
        &mut self,
        documents: &[SearchDocumentRef<'_>],
        older_unsearched: bool,
        before: Option<Cursor>,
    ) {
        let previous = self.current.and_then(|i| self.matches.get(i)).cloned();
        self.matches.clear();
        self.older_unsearched = older_unsearched;
        self.before = before;
        let retained: std::collections::BTreeSet<_> = documents
            .iter()
            .filter(|doc| doc.durable)
            .map(|doc| doc.id)
            .collect();
        self.index.0.retain(|id, _| retained.contains(id));
        if !self.query.is_empty() {
            for doc in documents.iter().filter(|doc| doc.durable) {
                let raw = doc.source;
                let prepared = self
                    .index
                    .0
                    .entry(doc.id)
                    .or_insert_with(|| PreparedDocument {
                        raw: String::new(),
                        source: String::new(),
                        boundaries: vec![0],
                    });
                if prepared.raw != raw {
                    let source = sanitize(raw);
                    let boundaries = source
                        .grapheme_indices(true)
                        .map(|(i, _)| i)
                        .chain(std::iter::once(source.len()))
                        .collect();
                    *prepared = PreparedDocument {
                        raw: raw.to_owned(),
                        source,
                        boundaries,
                    };
                }
                let PreparedDocument {
                    source, boundaries, ..
                } = prepared;
                for (start, matched) in source.match_indices(&self.query) {
                    let end = start + matched.len();
                    self.matches.push(SearchMatch {
                        id: doc.id,
                        bytes: start..end,
                        graphemes: boundaries
                            .partition_point(|b| *b <= start)
                            .saturating_sub(1)
                            ..boundaries.partition_point(|b| *b < end),
                        reveal: doc.collapsed,
                    });
                }
            }
        }
        self.current = previous
            .and_then(|old| {
                self.matches
                    .iter()
                    .position(|m| m.id == old.id && m.bytes == old.bytes)
            })
            .or(if self.matches.is_empty() {
                None
            } else {
                Some(0)
            });
    }
    pub fn navigate(&mut self, backwards: bool) -> Option<&SearchMatch> {
        if self.matches.is_empty() {
            self.current = None;
            return None;
        }
        let n = self.matches.len();
        let i = self
            .current
            .map_or(if backwards { 0 } else { n - 1 }, |i| i.min(n - 1));
        let next = if backwards {
            (i + n - 1) % n
        } else {
            (i + 1) % n
        };
        self.current = Some(next);
        self.matches.get(next)
    }
    pub fn status(&self) -> String {
        if self.matches.is_empty() {
            if self.query.is_empty() {
                return "No matches · edit the search or Esc".into();
            }
            let query = sanitize(&self.query);
            let shown = if query.chars().count() > 40 {
                format!("{}…", query.chars().take(39).collect::<String>())
            } else {
                query
            };
            return format!("No matches for \"{shown}\" · edit or Esc");
        }
        format!(
            "Find: {} · {}/{}{}",
            sanitize(&self.query),
            self.current.map_or(0, |i| i + 1),
            self.matches.len(),
            if self.older_unsearched {
                " · older history unsearched"
            } else {
                ""
            }
        )
    }
    /// Navigation keys, listed from the binding table.
    pub fn hint(&self) -> String {
        use crate::help::bindings::{Action, key};
        format!(
            "{}/{} Next · {}/{} Prev · {} Close",
            key(Action::Enter),
            key(Action::Down),
            key(Action::Up),
            key(Action::SearchPrevious),
            key(Action::Escape)
        )
    }
    pub fn needs_page(&self) -> bool {
        !self.query.is_empty() && self.older_unsearched
    }
}
