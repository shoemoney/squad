//! Wall-clock conversion with explicit range errors instead of Chrono's panicking `now`.
#[cfg(not(unix))]
use chrono::TimeZone;
use chrono::{Datelike, FixedOffset, Offset};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockError;
impl std::fmt::Display for ClockError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(
            "System clock or timezone is outside the supported range; correct the clock or timezone and retry",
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

/// Resolve local accounting days without Chrono's infallible timezone conversion.
pub fn try_local_now() -> Result<chrono::DateTime<FixedOffset>, ClockError> {
    let utc = try_now()?;
    #[cfg(unix)]
    {
        static CACHE: std::sync::OnceLock<std::sync::Mutex<Option<LocalZoneCache>>> =
            std::sync::OnceLock::new();
        let mut cache = CACHE
            .get_or_init(|| std::sync::Mutex::new(None))
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        cached_local_at(
            &mut cache,
            utc,
            std::env::var_os("TZ"),
            std::time::Instant::now(),
        )
    }
    #[cfg(not(unix))]
    {
        // Windows obtains its offset from the OS, rather than a user-supplied TZif file.
        Ok(chrono::Local
            .from_utc_datetime(&utc.naive_utc())
            .fixed_offset())
    }
}

// Cache parsing (including typed failures) for one second, like Chrono's local
// resolver. Resolve each timestamp against its transitions, so DST stays exact.
// A changed TZ value takes effect immediately; file changes refresh within one second.
#[cfg(unix)]
struct LocalZoneCache {
    source: Option<std::ffi::OsString>,
    checked_at: std::time::Instant,
    zone: Result<tz::TimeZone, ClockError>,
}
#[cfg(unix)]
fn cached_local_at(
    cache: &mut Option<LocalZoneCache>,
    utc: crate::DateTime,
    source: Option<std::ffi::OsString>,
    now: std::time::Instant,
) -> Result<chrono::DateTime<FixedOffset>, ClockError> {
    let refresh = cache.as_ref().is_none_or(|cached| {
        cached.source != source
            || now.saturating_duration_since(cached.checked_at) >= std::time::Duration::from_secs(1)
    });
    if refresh {
        let settings = tz::timezone::TimeZoneSettings::new(
            tz::timezone::TimeZoneSettings::DEFAULT_DIRECTORIES,
            bounded_timezone_file,
        );
        let zone = match source.as_deref() {
            Some(value) if value.is_empty() => Ok(tz::TimeZone::utc()),
            Some(value) => value
                .to_str()
                .ok_or(ClockError)
                .and_then(|value| settings.parse_posix_tz(value).map_err(|_| ClockError)),
            None => settings.parse_local().map_err(|_| ClockError),
        };
        *cache = Some(LocalZoneCache {
            source,
            checked_at: now,
            zone,
        });
    }
    let zone = cache
        .as_ref()
        .ok_or(ClockError)?
        .zone
        .as_ref()
        .map_err(|_| ClockError)?;
    local_at(utc, zone)
}

#[cfg(unix)]
fn bounded_timezone_file(path: &str) -> Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>> {
    use std::io::Read;
    const MAX_TIMEZONE_BYTES: u64 = 1024 * 1024;
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(MAX_TIMEZONE_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_TIMEZONE_BYTES as usize {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Timezone file is too large",
        )
        .into());
    }
    Ok(bytes)
}

#[cfg(unix)]
fn local_at(
    utc: crate::DateTime,
    zone: &tz::TimeZone,
) -> Result<chrono::DateTime<FixedOffset>, ClockError> {
    let offset = zone
        .find_local_time_type(utc.timestamp())
        .map_err(|_| ClockError)?
        .ut_offset();
    let offset = FixedOffset::east_opt(offset).ok_or(ClockError)?;
    Ok(utc.with_timezone(&offset))
}

/// Infallible diagnostics use UTC when the clock or timezone is damaged.
/// Writer admission checks `try_local_now` before accounting or durable mutation.
pub fn local_now() -> chrono::DateTime<FixedOffset> {
    try_local_now().unwrap_or_else(|_| now().with_timezone(&chrono::Utc.fix()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};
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
    #[cfg(unix)]
    #[test]
    fn timezone_offsets_and_corrupted_files_return_errors_without_panicking() {
        let utc = chrono::DateTime::UNIX_EPOCH;
        for offset in [-100_000, -86_400, 86_400, 100_000, i32::MAX] {
            let zone = tz::TimeZone::fixed(offset).unwrap();
            assert!(local_at(utc, &zone).is_err(), "offset {offset}");
        }
        for offset in [-86_399, 0, 86_399] {
            let zone = tz::TimeZone::fixed(offset).unwrap();
            let local = local_at(utc, &zone).unwrap();
            assert_eq!(local.offset().local_minus_utc(), offset);
            assert_eq!(local.timestamp(), 0);
        }
        for bytes in [&b""[..], &b"TZif"[..], &[0xff; 44][..]] {
            assert!(tz::TimeZone::from_tz_data(bytes).is_err());
        }
        let file = tempfile::NamedTempFile::new().unwrap();
        file.as_file().set_len(1024 * 1024 + 1).unwrap();
        let error = bounded_timezone_file(file.path().to_str().unwrap()).unwrap_err();
        assert!(error.to_string().contains("Timezone file is too large"));
    }
    #[cfg(unix)]
    #[test]
    fn timezone_cache_preserves_hot_path_and_refreshes_file_or_environment_changes() {
        fn file_bytes(offset: i32) -> Vec<u8> {
            let mut bytes = b"TZif".to_vec();
            bytes.extend([0; 16]);
            for value in [0_i32, 0, 0, 0, 1, 4] {
                bytes.extend(value.to_be_bytes());
            }
            bytes.extend(offset.to_be_bytes());
            bytes.extend([0, 0]);
            bytes.extend(b"FIX\0");
            bytes
        }
        let file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(file.path(), file_bytes(0)).unwrap();
        let source = Some(file.path().as_os_str().to_owned());
        let now = std::time::Instant::now();
        let utc = chrono::DateTime::UNIX_EPOCH;
        let mut cache = None;
        let first = cached_local_at(&mut cache, utc, source.clone(), now).unwrap();
        assert_eq!(first.offset().local_minus_utc(), 0);
        std::fs::write(file.path(), file_bytes(3600)).unwrap();
        let hot = cached_local_at(&mut cache, utc, source.clone(), now).unwrap();
        assert_eq!(hot.offset().local_minus_utc(), 0);
        let refreshed = cached_local_at(
            &mut cache,
            utc,
            source.clone(),
            now + std::time::Duration::from_secs(1),
        )
        .unwrap();
        assert_eq!(refreshed.offset().local_minus_utc(), 3600);
        std::fs::write(file.path(), b"broken").unwrap();
        assert!(
            cached_local_at(
                &mut cache,
                utc,
                source,
                now + std::time::Duration::from_secs(2)
            )
            .is_err()
        );
        let repaired = cached_local_at(
            &mut cache,
            utc,
            Some("UTC0".into()),
            now + std::time::Duration::from_secs(2),
        )
        .unwrap();
        assert_eq!(repaired.offset().local_minus_utc(), 0);
    }
}
