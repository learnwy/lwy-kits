use lwy_time::{
    CivilDate, HolidayCalendar, MinuteOfDay, TimeError, UtcOffset, UtcTimeWindow, Weekday,
    WindowBlockReason, WindowScheduleStatus, evaluate_utc_windows, parse_rfc3339,
};
use std::collections::BTreeSet;

fn unix(rfc3339: &str) -> i64 {
    parse_rfc3339(rfc3339).unwrap().seconds
}

#[test]
fn weekday_short_parsing_and_classification() {
    let cases = [
        ("mon", Weekday::Monday, true),
        ("tue", Weekday::Tuesday, true),
        ("wed", Weekday::Wednesday, true),
        ("thu", Weekday::Thursday, true),
        ("fri", Weekday::Friday, true),
        ("sat", Weekday::Saturday, false),
        ("sun", Weekday::Sunday, false),
    ];
    for (short, day, is_wk) in cases {
        assert_eq!(Weekday::parse_short(short), Some(day));
        assert_eq!(day.short_name(), short);
        assert_eq!(day.is_weekday(), is_wk);
    }
    assert_eq!(Weekday::parse_short("Mon"), None);
    assert_eq!(Weekday::parse_short("monday"), None);
}

#[test]
fn minute_of_day_parsing_and_bounds() {
    assert_eq!(
        MinuteOfDay::parse_hh_mm("00:00", false)
            .unwrap()
            .as_minutes(),
        0
    );
    assert_eq!(
        MinuteOfDay::parse_hh_mm("23:59", false)
            .unwrap()
            .as_minutes(),
        1439
    );
    assert!(MinuteOfDay::parse_hh_mm("24:00", false).is_err());
    let midnight = MinuteOfDay::parse_hh_mm("24:00", true).unwrap();
    assert_eq!(midnight.as_minutes(), 1440);
    assert_eq!(midnight.as_seconds(), 86_400);
    assert_eq!(midnight.to_string(), "24:00");
    assert!(matches!(
        MinuteOfDay::parse_hh_mm("9:00", false),
        Err(TimeError::Malformed { .. })
    ));
    assert!(matches!(
        MinuteOfDay::parse_hh_mm("25:00", true),
        Err(TimeError::OutOfRange { .. })
    ));
    assert!(matches!(
        MinuteOfDay::parse_hh_mm("12:60", false),
        Err(TimeError::OutOfRange { .. })
    ));
}

#[test]
fn window_and_calendar_evaluation_covers_margin_holidays_and_workdays() {
    let weekdays = vec![
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
    ];
    let win = UtcTimeWindow::new(
        weekdays,
        MinuteOfDay::parse_hh_mm("01:00", false).unwrap(),
        MinuteOfDay::parse_hh_mm("04:00", false).unwrap(),
    )
    .unwrap();

    // Outside window: Monday 00:30Z -> open, next_blocked at 00:58Z (with 120s margin).
    assert_eq!(
        evaluate_utc_windows(
            std::slice::from_ref(&win),
            120,
            None,
            unix("2026-12-14T00:30:00Z"),
            16
        ),
        WindowScheduleStatus::Open {
            next_blocked_unix: Some(unix("2026-12-14T00:58:00Z")),
        }
    );
    // Inside pre-block margin: Monday 00:59Z -> blocked (PreWindowMargin) until 04:00Z.
    assert_eq!(
        evaluate_utc_windows(
            std::slice::from_ref(&win),
            120,
            None,
            unix("2026-12-14T00:59:00Z"),
            16
        ),
        WindowScheduleStatus::Blocked {
            reason: WindowBlockReason::PreWindowMargin,
            next_open_unix: unix("2026-12-14T04:00:00Z"),
            retry_after_secs: 3 * 3600 + 60,
        }
    );
    // Inside window: Monday 02:00Z -> blocked (InWindow) until 04:00Z.
    assert_eq!(
        evaluate_utc_windows(
            std::slice::from_ref(&win),
            120,
            None,
            unix("2026-12-14T02:00:00Z"),
            16
        ),
        WindowScheduleStatus::Blocked {
            reason: WindowBlockReason::InWindow,
            next_open_unix: unix("2026-12-14T04:00:00Z"),
            retry_after_secs: 2 * 3600,
        }
    );

    // Holiday exempts a weekday; make-up workday blocks a weekend day.
    let cal = HolidayCalendar::new(
        UtcOffset::parse("+08:00").unwrap(),
        CivilDate::parse("2026-01-01").unwrap(),
        CivilDate::parse("2026-12-31").unwrap(),
        BTreeSet::from([CivilDate::parse("2026-12-14").unwrap()]),
        BTreeSet::from([CivilDate::parse("2026-12-19").unwrap()]), // Saturday
    )
    .unwrap();
    assert!(matches!(
        evaluate_utc_windows(
            std::slice::from_ref(&win),
            0,
            Some(&cal),
            unix("2026-12-14T02:00:00Z"),
            16
        ),
        WindowScheduleStatus::Open { .. }
    ));
    assert!(matches!(
        evaluate_utc_windows(
            std::slice::from_ref(&win),
            0,
            Some(&cal),
            unix("2026-12-19T02:00:00Z"),
            16
        ),
        WindowScheduleStatus::Blocked {
            reason: WindowBlockReason::InWindow,
            ..
        }
    ));

    // Rejects overlapping holiday + workday or inverted range.
    assert!(
        HolidayCalendar::new(
            UtcOffset::UTC,
            CivilDate::parse("2026-12-31").unwrap(),
            CivilDate::parse("2026-01-01").unwrap(),
            BTreeSet::new(),
            BTreeSet::new(),
        )
        .is_err()
    );
    let dup = BTreeSet::from([CivilDate::parse("2026-05-01").unwrap()]);
    assert!(
        HolidayCalendar::new(
            UtcOffset::UTC,
            CivilDate::parse("2026-01-01").unwrap(),
            CivilDate::parse("2026-12-31").unwrap(),
            dup.clone(),
            dup,
        )
        .is_err()
    );
}
