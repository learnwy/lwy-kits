use super::*;

#[test]
fn parses_each_unit() {
    assert_eq!(parse_secs("500s"), Some(500));
    assert_eq!(parse_secs("15m"), Some(900));
    assert_eq!(parse_secs("30m"), Some(1_800));
    assert_eq!(parse_secs("90m"), Some(5_400));
    assert_eq!(parse_secs("2h"), Some(7_200));
    assert_eq!(parse_secs("1d"), Some(86_400));
    assert_eq!(parse_secs("1w"), Some(604_800));
}

#[test]
fn parses_fractional_durations() {
    assert_eq!(parse_secs("1.5h"), Some(5_400));
    assert_eq!(parse_secs("0.5d"), Some(43_200));
    assert_eq!(parse_secs("0.1m"), Some(6));
    assert_eq!(parse_secs("1.25h"), Some(4_500));
}

#[test]
fn rejects_bad_input() {
    assert_eq!(parse_secs(""), None);
    assert_eq!(parse_secs("m"), None);
    assert_eq!(parse_secs("30"), None);
    assert_eq!(parse_secs("0m"), None);
    assert_eq!(parse_secs("-5m"), None);
    assert_eq!(parse_secs("abc"), None);
    assert_eq!(parse_secs("0.0001s"), None);
    // Calendar units are not fixed durations; the scheduling calendar layer owns them.
    assert_eq!(parse_secs("1M"), None);
    assert_eq!(parse_secs("1y"), None);
}

#[test]
fn formats_every_non_zero_unit() {
    let text = |secs| format_compact(std::time::Duration::from_secs(secs));
    assert_eq!(text(0), "0s");
    assert_eq!(text(5), "5s");
    assert_eq!(text(184), "3m4s");
    assert_eq!(text(3_600), "1h");
    assert_eq!(text(3_720), "1h2m");
    assert_eq!(text(3_605), "1h5s");
    assert_eq!(text(2 * 86_400 + 3 * 3_600), "2d3h");
    assert_eq!(text(86_401), "1d1s");
    assert_eq!(text(14 * 86_400), "14d");
    assert_eq!(
        format_compact(std::time::Duration::from_millis(1_999)),
        "1s"
    );
}

#[test]
fn formatted_text_parses_back_for_one_unit() {
    for raw in ["45s", "30m", "2h", "3d"] {
        let secs = parse_secs(raw).unwrap();
        assert_eq!(
            format_compact(std::time::Duration::from_secs(secs as u64)),
            raw
        );
    }
}

#[test]
fn trims_whitespace() {
    assert_eq!(parse_secs("  30m "), Some(1_800));
}
