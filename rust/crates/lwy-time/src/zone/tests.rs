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
