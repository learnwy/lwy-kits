use super::*;
use axum::http::StatusCode;

const RESERVED: &[&str] = &["/api/", "/assets/"];

#[test]
fn deep_links_get_the_index_but_reserved_prefixes_and_non_get_do_not() {
    let ok = spa_fallback_response(&Method::GET, "/models", RESERVED, "<html></html>");
    assert_eq!(ok.status(), StatusCode::OK);
    for path in ["/api/nope", "/assets/nope.js"] {
        let r = spa_fallback_response(&Method::GET, path, RESERVED, "<html></html>");
        assert_eq!(r.status(), StatusCode::NOT_FOUND, "{path}");
    }
    let post = spa_fallback_response(&Method::POST, "/models", RESERVED, "<html></html>");
    assert_eq!(post.status(), StatusCode::NOT_FOUND);
}
