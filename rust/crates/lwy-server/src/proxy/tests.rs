use super::*;
use crate::access::auth::{Auth, ScopeVerdict};
use axum::Router;
use axum::body::to_bytes;
use axum::http::Request as HttpRequest;
use axum::http::StatusCode;
use std::sync::Mutex;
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
    serve(upstream).await
}

async fn serve(upstream: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });
    format!("http://127.0.0.1:{port}")
}

fn upstream(path: &str, base: &str) -> Upstream {
    Upstream {
        path: path.into(),
        base: base.into(),
        credential: None,
    }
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

#[test]
fn credentials_and_hop_by_hop_headers_are_stripped_and_the_service_token_is_set() {
    let mut incoming = HeaderMap::new();
    for (name, value) in [
        ("authorization", "Bearer primary"),
        ("cookie", "session=1"),
        ("proxy-authorization", "Basic x"),
        ("x-lwy-service-token", "forged"),
        ("connection", "keep-alive, x-private-hop"),
        ("keep-alive", "timeout=5"),
        ("x-private-hop", "1"),
        ("te", "trailers"),
        ("upgrade", "websocket"),
        ("accept", "application/json"),
        ("content-type", "application/json"),
    ] {
        incoming.append(name, value.parse().unwrap());
    }
    let token = ServiceToken::new("service-secret").unwrap();
    let out = upstream_headers(&incoming, Some(&token));
    let names: Vec<&str> = out.keys().map(|name| name.as_str()).collect();
    assert_eq!(names, ["accept", "content-type", "x-lwy-service-token"]);
    assert_eq!(out[SERVICE_TOKEN_HEADER], "service-secret");
    // Without a credential the forged header is still dropped and nothing replaces it.
    assert!(!upstream_headers(&incoming, None).contains_key(SERVICE_TOKEN_HEADER));
}

#[tokio::test]
async fn the_upstream_sees_the_service_token_and_never_the_callers_credentials() {
    let seen: Arc<Mutex<Vec<HeaderMap>>> = Arc::default();
    let record = seen.clone();
    let base = serve(Router::new().fallback(any(move |request: Request| {
        record.lock().unwrap().push(request.headers().clone());
        async { StatusCode::OK }
    })))
    .await;
    let router = proxy_router(
        vec![
            Upstream {
                credential: ServiceToken::new("service-secret"),
                ..upstream("/api/app", &base)
            },
            Upstream {
                credential: ServiceToken::new("service-secret"),
                ..upstream("/app", &base)
            },
        ],
        "/api/",
    )
    .unwrap()
    .into_router(Arc::new(Auth::new("primary")));
    for (path, token) in [("/api/app/menu", Some("primary")), ("/app/", None)] {
        let mut request = HttpRequest::builder()
            .uri(path)
            .header("cookie", "lwy=1")
            .header("x-lwy-service-token", "forged");
        if let Some(token) = token {
            request = request.header("authorization", format!("Bearer {token}"));
        }
        let response = router
            .clone()
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK, "{path}");
    }
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 2);
    for headers in seen.iter() {
        assert!(!headers.contains_key("authorization"));
        assert!(!headers.contains_key("cookie"));
        assert_eq!(headers[SERVICE_TOKEN_HEADER], "service-secret");
    }
}

#[tokio::test]
async fn scoped_token_reaches_only_its_own_protected_prefix() {
    let base = spawn_upstream("app").await;
    let auth =
        Auth::new("primary").with_scope_check(Arc::new(|token: &str, path: &str| match token {
            "scoped" if path.starts_with("/api/app") => ScopeVerdict::Within,
            "scoped" => ScopeVerdict::Outside,
            _ => ScopeVerdict::Unknown,
        }));
    let router = proxy_router(
        vec![upstream("/api/app", &base), upstream("/api/other", &base)],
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
            upstream("/app", &outer),
            upstream("/app/nested", &inner),
            upstream("/api/app", &outer),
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

#[tokio::test]
async fn an_upstream_401_becomes_502_service_auth_so_primary_session_stays_valid() {
    let base = serve(Router::new().fallback(any(|| async {
        (StatusCode::UNAUTHORIZED, "bad service token").into_response()
    })))
    .await;
    let router = proxy_router(vec![upstream("/api/ext", &base)], "/api/")
        .unwrap()
        .into_router(Arc::new(Auth::new("primary")));

    let (status, raw) = send(&router, "/api/ext/items", Some("primary")).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    let body: crate::ErrorBody = serde_json::from_str(&raw).unwrap();
    assert_eq!(body.code, ErrorCode::Upstream);
    assert_eq!(body.check.as_deref(), Some("service-auth"));
}
