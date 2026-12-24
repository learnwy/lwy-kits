//! The `pinned_collection_size` shape: a test that pins how many entries a collection holds
//! (`assert_eq!(icons.count(), 55)`). The total describes how much data the repository holds
//! today, so every legitimate addition breaks it and a wrong entry with the same count passes;
//! assert the property each entry holds and name the entries callers depend on instead
//! (the lwy `testing` skill, references/bad-cases.md).

use crate::has_marker;

/// The escape for a large count that really is the behavior under test (a hex digest's length,
/// a truncation limit, the writes a concurrency test made): `// lwy:count-is-behavior <reason>`
/// on the line or the line before.
pub const COUNT_IS_BEHAVIOR: &str = "lwy:count-is-behavior";

/// The smallest pinned count the shape reports. A test that builds its own input names a
/// handful of entries (one to eight across this workspace), while a count of repository data
/// (icons, tokens, countries, routes) is in the tens or hundreds; counting below 10 would bury
/// the gate in fixture counts that are the behavior.
pub const PINNED_SIZE_FLOOR: u64 = 10;

const SIZE_CALLS: &[&str] = &[".len()", ".count()"];

/// A size call compared with an integer literal of at least [`PINNED_SIZE_FLOOR`]:
/// `assert_eq!(x.len(), 55)`, `assert_eq!(55, x.count())`, `assert!(x.len() == 55)`, and the
/// multi-line `assert_eq!(` whose arguments sit on consecutive lines (`previous` is the previous
/// non-blank line). A [`COUNT_IS_BEHAVIOR`] marker with a reason on either line exempts it.
pub fn pinned_collection_size(code: &str, previous: &str) -> bool {
    if has_marker(code, COUNT_IS_BEHAVIOR) || has_marker(previous, COUNT_IS_BEHAVIOR) {
        return false;
    }
    let line = without_comment(code);
    if let Some(args) = macro_args(line, "assert_eq!(") {
        if let [a, b, ..] = args.as_slice() {
            return pinned(a, b);
        }
    }
    let in_assert = line.contains("assert!(") || previous.ends_with("assert!(");
    if in_assert {
        let condition = macro_args(line, "assert!(")
            .and_then(|args| args.into_iter().next())
            .unwrap_or_else(|| argument(line));
        let pinned_conjunct = split_top(condition, &["&&", "||"])
            .into_iter()
            .any(|part| matches!(split_top(part, &["=="]).as_slice(), [a, b] if pinned(a, b)));
        if pinned_conjunct {
            return true;
        }
    }
    let previous = without_comment(previous);
    previous.ends_with(',') && pinned(argument(previous), argument(line))
}

/// One side is a size call and the other a large integer literal.
fn pinned(a: &str, b: &str) -> bool {
    (sized(a) && large_literal(b)) || (sized(b) && large_literal(a))
}

fn sized(expr: &str) -> bool {
    let expr = expr.trim();
    SIZE_CALLS.iter().any(|call| expr.ends_with(call))
}

/// A decimal integer literal (`249`, `1_000`, `55usize`) of at least [`PINNED_SIZE_FLOOR`].
fn large_literal(expr: &str) -> bool {
    let expr = expr.trim();
    let end = expr
        .find(|c: char| !c.is_ascii_digit() && c != '_')
        .unwrap_or(expr.len());
    let (number, suffix) = expr.split_at(end);
    let suffix = suffix.trim_start_matches('_');
    let integer_suffix = suffix.is_empty()
        || ["u", "i"].iter().any(|sign| {
            suffix
                .strip_prefix(sign)
                .is_some_and(|bits| ["8", "16", "32", "64", "128", "size"].contains(&bits))
        });
    let digits: String = number.chars().filter(|c| *c != '_').collect();
    integer_suffix
        && number.starts_with(|c: char| c.is_ascii_digit())
        && digits.parse::<u64>().is_ok_and(|n| n >= PINNED_SIZE_FLOOR)
}

/// A line that is one macro argument: without its trailing `,`, `;`, or the macro's `)`.
fn argument(line: &str) -> &str {
    let line = line.trim();
    let line = line.strip_suffix(';').unwrap_or(line);
    let line = if line.matches(')').count() > line.matches('(').count() {
        line.strip_suffix(')').unwrap_or(line)
    } else {
        line
    };
    line.strip_suffix(',').unwrap_or(line).trim()
}

/// `line` up to a `//` comment outside a string literal.
fn without_comment(line: &str) -> &str {
    let mut in_string = false;
    let mut escaped = false;
    for (at, c) in line.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' if in_string => escaped = true,
            '"' => in_string = !in_string,
            '/' if !in_string && line[at..].starts_with("//") => return line[..at].trim_end(),
            _ => {}
        }
    }
    line.trim_end()
}

/// The top-level comma-separated arguments after `open`, up to its closing `)` or the line end.
fn macro_args<'a>(line: &'a str, open: &str) -> Option<Vec<&'a str>> {
    let at = line.find(open)?;
    Some(split_top(&line[at + open.len()..], &[","]))
}

/// `text` split at each depth-0 occurrence of a separator, stopping at an unmatched closer;
/// brackets and string or char literals nest.
fn split_top<'a>(text: &'a str, separators: &[&str]) -> Vec<&'a str> {
    let bytes = text.as_bytes();
    let (mut depth, mut start, mut at) = (0usize, 0usize, 0usize);
    let mut parts = Vec::new();
    while at < bytes.len() {
        match bytes[at] {
            b'"' => at = skip_string(bytes, at),
            b'\'' if bytes.get(at + 1) == Some(&b'\\') => {
                let close = bytes
                    .get(at + 3..)
                    .and_then(|r| r.iter().position(|b| *b == b'\''));
                at += close.map_or(0, |p| p + 3);
            }
            b'\'' if bytes.get(at + 2) == Some(&b'\'') => at += 2,
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' if depth == 0 => break,
            b')' | b']' | b'}' => depth -= 1,
            _ if depth == 0 => {
                let rest = &bytes[at..];
                if let Some(sep) = separators.iter().find(|s| rest.starts_with(s.as_bytes())) {
                    parts.push(&text[start..at]);
                    start = at + sep.len();
                    at = start;
                    continue;
                }
            }
            _ => {}
        }
        at += 1;
    }
    parts.push(&text[start..at.min(bytes.len())]);
    parts
}

/// The index of the quote closing the string that opens at `open`, or the end.
fn skip_string(bytes: &[u8], open: usize) -> usize {
    let mut at = open + 1;
    while at < bytes.len() {
        match bytes[at] {
            b'\\' => at += 1,
            b'"' => return at,
            _ => {}
        }
        at += 1;
    }
    at
}

#[cfg(test)]
mod tests;
