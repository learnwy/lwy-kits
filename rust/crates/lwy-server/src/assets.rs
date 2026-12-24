//! Embedded static assets: an in-memory table matched exactly by path.
//!
//! Security: assets are embedded at compile time and form an in-memory table matched exactly by
//! `path`, **never touching the filesystem**, so a request path cannot escape the asset
//! directory (`../` and the like simply fail to match → 404).

use crate::error::ApiError;
use axum::{
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use lwy_wire::ErrorCode;

/// A static asset (embedded at compile time).
#[derive(Debug, Clone)]
pub struct Asset {
    /// Path relative to the asset mount point (such as `index.js`).
    pub path: &'static str,
    /// MIME type.
    pub content_type: &'static str,
    /// Content (embedded with `include_str!`).
    pub body: &'static str,
}

/// A static asset with a byte body (embedded with `include_bytes!`), for files that are not
/// UTF-8 text, such as fonts and images. Lookup and responses follow [`Asset`]'s rules.
#[derive(Debug, Clone)]
pub struct BinaryAsset {
    /// Path relative to the asset mount point (such as `assets/font.woff2`).
    pub path: &'static str,
    /// MIME type.
    pub content_type: &'static str,
    /// Content, served byte for byte.
    pub body: &'static [u8],
}

/// The first asset whose path equals `path` exactly.
pub fn find_asset<'a>(
    assets: impl IntoIterator<Item = &'a Asset>,
    path: &str,
) -> Option<&'a Asset> {
    assets.into_iter().find(|a| a.path == path)
}

/// The first binary asset whose path equals `path` exactly.
pub fn find_binary_asset<'a>(
    assets: impl IntoIterator<Item = &'a BinaryAsset>,
    path: &str,
) -> Option<&'a BinaryAsset> {
    assets.into_iter().find(|a| a.path == path)
}

/// `200` with the asset's content type and body, or `404 asset not found`.
pub fn asset_response(asset: Option<&Asset>) -> Response {
    found_or_404(asset.map(|a| (a.content_type, a.body.as_bytes())))
}

/// `200` with the binary asset's content type and its bytes unchanged, or `404 asset not found`.
pub fn binary_asset_response(asset: Option<&BinaryAsset>) -> Response {
    found_or_404(asset.map(|a| (a.content_type, a.body)))
}

fn found_or_404(found: Option<(&'static str, &'static [u8])>) -> Response {
    match found {
        Some((content_type, body)) => {
            (StatusCode::OK, [(header::CONTENT_TYPE, content_type)], body).into_response()
        }
        None => ApiError::new(ErrorCode::NotFound, "asset not found").into_response(),
    }
}

#[cfg(test)]
mod tests;
