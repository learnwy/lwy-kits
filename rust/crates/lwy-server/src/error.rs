//! Error responses: every refusal a server built on this crate sends is the one wire body,
//! `lwy_wire::ErrorBody`, as JSON with the status its `code` owns.

use axum::{
    Json,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use lwy_wire::{ErrorBody, ErrorCode};

/// A refusal: an [`ErrorBody`] that answers as JSON with its code's status.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApiError(ErrorBody);

impl ApiError {
    /// A refusal with `code` and an English `message` for logs and developers.
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self(ErrorBody::new(code, message))
    }

    /// With the occurrence's specifics.
    #[must_use]
    pub fn with_detail(self, detail: impl Into<String>) -> Self {
        Self(self.0.with_detail(detail))
    }

    /// With what the caller can do.
    #[must_use]
    pub fn with_fix(self, fix: impl Into<String>) -> Self {
        Self(self.0.with_fix(fix))
    }

    /// With the refusing check's name.
    #[must_use]
    pub fn with_check(self, check: impl Into<String>) -> Self {
        Self(self.0.with_check(check))
    }

    /// The body as sent.
    pub fn body(&self) -> &ErrorBody {
        &self.0
    }

    /// The HTTP status the code owns.
    pub fn status(&self) -> StatusCode {
        StatusCode::from_u16(self.0.code.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR)
    }
}

impl From<ErrorBody> for ApiError {
    fn from(body: ErrorBody) -> Self {
        Self(body)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status(), Json(self.0)).into_response()
    }
}

/// A refusal that must not be cached (an auth decision): the body plus `cache-control:
/// no-store`.
pub(crate) fn uncacheable(error: ApiError) -> Response {
    (
        error.status(),
        [(header::CACHE_CONTROL, "no-store")],
        Json(error.0),
    )
        .into_response()
}

#[cfg(test)]
mod tests;
