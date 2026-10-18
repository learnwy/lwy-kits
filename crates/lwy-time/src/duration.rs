//! Generic duration parsing: `<n><unit>` text -> seconds.
//!
//! Units (all fixed durations, each step = the previous step x a fixed multiplier):
//! - `s` seconds · `m` minutes (60s) · `h` hours (60m) · `d` days (24h) · `w` weeks (7d)
//!
//! Calendar units such as `M` (month) / `y` (year) are not supported: they have no fixed number
//! of seconds and belong to the scheduling calendar layer (cron's daily/weekly specs), not to
//! durations. Lower/upper bounds are added by the caller per scenario (for example a polling
//! interval of no less than 60s); the parser itself only does the pure conversion of
//! `<positive number><unit>`.

const UNIT_SECS: &[(&str, i64)] = &[
    ("s", 1),
    ("m", 60),
    ("h", 3_600),
    ("d", 86_400),
    ("w", 604_800),
];

/// `30m` → 1800, `1.5h` → 5400, `2h` → 7200, `0.5d` → 43200.
/// An empty string, no unit, a non-positive number, or an unknown unit (including the calendar
/// units `M`/`y`) -> None. The result is rounded to whole seconds.
pub fn parse_secs(raw: &str) -> Option<i64> {
    let raw = raw.trim();
    if raw.len() < 2 {
        return None;
    }
    let (num_part, unit) = raw.split_at(raw.len() - 1);
    let n: f64 = num_part.parse().ok()?;
    if !n.is_finite() || n <= 0.0 {
        return None;
    }
    let mult = UNIT_SECS
        .iter()
        .find(|(u, _)| *u == unit)
        .map(|(_, secs)| *secs)?;
    let secs = (n * mult as f64).round();
    // A duration under 1 second (such as `0.0001s`) is meaningless and is rejected.
    if secs >= 1.0 { Some(secs as i64) } else { None }
}

/// Compact whole-second duration text: every non-zero unit from days down to seconds (`d`, `h`,
/// `m`, `s`; weeks are not used), so `5s`, `3m4s`, `1h`, `1h2m`, `2d3h`, and 86 401 s is `1d1s`;
/// zero is `0s`. Sub-second parts are dropped. The text is exact: a caller that wants fewer
/// units truncates the duration first (for example to whole minutes) and formats the result.
pub fn format_compact(duration: std::time::Duration) -> String {
    let mut rest = duration.as_secs();
    if rest == 0 {
        return "0s".to_string();
    }
    let mut out = String::new();
    for (unit, secs) in UNIT_SECS[..4].iter().rev() {
        let secs = *secs as u64;
        let count = rest / secs;
        rest %= secs;
        if count > 0 {
            out.push_str(&format!("{count}{unit}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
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
}
