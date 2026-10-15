//! Reverse proxy over a host-supplied upstream table.
//!
//! Each upstream maps a path prefix to a base URL. A request goes to the upstream with the
//! longest matching prefix. Routes under the host's protected prefix are classified
//! [`RouteClass::PrimaryOrScoped`] and the rest [`RouteClass::Public`]; the host's auth layer
//! enforces them before anything is forwarded. URL normalization must not change the requested
//! path (so a public route cannot be turned into a protected one), and upstream redirects are
//! returned to the client, never followed.

use crate::error::ApiError;
use crate::routes::{RouteClass, Routes};
use axum::{
    body::Body,
    extract::{Request, State},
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
}

/// The upstream client's purpose name in egress refusals.
const PURPOSE: lwy_http::Purpose = lwy_http::Purpose::new("proxy-upstream");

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
    let headers = req.headers().clone();
    let body_bytes = match axum::body::to_bytes(req.into_body(), MAX_BODY_BYTES).await {
        Ok(b) => b,
        Err(_) => {
            return ApiError::new(ErrorCode::PayloadTooLarge, "body too large").into_response();
        }
    };

    let Ok(rb) = st.client.request(method, target) else {
        return ApiError::new(ErrorCode::BadRequest, "invalid upstream path").into_response();
    };
    let mut rb = rb.body(body_bytes.to_vec());
    for (name, value) in headers.iter() {
        // Forward most headers; skip host (reqwest sets it itself).
        if name.as_str().eq_ignore_ascii_case("host") {
            continue;
        }
        rb = rb.header(name, value);
    }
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
mod tests {
    use super::*;
    use crate::auth::{Auth, ScopeVerdict};
    use axum::Router;
    use axum::body::to_bytes;
    use axum::http::Request as HttpRequest;
    use axum::http::StatusCode;
    use tower::ServiceExt;

    async fn spawn_upstream(label: &'static str) -> String {
        let upstream = Router::new().fallback(any(move |request: Request| async move {
            if request.uri().path().ends_with("/redirect") {
                (
                    StatusCode::FOUND,
                    [("location", "/api/app/target")],
                    "redirect",
                )
                    .into_response()
            } else {
                (StatusCode::OK, format!("{label} {}", request.uri().path())).into_response()
            }
        }));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });
        format!("http://127.0.0.1:{port}")
    }

    async fn send(router: &Router, path: &str, token: Option<&str>) -> (StatusCode, String) {
        let mut request = HttpRequest::builder().uri(path);
        if let Some(token) = token {
            request = request.header("authorization", format!("Bearer {token}"));
        }
        let response = router
            .clone()
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let body = to_bytes(response.into_body(), 1 << 16).await.unwrap();
        (status, String::from_utf8_lossy(&body).into_owned())
    }

    #[test]
    fn empty_table_mounts_nothing() {
        assert!(proxy_router(vec![], "/api/").is_none());
    }

    #[test]
    fn a_prefix_reaching_the_protected_area_is_protected_as_a_whole() {
        assert_eq!(
            proxy_class("/api/app", "/api/"),
            RouteClass::PrimaryOrScoped
        );
        assert_eq!(proxy_class("/api", "/api/"), RouteClass::PrimaryOrScoped);
        assert_eq!(proxy_class("", "/api/"), RouteClass::PrimaryOrScoped);
        assert_eq!(proxy_class("/app", "/api/"), RouteClass::Public);
        assert_eq!(proxy_class("/apix", "/api/"), RouteClass::Public);
    }

    #[tokio::test]
    async fn scoped_token_reaches_only_its_own_protected_prefix() {
        let base = spawn_upstream("app").await;
        let auth =
            Auth::new("primary").with_scope_check(Arc::new(
                |token: &str, path: &str| match token {
                    "scoped" if path.starts_with("/api/app") => ScopeVerdict::Within,
                    "scoped" => ScopeVerdict::Outside,
                    _ => ScopeVerdict::Unknown,
                },
            ));
        let router = proxy_router(
            vec![
                Upstream {
                    path: "/api/app".into(),
                    base: base.clone(),
                },
                Upstream {
                    path: "/api/other".into(),
                    base,
                },
            ],
            "/api/",
        )
        .unwrap()
        .into_router(Arc::new(auth));
        assert_eq!(
            send(&router, "/api/app/menu", Some("scoped")).await.0,
            StatusCode::OK
        );
        assert_eq!(
            send(&router, "/api/other/menu", Some("scoped")).await.0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            send(&router, "/api/other/menu", Some("primary")).await.0,
            StatusCode::OK
        );
        assert_eq!(
            send(&router, "/api/app/menu", None).await.0,
            StatusCode::UNAUTHORIZED
        );
    }

    #[tokio::test]
    async fn longest_prefix_wins_protected_prefix_needs_bearer_redirects_pass_through() {
        let outer = spawn_upstream("outer").await;
        let inner = spawn_upstream("inner").await;
        let router = proxy_router(
            vec![
                Upstream {
                    path: "/app".into(),
                    base: outer.clone(),
                },
                Upstream {
                    path: "/app/nested".into(),
                    base: inner,
                },
                Upstream {
                    path: "/api/app".into(),
                    base: outer,
                },
            ],
            "/api/",
        )
        .unwrap()
        .into_router(Arc::new(Auth::new("fixture-token")));

        assert_eq!(
            send(&router, "/app/page", None).await,
            (StatusCode::OK, "outer /app/page".into())
        );
        // The bare prefix with a trailing slash is the app's own index, not the shell's.
        assert_eq!(
            send(&router, "/app/", None).await,
            (StatusCode::OK, "outer /app/".into())
        );
        assert_eq!(
            send(&router, "/app/nested/page", None).await,
            (StatusCode::OK, "inner /app/nested/page".into())
        );
        assert_eq!(
            send(&router, "/api/app/x", None).await.0,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            send(&router, "/api/app/x", Some("fixture-token")).await,
            (StatusCode::OK, "outer /api/app/x".into())
        );
        assert_eq!(
            send(&router, "/api/app/redirect", Some("fixture-token"))
                .await
                .0,
            StatusCode::FOUND
        );
        assert_eq!(
            send(&router, "/app/%2e%2e/api/app", None).await.0,
            StatusCode::BAD_REQUEST
        );
    }
}
