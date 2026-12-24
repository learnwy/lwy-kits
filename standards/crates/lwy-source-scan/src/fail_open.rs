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
mod tests;
