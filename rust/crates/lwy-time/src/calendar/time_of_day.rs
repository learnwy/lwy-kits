//! Validated wall-clock minute offsets within a day (`00:00`..=`24:00`).

use crate::TimeError;
use std::fmt;

/// Minutes in one civil day (`24:00`).
pub const MINUTES_PER_DAY: u16 = 24 * 60;

/// A validated minute-of-day offset (`0..=1440`, where `1440` represents exclusive `24:00`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MinuteOfDay(u16);

impl MinuteOfDay {
    /// Construct from a raw minute count; `1440` (`24:00`) is permitted only when `allow_24_00` is
    /// `true`.
    pub const fn from_minutes(minutes: u16, allow_24_00: bool) -> Result<Self, TimeError> {
        if minutes < MINUTES_PER_DAY || (allow_24_00 && minutes == MINUTES_PER_DAY) {
            Ok(Self(minutes))
        } else {
            Err(TimeError::out_of_range("minute of day"))
        }
    }

    /// Parse `HH:MM` (exactly 5 ASCII bytes); `24:00` is permitted only when `allow_24_00` is
    /// `true`.
    pub fn parse_hh_mm(raw: &str, allow_24_00: bool) -> Result<Self, TimeError> {
        const SHAPE: &str = "HH:MM";
        let bytes = raw.as_bytes();
        if bytes.len() != 5 || bytes[2] != b':' {
            return Err(TimeError::malformed(SHAPE));
        }
        let hour = super::civil::digits(&bytes[0..2]).ok_or(TimeError::malformed(SHAPE))?;
        let minute = super::civil::digits(&bytes[3..5]).ok_or(TimeError::malformed(SHAPE))?;
        if allow_24_00 && hour == 24 && minute == 0 {
            return Ok(Self(MINUTES_PER_DAY));
        }
        if hour >= 24 {
            return Err(TimeError::out_of_range("hour"));
        }
        if minute >= 60 {
            return Err(TimeError::out_of_range("minute"));
        }
        Ok(Self((hour * 60 + minute) as u16))
    }

    /// Whole minutes since `00:00` (`0..=1440`).
    pub const fn as_minutes(self) -> u16 {
        self.0
    }

    /// Whole seconds since `00:00` (`0..=86400`).
    pub const fn as_seconds(self) -> i64 {
        self.0 as i64 * 60
    }
}

impl fmt::Display for MinuteOfDay {
    /// `HH:MM` (`00:00`..=`24:00`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.0 / 60, self.0 % 60)
    }
}
