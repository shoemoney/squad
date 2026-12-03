//! Wall-clock conversion with explicit range errors instead of Chrono's panicking `now`.
use chrono::{Datelike, Local, TimeZone};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockError;
impl std::fmt::Display for ClockError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(
            "System clock is outside the supported calendar range; correct the clock and retry",
        )
    }
}
impl std::error::Error for ClockError {}

/// Leave a calendar year of headroom for timezone conversion and short deadlines.
pub fn from_system_time(time: SystemTime) -> Result<crate::DateTime, ClockError> {
    let (seconds, nanos) = match time.duration_since(UNIX_EPOCH) {
        Ok(elapsed) => (
            i64::try_from(elapsed.as_secs()).map_err(|_| ClockError)?,
            elapsed.subsec_nanos(),
        ),
        Err(error) => {
            let elapsed = error.duration();
            let seconds = i64::try_from(elapsed.as_secs())
                .ok()
                .and_then(i64::checked_neg)
                .ok_or(ClockError)?;
            if elapsed.subsec_nanos() == 0 {
                (seconds, 0)
            } else {
                (
                    seconds.checked_sub(1).ok_or(ClockError)?,
                    1_000_000_000_u32.saturating_sub(elapsed.subsec_nanos()),
                )
            }
        }
    };
    let date = chrono::DateTime::from_timestamp(seconds, nanos).ok_or(ClockError)?;
    if !(2..=9998).contains(&date.year()) {
        return Err(ClockError);
    }
    Ok(date)
}

pub fn try_now() -> Result<crate::DateTime, ClockError> {
    from_system_time(SystemTime::now())
}

/// Infallible event/diagnostic APIs use the epoch if the host clock is unusable.
/// Durable commit and writer admission must use `try_now` and return its error.
pub fn now() -> crate::DateTime {
    try_now().unwrap_or(chrono::DateTime::UNIX_EPOCH)
}

/// Keep local-day accounting semantics while avoiding Local::now's panicking UTC read.
pub fn local_now() -> chrono::DateTime<Local> {
    // The bounded UTC calendar leaves room for any legal fixed timezone offset.
    Local.from_utc_datetime(&now().naive_utc())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use std::time::Duration;

    #[test]
    fn clock_conversion_preserves_both_sides_of_the_epoch() {
        for (time, seconds, nanos) in [
            (UNIX_EPOCH, 0, 0),
            (UNIX_EPOCH - Duration::from_nanos(1), -1, 999_999_999),
            (UNIX_EPOCH - Duration::from_secs(1), -1, 0),
            (UNIX_EPOCH + Duration::from_nanos(1), 0, 1),
        ] {
            let date = from_system_time(time).expect("representable clock");
            assert_eq!(date.timestamp(), seconds);
            assert_eq!(date.timestamp_subsec_nanos(), nanos);
        }
    }

    #[test]
    fn extreme_calendars_return_an_actionable_error() {
        for year in [1, 9999, 10000] {
            let date = Utc.with_ymd_and_hms(year, 1, 1, 0, 0, 0).unwrap();
            let time: SystemTime = date.into();
            let error = from_system_time(time).expect_err("unsupported clock");
            assert!(error.to_string().contains("correct the clock"));
        }
        for year in [2, 1969, 9998] {
            let date = Utc.with_ymd_and_hms(year, 1, 1, 0, 0, 0).unwrap();
            assert_eq!(from_system_time(date.into()).unwrap(), date);
        }
    }
}
