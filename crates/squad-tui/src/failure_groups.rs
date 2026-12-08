//! Replies that failed the same way read as one card, not a stack of identical ones.
//!
//! When several members fail with the same text (a rate limit, an outage), the first failed
//! reply stands for all of them and names the rest; the others are held back until the
//! details key opens them. A single failure, and failures that differ, are untouched.
use crate::{session::Session, transcript::CardState};
use squad_protocol::{Actor, MessageId};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct FailureGroups {
    /// The card that stands for its group, and the other members' names in reply order.
    pub leaders: BTreeMap<MessageId, Vec<String>>,
    /// Cards held back behind their leader.
    pub hidden: BTreeSet<MessageId>,
    /// Every card that belongs to a group, led or hidden: the cards whose look depends on it.
    pub members: BTreeSet<MessageId>,
}

/// Group the failed replies. With `expanded` the groups are still found (the leader keeps its
/// count) but nothing is hidden, so every reply can be reached and retried.
pub fn collapse(session: &Session, expanded: bool) -> FailureGroups {
    let mut by_text: BTreeMap<&str, Vec<MessageId>> = BTreeMap::new();
    for (id, card) in &session.transcript.cards {
        if session.debate_messages.contains(id) {
            continue;
        }
        if card.state(session.transcript.superseded.contains_key(id))
            == CardState::Incomplete(false)
        {
            by_text.entry(card.text.as_str()).or_default().push(*id);
        }
    }
    let mut groups = FailureGroups::default();
    for ids in by_text.into_values().filter(|ids| ids.len() > 1) {
        let name = |id: &MessageId| match session.transcript.cards.get(id).map(|c| &c.author) {
            Some(Actor::Member(nick)) => nick.to_string(),
            _ => "a member".to_owned(),
        };
        groups
            .leaders
            .insert(ids[0], ids[1..].iter().map(name).collect());
        groups.members.extend(ids.iter().copied());
        if !expanded {
            groups.hidden.extend(ids[1..].iter().copied());
        }
    }
    groups
}
