//! Civil-date arithmetic against known calendar facts.

use lwy_time::{CivilDate, DateTime, IsoWeek, TimeError, UtcOffset, Weekday};

fn date(text: &str) -> CivilDate {
    CivilDate::parse(text).unwrap()
}

#[test]
fn known_days_since_the_epoch() {
    assert_eq!(CivilDate::from_days(0).to_string(), "1970-01-01");
    assert_eq!(CivilDate::from_days(-1).to_string(), "1969-12-31");
    assert_eq!(CivilDate::from_days(11_016).to_string(), "2000-02-29");
    // 2026-08-25 00:00 UTC = 1 787 616 000.
    assert_eq!(
        CivilDate::from_unix_seconds(1_787_616_000).to_string(),
        "2026-08-25"
    );
    assert_eq!(CivilDate::from_unix_seconds(-1).to_string(), "1969-12-31");
    assert_eq!(date("2026-08-25").to_unix_seconds(), 1_787_616_000);
}

#[test]
fn days_round_trip_across_eras() {
    let mut previous = CivilDate::from_days(-800_000);
    for days in -799_999..800_000 {
        let current = CivilDate::from_days(days);
        assert_eq!(current.to_days(), days);
        assert!(current > previous, "{current} after {previous}");
        assert_eq!(previous.add_days(1), current);
        previous = current;
    }
}

#[test]
fn parse_validates_shape_and_calendar() {
    assert_eq!(date("2024-02-29").day(), 29);
    assert_eq!(
        CivilDate::parse("2023-02-29"),
        Err(TimeError::OutOfRange { component: "day" })
    );
    assert_eq!(
        CivilDate::parse("2023-13-01"),
        Err(TimeError::OutOfRange { component: "month" })
    );
    for bad in [
        "",
        "2023-1-01",
        "20230101",
        "2023/01/01",
        "2023-01-0x",
        "2023-01-01 ",
    ] {
        assert!(
            matches!(CivilDate::parse(bad), Err(TimeError::Malformed { .. })),
            "{bad:?}"
        );
    }
    assert_eq!("1999-12-31".parse::<CivilDate>().unwrap().year(), 1999);
}

#[test]
fn compact_form() {
    assert_eq!(date("2026-01-05").compact(), "20260105");
}

#[test]
fn weekdays() {
    assert_eq!(date("1970-01-01").weekday(), Weekday::Thursday);
    assert_eq!(date("2026-10-16").weekday(), Weekday::Friday);
    assert_eq!(date("2026-10-18").weekday().days_from_sunday(), 0);
    assert_eq!(date("2026-10-18").weekday().number_from_monday(), 7);
    assert_eq!(date("1969-12-29").weekday(), Weekday::Monday);
}

#[test]
fn iso_weeks_around_new_year() {
    let week = |text: &str| date(text).iso_week();
    assert_eq!(
        week("2026-01-01"),
        IsoWeek {
            year: 2026,
            week: 1
        }
    );
    assert_eq!(
        week("2027-01-01"),
        IsoWeek {
            year: 2026,
            week: 53
        }
    );
    assert_eq!(
        week("2024-12-30"),
        IsoWeek {
            year: 2025,
            week: 1
        }
    );
    assert_eq!(
        week("2021-01-03"),
        IsoWeek {
            year: 2020,
            week: 53
        }
    );
    assert_eq!(
        week("2026-10-16"),
        IsoWeek {
            year: 2026,
            week: 42
        }
    );
}

#[test]
fn wall_clock_at_an_offset() {
    let plus8 = UtcOffset::from_minutes(480).unwrap();
    // 2026-07-22T15:06:54.123Z is 23:06:54.123 at +08:00.
    let at = DateTime::from_unix_millis(1_784_732_814_123, plus8);
    assert_eq!(at.date().to_string(), "2026-07-22");
    assert_eq!((at.hour(), at.minute(), at.second()), (23, 6, 54));
    assert_eq!(at.millisecond(), 123);
    let west = DateTime::from_unix_seconds(0, UtcOffset::from_minutes(-60).unwrap());
    assert_eq!(west.date().to_string(), "1969-12-31");
    assert_eq!(west.hour(), 23);
    assert!(UtcOffset::from_minutes(26 * 60).is_err());
}
