use super::*;

const TABLE: &[Asset] = &[
    Asset {
        path: "index.js",
        content_type: "text/javascript; charset=utf-8",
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
