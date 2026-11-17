//! Wall-clock components of an instant at a fixed UTC offset.

use crate::{CivilDate, SECONDS_PER_DAY, UtcOffset};

/// The calendar date and time of day an instant shows on a clock at some offset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DateTime {
    date: CivilDate,
    second_of_day: u32,
    millisecond: u16,
}

impl DateTime {
    /// The wall clock at `offset` for Unix second `seconds`.
    pub fn from_unix_seconds(seconds: i64, offset: UtcOffset) -> Self {
        Self::from_unix_millis(seconds.saturating_mul(1_000), offset)
    }

    /// The wall clock at `offset` for Unix millisecond `millis`.
    pub fn from_unix_millis(millis: i64, offset: UtcOffset) -> Self {
        let local = millis.saturating_add(i64::from(offset.seconds()) * 1_000);
        let seconds = local.div_euclid(1_000);
        Self {
            date: CivilDate::from_unix_seconds(seconds),
            second_of_day: seconds.rem_euclid(SECONDS_PER_DAY) as u32,
            millisecond: local.rem_euclid(1_000) as u16,
        }
    }

    /// The calendar date.
    pub const fn date(self) -> CivilDate {
        self.date
    }

    /// The hour, 0–23.
    pub const fn hour(self) -> u32 {
        self.second_of_day / 3_600
    }

    /// The minute, 0–59.
    pub const fn minute(self) -> u32 {
        self.second_of_day % 3_600 / 60
    }

    /// The second, 0–59.
    pub const fn second(self) -> u32 {
        self.second_of_day % 60
    }

    /// The millisecond, 0–999.
    pub const fn millisecond(self) -> u32 {
        self.millisecond as u32
    }

    /// Seconds since this date's midnight, 0–86 399.
    pub const fn second_of_day(self) -> u32 {
        self.second_of_day
    }
}
