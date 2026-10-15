//! The auth layer over classified routes: each class admits, refuses (401), or forbids (403)
//! before a handler runs, a scoped token stays inside its scope, and a route without a class
//! fails closed.

use axum::{
    Extension, Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
    routing::{any, get},
};
use lwy_server::{Access, Auth, Credential, RouteClass, Routes, ScopeVerdict};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use tower::ServiceExt;

const PRIMARY: &str = "primary-token";
const DEVICE: &str = "device-token";
/// A scoped token whose scope is everything under `/api/ext/demo/`.
const SCOPED: &str = "scoped-token";

fn auth() -> Arc<Auth> {
    Arc::new(
        Auth::new(PRIMARY)
            .with_device_check(Arc::new(|t: &str| t == DEVICE))
            .with_scope_check(Arc::new(|token: &str, path: &str| match token {
                SCOPED if path.starts_with("/api/ext/demo/") => ScopeVerdict::Within,
                SCOPED => ScopeVerdict::Outside,
                _ => ScopeVerdict::Unknown,
            })),
    )
}

/// The handler echoes the credential the layer admitted.
async fn echo(credential: Option<Extension<Credential>>) -> String {
    match credential {
        Some(Extension(c)) => format!("{c:?}"),
        None => "public".into(),
    }
}

fn app() -> Router {
    Routes::new()
        .route("/public", RouteClass::Public, get(echo))
        .route("/api/primary", RouteClass::Primary, get(echo))
        .route("/api/device", RouteClass::PrimaryOrDevice, get(echo))
        .route("/api/ext/demo/data", RouteClass::PrimaryOrScoped, get(echo))
        .route(
            "/api/ext/other/data",
            RouteClass::PrimaryOrScoped,
            get(echo),
        )
        .route(
            "/api/ext/demo/events",
            RouteClass::PrimaryOrScopedQuery,
            get(echo),
        )
        .route(
            "/api/control",
            Access::new(RouteClass::Primary).method(Method::GET, RouteClass::PrimaryOrScoped),
            get(echo).put(echo),
        )
        .into_router(auth())
}

async fn send(
    app: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
) -> (StatusCode, String) {
    let mut request = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        request = request.header("authorization", format!("Bearer {token}"));
    }
    let response = app
        .clone()
        .oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), 1 << 16).await.unwrap();
    (status, String::from_utf8_lossy(&body).into_owned())
}

async fn status(app: &Router, uri: &str, token: Option<&str>) -> StatusCode {
    send(app, Method::GET, uri, token).await.0
}

#[tokio::test]
async fn each_class_refuses_forbids_and_admits() {
    use StatusCode as S;
    let app = app();
    // (route, no token, wrong token, primary, device, scoped)
    let rows = [
        ("/public", [S::OK, S::OK, S::OK, S::OK, S::OK]),
        (
            "/api/primary",
            [
                S::UNAUTHORIZED,
                S::UNAUTHORIZED,
                S::OK,
                S::FORBIDDEN,
                S::FORBIDDEN,
            ],
        ),
        (
            "/api/device",
            [S::UNAUTHORIZED, S::UNAUTHORIZED, S::OK, S::OK, S::FORBIDDEN],
        ),
        (
            "/api/ext/demo/data",
            [S::UNAUTHORIZED, S::UNAUTHORIZED, S::OK, S::FORBIDDEN, S::OK],
        ),
    ];
    for (route, expected) in rows {
        let tokens = [
            None,
            Some("wrong"),
            Some(PRIMARY),
            Some(DEVICE),
            Some(SCOPED),
        ];
        for (token, want) in tokens.into_iter().zip(expected) {
            assert_eq!(
                status(&app, route, token).await,
                want,
                "{route} with {token:?}"
            );
        }
    }
}

#[tokio::test]
async fn the_admitted_credential_reaches_the_handler() {
    let app = app();
    assert_eq!(
        send(&app, Method::GET, "/api/device", Some(DEVICE)).await.1,
        "Device"
    );
    assert_eq!(
        send(&app, Method::GET, "/api/ext/demo/data", Some(SCOPED))
            .await
            .1,
        "Scoped { in_scope: true }"
    );
    assert_eq!(
        send(&app, Method::GET, "/public", Some(PRIMARY)).await.1,
        "public"
    );
}

#[tokio::test]
async fn a_scoped_token_stays_inside_its_scope() {
    let app = app();
    assert_eq!(
        status(&app, "/api/ext/demo/data", Some(SCOPED)).await,
        StatusCode::OK
    );
    assert_eq!(
        status(&app, "/api/ext/other/data", Some(SCOPED)).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        status(&app, "/api/primary", Some(SCOPED)).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        status(&app, "/api/ext/other/data", Some(PRIMARY)).await,
        StatusCode::OK
    );
}

#[tokio::test]
async fn only_a_scoped_token_may_ride_in_the_query_and_only_where_the_class_allows() {
    let app = app();
    let events = "/api/ext/demo/events";
    assert_eq!(
        status(&app, &format!("{events}?token={SCOPED}"), None).await,
        StatusCode::OK
    );
    assert_eq!(
        status(&app, &format!("{events}?token={PRIMARY}"), None).await,
        StatusCode::UNAUTHORIZED,
        "the primary token never rides in a URL"
    );
    assert_eq!(
        status(&app, &format!("/api/ext/demo/data?token={SCOPED}"), None).await,
        StatusCode::UNAUTHORIZED,
        "a class without the query allowance ignores it"
    );
    assert_eq!(status(&app, events, Some(PRIMARY)).await, StatusCode::OK);
}

#[tokio::test]
async fn method_overrides_widen_only_the_named_method() {
    let app = app();
    assert_eq!(
        send(&app, Method::GET, "/api/control", Some(SCOPED))
            .await
            .0,
        StatusCode::FORBIDDEN,
        "the scope does not include /api/control"
    );
    let wide = Arc::new(
        Auth::new(PRIMARY).with_scope_check(Arc::new(|t: &str, _: &str| {
            if t == SCOPED {
                ScopeVerdict::Within
            } else {
                ScopeVerdict::Unknown
            }
        })),
    );
    let app = Routes::new()
        .route(
            "/api/control",
            Access::new(RouteClass::Primary).method(Method::GET, RouteClass::PrimaryOrScoped),
            get(echo).put(echo),
        )
        .into_router(wide);
    assert_eq!(
        send(&app, Method::GET, "/api/control", Some(SCOPED))
            .await
            .0,
        StatusCode::OK
    );
    assert_eq!(
        send(&app, Method::PUT, "/api/control", Some(SCOPED))
            .await
            .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        send(&app, Method::PUT, "/api/control", Some(PRIMARY))
            .await
            .0,
        StatusCode::OK
    );
}

#[tokio::test]
async fn a_route_without_a_class_fails_closed_before_its_handler_runs() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = calls.clone();
    let app = Routes::new()
        .route("/api/known", RouteClass::Primary, get(echo))
        .map_router(|router| {
            router.route(
                "/api/raw",
                any(move || {
                    counted.fetch_add(1, Ordering::SeqCst);
                    async { "ran" }
                }),
            )
        })
        .into_router(auth());
    for token in [None, Some(PRIMARY)] {
        assert_eq!(
            status(&app, "/api/raw", token).await,
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }
    assert_eq!(calls.load(Ordering::SeqCst), 0, "the raw handler never ran");
}

#[tokio::test]
async fn nested_services_and_the_fallback_take_their_declared_class() {
    let service = Router::new().fallback(any(|| async { "nested" }));
    let app = Routes::new()
        .nest_service("/ext/demo", RouteClass::Public, service)
        .fallback(RouteClass::Public, || async { "shell" })
        .into_router(auth());
    for path in [
        "/ext/demo",
        "/ext/demo/",
        "/ext/demo/index.html",
        "/ext/demo/a/b.js",
    ] {
        assert_eq!(
            send(&app, Method::GET, path, None).await,
            (StatusCode::OK, "nested".into()),
            "{path}"
        );
    }
    assert_eq!(
        send(&app, Method::GET, "/deep/link", None).await,
        (StatusCode::OK, "shell".into())
    );

    let protected = Routes::new()
        .nest_service(
            "/files",
            RouteClass::Primary,
            Router::new().fallback(any(|| async { "f" })),
        )
        .into_router(auth());
    assert_eq!(
        status(&protected, "/files/a", None).await,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        status(&protected, "/files/a", Some(PRIMARY)).await,
        StatusCode::OK
    );
    assert_eq!(
        status(&protected, "/elsewhere", Some(PRIMARY)).await,
        StatusCode::NOT_FOUND,
        "no fallback: an unrouted request is a plain 404"
    );
}

#[test]
fn the_table_enumerates_every_classified_route() {
    let routes: Routes = Routes::new()
        .route("/a", RouteClass::Public, get(echo))
        .nest_service("/n", RouteClass::Primary, Router::new());
    let listed: Vec<(&str, RouteClass)> = routes
        .table()
        .routes()
        .map(|(path, access)| (path, access.class_for(&Method::GET)))
        .collect();
    assert_eq!(
        listed,
        [
            ("/a", RouteClass::Public),
            ("/n", RouteClass::Primary),
            ("/n/", RouteClass::Primary)
        ]
    );
    assert_eq!(
        routes.table().nested().collect::<Vec<_>>(),
        [("/n", RouteClass::Primary)]
    );
}
