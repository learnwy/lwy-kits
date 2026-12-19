//! RFC 3339 timestamps.
//!
//! Formatting is always UTC with a `Z` suffix, at second (`2026-07-22T15:06:54Z`) or millisecond
//! (`2026-07-22T15:06:54.123Z`, the shape of JavaScript's `toISOString`) precision. Parsing accepts
//! the full RFC 3339 `date-time`: a `T`/`t` separator, any fraction (up to nanoseconds kept), and
//! `Z`/`z` or a `±HH:MM` offset. A leap second (`:60`) reads as the last nanosecond of its minute.

use crate::calendar::civil::digits;
use crate::{
    CivilDate, DateTime, SECONDS_PER_DAY, TimeError, UtcOffset, unix_millis, unix_seconds,
};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const SHAPE: &str = "RFC 3339";

/// A parsed instant: whole Unix seconds (floor) and the nanoseconds past them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UnixTime {
    /// Seconds since the Unix epoch, negative before it.
    pub seconds: i64,
    /// Nanoseconds past `seconds`, 0–999 999 999.
    pub nanos: u32,
}

impl UnixTime {
    /// Milliseconds since the Unix epoch (floor).
    pub fn unix_millis(self) -> i64 {
        self.seconds * 1_000 + i64::from(self.nanos / 1_000_000)
    }

    /// The instant as a `SystemTime`.
    pub fn to_system_time(self) -> SystemTime {
        let nanos = Duration::from_nanos(u64::from(self.nanos));
        let whole = Duration::from_secs(self.seconds.unsigned_abs());
        if self.seconds >= 0 {
            UNIX_EPOCH + whole + nanos
        } else {
            UNIX_EPOCH - whole + nanos
        }
    }
}

/// `YYYY-MM-DDTHH:MM:SSZ` for Unix second `seconds`.
pub fn format_unix_seconds(seconds: i64) -> String {
    format_unix_seconds_at(seconds, UtcOffset::UTC)
}

/// `YYYY-MM-DDTHH:MM:SS` with the RFC 3339 offset suffix (`Z` at UTC, else `±HH:MM`), rendered
/// at `offset` rather than UTC. The parsed instant stays the same; only its wall-clock
/// presentation changes.
#[must_use]
pub fn format_unix_seconds_at(seconds: i64, offset: UtcOffset) -> String {
    let at = DateTime::from_unix_seconds(seconds, offset);
    format!(
        "{}T{:02}:{:02}:{:02}{}",
        at.date(),
        at.hour(),
        at.minute(),
        at.second(),
        offset_suffix(offset)
    )
}

/// The RFC 3339 offset suffix: `Z` for UTC, else `±HH:MM`.
#[must_use]
pub fn offset_suffix(offset: UtcOffset) -> String {
    let mins = offset.minutes();
    if mins == 0 {
        return "Z".to_owned();
    }
    let sign = if mins < 0 { '-' } else { '+' };
    let magnitude = mins.unsigned_abs();
    format!("{sign}{:02}:{:02}", magnitude / 60, magnitude % 60)
}

/// `YYYY-MM-DDTHH:MM:SS.mmmZ` for Unix millisecond `millis`.
pub fn format_unix_millis(millis: i64) -> String {
    let at = DateTime::from_unix_millis(millis, UtcOffset::UTC);
    format!(
        "{}T{:02}:{:02}:{:02}.{:03}Z",
        at.date(),
        at.hour(),
        at.minute(),
        at.second(),
        at.millisecond()
    )
}

/// `YYYY-MM-DDTHH:MM:SSZ` for an instant (the epoch for an instant before it).
pub fn format_rfc3339_seconds(at: SystemTime) -> String {
    format_unix_seconds(unix_seconds(at))
}

/// `YYYY-MM-DDTHH:MM:SS.mmmZ` for an instant (the epoch for an instant before it).
pub fn format_rfc3339_millis(at: SystemTime) -> String {
    format_unix_millis(i64::try_from(unix_millis(at)).unwrap_or(i64::MAX))
}

/// Parse an RFC 3339 `date-time` with any offset into a UTC instant.
pub fn parse_rfc3339(text: &str) -> Result<UnixTime, TimeError> {
    let bytes = text.as_bytes();
    if bytes.len() < 20 || !matches!(bytes[10], b'T' | b't') {
        return Err(TimeError::malformed(SHAPE));
    }
    let date = CivilDate::parse(&text[..10]).map_err(|error| match error {
        TimeError::Malformed { .. } => TimeError::malformed(SHAPE),
        other => other,
    })?;
    if bytes[13] != b':' || bytes[16] != b':' {
        return Err(TimeError::malformed(SHAPE));
    }
    let hour = two_digits(&bytes[11..13])?;
    let minute = two_digits(&bytes[14..16])?;
    let second = two_digits(&bytes[17..19])?;
    if hour > 23 {
        return Err(TimeError::out_of_range("hour"));
    }
    if minute > 59 {
        return Err(TimeError::out_of_range("minute"));
    }
    if second > 60 {
        return Err(TimeError::out_of_range("second"));
    }
    let mut rest = &bytes[19..];
    let mut nanos = 0u32;
    if let Some((b'.', fraction)) = rest.split_first() {
        let len = fraction.iter().take_while(|b| b.is_ascii_digit()).count();
        if len == 0 {
            return Err(TimeError::malformed(SHAPE));
        }
        let kept = &fraction[..len.min(9)];
        nanos = digits(kept).ok_or(TimeError::malformed(SHAPE))? * 10u32.pow(9 - kept.len() as u32);
        rest = &fraction[len..];
    }
    let offset_seconds = parse_offset(rest)?;
    let (second, nanos) = if second == 60 {
        (59, 999_999_999)
    } else {
        (second, nanos)
    };
    let local = date.to_days() * SECONDS_PER_DAY + i64::from(hour * 3_600 + minute * 60 + second);
    Ok(UnixTime {
        seconds: local - i64::from(offset_seconds),
        nanos,
    })
}

fn parse_offset(rest: &[u8]) -> Result<i32, TimeError> {
    match rest {
        [b'Z' | b'z'] => Ok(0),
        [sign @ (b'+' | b'-'), h1, h2, b':', m1, m2] => {
            let hours = two_digits(&[*h1, *h2])?;
            let minutes = two_digits(&[*m1, *m2])?;
            if hours > 23 || minutes > 59 {
                return Err(TimeError::out_of_range("UTC offset"));
            }
            let magnitude = (hours * 3_600 + minutes * 60) as i32;
            Ok(if *sign == b'-' { -magnitude } else { magnitude })
        }
        _ => Err(TimeError::malformed(SHAPE)),
    }
}

fn two_digits(bytes: &[u8]) -> Result<u32, TimeError> {
    digits(bytes).ok_or(TimeError::malformed(SHAPE))
}
