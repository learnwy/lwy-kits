//! The `blocking_in_async` shape: a blocking call (a file read, a subprocess, a git run) written
//! inside an `async fn` or `async` block, outside the host's blocking helper. It parks a runtime
//! worker thread for the call's duration, so one slow disk or git command stalls every request
//! that worker serves. The host runs such work through its helper (a `spawn_blocking` wrapper);
//! a call that is known to be instant says so with `// lwy:blocking-ok <reason>`.
//!
//! The scan is lexical: it sees the calls written in the async body, not the ones a synchronous
//! function it calls makes. Strings, char literals, and comments are skipped.

use crate::has_marker;

/// The escape for a blocking call that is known to be brief:
/// `// lwy:blocking-ok <reason>` on the line or the line before.
pub const BLOCKING_OK: &str = "lwy:blocking-ok";

/// What one repository counts as blocking, and the helpers that move work off the runtime.
pub struct BlockingScan<'a> {
    /// Path prefixes of blocking calls (`std::fs::`, `fs::`, `lwy_proc::`, `ProcessGit`). A
    /// prefix matches at an identifier start not preceded by `::`, so `fs::` does not match
    /// `tokio::fs::`.
    pub calls: &'a [&'a str],
    /// Functions whose call arguments run off the runtime (`blocking`, `spawn_blocking`).
    pub helpers: &'a [&'a str],
}

/// `rel:line: text` for every line of `text` that writes one of `scan.calls` inside an async
/// body and outside every `scan.helpers(..)` call. Pass production text.
pub fn blocking_in_async(text: &str, rel: &str, scan: &BlockingScan) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut hits: Vec<usize> = Vec::new();
    let mut lexer = Lexer::default();
    let bytes = text.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        at = lexer.step(text, at, scan, &mut hits);
    }
    hits.dedup();
    hits.into_iter()
        .filter(|&n| !escaped(&lines, n))
        .map(|n| format!("{rel}:{}: {}", n + 1, lines[n].trim()))
        .collect()
}

/// Whether line `n` or the previous non-blank line carries [`BLOCKING_OK`] with a reason.
fn escaped(lines: &[&str], n: usize) -> bool {
    let previous = lines[..n].iter().rev().find(|l| !l.trim().is_empty());
    has_marker(lines[n], BLOCKING_OK) || previous.is_some_and(|l| has_marker(l, BLOCKING_OK))
}

#[derive(Default)]
struct Lexer {
    line: usize,
    braces: usize,
    nesting: usize,
    /// The nesting level where an `async` keyword waits for its body's `{`.
    pending_async: Option<usize>,
    /// The brace depth each open async body started at.
    async_bodies: Vec<usize>,
    /// The nesting level each open helper call's arguments started at.
    helper_calls: Vec<usize>,
}

impl Lexer {
    /// Consume one token from `at` and return where the next starts.
    fn step(&mut self, text: &str, at: usize, scan: &BlockingScan, hits: &mut Vec<usize>) -> usize {
        let bytes = text.as_bytes();
        let rest = &text[at..];
        match bytes[at] {
            b'\n' => self.line += 1,
            b'/' if rest.starts_with("//") => {
                return at + rest.find('\n').unwrap_or(rest.len());
            }
            b'/' if rest.starts_with("/*") => {
                let end = rest.find("*/").map_or(rest.len(), |e| e + 2);
                self.line += rest[..end].matches('\n').count();
                return at + end;
            }
            b'"' => return self.skip_quoted(text, at + 1, 0),
            b'r' if raw_string_hashes(rest).is_some() => {
                let hashes = raw_string_hashes(rest).unwrap_or(0);
                return self.skip_quoted(text, at + 2 + hashes, hashes);
            }
            b'\'' => return at + char_literal_len(rest),
            b'{' => {
                if self.pending_async.take().is_some() {
                    self.async_bodies.push(self.braces);
                }
                self.braces += 1;
            }
            b'}' => {
                self.braces = self.braces.saturating_sub(1);
                if self.async_bodies.last() == Some(&self.braces) {
                    self.async_bodies.pop();
                }
            }
            b'(' | b'[' => self.nesting += 1,
            b')' | b']' => {
                self.nesting = self.nesting.saturating_sub(1);
                if self.helper_calls.last() == Some(&self.nesting) {
                    self.helper_calls.pop();
                }
            }
            b';' if self.pending_async == Some(self.nesting) => self.pending_async = None,
            c if c.is_ascii_alphabetic() || c == b'_' => {
                let word_len = rest
                    .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                    .unwrap_or(rest.len());
                let after_path = at >= 1 && bytes[at - 1] == b':';
                self.word(&rest[..word_len], &rest[word_len..], after_path, scan);
                if !after_path
                    && !self.async_bodies.is_empty()
                    && self.helper_calls.is_empty()
                    && scan.calls.iter().any(|call| rest.starts_with(call))
                {
                    hits.push(self.line);
                }
                return at + word_len;
            }
            _ => {}
        }
        at + 1
    }

    /// Note an `async` keyword or the start of a helper call's arguments.
    fn word(&mut self, word: &str, after: &str, after_path: bool, scan: &BlockingScan) {
        if word == "async" && !after_path {
            self.pending_async = Some(self.nesting);
        } else if scan.helpers.contains(&word) && after.trim_start().starts_with('(') {
            self.helper_calls.push(self.nesting);
        }
    }

    /// Skip a string body from `at` to its closing quote and `hashes` `#`s.
    fn skip_quoted(&mut self, text: &str, mut at: usize, hashes: usize) -> usize {
        let bytes = text.as_bytes();
        let close: String = std::iter::once('"')
            .chain(std::iter::repeat_n('#', hashes))
            .collect();
        while at < bytes.len() {
            match bytes[at] {
                b'\\' if hashes == 0 => {
                    if bytes.get(at + 1) == Some(&b'\n') {
                        self.line += 1;
                    }
                    at += 2;
                    continue;
                }
                b'\n' => self.line += 1,
                b'"' if text[at..].starts_with(&close) => return at + close.len(),
                _ => {}
            }
            at += 1;
        }
        at
    }
}

/// The `#` count of a raw string opening at `rest` (`r"`, `r#"`), if it is one.
fn raw_string_hashes(rest: &str) -> Option<usize> {
    let after = rest.strip_prefix('r')?;
    let hashes = after.len() - after.trim_start_matches('#').len();
    after[hashes..].starts_with('"').then_some(hashes)
}

/// The length of a char literal at `rest` (`'x'`, `'\n'`, `'\''`), or 1 for a lifetime's quote.
fn char_literal_len(rest: &str) -> usize {
    let bytes = rest.as_bytes();
    if bytes.get(1) == Some(&b'\\') {
        return rest[2..].find('\'').map_or(1, |p| p + 3);
    }
    let mut chars = rest[1..].chars();
    match (chars.next(), chars.next()) {
        (Some(c), Some('\'')) => 2 + c.len_utf8(),
        _ => 1,
    }
}

#[cfg(test)]
#[path = "blocking_tests.rs"]
mod tests;
