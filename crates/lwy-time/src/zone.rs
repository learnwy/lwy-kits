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
mod tests {
    use super::*;

    fn ms(rfc3339: &str) -> i64 {
        crate::parse_rfc3339(rfc3339).unwrap().unix_millis()
    }

    #[test]
    fn a_day_runs_from_the_zones_midnight_to_the_next() {
        let shanghai = ReaderZone::parse("Asia/Shanghai").unwrap();
        assert_eq!(
            shanghai.day_bounds("2026-07-22"),
            Some((ms("2026-07-21T16:00:00Z"), ms("2026-07-22T16:00:00Z")))
        );
        let utc = ReaderZone::parse("UTC").unwrap();
        assert_eq!(
            utc.day_bounds("2026-07-22"),
            Some((ms("2026-07-22T00:00:00Z"), ms("2026-07-23T00:00:00Z")))
        );
        assert_eq!(utc.day_bounds("2026-02-30"), None);
        assert_eq!(utc.day_bounds("July 22"), None);
    }

    #[test]
    fn a_daylight_saving_day_is_23_or_25_hours() {
        let new_york = ReaderZone::parse("America/New_York").unwrap();
        let hours = |ymd: &str| {
            let (start, end) = new_york.day_bounds(ymd).unwrap();
            (end - start) / 3_600_000
        };
        assert_eq!(hours("2026-03-08"), 23);
        assert_eq!(hours("2026-11-01"), 25);
        assert_eq!(hours("2026-07-22"), 24);
    }

    #[test]
    fn today_is_the_zones_date_at_the_instant() {
        let at = ms("2026-07-22T23:30:00Z") / 1000;
        assert_eq!(
            ReaderZone::parse("Asia/Shanghai").unwrap().ymd(at),
            "2026-07-23"
        );
        assert_eq!(
            ReaderZone::parse("America/New_York").unwrap().ymd(at),
            "2026-07-22"
        );
    }

    #[test]
    fn unknown_or_empty_names_are_refused() {
        for bad in ["", "   ", "Mars/Olympus", "UTC+8"] {
            assert!(ReaderZone::parse(bad).is_err(), "{bad}");
        }
    }
}
