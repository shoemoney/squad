//! A built-in retirement is independent of provider health or ping caches.
use crate::resolver::Catalog;

pub fn reason(id: &str) -> Option<String> {
    let reasons: std::collections::BTreeMap<String, String> =
        serde_json::from_str(include_str!("builtin-retired.json")).ok()?;
    reasons.get(id).cloned()
}

/// Maintained suggestions backed by existing catalog qualification.
/// A similarly named free successor is not evidence of qualification.
pub fn replacement(id: &str) -> Option<&'static str> {
    squad_protocol::roster::REPLACEMENTS
        .iter()
        .find_map(|(retired, target)| (*retired == id).then_some(*target))
}

pub fn message(id: &str, reason: &str, listed: bool) -> String {
    let keep = if listed {
        "2. Keep using it for this run (provider still lists it)\n"
    } else {
        "Keep using it for this run is unavailable: the current provider listing has not confirmed it.\n"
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
    choose_with_proof_limit(id, inventory, interactive, None)
}

/// Saved-roster Keep is an explicit proof consent, with its maximum shown before
/// input. The host must still run and account the proof before committing it.
pub fn choose_with_proof_limit(
    id: &str,
    inventory: &Catalog,
    interactive: bool,
    maximum: Option<f64>,
) -> Result<String, String> {
    use std::io::{IsTerminal, Write};
    let Some(reason) = reason(id) else {
        return Ok(id.to_owned());
    };
    let notice = message(id, &reason, inventory.contains_key(id));
    if !interactive || !std::io::stdin().is_terminal() || !std::io::stderr().is_terminal() {
        return Err(notice);
    }
    eprintln!("{notice}");
    if let Some(model) = inventory.get(id) {
        eprintln!(
            "Current provider price: {} [{}]",
            model.pricing,
            if model.is_free() {
                "FREE"
            } else {
                "PAID/unknown"
            }
        );
    }
    if let Some(maximum) = maximum.filter(|_| inventory.contains_key(id)) {
        eprintln!(
            "Choosing 2 explicitly authorizes four strict proof requests to {id}, up to ${maximum:.6} total, within your daily limit. A failed proof authorizes nothing."
        );
    }
    eprint!("Choice [1]: ");
    let _ = std::io::stderr().flush();
    let mut choice = String::new();
    std::io::stdin()
        .read_line(&mut choice)
        .map_err(|_| notice.clone())?;
    match choice.trim() {
        "2" => decide(id, inventory, None, true),
        "" | "1" => choose_replacement(inventory, &notice),
        _ => Err(notice),
    }
}

/// An unlisted saved model has no Keep option. The default opens model selection.
pub fn choose_missing(id: &str, inventory: &Catalog, interactive: bool) -> Result<String, String> {
    use std::io::{IsTerminal, Write};
    let notice = format!(
        "OpenRouter no longer lists the saved model {id}.\n1. Pick a replacement (recommended, preselected)\n2. Cancel\nRun `squad setup` to choose a replacement in a terminal."
    );
    if !interactive || !std::io::stdin().is_terminal() || !std::io::stderr().is_terminal() {
        return Err(notice);
    }
    eprintln!("{notice}");
    eprint!("Choice [1]: ");
    let _ = std::io::stderr().flush();
    let mut choice = String::new();
    std::io::stdin()
        .read_line(&mut choice)
        .map_err(|_| notice.clone())?;
    match choice.trim() {
        "" | "1" => choose_replacement(inventory, &notice),
        _ => Err(notice),
    }
}

fn choose_replacement(inventory: &Catalog, notice: &str) -> Result<String, String> {
    use std::io::Write;
    let mut choice = String::new();
    let mut candidates: Vec<_> = inventory
        .values()
        .filter(|m| self::reason(&m.id).is_none())
        .collect();
    // The recommended action never preselects a paid replacement for
    // a free seat. Selecting a model always requires another answer.
    candidates.sort_by(|a, b| (!a.is_free(), &a.id).cmp(&(!b.is_free(), &b.id)));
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
    std::io::stdin()
        .read_line(&mut choice)
        .map_err(|_| notice.to_owned())?;
    choice
        .trim()
        .parse::<usize>()
        .ok()
        .and_then(|n| n.checked_sub(1))
        .and_then(|n| candidates.get(n))
        .map(|m| m.id.clone())
        .ok_or_else(|| notice.to_owned())
}

/// Refuse a known retirement before constructing a provider request.
pub fn check(
    id: &str,
    listed: bool,
    permitted: bool,
) -> Result<(), crate::openrouter::TransportError> {
    if !permitted && let Some(reason) = reason(id) {
        return Err(crate::openrouter::TransportError::Failure {
            kind: crate::openrouter::ProviderFailureKind::ModelUnavailable,
            status: None,
            message: message(id, &reason, listed),
            raw: String::new(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod replacement_tests {
    #[test]
    fn suggestions_are_explicit_and_never_qualify_a_free_successor_by_name() {
        assert_eq!(
            super::replacement("openrouter/free"),
            Some("nvidia/nemotron-3.5-super-vl:free")
        );
        assert_eq!(super::replacement("recursive/flint-v1.0:free"), None);
        assert_eq!(super::replacement("unknown/model"), None);
        let hints: serde_json::Value =
            serde_json::from_str(include_str!("builtin-catalog.json")).unwrap();
        let target = super::replacement("openrouter/free").unwrap();
        for role in ["attack", "ballot", "ruling", "revise"] {
            assert_eq!(hints["models"][target]["proven"][role], true);
        }
        assert_eq!(super::replacement("anthropic/claude-opus-latest"), None);
    }
}
