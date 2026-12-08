//! Setup-only interpretation of explicit provider rate-limit evidence.
use chrono::{DateTime, Local, TimeZone, Utc};
use squad_core::ping::{FailureKind, PingReport};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub(super) struct QuotaNotice {
    pub account_daily: bool,
    pub all_free_blocked: bool,
    pub reset_at: Option<DateTime<Utc>>,
    provider_reset: bool,
    multiple_provider_resets: bool,
    limited_free: usize,
    total_free: usize,
}
impl QuotaNotice {
    pub fn reset_local(&self) -> Option<String> {
        self.reset_in(&Local)
    }
    fn reset_in<T: TimeZone>(&self, zone: &T) -> Option<String>
    where
        T::Offset: std::fmt::Display,
    {
        self.reset_at.map(|at| {
            at.with_timezone(zone)
                .format("%Y-%m-%d %H:%M:%S %:z")
                .to_string()
        })
    }
    pub fn message(&self) -> String {
        let mut message = if self.account_daily {
            "OpenRouter reports that this account's daily free-model quota is exhausted.".to_owned()
        } else {
            format!(
                "{} of {} free models are rate limited right now.",
                self.limited_free, self.total_free
            )
        };
        if self.all_free_blocked {
            message.push_str(" No usable free models responded in this scan.");
        }
        if let Some(local) = self.reset_local() {
            if self.provider_reset {
                let source = if self.multiple_provider_resets {
                    "Latest provider reset"
                } else {
                    "Provider reset"
                };
                message.push_str(&format!(" {source}: {local} local time."));
            } else {
                message.push_str(&format!(
                    " Daily free-model quota reset: {local} local time (00:00 UTC)."
                ));
            }
        } else {
            message.push_str(" The provider did not supply a reset time.");
        }
        message
    }
}

pub(super) fn for_report(report: &PingReport, observed_at: DateTime<Utc>) -> Option<QuotaNotice> {
    let free = report
        .models
        .iter()
        .filter(|result| result.free)
        .map(|result| (result.model.as_str(), result))
        .collect::<BTreeMap<_, _>>();
    let limited = free
        .values()
        .filter(|result| result.failure() == Some(FailureKind::Busy))
        .collect::<Vec<_>>();
    if limited.is_empty() {
        return None;
    }
    let daily = limited
        .iter()
        .filter(|result| {
            let text = result.detail.to_ascii_lowercase();
            squad_protocol::free_quota::is_daily_identifier(&text)
        })
        .collect::<Vec<_>>();
    let known_midnight_policy = daily
        .iter()
        .any(|result| squad_protocol::free_quota::is_daily_identifier(&result.detail));
    let resets = daily
        .iter()
        .filter_map(|result| {
            let value = result
                .detail
                .split("[free-quota-reset-ms=")
                .nth(1)?
                .split(']')
                .next()?;
            let reset = DateTime::<Utc>::from_timestamp_millis(value.parse().ok()?)?;
            (reset > observed_at).then_some(reset)
        })
        .collect::<BTreeSet<_>>();
    let provider_reset = !resets.is_empty();
    let multiple_provider_resets = resets.len() > 1;
    let reset_at = if provider_reset {
        // Several free endpoints can supply slightly different reset times.
        // Use the latest actual public timestamp so the suggested retry does
        // not precede any reported reset; never invent one for plain429s.
        resets.last().copied()
    } else if resets.is_empty() && known_midnight_policy {
        // This named provider quota has the documented midnight-UTC daily
        // window. Ordinary 429s never enter this policy fallback.
        observed_at
            .date_naive()
            .succ_opt()?
            .and_hms_opt(0, 0, 0)
            .map(|at| DateTime::from_naive_utc_and_offset(at, Utc))
    } else {
        None
    };
    let usable_free = free.values().any(|result| {
        result.ok
            && result.price_known
            && result.contest_readiness() != squad_core::ping::readiness::Readiness::NotReady
    });
    Some(QuotaNotice {
        account_daily: !daily.is_empty(),
        all_free_blocked: !usable_free,
        reset_at,
        provider_reset,
        multiple_provider_resets,
        limited_free: limited.len(),
        total_free: free.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use squad_core::ping::PingResult;
    fn report(details: &[(&str, bool)]) -> PingReport {
        PingReport {
            notice: None,
            models: details
                .iter()
                .enumerate()
                .map(|(i, (detail, ok))| PingResult {
                    nick: format!("free{i}"),
                    model: format!("fixture/free{i}"),
                    free: true,
                    price_known: true,
                    ok: *ok,
                    detail: (*detail).into(),
                    response: None,
                    latency_ms: 0,
                    cached_age_seconds: None,
                    readiness: None,
                })
                .collect(),
        }
    }
    fn observed() -> DateTime<Utc> {
        "2026-12-03T23:30:00Z".parse().unwrap()
    }
    #[test]
    fn real_daily_identifiers_exclude_lookalikes() {
        for name in [
            "free-models-per-day",
            "free-models-per-day-high-balance",
            "free-models-per-min",
            "free-models-per-day-high-balance-preview",
            "not-free-models-per-day",
        ] {
            let detail = format!("rate limited; {name}");
            let notice = for_report(&report(&[(&detail, false)]), observed()).unwrap();
            assert_eq!(
                notice.account_daily,
                matches!(
                    name,
                    "free-models-per-day" | "free-models-per-day-high-balance"
                ),
                "{name}"
            );
        }
    }
    #[test]
    fn ordinary_all_free_429s_do_not_invent_daily_account_quota_or_reset() {
        let notice = for_report(
            &report(&[
                ("rate limited; provider busy", false),
                ("rate limited", false),
            ]),
            observed(),
        )
        .unwrap();
        assert!(notice.all_free_blocked && !notice.account_daily);
        assert!(notice.reset_at.is_none());
        assert!(notice.message().contains("did not supply a reset time"));
    }
    #[test]
    fn named_account_daily_quota_uses_explicit_policy_and_formats_local_time() {
        let notice = for_report(
            &report(&[("rate limited; free-models-per-day", false)]),
            observed(),
        )
        .unwrap();
        assert!(notice.account_daily && notice.all_free_blocked);
        assert_eq!(
            notice.reset_at.unwrap().to_rfc3339(),
            "2026-12-04T00:00:00+00:00"
        );
        let zone = chrono::FixedOffset::west_opt(6 * 3600).unwrap();
        assert_eq!(
            notice.reset_in(&zone).as_deref(),
            Some("2026-12-03 18:00:00 -06:00")
        );
        assert!(!notice.provider_reset);
    }
    #[test]
    fn multiple_actual_resets_use_the_latest_public_timestamp_and_show_local_time() {
        let first: DateTime<Utc> = "2026-12-05T04:00:00Z".parse().unwrap();
        let latest: DateTime<Utc> = "2026-12-05T04:03:00Z".parse().unwrap();
        let first_detail = format!(
            "rate limited; free-models-per-day [free-quota-reset-ms={}]",
            first.timestamp_millis()
        );
        let last_detail = format!(
            "rate limited; free-models-per-day [free-quota-reset-ms={}]",
            latest.timestamp_millis()
        );
        let notice = for_report(
            &report(&[(&first_detail, false), (&last_detail, false)]),
            observed(),
        )
        .unwrap();
        assert!(notice.account_daily && notice.all_free_blocked && notice.provider_reset);
        assert_eq!(notice.reset_at, Some(latest));
        assert_eq!(
            notice
                .reset_in(&chrono::FixedOffset::west_opt(6 * 3600).unwrap())
                .as_deref(),
            Some("2026-12-04 22:03:00 -06:00")
        );
        let message = notice.message();
        assert!(
            message.contains("daily")
                && message.contains("Latest provider reset")
                && message.contains("local time")
        );
        assert!(!message.contains("did not supply a reset time"));
    }

    #[test]
    fn actual_reset_evidence_overrides_policy_and_one_usable_free_model_prevents_empty_claim() {
        let reset: DateTime<Utc> = "2026-12-05T04:00:00Z".parse().unwrap();
        let detail = format!(
            "rate limited; free-models-per-day [free-quota-reset-ms={}]",
            reset.timestamp_millis()
        );
        let notice =
            for_report(&report(&[(&detail, false), ("answered", true)]), observed()).unwrap();
        assert!(notice.account_daily && !notice.all_free_blocked && notice.provider_reset);
        assert_eq!(notice.reset_at, Some(reset));
        assert!(!notice.message().contains("No usable free"));
    }
}
