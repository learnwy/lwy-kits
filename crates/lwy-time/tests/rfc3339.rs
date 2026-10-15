//! RFC 3339 formatting and parsing, and the clock shape.

use lwy_time::{
    Clock, FixedClock, TimeError, UnixTime, format_rfc3339_millis, format_rfc3339_seconds,
    format_unix_millis, format_unix_seconds, from_unix_millis, parse_rfc3339, unix_millis,
    unix_seconds,
};
use std::time::Duration;

#[test]
fn formats_utc_at_second_and_millisecond_precision() {
    assert_eq!(format_unix_seconds(0), "1970-01-01T00:00:00Z");
    assert_eq!(format_unix_seconds(1_784_732_814), "2026-07-22T15:06:54Z");
    assert_eq!(
        format_unix_millis(1_784_732_814_000),
        "2026-07-22T15:06:54.000Z"
    );
    assert_eq!(
        format_unix_millis(1_784_732_814_123),
        "2026-07-22T15:06:54.123Z"
    );
    assert_eq!(format_unix_millis(-1), "1969-12-31T23:59:59.999Z");
    let at = from_unix_millis(1_784_732_814_123);
    assert_eq!(format_rfc3339_seconds(at), "2026-07-22T15:06:54Z");
    assert_eq!(format_rfc3339_millis(at), "2026-07-22T15:06:54.123Z");
}

#[test]
fn parses_offsets_and_fractions() {
    let millis = |text: &str| parse_rfc3339(text).unwrap().unix_millis();
    assert_eq!(millis("2026-07-22T15:06:54.000Z"), 1_784_732_814_000);
    assert_eq!(millis("2026-07-22T23:06:54+08:00"), 1_784_732_814_000);
    assert_eq!(millis("2026-07-22t07:06:54-08:00"), 1_784_732_814_000);
    assert_eq!(millis("2026-07-22T15:06:54.5z"), 1_784_732_814_500);
    assert_eq!(
        parse_rfc3339("2026-07-22T15:06:54.123456789123Z").unwrap(),
        UnixTime {
            seconds: 1_784_732_814,
            nanos: 123_456_789
        }
    );
    assert_eq!(millis("1969-12-31T23:59:59.250Z"), -750);
    let leap = parse_rfc3339("2016-12-31T23:59:60Z").unwrap();
    assert_eq!(leap.nanos, 999_999_999);
    assert_eq!(format_unix_seconds(leap.seconds), "2016-12-31T23:59:59Z");
}

#[test]
fn round_trips_through_system_time() {
    let parsed = parse_rfc3339("1969-12-31T23:59:59.250Z").unwrap();
    assert_eq!(parsed.to_system_time(), from_unix_millis(-750));
}

#[test]
fn rejects_malformed_and_out_of_range_text() {
    for bad in [
        "",
        "2026-07-22",
        "2026-07-22 15:06:54Z",
        "2026-07-22T15:06:54",
        "2026-07-22T15:06:54.Z",
        "2026-07-22T15:06:54+0800",
        "2026-07-22T15:06Z",
        "2026-07-22T15:06:54Z ",
    ] {
        assert!(
            matches!(parse_rfc3339(bad), Err(TimeError::Malformed { .. })),
            "{bad:?}"
        );
    }
    assert!(matches!(
        parse_rfc3339("2026-02-30T00:00:00Z"),
        Err(TimeError::OutOfRange { component: "day" })
    ));
    assert!(matches!(
        parse_rfc3339("2026-07-22T24:00:00Z"),
        Err(TimeError::OutOfRange { component: "hour" })
    ));
    assert!(parse_rfc3339("2026-07-22T00:00:00+24:00").is_err());
}

#[test]
fn fixed_clock_moves_only_when_told() {
    let clock = FixedClock::at_unix_seconds(1_700_000_000);
    assert_eq!(unix_seconds(clock.now()), 1_700_000_000);
    clock.advance(Duration::from_millis(1_500));
    assert_eq!(unix_millis(clock.now()), 1_700_000_001_500);
    clock.set(from_unix_millis(-5));
    assert_eq!(unix_millis(clock.now()), 0, "before the epoch reads as 0");
    assert_eq!(unix_seconds(clock.now()), 0);
    let shared: lwy_time::SharedClock = std::sync::Arc::new(FixedClock::at_unix_millis(42));
    assert_eq!(unix_millis(shared.now()), 42);
}
