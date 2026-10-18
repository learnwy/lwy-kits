//! UTC offset text: every form configuration has used, and the real-offset bound.

use lwy_time::{TimeError, UtcOffset};

fn minutes(text: &str) -> i32 {
    UtcOffset::parse(text)
        .unwrap_or_else(|e| panic!("{text}: {e}"))
        .minutes()
}

#[test]
fn utc_spellings() {
    for text in [
        "0", "Z", "z", "UTC", "utc", "+00:00", "-00:00", "+0000", " 0 ",
    ] {
        assert_eq!(minutes(text), 0, "{text}");
    }
}

#[test]
fn signed_forms() {
    assert_eq!(minutes("+08:00"), 480);
    assert_eq!(minutes("+0800"), 480);
    assert_eq!(minutes("+08"), 480);
    assert_eq!(minutes("+8"), 480);
    assert_eq!(minutes("+8:30"), 510);
    assert_eq!(minutes("-05:30"), -330);
    assert_eq!(minutes("-0530"), -330);
    assert_eq!(minutes("-5"), -300);
    assert_eq!(minutes("+14:00"), 840);
    assert_eq!(minutes("-12:00"), -720);
}

#[test]
fn an_unsigned_offset_is_east() {
    assert_eq!(minutes("8"), 480);
    assert_eq!(minutes("08:00"), 480);
    assert_eq!(minutes("0545"), 345);
}

#[test]
fn offsets_beyond_real_zones_are_out_of_range() {
    for text in ["+14:01", "+15", "-1500", "+23:59", "+08:60"] {
        assert!(
            matches!(UtcOffset::parse(text), Err(TimeError::OutOfRange { .. })),
            "{text}"
        );
    }
}

#[test]
fn malformed_text_is_rejected() {
    for text in [
        "",
        "bad",
        "+",
        "-",
        "800",
        "+08:0",
        "+008:00",
        "+08:00:00",
        "+-5",
        "8h",
        "1é1",
        "+ 8",
    ] {
        assert!(
            matches!(UtcOffset::parse(text), Err(TimeError::Malformed { .. })),
            "{text}"
        );
    }
}

#[test]
fn display_round_trips() {
    for text in ["+08:00", "-05:30", "+00:00", "+14:00", "-12:00", "+05:45"] {
        let offset: UtcOffset = text.parse().unwrap();
        assert_eq!(offset.to_string(), text);
    }
    assert_eq!(
        UtcOffset::from_seconds(-3_690).unwrap().to_string(),
        "-01:01:30"
    );
}
