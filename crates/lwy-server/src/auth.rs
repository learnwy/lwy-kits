//! Bearer verification: one primary token plus an optional injected verifier for paired devices.

use axum::http::{HeaderMap, StatusCode};
use std::sync::Arc;

/// Verifies the token of a **paired device**. Injected by the host (which owns where devices are
/// recorded); this crate only evaluates the predicate. It is consulted on every request, so a
/// revocation takes effect immediately.
pub type DeviceCheck = Arc<dyn Fn(&str) -> bool + Send + Sync>;

/// Verifies a **scoped** token for one request path: the host mints tokens that are valid only
/// for the routes of one extension (a hosted page never holds the primary token), and this
/// predicate answers whether `(token, path)` is within that scope. Consulted on every request,
/// so expiry and revocation take effect immediately.
pub type ScopeCheck = Arc<dyn Fn(&str, &str) -> bool + Send + Sync>;

/// Bearer authentication capability: one **primary** token + an optional **device verifier**
/// + an optional **scope verifier**.
///
/// This type does no file I/O; device and scope verification are injected closures.
#[derive(Clone)]
pub struct Auth {
    primary: Arc<String>,
    device_check: Option<DeviceCheck>,
    scope_check: Option<ScopeCheck>,
}

impl Auth {
    /// Primary token only. Surrounding ASCII whitespace (a token file's trailing newline) is
    /// removed, so the stored token compares the same way as a trimmed bearer.
    pub fn new(primary: impl Into<String>) -> Self {
        let primary: String = primary.into();
        let primary = primary
            .trim_matches(|c: char| c.is_ascii_whitespace())
            .to_string();
        Self {
            primary: Arc::new(primary),
            device_check: None,
            scope_check: None,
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

    /// Whether a nonempty token may reach `path`: the primary always, a scoped token only where
    /// its scope verifier admits it. Paired devices are not admitted here.
    pub fn accepts_for_path(&self, token: &str, path: &str) -> bool {
        if self.accepts_primary(token) {
            return true;
        }
        !token.is_empty()
            && self
                .scope_check
                .as_ref()
                .map(|f| f(token, path))
                .unwrap_or(false)
    }

    /// Whether a token is valid for a route that explicitly admits paired devices.
    pub fn accepts(&self, token: &str) -> bool {
        if token.is_empty() {
            return false;
        }
        if token == self.primary.as_str() {
            return true;
        }
        self.device_check
            .as_ref()
            .map(|f| f(token))
            .unwrap_or(false)
    }

    /// Whether a nonempty token is the primary token, excluding paired devices.
    pub fn accepts_primary(&self, token: &str) -> bool {
        !token.is_empty() && token == self.primary.as_str()
    }
}

/// Validate the primary bearer for protected routes; paired tokens are denied by default.
pub fn check_bearer(headers: &HeaderMap, auth: &Auth) -> Result<(), (StatusCode, &'static str)> {
    check_primary_bearer(headers, auth)
}

/// Validate a primary bearer for host controls and other primary-only routes.
pub fn check_primary_bearer(
    headers: &HeaderMap,
    auth: &Auth,
) -> Result<(), (StatusCode, &'static str)> {
    if auth.accepts_primary(bearer_token(headers)) {
        Ok(())
    } else {
        Err((StatusCode::UNAUTHORIZED, "missing or invalid bearer token"))
    }
}

/// Opt in to paired-device access on a specific route.
pub fn check_paired_or_primary_bearer(
    headers: &HeaderMap,
    auth: &Auth,
) -> Result<(), (StatusCode, &'static str)> {
    if auth.accepts(bearer_token(headers)) {
        Ok(())
    } else {
        Err((StatusCode::UNAUTHORIZED, "missing or invalid bearer token"))
    }
}

/// Validate the primary bearer, or a scoped token whose scope admits this request path. For
/// routes an extension's own page may call: its proxied API, its store, its events.
pub fn check_scoped_or_primary_bearer(
    headers: &HeaderMap,
    path: &str,
    auth: &Auth,
) -> Result<(), (StatusCode, &'static str)> {
    if auth.accepts_for_path(bearer_token(headers), path) {
        Ok(())
    } else {
        Err((StatusCode::UNAUTHORIZED, "missing or invalid bearer token"))
    }
}

/// The token after `Bearer `, with surrounding ASCII whitespace (spaces, tabs, CR, LF) removed.
/// A token that is empty after trimming is absent, and every `accepts*` refuses an empty token.
fn bearer_token(headers: &HeaderMap) -> &str {
    let raw = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    raw.strip_prefix("Bearer ")
        .unwrap_or("")
        .trim_matches(|c: char| c.is_ascii_whitespace())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bearer_check() {
        let auth = Auth::new("secret");
        let mut h = HeaderMap::new();
        assert!(check_bearer(&h, &auth).is_err());
        h.insert("authorization", "Bearer secret".parse().unwrap());
        assert!(check_bearer(&h, &auth).is_ok());
        h.insert("authorization", "Bearer wrong".parse().unwrap());
        assert!(check_bearer(&h, &auth).is_err());
    }

    #[test]
    fn surrounding_whitespace_is_trimmed_on_both_sides() {
        // A pasted token often carries a trailing newline or spaces; a token file ends in `\n`.
        // An HTTP header value cannot carry CR or LF (the parser rejects or strips them), so the
        // header cases use spaces and tabs; the stored side covers the newline.
        let auth = Auth::new("secret\n");
        let mut h = HeaderMap::new();
        for value in ["Bearer secret  ", "Bearer \tsecret\t", "Bearer   secret"] {
            h.insert("authorization", value.parse().unwrap());
            assert!(check_bearer(&h, &auth).is_ok(), "`{value}` is accepted");
            assert!(check_paired_or_primary_bearer(&h, &auth).is_ok());
        }
        h.insert("authorization", "Bearer other  ".parse().unwrap());
        assert!(
            check_bearer(&h, &auth).is_err(),
            "a different token is refused"
        );
        h.insert("authorization", "Bearer  \t ".parse().unwrap());
        assert!(
            check_bearer(&h, &auth).is_err(),
            "whitespace only is absent"
        );
        assert!(check_paired_or_primary_bearer(&h, &auth).is_err());
        let blank = Auth::new(" \n");
        assert!(
            check_bearer(&h, &blank).is_err(),
            "a blank primary never matches a blank bearer"
        );
    }

    #[test]
    fn empty_token_never_accepted() {
        // An empty primary never passes (otherwise a request without an Authorization header
        // would pass by mistake).
        let auth = Auth::new("");
        let mut h = HeaderMap::new();
        assert!(check_bearer(&h, &auth).is_err(), "no header → 401");
        h.insert("authorization", "Bearer ".parse().unwrap());
        assert!(check_bearer(&h, &auth).is_err(), "empty bearer → 401");
    }

    #[test]
    fn scoped_token_is_admitted_only_where_its_scope_says() {
        // A hosted page holds a token minted for one extension; it reaches that extension's
        // routes and nothing else. The primary is admitted everywhere; a device token nowhere.
        let auth = Auth::new("primary")
            .with_scope_check(Arc::new(|token: &str, path: &str| {
                token == "ext-tok" && path.starts_with("/api/canteen")
            }))
            .with_device_check(Arc::new(|t: &str| t == "dev-tok"));
        let mut h = HeaderMap::new();
        h.insert("authorization", "Bearer ext-tok".parse().unwrap());
        assert!(check_scoped_or_primary_bearer(&h, "/api/canteen/menu", &auth).is_ok());
        assert!(check_scoped_or_primary_bearer(&h, "/api/entities", &auth).is_err());
        assert!(
            check_bearer(&h, &auth).is_err(),
            "primary-only routes still refuse it"
        );
        h.insert("authorization", "Bearer primary".parse().unwrap());
        assert!(check_scoped_or_primary_bearer(&h, "/api/entities", &auth).is_ok());
        h.insert("authorization", "Bearer dev-tok".parse().unwrap());
        assert!(check_scoped_or_primary_bearer(&h, "/api/canteen/menu", &auth).is_err());
        let plain = Auth::new("primary");
        h.insert("authorization", "Bearer ext-tok".parse().unwrap());
        assert!(check_scoped_or_primary_bearer(&h, "/api/canteen/menu", &plain).is_err());
    }

    #[test]
    fn paired_device_token_requires_explicit_route_opt_in() {
        // Device tokens are valid only on routes with an explicit paired-device grant.
        let paired = std::sync::Arc::new(std::sync::Mutex::new(vec!["dev-tok".to_string()]));
        let p2 = paired.clone();
        let auth = Auth::new("primary").with_device_check(Arc::new(move |t: &str| {
            p2.lock().unwrap().iter().any(|d| d == t)
        }));
        let mut h = HeaderMap::new();
        h.insert("authorization", "Bearer dev-tok".parse().unwrap());
        assert!(check_bearer(&h, &auth).is_err(), "default is primary-only");
        assert!(
            check_paired_or_primary_bearer(&h, &auth).is_ok(),
            "explicit paired-device route accepts the token"
        );
        h.insert("authorization", "Bearer primary".parse().unwrap());
        assert!(check_bearer(&h, &auth).is_ok(), "primary still accepted");
        assert!(check_paired_or_primary_bearer(&h, &auth).is_ok());
        // Revoke the device → rejected immediately (checked on every request, not cached).
        paired.lock().unwrap().clear();
        h.insert("authorization", "Bearer dev-tok".parse().unwrap());
        assert!(
            check_paired_or_primary_bearer(&h, &auth).is_err(),
            "revoked device token rejected"
        );
    }
}
