//! Line matching: comment-aware hits, allowlist prefixes, test-code boundaries, and the escape
//! markers a gate honours.

use crate::SourceFile;

/// Whether a line is a `//` comment (doc comments included).
pub fn is_comment(line: &str) -> bool {
    line.trim_start().starts_with("//")
}

/// `rel:line: text` for every non-comment line of `text` that `hit` accepts; `hit` sees the
/// trimmed line and the trimmed previous non-blank line (a comment included, so a marker on the
/// line before reaches it).
pub fn lines_where(text: &str, rel: &str, hit: impl Fn(&str, &str) -> bool) -> Vec<String> {
    lines_where_from(text, rel, 0, hit)
}

/// [`lines_where`] for the lines from index `first` (0-based) on; numbers stay file-relative.
pub fn lines_where_from(
    text: &str,
    rel: &str,
    first: usize,
    hit: impl Fn(&str, &str) -> bool,
) -> Vec<String> {
    let mut previous = "";
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let code = line.trim();
        if n >= first && !is_comment(code) && hit(code, previous) {
            out.push(format!("{rel}:{}: {code}", n + 1));
        }
        if !code.is_empty() {
            previous = code;
        }
    }
    out
}

/// Whether an allowlist entry `prefix` covers `rel`: equal, or a directory prefix ending in `/`.
pub fn covered(prefix: &str, rel: &str) -> bool {
    if prefix.ends_with('/') {
        rel.starts_with(prefix)
    } else {
        rel == prefix
    }
}

/// Whether `rel` is test code as a whole: under a `tests/` directory, or a `tests.rs` or
/// `*_tests.rs` file.
pub fn is_test_path(rel: &str) -> bool {
    let mut parts = rel.split('/');
    let file = parts.next_back().unwrap_or("");
    parts.any(|part| part == "tests") || file == "tests.rs" || file.ends_with("_tests.rs")
}

/// The production part of a file: everything before its first `#[cfg(test)]` line.
pub fn production_text(text: &str) -> String {
    text.lines()
        .take_while(|line| line.trim() != "#[cfg(test)]")
        .collect::<Vec<_>>()
        .join("\n")
}

/// The first line (0-based) of `file`'s test code: all of a test file, else the lines from its
/// first `#[cfg(test)]` on; `None` without test code.
pub fn test_start(file: &SourceFile) -> Option<usize> {
    if is_test_path(&file.rel) {
        return Some(0);
    }
    file.text
        .lines()
        .position(|line| line.trim() == "#[cfg(test)]")
}

/// Whether `line` carries the escape `marker` in a `//` comment, followed by a reason: a bare
/// marker does not escape, so every exemption says why.
pub fn has_marker(line: &str, marker: &str) -> bool {
    line.find(marker)
        .is_some_and(|at| line[..at].contains("//") && !line[at + marker.len()..].trim().is_empty())
}

#[cfg(test)]
mod tests;
