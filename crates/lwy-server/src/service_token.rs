//! The credential a host's reverse proxy presents to a boundary service.
//!
//! The proxy never forwards the caller's own credentials (`Authorization`, `Cookie`); it sends
//! [`SERVICE_TOKEN_HEADER`] with the service's secret instead, so a service admits exactly the
//! requests its host relayed. The host and the service read the same secret; where it lives is
//! the host's decision, not this crate's. A service checks it with [`crate::Auth::service`].

use std::fmt;
use std::sync::Arc;

/// The request header that carries a [`ServiceToken`] from the proxy to the service.
pub const SERVICE_TOKEN_HEADER: &str = "x-lwy-service-token";

/// A service secret. Its `Debug` form never shows the value, and comparisons take the same time
/// whatever the presented token's content.
#[derive(Clone)]
pub struct ServiceToken(Arc<str>);

impl ServiceToken {
    /// The token with surrounding ASCII whitespace (a token file's trailing newline) removed;
    /// `None` when nothing is left, because an empty secret would admit an absent header.
    pub fn new(token: impl AsRef<str>) -> Option<Self> {
        let token = token
            .as_ref()
            .trim_matches(|c: char| c.is_ascii_whitespace());
        (!token.is_empty()).then(|| Self(Arc::from(token)))
    }

    /// Whether `presented` is this token, compared in constant time.
    pub fn matches(&self, presented: &str) -> bool {
        constant_time_eq(self.0.as_bytes(), presented.as_bytes())
    }

    /// The raw value, for the proxy's outgoing header.
    pub(crate) fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for ServiceToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ServiceToken(<redacted>)")
    }
}

impl PartialEq for ServiceToken {
    fn eq(&self, other: &Self) -> bool {
        self.matches(&other.0)
    }
}

impl Eq for ServiceToken {}

/// Byte equality whose running time depends only on the lengths. Token lengths are not secret
/// (every generated token has the same length), so a length mismatch returns early.
pub(crate) fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_tokens_are_refused_and_whitespace_is_trimmed() {
        assert!(ServiceToken::new("").is_none());
        assert!(ServiceToken::new(" \n").is_none());
        let token = ServiceToken::new("secret\n").unwrap();
        assert!(token.matches("secret"));
        assert!(!token.matches("secret\n"));
        assert!(!token.matches("secreT"));
        assert!(!token.matches(""));
    }

    #[test]
    fn debug_never_shows_the_value() {
        let token = ServiceToken::new("hidden-value").unwrap();
        assert!(!format!("{token:?}").contains("hidden-value"));
    }

    #[test]
    fn constant_time_eq_is_byte_equality() {
        assert!(constant_time_eq(b"abc", b"abc"));
        assert!(!constant_time_eq(b"abc", b"abd"));
        assert!(!constant_time_eq(b"abc", b"abcd"));
        assert!(constant_time_eq(b"", b""));
    }
}
