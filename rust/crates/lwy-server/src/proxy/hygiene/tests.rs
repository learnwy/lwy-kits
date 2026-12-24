use super::*;

#[test]
fn filters_hop_by_hop_credentials_and_connection_nominated_headers() {
    let mut req = HeaderMap::new();
    req.insert("authorization", HeaderValue::from_static("Bearer secret"));
    req.insert("connection", HeaderValue::from_static("x-custom-hop"));
    req.insert("x-custom-hop", HeaderValue::from_static("drop"));
    req.insert("x-api-key", HeaderValue::from_static("drop-extra"));
    req.insert("x-keep", HeaderValue::from_static("ok"));
    let filtered = filter_request_headers(&req, &["x-api-key"]);
    assert!(filtered.get("authorization").is_none());
    assert!(filtered.get("x-custom-hop").is_none());
    assert!(filtered.get("x-api-key").is_none());
    assert_eq!(filtered.get("x-keep").unwrap(), "ok");

    let mut resp = HeaderMap::new();
    resp.insert("set-cookie", HeaderValue::from_static("sid=1"));
    resp.insert("connection", HeaderValue::from_static("x-resp-hop"));
    resp.insert("x-resp-hop", HeaderValue::from_static("drop"));
    resp.insert(
        "content-type",
        HeaderValue::from_static("text/event-stream"),
    );
    let out = filter_response_headers(&resp, &["content-length"]);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].0, "content-type");
}

#[test]
fn joins_percent_encoded_paths_and_refuses_dot_segments() {
    let ok = join_upstream_url(
        "https://api.example.test",
        "v1/models/foo%20bar",
        "v1/models/foo bar",
        Some("a=1"),
    )
    .unwrap();
    assert_eq!(
        ok.as_str(),
        "https://api.example.test/v1/models/foo%20bar?a=1"
    );
    assert!(
        join_upstream_url("https://api.example.test", "v1/%2e%2e/x", "v1/../x", None).is_none()
    );
    assert!(join_upstream_url("https://api.example.test", "v1\\x", "v1\\x", None).is_none());
}
