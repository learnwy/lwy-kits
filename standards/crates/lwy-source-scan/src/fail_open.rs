//! The `fail_open_parse` shape: a document parse whose error is thrown away
//! (`toml::from_str(&raw).unwrap_or_default()`, `serde_yaml::from_str(f).ok()`). On a config or
//! state read that turns a malformed file into an empty one, so a typo silently selects the
//! defaults (a bin-name prefix, a disabled gate) instead of being reported. Propagate the error;
//! where an empty value really is the protocol (a hook payload that may be absent, a read-only
//! view of hand-written files), say so with `// lwy:fail-open <reason>`.

use crate::has_marker;

/// The escape for a parse whose fallback is the documented protocol:
/// `// lwy:fail-open <reason>` on the line or the line before.
pub const FAIL_OPEN: &str = "lwy:fail-open";

/// The document parsers the shape watches: the serde formats lwy reads config and state with.
const PARSERS: &[&str] = &[
    "toml::from_str",
    "toml::from_slice",
    "serde_json::from_str",
    "serde_json::from_slice",
    "serde_json::from_reader",
    "serde_json::from_value",
    "serde_yaml::from_str",
    "serde_yaml::from_slice",
    "serde_yaml::from_reader",
    "serde_yaml::from_value",
];

/// The calls that turn a parse error into a value.
const DISCARDS: &[&str] = &[
    ".ok()",
    ".unwrap_or_default()",
    ".unwrap_or_else(|_|",
    ".unwrap_or(",
];

/// A parse ([`PARSERS`]) followed by a discard ([`DISCARDS`]) on the same line, or a discard
/// line continuing a chain whose `previous` non-blank line holds the parse. A [`FAIL_OPEN`]
/// marker with a reason on either line exempts it. Check it in production code: a test may
/// parse a fixture however it likes.
pub fn fail_open_parse(code: &str, previous: &str) -> bool {
    if has_marker(code, FAIL_OPEN) || has_marker(previous, FAIL_OPEN) {
        return false;
    }
    let discards_after =
        |text: &str, from: usize| DISCARDS.iter().any(|d| text[from..].contains(d));
    let parse_at = |text: &str| PARSERS.iter().filter_map(|p| text.find(p)).min();
    if let Some(at) = parse_at(code) {
        return discards_after(code, at);
    }
    code.starts_with('.')
        && DISCARDS.iter().any(|d| code.starts_with(d))
        && parse_at(previous).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lines_where;

    #[test]
    fn a_discarded_parse_error_fires_in_every_spelling() {
        for line in [
            "let cfg: ConfigFile = toml::from_str(&raw).unwrap_or_default();",
            "let meta: ProjectMeta = serde_yaml::from_str(&raw).ok()?;",
            "front.and_then(|f| serde_yaml::from_str(f).ok());",
            "serde_json::from_str::<Value>(&s).unwrap_or_else(|_| Value::Null)",
            "let v: State = serde_json::from_slice(&bytes).unwrap_or(State::EMPTY);",
        ] {
            assert!(fail_open_parse(line, ""), "{line}");
        }
        let chained = "let cfg: ConfigFile = toml::from_str(&raw)\n    .unwrap_or_default();\n";
        let hits = lines_where(chained, "x.rs", fail_open_parse);
        assert_eq!(hits, ["x.rs:2: .unwrap_or_default();"]);
    }

    #[test]
    fn a_propagated_or_handled_parse_passes() {
        for line in [
            "let cfg: ConfigFile = toml::from_str(&raw).map_err(Error::Config)?;",
            "let v: Value = serde_json::from_str(&s)?;",
            "match serde_yaml::from_str::<Meta>(&raw) {",
            "let name = map.get(\"x\").ok();",
            "if let Some(h) = HeaderValue::from_str(t).ok() {",
        ] {
            assert!(!fail_open_parse(line, ""), "{line}");
        }
        // A discard on the next line of something that is not a parse.
        assert!(!fail_open_parse(".ok();", "let file = File::open(path)"));
    }

    #[test]
    fn the_marker_with_a_reason_exempts() {
        let line = "let p: Payload = serde_json::from_str(input).ok()?;";
        assert!(!fail_open_parse(
            line,
            "// lwy:fail-open a hook payload that does not parse is not ours to act on"
        ));
        assert!(!fail_open_parse(
            &format!("{line} // lwy:fail-open optional payload"),
            ""
        ));
        assert!(fail_open_parse(&format!("{line} // lwy:fail-open"), ""));
    }
}
