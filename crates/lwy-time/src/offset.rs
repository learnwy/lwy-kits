//! A fixed UTC offset and its configuration text.
//!
//! The accepted text is the union of what configuration files and command flags have used,
//! limited to real offsets (within ±14:00):
//!
//! - UTC: `Z`, `z`, `UTC` (any case), `0`
//! - `[sign] H`, `[sign] HH`, `[sign] HHMM`, `[sign] H:MM`, `[sign] HH:MM`
//!
//! The sign is `+` (east) or `-` (west); without one the offset is east. Hours run 0–14 and
//! minutes 00–59, and the whole offset is at most 14:00 either way. Surrounding whitespace is
//! ignored. [`Display`](std::fmt::Display) writes `±HH:MM` (`+08:00`, `-05:30`, `+00:00`).

use std::fmt;
use std::str::FromStr;

use crate::TimeError;

const SHAPE: &str = "UTC offset";
/// The largest real offset (UTC+14:00, Line Islands; the westmost is UTC-12:00).
const MAX_TEXT_SECONDS: i32 = 14 * 3_600;

/// A fixed offset from UTC, east positive, below 26 hours in magnitude.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct UtcOffset {
    seconds: i32,
}

impl UtcOffset {
    /// UTC itself.
    pub const UTC: Self = Self { seconds: 0 };

    /// An offset of `minutes` minutes east of UTC.
    pub fn from_minutes(minutes: i32) -> Result<Self, TimeError> {
        Self::from_seconds(minutes.saturating_mul(60))
    }

    /// An offset of `seconds` seconds east of UTC.
    pub fn from_seconds(seconds: i32) -> Result<Self, TimeError> {
        if seconds.unsigned_abs() >= 26 * 3_600 {
            return Err(TimeError::out_of_range(SHAPE));
        }
        Ok(Self { seconds })
    }

    /// The offset in seconds, east positive.
    pub const fn seconds(self) -> i32 {
        self.seconds
    }

    /// The offset in whole minutes, east positive (any leftover seconds are dropped).
    pub const fn minutes(self) -> i32 {
        self.seconds / 60
    }

    /// Parse offset text in the grammar the module documents (`+08:00`, `-0530`, `8`, `Z`).
    pub fn parse(text: &str) -> Result<Self, TimeError> {
        let text = text.trim();
        if text == "0" || text.eq_ignore_ascii_case("z") || text.eq_ignore_ascii_case("utc") {
            return Ok(Self::UTC);
        }
        let (sign, magnitude) = match text.as_bytes().first() {
            Some(b'-') => (-1, &text[1..]),
            Some(b'+') => (1, &text[1..]),
            _ => (1, text),
        };
        if !magnitude.is_ascii() {
            return Err(TimeError::malformed(SHAPE));
        }
        let (hours, minutes) = match magnitude.split_once(':') {
            Some((hours, minutes)) if (1..=2).contains(&hours.len()) && minutes.len() == 2 => {
                (hours, minutes)
            }
            Some(_) => return Err(TimeError::malformed(SHAPE)),
            None => match magnitude.len() {
                1 | 2 => (magnitude, "00"),
                4 => magnitude.split_at(2),
                _ => return Err(TimeError::malformed(SHAPE)),
            },
        };
        let hours = digits(hours)?;
        let minutes = digits(minutes)?;
        if minutes > 59 {
            return Err(TimeError::out_of_range(SHAPE));
        }
        let seconds = hours * 3_600 + minutes * 60;
        if seconds > MAX_TEXT_SECONDS {
            return Err(TimeError::out_of_range(SHAPE));
        }
        Ok(Self {
            seconds: sign * seconds,
        })
    }
}

fn digits(text: &str) -> Result<i32, TimeError> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(TimeError::malformed(SHAPE));
    }
    text.parse().map_err(|_| TimeError::malformed(SHAPE))
}

impl FromStr for UtcOffset {
    type Err = TimeError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse(text)
    }
}

impl fmt::Display for UtcOffset {
    /// `±HH:MM`, with `:SS` only when the offset is not a whole minute.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.seconds < 0 { '-' } else { '+' };
        let magnitude = self.seconds.unsigned_abs();
        let (hours, minutes, seconds) = (magnitude / 3_600, magnitude % 3_600 / 60, magnitude % 60);
        write!(f, "{sign}{hours:02}:{minutes:02}")?;
        if seconds != 0 {
            write!(f, ":{seconds:02}")?;
        }
        Ok(())
    }
}
