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
mod tests;
