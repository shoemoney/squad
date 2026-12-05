//! A built-in retirement is independent of provider health or ping caches.
use crate::resolver::Catalog;

pub fn reason(id: &str) -> Option<String> {
    let reasons: std::collections::BTreeMap<String, String> =
        serde_json::from_str(include_str!("builtin-retired.json")).ok()?;
    reasons.get(id).cloned()
}

pub fn message(id: &str, reason: &str, listed: bool) -> String {
    let keep = if listed {
        "2. Keep using it for this run (provider still lists it)\n"
    } else {
        "Keep using it for this run is unavailable: the provider does not list it.\n"
    };
    format!(
        "MODEL_RETIRED: {id} was retired from the built-in list: {reason}.\n1. Pick a replacement (recommended, preselected)\n{keep}3. Cancel\nNo model or price class has been changed.\nRun `squad setup` to choose a replacement, then retry with that selection. Explicit proofs can name a replacement from `squad catalog`."
    )
}

/// Apply an explicit run-local decision. An empty replacement or an absent
/// model never changes the caller's selection.
pub fn decide(
    id: &str,
    inventory: &Catalog,
    replacement: Option<&str>,
    keep: bool,
) -> Result<String, String> {
    if keep && inventory.contains_key(id) {
        return Ok(id.to_owned());
    }
    if let Some(replacement) = replacement
        && inventory.contains_key(replacement)
        && reason(replacement).is_none()
    {
        return Ok(replacement.to_owned());
    }
    Err(message(
        id,
        &reason(id).unwrap_or_else(|| "retired".into()),
        inventory.contains_key(id),
    ))
}

/// Plain-terminal proof UI. Startup screens must own their own input and use
/// `message` as the structured decision boundary instead of reading stdin here.
pub fn choose(id: &str, inventory: &Catalog, interactive: bool) -> Result<String, String> {
    choose_typed(id, inventory, interactive).map_err(|error| match error {
        ChoiceError::Cancelled => "Model proof cancelled.".into(),
        ChoiceError::Unresolved(notice) => notice,
    })
}

#[derive(Debug)]
pub enum ChoiceError {
    Cancelled,
    Unresolved(String),
}

pub fn choose_typed(
    id: &str,
    inventory: &Catalog,
    interactive: bool,
) -> Result<String, ChoiceError> {
    use std::io::{IsTerminal, Write};
    let Some(reason) = reason(id) else {
        return Ok(id.to_owned());
    };
    let notice = message(id, &reason, inventory.contains_key(id));
    if !interactive || !std::io::stdin().is_terminal() || !std::io::stderr().is_terminal() {
        return Err(ChoiceError::Unresolved(notice));
    }
    eprintln!("{notice}");
    eprint!("Choice [1]: ");
    let _ = std::io::stderr().flush();
    let mut choice = String::new();
    if std::io::stdin()
        .read_line(&mut choice)
        .map_err(|_| ChoiceError::Unresolved(notice.clone()))?
        == 0
    {
        return Err(ChoiceError::Cancelled);
    }
    match choice.trim() {
        "2" => decide(id, inventory, None, true).map_err(ChoiceError::Unresolved),
        "3" => Err(ChoiceError::Cancelled),
        "" | "1" => {
            let candidates: Vec<_> = inventory
                .values()
                .filter(|m| self::reason(&m.id).is_none())
                .collect();
            for (index, model) in candidates.iter().enumerate() {
                eprintln!(
                    "{}. {} [{}; provider pricing {}]",
                    index + 1,
                    model.id,
                    if model.is_free() {
                        "FREE"
                    } else {
                        "PAID/unknown"
                    },
                    model.pricing
                );
            }
            eprint!("Replacement number (no default; empty cancels): ");
            let _ = std::io::stderr().flush();
            choice.clear();
            std::io::stdin()
                .read_line(&mut choice)
                .map_err(|_| ChoiceError::Unresolved(notice.clone()))?;
            if choice.trim().is_empty() {
                return Err(ChoiceError::Cancelled);
            }
            let replacement = choice
                .trim()
                .parse::<usize>()
                .ok()
                .and_then(|n| n.checked_sub(1))
                .and_then(|n| candidates.get(n))
                .map(|m| m.id.as_str());
            decide(id, inventory, replacement, false).map_err(ChoiceError::Unresolved)
        }
        _ => Err(ChoiceError::Unresolved(notice)),
    }
}
