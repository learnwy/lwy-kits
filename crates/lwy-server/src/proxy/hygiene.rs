//! Shared HTTP proxy header hygiene and upstream path-join guards.
//!
//! Used by `lwy-server`'s own prefix reverse proxy and by host-specific proxies (such as a
//! streaming model proxy) so hop-by-hop stripping, credential isolation, `Connection`-nominated
//! header removal, and dot-segment/path-normalization refusal have one implementation.

use axum::http::{HeaderMap, HeaderName, HeaderValue, header};

/// Request headers always stripped before upstream dispatch: target `Host`, caller credentials,
/// and RFC 9110 §7.6.1 hop-by-hop headers.
const BASE_STRIPPED_REQUEST_HEADERS: &[&str] = &[
    "host",
    "authorization",
    "proxy-authorization",
    "cookie",
    "connection",
    "keep-alive",
    "proxy-connection",
    "te",
    "trailer",
    "transfer-encoding",
    "upgrade",
];

/// Response headers always stripped when relaying an upstream response: RFC 9110 hop-by-hop
/// headers and `set-cookie`.
const BASE_STRIPPED_RESPONSE_HEADERS: &[&str] = &[
    "connection",
    "keep-alive",
    "proxy-authenticate",
    "proxy-authorization",
    "set-cookie",
    "te",
    "trailer",
    "transfer-encoding",
    "upgrade",
];

/// Lowercase header names nominated for hop-by-hop removal by `Connection` headers.
pub fn connection_nominated_headers(headers: &HeaderMap) -> Vec<String> {
    headers
        .get_all(header::CONNECTION)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .map(|name| name.trim().to_ascii_lowercase())
        .filter(|name| !name.is_empty())
        .collect()
}

/// Filter incoming request headers for upstream forwarding, stripping base hop-by-hop and
/// credential headers, `Connection`-nominated headers, and caller-supplied `extra_strip`
/// lowercase header names.
pub fn filter_request_headers(incoming: &HeaderMap, extra_strip: &[&str]) -> HeaderMap {
    let nominated = connection_nominated_headers(incoming);
    let mut out = HeaderMap::new();
    for (name, value) in incoming {
        let lower = name.as_str();
        if BASE_STRIPPED_REQUEST_HEADERS.contains(&lower)
            || extra_strip.contains(&lower)
            || nominated.iter().any(|n| n == lower)
        {
            continue;
        }
        out.append(name.clone(), value.clone());
    }
    out
}

/// Filter upstream response headers for relaying back to a caller, stripping base hop-by-hop and
/// `Set-Cookie` headers, `Connection`-nominated headers, and caller-supplied `extra_strip`
/// lowercase header names.
pub fn filter_response_headers(
    incoming: &HeaderMap,
    extra_strip: &[&str],
) -> Vec<(HeaderName, HeaderValue)> {
    let nominated = connection_nominated_headers(incoming);
    let mut out = Vec::new();
    for (name, value) in incoming {
        let lower = name.as_str();
        if BASE_STRIPPED_RESPONSE_HEADERS.contains(&lower)
            || extra_strip.contains(&lower)
            || nominated.iter().any(|n| n == lower)
        {
            continue;
        }
        out.push((name.clone(), value.clone()));
    }
    out
}

/// Join `raw_suffix` onto `base_url` while preserving valid percent-encoding, rejecting
/// backslashes and dot-segments across both raw and decoded paths, and ensuring URL normalization
/// does not change the resulting path.
pub fn join_upstream_url(
    base_url: &str,
    raw_suffix: &str,
    decoded_suffix: &str,
    query: Option<&str>,
) -> Option<lwy_http::Url> {
    let base = base_url.trim().trim_end_matches('/');
    let trimmed = raw_suffix.trim_start_matches('/');
    let decoded_trimmed = decoded_suffix.trim_start_matches('/');
    if trimmed.contains('\\')
        || decoded_trimmed.contains('\\')
        || has_dot_segment(trimmed)
        || has_dot_segment(decoded_trimmed)
    {
        return None;
    }
    let base_parsed = lwy_http::Url::parse(base).ok()?;
    let expected_path = if trimmed.is_empty() {
        base_parsed.path().to_string()
    } else {
        format!("{}/{}", base_parsed.path().trim_end_matches('/'), trimmed)
    };
    let mut full = if trimmed.is_empty() {
        base.to_string()
    } else {
        format!("{base}/{trimmed}")
    };
    if let Some(q) = query {
        full.push('?');
        full.push_str(q);
    }
    let parsed = lwy_http::Url::parse(&full).ok()?;
    if parsed.path() != expected_path {
        return None;
    }
    Some(parsed)
}

fn has_dot_segment(path: &str) -> bool {
    path.split('/').any(|seg| {
        seg == "."
            || seg == ".."
            || seg.eq_ignore_ascii_case("%2e")
            || seg.eq_ignore_ascii_case("%2e%2e")
            || seg.eq_ignore_ascii_case(".%2e")
            || seg.eq_ignore_ascii_case("%2e.")
    })
}

#[cfg(test)]
mod tests {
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
}
