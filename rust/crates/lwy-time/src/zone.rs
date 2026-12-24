//! Named IANA time zones (`Asia/Shanghai`, `America/New_York`, `UTC`) resolved over the
//! platform zone database via `jiff`.

use crate::CivilDate;
use jiff::Timestamp;
use jiff::tz::TimeZone;

/// A named IANA time zone (`Asia/Shanghai`, `America/New_York`, `UTC`), resolved from the
/// system or bundled zone database.
#[derive(Debug, Clone)]
pub struct ReaderZone(TimeZone);

/// Error returned when an IANA time-zone identifier is not recognized by the zone database.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown time zone `{0}`")]
pub struct UnknownZone(pub String);

impl ReaderZone {
    /// Resolve an IANA time-zone name.
    pub fn parse(name: &str) -> Result<Self, UnknownZone> {
        let name = name.trim();
        if name.is_empty() {
            return Err(UnknownZone(String::new()));
        }
        jiff::tz::db()
            .get(name)
            .map(Self)
            .map_err(|_| UnknownZone(name.to_owned()))
    }

    /// The zone's calendar day (`YYYY-MM-DD`) at `unix_secs`.
    pub fn ymd(&self, unix_secs: i64) -> String {
        let at = Timestamp::from_second(unix_secs).unwrap_or(if unix_secs < 0 {
            Timestamp::MIN
        } else {
            Timestamp::MAX
        });
        let date = at.to_zoned(self.0.clone()).date();
        CivilDate::new(
            i32::from(date.year()),
            date.month().unsigned_abs(),
            date.day().unsigned_abs(),
        )
        .expect("a zoned date is a valid civil date")
        .to_string()
    }

    /// `[start_ms, end_ms)` (UTC milliseconds) of the zone's calendar day `ymd`: from that day's
    /// first instant to the next day's, so a day across a daylight-saving change is 23 or 25
    /// hours. `None` when `ymd` is not a valid `YYYY-MM-DD` civil date.
    pub fn day_bounds(&self, ymd: &str) -> Option<(i64, i64)> {
        let civil = CivilDate::parse(ymd).ok()?;
        let date = Timestamp::from_second(civil.to_unix_seconds())
            .ok()?
            .to_zoned(TimeZone::UTC)
            .date();
        let start = date.to_zoned(self.0.clone()).ok()?.start_of_day().ok()?;
        let end = date
            .tomorrow()
            .ok()?
            .to_zoned(self.0.clone())
            .ok()?
            .start_of_day()
            .ok()?;
        Some((
            start.timestamp().as_millisecond(),
            end.timestamp().as_millisecond(),
        ))
    }
}

#[cfg(test)]
mod tests;
