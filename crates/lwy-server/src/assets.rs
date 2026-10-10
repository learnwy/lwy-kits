//! Embedded static assets: an in-memory table matched exactly by path.
//!
//! Security: assets are embedded at compile time and form an in-memory table matched exactly by
//! `path`, **never touching the filesystem**, so a request path cannot escape the asset
//! directory (`../` and the like simply fail to match → 404).

use axum::{
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};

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

/// The first asset whose path equals `path` exactly.
pub fn find_asset<'a>(
    assets: impl IntoIterator<Item = &'a Asset>,
    path: &str,
) -> Option<&'a Asset> {
    assets.into_iter().find(|a| a.path == path)
}

/// `200` with the asset's content type and body, or `404 asset not found`.
pub fn asset_response(asset: Option<&Asset>) -> Response {
    match asset {
        Some(a) => (
            StatusCode::OK,
            [(header::CONTENT_TYPE, a.content_type)],
            a.body,
        )
            .into_response(),
        None => (StatusCode::NOT_FOUND, "asset not found").into_response(),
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
}
