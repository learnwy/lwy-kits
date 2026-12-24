//! Single-page-app fallback: deep links of the browser's history routing get the app's
//! `index.html`; reserved prefixes (APIs, assets) and non-GET requests still 404.

use crate::error::ApiError;
use axum::{
    http::Method,
    response::{Html, IntoResponse, Response},
};
use lwy_wire::ErrorCode;

/// The response for an unmatched route: `404` (`not_found`) when `path` starts with one of
/// `reserved_prefixes` or the method is not GET; otherwise `index_html`.
pub fn spa_fallback_response(
    method: &Method,
    path: &str,
    reserved_prefixes: &[&str],
    index_html: &'static str,
) -> Response {
    if reserved_prefixes
        .iter()
        .any(|prefix| path.starts_with(prefix))
        || method != Method::GET
    {
        return ApiError::new(ErrorCode::NotFound, "not found").into_response();
    }
    Html(index_html).into_response()
}

#[cfg(test)]
mod tests;
