//! The one HTTP error body every daemon (and every server built on the kits) answers with.
//!
//! `code` is the stable, machine-readable class a client branches on and maps to its own
//! wording; `message` is one English sentence for logs and developers; `detail`, `fix`, and
//! `check` are optional specifics. A client never parses `message`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The class of a refusal, stable across releases. Each code has one HTTP status (named on
/// each value); a new code is a contract change for every client.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// The request is malformed or names an invalid value (400).
    BadRequest,
    /// No credential, or one the server does not recognize (401).
    Unauthorized,
    /// A recognized credential that may not reach this route (403).
    Forbidden,
    /// The named resource does not exist (404).
    NotFound,
    /// The resource exists but is not in a state that admits the request (409).
    Conflict,
    /// The request body exceeds the route's limit (413).
    PayloadTooLarge,
    /// Too many requests in the current rate-limit window (429).
    RateLimited,
    /// The server cannot perform this on this host or build (501).
    Unsupported,
    /// The server failed while handling a valid request (500).
    Internal,
    /// An upstream service answered badly or not at all (502).
    Upstream,
    /// A dependency the route needs is not available right now (503).
    Unavailable,
    /// An upstream or bounded operation ran out of time (504).
    Timeout,
}

impl ErrorCode {
    /// Every code, in contract order.
    pub const ALL: [ErrorCode; 12] = [
        ErrorCode::BadRequest,
        ErrorCode::Unauthorized,
        ErrorCode::Forbidden,
        ErrorCode::NotFound,
        ErrorCode::Conflict,
        ErrorCode::PayloadTooLarge,
        ErrorCode::RateLimited,
        ErrorCode::Unsupported,
        ErrorCode::Internal,
        ErrorCode::Upstream,
        ErrorCode::Unavailable,
        ErrorCode::Timeout,
    ];

    /// The HTTP status a response with this code carries.
    pub fn status(self) -> u16 {
        match self {
            ErrorCode::BadRequest => 400,
            ErrorCode::Unauthorized => 401,
            ErrorCode::Forbidden => 403,
            ErrorCode::NotFound => 404,
            ErrorCode::Conflict => 409,
            ErrorCode::PayloadTooLarge => 413,
            ErrorCode::RateLimited => 429,
            ErrorCode::Internal => 500,
            ErrorCode::Unsupported => 501,
            ErrorCode::Upstream => 502,
            ErrorCode::Unavailable => 503,
            ErrorCode::Timeout => 504,
        }
    }

    /// The code a bare status stands for: the exact code when one owns it, else the class
    /// (`BadRequest` for any other 4xx, `Internal` for any other status).
    pub fn for_status(status: u16) -> ErrorCode {
        ErrorCode::ALL
            .into_iter()
            .find(|code| code.status() == status)
            .unwrap_or(if (400..500).contains(&status) {
                ErrorCode::BadRequest
            } else {
                ErrorCode::Internal
            })
    }

    /// The wire spelling (`not_found`).
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorCode::BadRequest => "bad_request",
            ErrorCode::Unauthorized => "unauthorized",
            ErrorCode::Forbidden => "forbidden",
            ErrorCode::NotFound => "not_found",
            ErrorCode::Conflict => "conflict",
            ErrorCode::PayloadTooLarge => "payload_too_large",
            ErrorCode::RateLimited => "rate_limited",
            ErrorCode::Unsupported => "unsupported",
            ErrorCode::Internal => "internal",
            ErrorCode::Upstream => "upstream",
            ErrorCode::Unavailable => "unavailable",
            ErrorCode::Timeout => "timeout",
        }
    }
}

/// The JSON body of every error response (`content-type: application/json`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ErrorBody {
    /// The stable class of the refusal; clients branch and choose wording on this.
    pub code: ErrorCode,
    /// One English sentence for logs and developers; never parsed, never shown as-is.
    pub message: String,
    /// Specifics of this occurrence (the rejected value, the failing path).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// What the caller can do about it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fix: Option<String>,
    /// The named precondition that refused the request (a readiness check such as `slug`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check: Option<String>,
}

impl ErrorBody {
    /// A body with `code` and `message` only.
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            detail: None,
            fix: None,
            check: None,
        }
    }

    /// With the occurrence's specifics.
    #[must_use]
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// With what the caller can do.
    #[must_use]
    pub fn with_fix(mut self, fix: impl Into<String>) -> Self {
        self.fix = Some(fix.into());
        self
    }

    /// With the refusing check's name.
    #[must_use]
    pub fn with_check(mut self, check: impl Into<String>) -> Self {
        self.check = Some(check.into());
        self
    }

    /// Whether `check` is a machine-readable check slug (`^[a-z0-9_-]+$`, no whitespace or prose).
    pub fn is_valid_check_slug(check: &str) -> bool {
        !check.is_empty()
            && check
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_round_trip_and_own_one_status_each() {
        let mut statuses = std::collections::BTreeSet::new();
        for code in ErrorCode::ALL {
            let wire = serde_json::to_value(code).unwrap();
            assert_eq!(wire, code.as_str());
            assert_eq!(serde_json::from_value::<ErrorCode>(wire).unwrap(), code);
            assert!(statuses.insert(code.status()), "{code:?} shares a status");
            assert_eq!(ErrorCode::for_status(code.status()), code);
        }
        assert_eq!(ErrorCode::for_status(429), ErrorCode::RateLimited);
        assert_eq!(ErrorCode::for_status(418), ErrorCode::BadRequest);
        assert_eq!(ErrorCode::for_status(507), ErrorCode::Internal);
    }

    #[test]
    fn check_slug_validator_accepts_machine_slugs_and_rejects_prose() {
        assert!(ErrorBody::is_valid_check_slug("if-match"));
        assert!(ErrorBody::is_valid_check_slug("service-auth"));
        assert!(ErrorBody::is_valid_check_slug("lore_validation"));
        assert!(!ErrorBody::is_valid_check_slug(""));
        assert!(!ErrorBody::is_valid_check_slug(
            "name a project from GET /api"
        ));
        assert!(!ErrorBody::is_valid_check_slug("UpperCase"));
    }

    #[test]
    fn the_body_omits_absent_specifics_and_round_trips() {
        let body = ErrorBody::new(ErrorCode::NotFound, "unknown extension");
        assert_eq!(
            serde_json::to_string(&body).unwrap(),
            r#"{"code":"not_found","message":"unknown extension"}"#
        );
        let full = body.with_detail("x").with_fix("y").with_check("slug");
        let text = serde_json::to_string(&full).unwrap();
        assert_eq!(serde_json::from_str::<ErrorBody>(&text).unwrap(), full);
    }
}
