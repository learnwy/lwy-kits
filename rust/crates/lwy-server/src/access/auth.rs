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
mod tests;
