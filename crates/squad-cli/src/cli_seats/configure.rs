//! Syntax-only seat and pin parsing. File contents are checked at load/use time.
use super::{
    CliKind, CliSettings, Effort, FailurePolicy, Pin, SeatMap, kinds::valid_model, member_seat,
};
use crate::config::{ConfigError, Member, yolo_truthy};
use std::{collections::BTreeMap, path::PathBuf, time::Duration};
#[derive(Clone, Copy, Debug, Default)]
pub struct LaunchLimits {
    pub off: bool,
    pub cap: Option<u64>,
}
pub fn is_seat_key(key: &str) -> bool {
    matches!(
        key,
        "SQUAD_LEADER_SEAT"
            | "SQUAD_DEBATE_SEAT_A"
            | "SQUAD_DEBATE_SEAT_B"
            | "SQUAD_DEBATE_SEAT_JUDGE"
            | "SQUAD_SEATS_OFF"
    ) || key.starts_with("SQUAD_SEAT_")
        || key.starts_with("SQUAD_CLI_")
}
pub fn parse(
    values: &BTreeMap<String, String>,
    members: &[Member],
    limits: LaunchLimits,
) -> Result<(SeatMap, CliSettings), Vec<ConfigError>> {
    let mut seats = SeatMap::new();
    let mut cli = CliSettings::default();
    let mut errors = Vec::new();
    for (key, value) in values {
        let seat = match key.as_str() {
            "SQUAD_LEADER_SEAT" => Some("leader".to_string()),
            "SQUAD_DEBATE_SEAT_A" => Some("debate_a".to_string()),
            "SQUAD_DEBATE_SEAT_B" => Some("debate_b".to_string()),
            "SQUAD_DEBATE_SEAT_JUDGE" => Some("debate_judge".to_string()),
            _ => key
                .strip_prefix("SQUAD_SEAT_")
                .map(|s| member_seat(&s.to_ascii_lowercase())),
        };
        if let Some(seat) = seat {
            if let Some(nick) = seat.strip_prefix("member:")
                && !members.iter().any(|m| m.nick == nick)
            {
                errors.push(ConfigError::BadSeat(
                    key.clone(),
                    members.iter().map(|m| m.nick.clone()).collect(),
                ));
                continue;
            }
            match value.trim() {
                "" | "openrouter" => {}
                v => match CliKind::parse(v) {
                    Some(kind) => {
                        seats.insert(seat, kind);
                    }
                    None => errors.push(ConfigError::UnknownCli(key.clone())),
                },
            }
        }
    }
    let get = |key: &str| values.get(key).map(|v| v.trim()).filter(|v| !v.is_empty());
    let mut number = |key: &str, default: u64| {
        get(key).map_or(default, |v| {
            v.parse::<u64>().unwrap_or_else(|_| {
                errors.push(ConfigError::CliSetting(key.into()));
                default
            })
        })
    };
    cli.daily_max_calls =
        number("SQUAD_CLI_DAILY_MAX_CALLS", 200).min(limits.cap.unwrap_or(u64::MAX));
    cli.timeout = Duration::from_secs(number("SQUAD_CLI_TIMEOUT_SECS", 1800).clamp(60, 1800));
    cli.max_prompt_bytes = number("SQUAD_CLI_MAX_PROMPT_BYTES", 16 * 1024 * 1024)
        .try_into()
        .unwrap_or(usize::MAX);
    for (key, slot) in [
        ("SQUAD_CLI_REVIEW_EFFORT", &mut cli.review_effort),
        (
            "SQUAD_CLI_REVIEW_LEADER_EFFORT",
            &mut cli.review_leader_effort,
        ),
    ] {
        if let Some(value) = get(key) {
            *slot = Effort::parse(value);
            if slot.is_none() {
                errors.push(ConfigError::CliSetting(key.into()));
            }
        }
    }
    cli.off = limits.off || get("SQUAD_SEATS_OFF").is_some_and(yolo_truthy);
    cli.keep_workspace = get("SQUAD_CLI_KEEP_WORKSPACE").is_some_and(yolo_truthy);
    cli.on_failure = match get("SQUAD_CLI_ON_FAILURE") {
        None | Some("ask") => FailurePolicy::Ask,
        Some("fail") => FailurePolicy::Fail,
        Some("openrouter") => FailurePolicy::OpenRouter,
        Some("fallbacks") => FailurePolicy::Fallbacks,
        Some(_) => {
            errors.push(ConfigError::CliSetting("SQUAD_CLI_ON_FAILURE".into()));
            FailurePolicy::Ask
        }
    };
    match admitted_env(get("SQUAD_CLI_ENV_PASS").unwrap_or(""), &[]) {
        Ok(names) => cli.env_pass = names,
        Err(()) => errors.push(ConfigError::CliSetting("SQUAD_CLI_ENV_PASS".into())),
    }
    let valid = valid_cli_keys();
    for key in values.keys().filter(|k| k.starts_with("SQUAD_CLI_")) {
        if !valid.contains(key) {
            let nearest = valid
                .iter()
                .min_by_key(|v| (edit_distance(key, v), !v.starts_with(key)))
                .unwrap();
            errors.push(ConfigError::UnknownCliKey(key.clone(), nearest.clone()));
        }
    }
    for kind in CliKind::ALL {
        let prefix = format!("SQUAD_CLI_{}_", kind.env_name());
        let field = |s: &str| get(&format!("{prefix}{s}"));
        if let Some(bin) = field("BIN")
            && !std::path::Path::new(bin).is_absolute()
        {
            errors.push(ConfigError::CliBin(format!("{prefix}BIN")));
        }
        if let Some(interp) = field("INTERP")
            && !std::path::Path::new(interp).is_absolute()
        {
            errors.push(ConfigError::CliBin(format!("{prefix}INTERP")));
        }
        if field("MODEL").is_some() {
            let model = values
                .get(&format!("{prefix}MODEL"))
                .map(String::as_str)
                .unwrap_or_default();
            if valid_model(model) {
                cli.models.insert(kind, model.into());
            } else {
                errors.push(ConfigError::CliModel(format!("{prefix}MODEL")));
            }
        }
        if let Some(n) = field("CONCURRENCY") {
            match n.parse::<u8>() {
                Ok(n) if (1..=4).contains(&n) => {
                    cli.concurrency
                        .insert(kind, CliKind::resolved_concurrency(n, kind.rotating()));
                }
                _ => errors.push(ConfigError::CliSetting(format!("{prefix}CONCURRENCY"))),
            }
        }
        if let Some(n) = field("MAX_PROMPT_TOKENS") {
            match n.parse::<u64>() {
                Ok(n) if n > 0 => {
                    cli.token_limits
                        .insert(kind, n.min(kind.prompt_token_limit()));
                }
                _ => errors.push(ConfigError::CliSetting(format!(
                    "{prefix}MAX_PROMPT_TOKENS"
                ))),
            }
        }
        if let Some(p) = field("PROVEN") {
            let parts: Vec<_> = p.split(':').collect();
            if parts.len() == 4
                && !parts[0].is_empty()
                && is_hash(parts[1])
                && parts[2..].iter().all(|p| p.is_empty() || is_hash(p))
            {
                cli.proven.insert(kind, p.into());
            } else {
                errors.push(ConfigError::CliSetting(format!("{prefix}PROVEN")));
            }
        }
        for key in ["SHA256", "RUNTIME_SHA256", "INTERP_SHA256"] {
            if let Some(hash) = field(key)
                && !is_hash(hash)
            {
                errors.push(ConfigError::CliSetting(format!("{prefix}{key}")));
            }
        }
        if let (Some(bin), Some(hash), Some(version)) =
            (field("BIN"), field("SHA256"), field("VERSION"))
        {
            let bin = PathBuf::from(bin);
            let runtime = field("RUNTIME_SHA256").map(str::to_owned);
            let interp = field("INTERP").map(PathBuf::from);
            let ih = field("INTERP_SHA256").map(str::to_owned);
            // Suffix completeness is syntax-only; load/use checks extensionless headers.
            let script = bin
                .extension()
                .is_some_and(|e| matches!(e.to_str(), Some("js" | "mjs" | "cjs" | "py" | "sh")));
            if (!script || interp.is_some() && ih.is_some())
                && (!kind.requires_runtime_pin(&bin) || runtime.is_some())
                && (interp.is_some() == ih.is_some())
            {
                cli.pins.insert(
                    kind,
                    Pin {
                        bin,
                        sha256: hash.into(),
                        version: version.into(),
                        runtime_sha256: runtime,
                        interp,
                        interp_sha256: ih,
                    },
                );
            }
        }
    }
    if errors.is_empty() {
        Ok((seats, cli))
    } else {
        Err(errors)
    }
}
pub fn is_hash(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Phase 1's reviewed list is empty. Only explicitly reviewed names can be admitted.
pub(crate) fn admitted_env(value: &str, reviewed: &[&str]) -> Result<Vec<String>, ()> {
    value
        .split(',')
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(|name| {
            if reviewed.contains(&name) {
                Ok(name.to_owned())
            } else {
                Err(())
            }
        })
        .collect()
}
fn valid_cli_keys() -> Vec<String> {
    let mut keys: Vec<String> = [
        "ON_FAILURE",
        "DAILY_MAX_CALLS",
        "TIMEOUT_SECS",
        "MAX_PROMPT_BYTES",
        "ENV_PASS",
        "KEEP_WORKSPACE",
        "REVIEW_EFFORT",
        "REVIEW_LEADER_EFFORT",
    ]
    .iter()
    .map(|s| format!("SQUAD_CLI_{s}"))
    .collect();
    for kind in CliKind::ALL {
        for field in [
            "BIN",
            "SHA256",
            "VERSION",
            "RUNTIME_SHA256",
            "INTERP",
            "INTERP_SHA256",
            "PROVEN",
            "MODEL",
            "CONCURRENCY",
            "MAX_PROMPT_TOKENS",
        ] {
            keys.push(format!("SQUAD_CLI_{}_{field}", kind.env_name()));
        }
    }
    keys
}
fn edit_distance(a: &str, b: &str) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.bytes().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, y) in b.bytes().enumerate() {
            let old = row[j + 1];
            row[j + 1] = (diagonal + usize::from(x != y))
                .min(row[j] + 1)
                .min(old + 1);
            diagonal = old;
        }
    }
    row[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn review_efforts_accept_three_values_and_refuse_the_rest_with_guidance() {
        let read = |key: &str, value: &str| {
            parse(
                &BTreeMap::from([(key.into(), value.into())]),
                &[],
                LaunchLimits::default(),
            )
        };
        for key in ["SQUAD_CLI_REVIEW_EFFORT", "SQUAD_CLI_REVIEW_LEADER_EFFORT"] {
            assert!(is_seat_key(key), "a launch .env must not set {key}");
            for value in ["low", "medium", "high"] {
                let (_, cli) = read(key, value).unwrap();
                let (own, other) = if key == "SQUAD_CLI_REVIEW_EFFORT" {
                    (cli.review_effort, cli.review_leader_effort)
                } else {
                    (cli.review_leader_effort, cli.review_effort)
                };
                assert_eq!(own.map(Effort::as_str), Some(value), "{key}");
                assert_eq!(other, None, "{key}");
            }
            let (_, cli) = read(key, "").unwrap();
            assert!(cli.review_effort.is_none() && cli.review_leader_effort.is_none());
            for value in ["xhigh", "max", "none", "HIGH", "hgih"] {
                let error = read(key, value).unwrap_err()[0].to_string();
                assert!(error.starts_with(key), "{error}");
                assert!(error.contains("low, medium, high"), "{error}");
                assert!(error.contains("remove the line"), "{error}");
            }
        }
    }
    #[test]
    fn muse_prompt_limit_can_only_lower_the_proven_cap() {
        for (requested, expected) in [("100000", 60_000), ("60000", 60_000), ("4096", 4096)] {
            let values =
                BTreeMap::from([("SQUAD_CLI_MUSE_MAX_PROMPT_TOKENS".into(), requested.into())]);
            let (_, settings) = parse(&values, &[], LaunchLimits::default()).unwrap();
            assert_eq!(settings.token_limits[&CliKind::Muse], expected);
        }
    }
    #[test]
    fn claude_prompt_limit_can_only_lower_the_proven_cap() {
        for requested in [240_000, 120_000, 4096] {
            let values = BTreeMap::from([(
                "SQUAD_CLI_CLAUDE_MAX_PROMPT_TOKENS".into(),
                requested.to_string(),
            )]);
            let (_, settings) = parse(&values, &[], LaunchLimits::default()).unwrap();
            assert_eq!(
                settings.token_limits[&CliKind::Claude],
                requested.min(CliKind::Claude.prompt_token_limit())
            );
        }
    }
    #[test]
    fn reviewed_pass_through_admits_only_reviewed_names() {
        assert_eq!(
            admitted_env("SQUAD_TEST_REVIEWED", &["SQUAD_TEST_REVIEWED"]),
            Ok(vec!["SQUAD_TEST_REVIEWED".into()])
        );
        for value in ["NODE_OPTIONS", "SQUAD_TEST_REVIEWED,NODE_OPTIONS"] {
            assert!(admitted_env(value, &["SQUAD_TEST_REVIEWED"]).is_err());
        }
        assert!(admitted_env("SQUAD_TEST_REVIEWED", &[]).is_err());
    }
}
