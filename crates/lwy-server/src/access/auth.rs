//! Bearer identification: one primary token plus optional injected verifiers for paired devices
//! and for scoped tokens. This module says *who* a bearer is ([`Credential`]); whether that
//! credential may reach a route is the route's class (`routes`).

use crate::access::service_token::{SERVICE_TOKEN_HEADER, ServiceToken, constant_time_eq};
use axum::http::HeaderMap;
use std::sync::Arc;

/// Verifies the token of a **paired device**. Injected by the host (which owns where devices are
/// recorded); this crate only evaluates the predicate. It is consulted on every request, so a
/// revocation takes effect immediately.
pub type DeviceCheck = Arc<dyn Fn(&str) -> bool + Send + Sync>;

/// Classifies a **scoped** token for one request path: the host mints tokens that are valid only
/// for the routes of one extension (a hosted page never holds the primary token), and this
/// verifier answers whether `(token, path)` is a live scoped token and whether its scope admits
/// the path. Consulted on every request, so expiry and revocation take effect immediately.
pub type ScopeCheck = Arc<dyn Fn(&str, &str) -> ScopeVerdict + Send + Sync>;

/// A scope verifier's answer for one `(token, path)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopeVerdict {
    /// Not a live scoped token (never minted, expired, or revoked).
    Unknown,
    /// A live scoped token whose scope does not include the path.
    Outside,
    /// A live scoped token whose scope includes the path.
    Within,
}

/// Who presented a request, as far as the bearer header says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Credential {
    /// No `Authorization: Bearer` value, or an empty one.
    Absent,
    /// A bearer no verifier recognizes: wrong, expired, or revoked.
    Unrecognized,
    /// The primary token.
    Primary,
    /// A paired device's token (only where a device verifier is attached).
    Device,
    /// A live scoped token; `in_scope` says whether its scope admits the request path.
    Scoped {
        /// Whether the token's scope includes the request path.
        in_scope: bool,
    },
}

/// Where [`Auth`] reads the presented token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TokenSource {
    /// `Authorization: Bearer <token>`.
    Bearer,
    /// The proxy's service header ([`SERVICE_TOKEN_HEADER`]).
    ServiceHeader,
}

/// Bearer authentication capability: one **primary** token + an optional **device verifier**
/// + an optional **scope verifier**.
///
/// This type does no file I/O; device and scope verification are injected closures. The
/// primary token is compared in constant time.
#[derive(Clone)]
pub struct Auth {
    primary: Arc<String>,
    source: TokenSource,
    device_check: Option<DeviceCheck>,
    scope_check: Option<ScopeCheck>,
}

impl Auth {
    /// Primary token only. Surrounding ASCII whitespace (a token file's trailing newline) is
    /// removed, so the stored token compares the same way as a trimmed bearer. An empty primary
    /// never matches anything.
    pub fn new(primary: impl Into<String>) -> Self {
        let primary: String = primary.into();
        let primary = primary
            .trim_matches(|c: char| c.is_ascii_whitespace())
            .to_string();
        Self {
            primary: Arc::new(primary),
            source: TokenSource::Bearer,
            device_check: None,
            scope_check: None,
        }
    }

    /// A boundary service's auth: the primary credential is `token`, presented in
    /// [`SERVICE_TOKEN_HEADER`] by the host's reverse proxy; a bearer header is ignored. Routes
    /// classed [`crate::RouteClass::Primary`] then admit only relayed requests.
    pub fn service(token: ServiceToken) -> Self {
        Self {
            source: TokenSource::ServiceHeader,
            ..Self::new(token.expose())
        }
    }

    /// Attach the paired-device token verifier.
    pub fn with_device_check(mut self, f: DeviceCheck) -> Self {
        self.device_check = Some(f);
        self
    }

    /// Attach the scoped-token verifier.
    pub fn with_scope_check(mut self, f: ScopeCheck) -> Self {
        self.scope_check = Some(f);
        self
    }

    /// The credential the request's headers carry (the bearer, or the service header for
    /// [`Auth::service`]), for a request to `path`.
    pub fn credential(&self, headers: &HeaderMap, path: &str) -> Credential {
        let token = match self.source {
            TokenSource::Bearer => bearer_token(headers),
            TokenSource::ServiceHeader => service_header(headers),
        };
        self.credential_of(token, path)
    }

    /// The credential `token` is, for a request to `path`. The primary is checked first, then
    /// the scope verifier, then the device verifier (which may read the host's device table).
    pub fn credential_of(&self, token: &str, path: &str) -> Credential {
        if token.is_empty() {
            return Credential::Absent;
        }
        if constant_time_eq(token.as_bytes(), self.primary.as_bytes()) {
            return Credential::Primary;
        }
        match self.scope_check.as_ref().map(|f| f(token, path)) {
            Some(ScopeVerdict::Within) => return Credential::Scoped { in_scope: true },
            Some(ScopeVerdict::Outside) => return Credential::Scoped { in_scope: false },
            Some(ScopeVerdict::Unknown) | None => {}
        }
        if self.device_check.as_ref().is_some_and(|f| f(token)) {
            return Credential::Device;
        }
        Credential::Unrecognized
    }
}

/// The token after `Bearer `, with surrounding ASCII whitespace (spaces, tabs, CR, LF) removed.
/// A token that is empty after trimming is absent.
pub(crate) fn bearer_token(headers: &HeaderMap) -> &str {
    let raw = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    raw.strip_prefix("Bearer ")
        .unwrap_or("")
        .trim_matches(|c: char| c.is_ascii_whitespace())
}

/// The service header's value, trimmed like a bearer; empty when absent.
fn service_header(headers: &HeaderMap) -> &str {
    headers
        .get(SERVICE_TOKEN_HEADER)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .trim_matches(|c: char| c.is_ascii_whitespace())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(value: &str) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert("authorization", value.parse().unwrap());
        h
    }

    #[test]
    fn primary_is_recognized_and_others_are_not() {
        let auth = Auth::new("secret");
        assert_eq!(auth.credential(&HeaderMap::new(), "/x"), Credential::Absent);
        assert_eq!(
            auth.credential(&headers("Bearer secret"), "/x"),
            Credential::Primary
        );
        assert_eq!(
            auth.credential(&headers("Bearer wrong"), "/x"),
            Credential::Unrecognized
        );
        assert_eq!(
            auth.credential(&headers("Basic secret"), "/x"),
            Credential::Absent
        );
    }

    #[test]
    fn surrounding_whitespace_is_trimmed_on_both_sides() {
        // A pasted token often carries a trailing newline or spaces; a token file ends in `\n`.
        // An HTTP header value cannot carry CR or LF (the parser rejects or strips them), so the
        // header cases use spaces and tabs; the stored side covers the newline.
        let auth = Auth::new("secret\n");
        for value in ["Bearer secret  ", "Bearer \tsecret\t", "Bearer   secret"] {
            assert_eq!(
                auth.credential(&headers(value), "/x"),
                Credential::Primary,
                "`{value}` is accepted"
            );
        }
        assert_eq!(
            auth.credential(&headers("Bearer other  "), "/x"),
            Credential::Unrecognized
        );
        assert_eq!(
            auth.credential(&headers("Bearer  \t "), "/x"),
            Credential::Absent,
            "whitespace only is absent"
        );
    }

    #[test]
    fn empty_primary_never_matches() {
        // Otherwise a request without an Authorization header would pass by mistake.
        let auth = Auth::new(" \n");
        assert_eq!(auth.credential(&HeaderMap::new(), "/x"), Credential::Absent);
        assert_eq!(
            auth.credential(&headers("Bearer "), "/x"),
            Credential::Absent
        );
    }

    #[test]
    fn scoped_and_device_tokens_are_told_apart() {
        let auth = Auth::new("primary")
            .with_scope_check(Arc::new(|token: &str, path: &str| match token {
                "ext-tok" if path.starts_with("/api/reports") => ScopeVerdict::Within,
                "ext-tok" => ScopeVerdict::Outside,
                _ => ScopeVerdict::Unknown,
            }))
            .with_device_check(Arc::new(|t: &str| t == "dev-tok"));
        assert_eq!(
            auth.credential_of("ext-tok", "/api/reports/latest"),
            Credential::Scoped { in_scope: true }
        );
        assert_eq!(
            auth.credential_of("ext-tok", "/api/entities"),
            Credential::Scoped { in_scope: false }
        );
        assert_eq!(auth.credential_of("dev-tok", "/x"), Credential::Device);
        assert_eq!(auth.credential_of("primary", "/x"), Credential::Primary);
        assert_eq!(auth.credential_of("nope", "/x"), Credential::Unrecognized);
        // Without the verifiers the same tokens are unrecognized.
        let plain = Auth::new("primary");
        assert_eq!(
            plain.credential_of("ext-tok", "/api/reports/latest"),
            Credential::Unrecognized
        );
        assert_eq!(
            plain.credential_of("dev-tok", "/x"),
            Credential::Unrecognized
        );
    }

    #[test]
    fn service_auth_reads_only_the_service_header() {
        let auth = Auth::service(ServiceToken::new("svc").unwrap());
        let mut relayed = HeaderMap::new();
        relayed.insert(SERVICE_TOKEN_HEADER, "svc".parse().unwrap());
        assert_eq!(auth.credential(&relayed, "/x"), Credential::Primary);
        // The same value as a bearer is not the service credential.
        assert_eq!(
            auth.credential(&headers("Bearer svc"), "/x"),
            Credential::Absent
        );
        let mut wrong = HeaderMap::new();
        wrong.insert(SERVICE_TOKEN_HEADER, "other".parse().unwrap());
        assert_eq!(auth.credential(&wrong, "/x"), Credential::Unrecognized);
    }

    #[test]
    fn device_revocation_takes_effect_on_the_next_request() {
        let paired = Arc::new(std::sync::Mutex::new(vec!["dev-tok".to_string()]));
        let p2 = paired.clone();
        let auth = Auth::new("primary").with_device_check(Arc::new(move |t: &str| {
            p2.lock().unwrap().iter().any(|d| d == t)
        }));
        assert_eq!(auth.credential_of("dev-tok", "/x"), Credential::Device);
        paired.lock().unwrap().clear();
        assert_eq!(
            auth.credential_of("dev-tok", "/x"),
            Credential::Unrecognized
        );
    }
}
