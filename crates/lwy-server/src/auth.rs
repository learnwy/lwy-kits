//! Bearer verification: one primary token plus an optional injected verifier for paired devices.

use axum::http::{HeaderMap, StatusCode};
use std::sync::Arc;

/// Verifies the token of a **paired device**. Injected by the host (which owns where devices are
/// recorded); this crate only evaluates the predicate. It is consulted on every request, so a
/// revocation takes effect immediately.
pub type DeviceCheck = Arc<dyn Fn(&str) -> bool + Send + Sync>;

/// Bearer authentication capability: one **primary** token + an optional **device verifier**.
///
/// This type does no file I/O; device verification is an injected closure.
#[derive(Clone)]
pub struct Auth {
    primary: Arc<String>,
    device_check: Option<DeviceCheck>,
}

impl Auth {
    /// Primary token only.
    pub fn new(primary: impl Into<String>) -> Self {
        Self {
            primary: Arc::new(primary.into()),
            device_check: None,
        }
    }

    /// Attach the paired-device token verifier.
    pub fn with_device_check(mut self, f: DeviceCheck) -> Self {
        self.device_check = Some(f);
        self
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

fn bearer_token(headers: &HeaderMap) -> &str {
    let raw = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    raw.strip_prefix("Bearer ").unwrap_or("")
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
