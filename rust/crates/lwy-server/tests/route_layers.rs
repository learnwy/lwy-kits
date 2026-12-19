//! Where the auth decision meets other layers: a refusal is visible to a layer a host adds per
//! group of routes (request diagnostics), and a classified route served without the gate fails
//! closed.

use axum::{
    Router,
    body::Body,
    extract::Request,
    http::StatusCode,
    middleware::{self, Next},
    routing::get,
};
use lwy_server::{Auth, RouteClass, Routes};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use tower::ServiceExt;

async fn status(app: &Router, uri: &str, token: Option<&str>) -> StatusCode {
    let mut request = Request::builder().uri(uri);
    if let Some(token) = token {
        request = request.header("authorization", format!("Bearer {token}"));
    }
    app.clone()
        .oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap()
        .status()
}

#[tokio::test]
async fn a_refusal_reaches_the_layers_of_its_route_group() {
    let failures = Arc::new(AtomicUsize::new(0));
    let counted = failures.clone();
    let observe = middleware::from_fn(move |request: Request, next: Next| {
        let counted = counted.clone();
        async move {
            let response = next.run(request).await;
            if response.status().is_client_error() {
                counted.fetch_add(1, Ordering::SeqCst);
            }
            response
        }
    });
    let app = Routes::new()
        .route("/api/x", RouteClass::Primary, get(|| async { "x" }))
        .map_router(|router| router.layer(observe))
        .into_router(Arc::new(Auth::new("primary")));
    assert_eq!(status(&app, "/api/x", None).await, StatusCode::UNAUTHORIZED);
    assert_eq!(
        status(&app, "/api/x", Some("wrong")).await,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        status(&app, "/api/x", Some("primary")).await,
        StatusCode::OK
    );
    assert_eq!(failures.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn a_classified_route_served_without_the_gate_fails_closed() {
    let mut escaped = None;
    let _ = Routes::new()
        .route("/api/x", RouteClass::Public, get(|| async { "x" }))
        .map_router(|router| {
            escaped = Some(router.clone());
            router
        });
    let raw: Router = escaped.unwrap();
    assert_eq!(
        status(&raw, "/api/x", Some("primary")).await,
        StatusCode::INTERNAL_SERVER_ERROR
    );
}
