#![cfg_attr(not(test), deny(clippy::expect_used, clippy::indexing_slicing))]
//! Human input is durable and has no provider deadline or automatic answer.
use squad_protocol::{
    ContestKind,
    parser::PendingHuman,
    validation::{ValidationError, ValidationResult},
};
pub fn complete(pending: &PendingHuman) -> bool {
    if pending.kind == ContestKind::Debugging {
        return !pending.answers.is_empty();
    }
    let Ok(items) = u32::try_from(pending.items.len()) else {
        return false;
    };
    pending.kind == ContestKind::Readback && (1..=items).all(|n| pending.answers.contains_key(&n))
}
pub fn apply(pending: &mut PendingHuman, text: &str) -> ValidationResult {
    let invalid = || ValidationError {
        message:
            "Choose a listed reading such as 1a, or enter a numbered answer such as 1: your reading"
                .into(),
    };
    if text.trim().is_empty() {
        return Err(invalid());
    }
    if pending.kind == ContestKind::BassAckwardsPrd {
        let next = u32::try_from(pending.answers.len())
            .ok()
            .and_then(|n| n.checked_add(1))
            .ok_or_else(|| ValidationError {
                message: "Too many saved notes; start a new run".into(),
            })?;
        pending.answers.insert(next, text.into());
    } else if pending.kind == ContestKind::Debugging {
        pending.answers.insert(1, text.into());
    } else if pending.kind != ContestKind::Readback {
        return Err(invalid());
    } else if let Some((n, reading)) = text.split_once(':') {
        let n = n.trim().parse::<u32>().map_err(|_| invalid())?;
        if n == 0
            || !usize::try_from(n).is_ok_and(|n| n <= pending.items.len())
            || reading.trim().is_empty()
        {
            return Err(invalid());
        }
        pending.answers.insert(n, reading.trim().into());
    } else {
        let updates = text
            .split_whitespace()
            .map(|token| {
                let (at, last) = token.char_indices().next_back().ok_or_else(invalid)?;
                if !last.is_ascii_lowercase() {
                    return Err(invalid());
                }
                // char_indices supplies a UTF-8 boundary; the final ASCII letter is one byte.
                let (number, reading) = token.split_at(at);
                let n = number.parse::<u32>().map_err(|_| invalid())?;
                let index = n
                    .checked_sub(1)
                    .and_then(|n| usize::try_from(n).ok())
                    .ok_or_else(invalid)?;
                // The ASCII-lowercase guard makes the cast and subtraction exact and nonnegative.
                let choice = usize::from(last as u8 - b'a');
                if index >= pending.items.len()
                    || !pending.choices.get(index).is_some_and(|c| choice < c.len())
                {
                    return Err(invalid());
                }
                Ok((n, reading.to_owned()))
            })
            .collect::<Result<Vec<_>, ValidationError>>()?;
        if updates.is_empty() {
            return Err(invalid());
        }
        pending.answers.extend(updates);
    }
    Ok(())
}
