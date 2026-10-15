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
mod tests {
    use super::*;
    use axum::body::to_bytes;

    #[tokio::test]
    async fn answers_json_with_the_codes_status() {
        let response = ApiError::new(ErrorCode::NotFound, "unknown extension")
            .with_detail("lab")
            .into_response();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(response.headers()[header::CONTENT_TYPE], "application/json");
        let body = to_bytes(response.into_body(), 1024).await.unwrap();
        let body: ErrorBody = serde_json::from_slice(&body).unwrap();
        assert_eq!(body.code, ErrorCode::NotFound);
        assert_eq!(body.detail.as_deref(), Some("lab"));
    }
}
