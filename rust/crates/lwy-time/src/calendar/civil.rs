//! Proleptic Gregorian civil dates and their day numbers.
//!
//! Day numbers count days since 1970-01-01 (day 0), negative before it. The conversions are Howard
//! Hinnant's `days_from_civil` / `civil_from_days` (<https://howardhinnant.github.io/date_algorithms.html>):
//! exact for every representable date, no tables, no time-zone database.

use crate::TimeError;
use std::fmt;
use std::str::FromStr;

/// Seconds in one civil day (a day has no leap second in Unix time).
pub const SECONDS_PER_DAY: i64 = 86_400;

/// Days from 0000-03-01 to 1970-01-01 in the shifted (March-based) era calendar.
const EPOCH_SHIFT: i64 = 719_468;
/// Days in one 400-year Gregorian era.
const DAYS_PER_ERA: i64 = 146_097;

/// A calendar date (year, month 1–12, day 1–31), always valid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CivilDate {
    year: i32,
    month: u8,
    day: u8,
}

/// A day of the week (Monday through Sunday).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Weekday {
    /// Monday.
    Monday,
    /// Tuesday.
    Tuesday,
    /// Wednesday.
    Wednesday,
    /// Thursday.
    Thursday,
    /// Friday.
    Friday,
    /// Saturday.
    Saturday,
    /// Sunday.
    Sunday,
}

/// An ISO 8601 week: the week-numbering year and the week number (1–53).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IsoWeek {
    /// The ISO week-numbering year (differs from the calendar year around New Year).
    pub year: i32,
    /// The week number, 1–53.
    pub week: u32,
}

impl CivilDate {
    /// A validated date; month and day out of range for the year are an error.
    pub fn new(year: i32, month: u8, day: u8) -> Result<Self, TimeError> {
        if !(1..=12).contains(&month) {
            return Err(TimeError::out_of_range("month"));
        }
        if day == 0 || day > days_in_month(year, month) {
            return Err(TimeError::out_of_range("day"));
        }
        Ok(Self { year, month, day })
    }

    /// The date `days` days after 1970-01-01 (Hinnant's `civil_from_days`).
    pub fn from_days(days: i64) -> Self {
        let z = days + EPOCH_SHIFT;
        let era = z.div_euclid(DAYS_PER_ERA);
        let doe = z.rem_euclid(DAYS_PER_ERA);
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = yoe + era * 400 + i64::from(month <= 2);
        Self {
            year: i32::try_from(year).unwrap_or(if year < 0 { i32::MIN } else { i32::MAX }),
            month: month as u8,
            day: day as u8,
        }
    }

    /// The UTC date containing Unix second `seconds`.
    pub fn from_unix_seconds(seconds: i64) -> Self {
        Self::from_days(seconds.div_euclid(SECONDS_PER_DAY))
    }

    /// Days since 1970-01-01 (Hinnant's `days_from_civil`).
    pub fn to_days(self) -> i64 {
        let month = i64::from(self.month);
        let year = i64::from(self.year) - i64::from(month <= 2);
        let era = year.div_euclid(400);
        let yoe = year.rem_euclid(400);
        let shifted_month = if month > 2 { month - 3 } else { month + 9 };
        let doy = (153 * shifted_month + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * DAYS_PER_ERA + doe - EPOCH_SHIFT
    }

    /// Unix seconds of this date's 00:00 UTC.
    pub fn to_unix_seconds(self) -> i64 {
        self.to_days() * SECONDS_PER_DAY
    }

    /// The date `days` days later (earlier when negative).
    pub fn add_days(self, days: i64) -> Self {
        Self::from_days(self.to_days() + days)
    }

    /// The year.
    pub const fn year(self) -> i32 {
        self.year
    }

    /// The month, 1–12.
    pub const fn month(self) -> u8 {
        self.month
    }

    /// The day of the month, 1–31.
    pub const fn day(self) -> u8 {
        self.day
    }

    /// The day of the week.
    pub fn weekday(self) -> Weekday {
        // 1970-01-01 was a Thursday.
        Weekday::from_days_since_monday((self.to_days() + 3).rem_euclid(7))
    }

    /// The ISO 8601 week containing this date (weeks start on Monday; week 1 holds the year's
    /// first Thursday).
    pub fn iso_week(self) -> IsoWeek {
        let days = self.to_days();
        let thursday = days + 3 - i64::from(self.weekday().days_from_monday());
        let year = Self::from_days(thursday).year;
        let first = Self {
            year,
            month: 1,
            day: 1,
        };
        IsoWeek {
            year,
            week: ((thursday - first.to_days()) / 7 + 1) as u32,
        }
    }

    /// The compact `YYYYMMDD` form (log shards, identifiers).
    pub fn compact(self) -> String {
        format!("{:04}{:02}{:02}", self.year, self.month, self.day)
    }

    /// Parse exactly `YYYY-MM-DD` (four-digit year), validating the calendar.
    pub fn parse(text: &str) -> Result<Self, TimeError> {
        const SHAPE: &str = "YYYY-MM-DD";
        let bytes = text.as_bytes();
        if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return Err(TimeError::malformed(SHAPE));
        }
        let year = digits(&bytes[0..4]).ok_or(TimeError::malformed(SHAPE))?;
        let month = digits(&bytes[5..7]).ok_or(TimeError::malformed(SHAPE))?;
        let day = digits(&bytes[8..10]).ok_or(TimeError::malformed(SHAPE))?;
        Self::new(year as i32, month as u8, day as u8)
    }
}

impl fmt::Display for CivilDate {
    /// `YYYY-MM-DD`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl FromStr for CivilDate {
    type Err = TimeError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse(text)
    }
}

impl Weekday {
    fn from_days_since_monday(days: i64) -> Self {
        match days {
            0 => Self::Monday,
            1 => Self::Tuesday,
            2 => Self::Wednesday,
            3 => Self::Thursday,
            4 => Self::Friday,
            5 => Self::Saturday,
            _ => Self::Sunday,
        }
    }

    /// 0 for Monday through 6 for Sunday.
    pub const fn days_from_monday(self) -> u32 {
        match self {
            Self::Monday => 0,
            Self::Tuesday => 1,
            Self::Wednesday => 2,
            Self::Thursday => 3,
            Self::Friday => 4,
            Self::Saturday => 5,
            Self::Sunday => 6,
        }
    }

    /// 0 for Sunday through 6 for Saturday (the cron convention).
    pub const fn days_from_sunday(self) -> u32 {
        (self.days_from_monday() + 1) % 7
    }

    /// 1 for Monday through 7 for Sunday (ISO 8601).
    pub const fn number_from_monday(self) -> u32 {
        self.days_from_monday() + 1
    }

    /// Parse a lowercase 3-letter weekday name (`mon`..`sun`).
    pub fn parse_short(raw: &str) -> Option<Self> {
        match raw {
            "mon" => Some(Self::Monday),
            "tue" => Some(Self::Tuesday),
            "wed" => Some(Self::Wednesday),
            "thu" => Some(Self::Thursday),
            "fri" => Some(Self::Friday),
            "sat" => Some(Self::Saturday),
            "sun" => Some(Self::Sunday),
            _ => None,
        }
    }

    /// Lowercase 3-letter canonical name (`mon`..`sun`).
    pub const fn short_name(self) -> &'static str {
        match self {
            Self::Monday => "mon",
            Self::Tuesday => "tue",
            Self::Wednesday => "wed",
            Self::Thursday => "thu",
            Self::Friday => "fri",
            Self::Saturday => "sat",
            Self::Sunday => "sun",
        }
    }

    /// True for Monday through Friday.
    pub const fn is_weekday(self) -> bool {
        matches!(
            self,
            Self::Monday | Self::Tuesday | Self::Wednesday | Self::Thursday | Self::Friday
        )
    }
}

/// Whether `year` is a Gregorian leap year.
pub(crate) const fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub(crate) const fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// ASCII decimal digits to a number; `None` for an empty slice or a non-digit.
pub(crate) fn digits(bytes: &[u8]) -> Option<u32> {
    if bytes.is_empty() || !bytes.iter().all(u8::is_ascii_digit) {
        return None;
    }
    Some(
        bytes
            .iter()
            .fold(0u32, |acc, b| acc * 10 + u32::from(b - b'0')),
    )
}
