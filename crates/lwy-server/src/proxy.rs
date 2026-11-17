//! Reverse proxy over a host-supplied upstream table.
//!
//! Each upstream maps a path prefix to a base URL. A request goes to the upstream with the
//! longest matching prefix. Routes under the host's protected prefix are classified
//! [`RouteClass::PrimaryOrScoped`] and the rest [`RouteClass::Public`]; the host's auth layer
//! enforces them before anything is forwarded. URL normalization must not change the requested
//! path (so a public route cannot be turned into a protected one), and upstream redirects are
//! returned to the client, never followed.
//!
//! The caller's credentials stop here: `Authorization`, `Cookie`, `Proxy-Authorization`, and
//! the hop-by-hop headers are never forwarded. An upstream with a [`ServiceToken`] receives it
//! in [`SERVICE_TOKEN_HEADER`] instead (a value the caller sent there is dropped), so the
//! service admits what its host relayed and nothing a local process sends it directly.

use crate::access::service_token::{SERVICE_TOKEN_HEADER, ServiceToken};
use crate::error::ApiError;
use crate::routes::{RouteClass, Routes};
use axum::{
    body::Body,
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, header},
    response::{IntoResponse, Response},
    routing::any,
};
use lwy_wire::ErrorCode;
use std::sync::Arc;

/// Request bodies larger than this are refused with `413` (`payload_too_large`).
const MAX_BODY_BYTES: usize = 1 << 20;

/// One proxy target: path prefix -> backend base URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Upstream {
    /// The path prefix this upstream serves (such as `/app` or `/api/app`).
    pub path: String,
    /// The backend base URL (`http://host:port`); the request path is appended unchanged.
    pub base: String,
    /// The secret presented to the backend in [`SERVICE_TOKEN_HEADER`]; `None` sends none.
    pub credential: Option<ServiceToken>,
}

/// The upstream client's purpose name in egress refusals.
const PURPOSE: lwy_http::Purpose = lwy_http::Purpose::new("proxy-upstream");

/// Request headers never forwarded: the target's own `Host`, the caller's credentials, the
/// service header (the proxy sets it), and the hop-by-hop headers of RFC 9110 §7.6.1.
const STRIPPED_REQUEST_HEADERS: &[&str] = &[
    "host",
    "authorization",
    "proxy-authorization",
    "cookie",
    SERVICE_TOKEN_HEADER,
    "connection",
    "keep-alive",
    "proxy-connection",
    "te",
    "trailer",
    "transfer-encoding",
    "upgrade",
];

#[derive(Clone)]
struct ProxyState {
    upstreams: Arc<Vec<Upstream>>,
    client: lwy_http::Client,
}

/// The upstream client: no client-side timeout, redirects returned to the caller, and only the
/// upstream table's origins admitted. A base that is not an absolute URL admits nothing; its
/// requests are refused as an invalid upstream path, as before.
fn upstream_client(upstreams: &[Upstream]) -> lwy_http::Client {
    let bases = upstreams
        .iter()
        .map(|u| u.base.as_str())
        .filter(|base| lwy_http::AllowOrigins::from_endpoints([base]).is_ok());
    let hook = lwy_http::AllowOrigins::from_endpoints(bases).expect("filtered to valid bases");
    lwy_http::Client::new(PURPOSE, &lwy_http::Policy::reverse_proxy(), Arc::new(hook))
        .expect("HTTP client")
}

/// Classified routes that proxy `path` and `path/*` of every upstream. Routes at or below
/// `protected_prefix` take the primary bearer, or a scoped token whose scope admits the request
/// path (an extension's own page reaching its own proxied API); the others are public. Returns
/// `None` for an empty table, so the host need not mount anything.
pub fn proxy_router(upstreams: Vec<Upstream>, protected_prefix: &'static str) -> Option<Routes> {
    if upstreams.is_empty() {
        return None;
    }
    let state = ProxyState {
        client: upstream_client(&upstreams),
        upstreams: Arc::new(upstreams),
    };
    let mut routes = Routes::new();
    // Register a prefix proxy for each path: the path itself, the path with a trailing slash
    // (axum's `{*rest}` never matches an empty tail), and everything below it.
    for up in state.upstreams.iter() {
        let prefix = up.path.trim_end_matches('/');
        let class = proxy_class(prefix, protected_prefix);
        routes = routes
            .route(prefix, class, any(proxy_handler))
            .route(&format!("{prefix}/"), class, any(proxy_handler))
            .route(&format!("{prefix}/{{*rest}}"), class, any(proxy_handler));
    }
    Some(routes.with_state(state))
}

/// One class for an upstream's three routes. It is protected when anything below the prefix
/// could lie under `protected_prefix`, so a prefix that only reaches the protected area through
/// its tail (`/api` with `/api/`) is protected as a whole.
fn proxy_class(prefix: &str, protected_prefix: &str) -> RouteClass {
    let below = format!("{prefix}/");
    if below.starts_with(protected_prefix) || protected_prefix.starts_with(&below) {
        RouteClass::PrimaryOrScoped
    } else {
        RouteClass::Public
    }
}

/// The headers sent upstream: the caller's, minus [`STRIPPED_REQUEST_HEADERS`] and every header
/// the caller's `Connection` names, plus the upstream's service token.
fn upstream_headers(incoming: &HeaderMap, credential: Option<&ServiceToken>) -> HeaderMap {
    let named_by_connection: Vec<String> = incoming
        .get_all(header::CONNECTION)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .map(|name| name.trim().to_ascii_lowercase())
        .filter(|name| !name.is_empty())
        .collect();
    let mut out = HeaderMap::new();
    for (name, value) in incoming {
        let name_str = name.as_str();
        if STRIPPED_REQUEST_HEADERS.contains(&name_str)
            || named_by_connection.iter().any(|named| named == name_str)
        {
            continue;
        }
        out.append(name.clone(), value.clone());
    }
    if let Some(value) = credential.and_then(|token| HeaderValue::from_str(token.expose()).ok()) {
        out.insert(SERVICE_TOKEN_HEADER, value);
    }
    out
}

/// Forward to the upstream with the longest matching path prefix.
async fn proxy_handler(State(st): State<ProxyState>, req: Request) -> Response {
    let path = req.uri().path().to_string();
    let Some(up) = st
        .upstreams
        .iter()
        .filter(|u| {
            path == u.path || path.starts_with(&format!("{}/", u.path.trim_end_matches('/')))
        })
        .max_by_key(|u| u.path.len())
    else {
        return ApiError::new(ErrorCode::NotFound, "no upstream").into_response();
    };
    let query = req
        .uri()
        .query()
        .map(|q| format!("?{q}"))
        .unwrap_or_default();
    let target = format!("{}{}{}", up.base, path, query);
    let target = match reqwest::Url::parse(&target) {
        // URL normalization must not turn an unauthenticated static route into an API route.
        Ok(target) if target.path() == path => target,
        _ => return ApiError::new(ErrorCode::BadRequest, "invalid upstream path").into_response(),
    };

    let method = req.method().clone();
    let headers = upstream_headers(req.headers(), up.credential.as_ref());
    let body_bytes = match axum::body::to_bytes(req.into_body(), MAX_BODY_BYTES).await {
        Ok(b) => b,
        Err(_) => {
            return ApiError::new(ErrorCode::PayloadTooLarge, "body too large").into_response();
        }
    };

    let Ok(rb) = st.client.request(method, target) else {
        return ApiError::new(ErrorCode::BadRequest, "invalid upstream path").into_response();
    };
    let rb = rb.body(body_bytes.to_vec()).headers(headers);
    match rb.send().await {
        Ok(resp) => {
            let status = resp.status();
            let ct = resp
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("application/octet-stream")
                .to_string();
            let bytes = resp.bytes().await.unwrap_or_default();
            Response::builder()
                .status(status)
                .header(axum::http::header::CONTENT_TYPE, ct)
                .body(Body::from(bytes))
                .unwrap_or_else(|_| {
                    ApiError::new(ErrorCode::Upstream, "upstream response not relayable")
                        .into_response()
                })
        }
        // Backend not started -> 502, so the shell can show "offline".
        Err(_) => ApiError::new(ErrorCode::Upstream, "upstream offline")
            .with_detail(up.base.clone())
            .into_response(),
    }
}

#[cfg(test)]
mod tests;
