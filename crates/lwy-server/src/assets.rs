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
mod tests {
    use super::*;

    const TABLE: &[Asset] = &[
        Asset {
            path: "index.js",
            content_type: "application/javascript; charset=utf-8",
            body: "console.log(1)",
        },
        Asset {
            path: "style.css",
            content_type: "text/css; charset=utf-8",
            body: "body{}",
        },
    ];

    #[test]
    fn lookup_is_exact_match_no_traversal() {
        assert!(find_asset(TABLE, "index.js").is_some());
        for evil in [
            "../secret",
            "../../etc/passwd",
            "index.js/../../x",
            "/abs/path",
            "./index.js",
        ] {
            assert!(
                find_asset(TABLE, evil).is_none(),
                "traversal `{evil}` must not resolve"
            );
        }
    }

    #[test]
    fn response_carries_the_content_type_or_404() {
        let found = asset_response(find_asset(TABLE, "style.css"));
        assert_eq!(found.status(), StatusCode::OK);
        assert_eq!(
            found.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/css; charset=utf-8"
        );
        assert_eq!(asset_response(None).status(), StatusCode::NOT_FOUND);
    }

    // A woff2 signature followed by bytes that are not valid UTF-8.
    const FONT: &[u8] = &[0x77, 0x4f, 0x46, 0x32, 0x00, 0xff, 0xfe, 0x80];
    const BINARY: &[BinaryAsset] = &[BinaryAsset {
        path: "assets/font.woff2",
        content_type: "font/woff2",
        body: FONT,
    }];

    #[tokio::test]
    async fn binary_assets_are_served_byte_for_byte_with_the_same_lookup_rules() {
        let found = binary_asset_response(find_binary_asset(BINARY, "assets/font.woff2"));
        assert_eq!(found.status(), StatusCode::OK);
        assert_eq!(
            found.headers().get(header::CONTENT_TYPE).unwrap(),
            "font/woff2"
        );
        let body = axum::body::to_bytes(found.into_body(), 1 << 10)
            .await
            .unwrap();
        assert_eq!(&body[..], FONT);
        for evil in [
            "../assets/font.woff2",
            "assets/../assets/font.woff2",
            "font.woff2",
        ] {
            assert!(find_binary_asset(BINARY, evil).is_none(), "`{evil}`");
        }
        assert_eq!(binary_asset_response(None).status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn text_assets_keep_their_body_bytes() {
        let found = asset_response(find_asset(TABLE, "index.js"));
        let body = axum::body::to_bytes(found.into_body(), 1 << 10)
            .await
            .unwrap();
        assert_eq!(&body[..], b"console.log(1)");
    }
}
