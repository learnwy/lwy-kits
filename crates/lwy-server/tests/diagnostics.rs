//! `RequestDiagnostics` records failed responses as small events: no token, body, path, or
//! query reaches the record, failures are coalesced per component and class, successes are not
//! recorded, and a failing sink never changes the response.

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use axum::routing::post;
use lwy_diag::{Event, EventError, EventSink};
use lwy_server::{Clock, REQUEST_DIAGNOSTIC_EVENT, RequestDiagnostics};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tower::ServiceExt;

#[derive(Default)]
struct MemorySink {
    events: Mutex<Vec<Event<String>>>,
    fail: bool,
}

impl EventSink<String> for MemorySink {
    fn write(&self, event: &Event<String>) -> Result<(), EventError> {
        if self.fail {
            return Err(EventError::Io(std::io::Error::other("blocked")));
        }
        self.events.lock().unwrap().push(event.clone());
        Ok(())
    }
    fn read(&self, _limit: usize) -> Result<Vec<Event<String>>, EventError> {
        Ok(self.events.lock().unwrap().clone())
    }
}

/// The events once `expected` have been written (writes run on the blocking pool), plus a short
/// grace period so an unexpected extra write would be seen too.
async fn written(sink: &MemorySink, expected: usize) -> Vec<Event<String>> {
    for _ in 0..200 {
        if sink.read(usize::MAX).unwrap().len() >= expected {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    tokio::time::sleep(Duration::from_millis(30)).await;
    sink.read(usize::MAX).unwrap()
}

fn data(events: &[Event<String>], field: &str) -> Vec<serde_json::Value> {
    let mut values: Vec<_> = events
        .iter()
        .map(|event| event.data.as_ref().unwrap()[field].clone())
        .collect();
    values.sort_by_key(|value| value.to_string());
    values
}

fn clock_at(now: &Arc<AtomicU64>) -> Clock {
    let now = now.clone();
    Arc::new(move || now.load(Ordering::SeqCst))
}

/// A route that refuses a request without the expected token and fails on any body.
fn app() -> Router {
    Router::new().route(
        "/api/items/{id}",
        post(|request: Request<Body>| async move {
            let authorized = request
                .headers()
                .get("authorization")
                .is_some_and(|value| value == "Bearer right-token");
            if !authorized {
                return (StatusCode::UNAUTHORIZED, "unauthorized");
            }
            let body = to_bytes(request.into_body(), 1024).await.unwrap();
            if body.is_empty() {
                (StatusCode::OK, "ok")
            } else {
                (StatusCode::BAD_GATEWAY, "upstream offline")
            }
        }),
    )
}

async fn send(router: &Router, token: &str, body: &'static str) -> StatusCode {
    let request = Request::post("/api/items/item-4711?q=private-query")
        .header("authorization", format!("Bearer {token}"))
        .header("cookie", "session=private-cookie")
        .body(Body::from(body))
        .unwrap();
    router.clone().oneshot(request).await.unwrap().status()
}

#[tokio::test]
async fn a_request_with_a_token_and_a_body_produces_an_event_without_either() {
    let sink = Arc::new(MemorySink::default());
    let now = Arc::new(AtomicU64::new(1_000));
    let diagnostics = RequestDiagnostics::new(
        sink.clone(),
        "daemon".to_string(),
        clock_at(&now),
        Duration::from_secs(60),
    );
    let router = diagnostics.observe(app(), "api");

    assert_eq!(
        send(&router, "secret-token", "").await,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        send(&router, "right-token", "private body text").await,
        StatusCode::BAD_GATEWAY
    );

    let events = written(&sink, 2).await;
    assert_eq!(events.len(), 2);
    for event in &events {
        assert_eq!(event.event_type, REQUEST_DIAGNOSTIC_EVENT);
        assert_eq!(event.name.as_deref(), Some("api"));
        assert_eq!(event.source, "daemon");
        assert_eq!(event.ts, "1000");
        assert_eq!(event.data.as_ref().unwrap()["count"], 1);
    }
    assert_eq!(data(&events, "class"), ["4xx", "5xx"]);
    let wire = serde_json::to_string(&events).unwrap();
    for secret in [
        "secret-token",
        "right-token",
        "private body text",
        "item-4711",
        "private-query",
        "private-cookie",
        "/api/items",
    ] {
        assert!(!wire.contains(secret), "{secret} leaked into {wire}");
    }
}

#[tokio::test]
async fn failures_inside_a_window_are_counted_into_the_next_event() {
    let sink = Arc::new(MemorySink::default());
    let now = Arc::new(AtomicU64::new(0));
    let diagnostics = RequestDiagnostics::new(
        sink.clone(),
        "daemon".to_string(),
        clock_at(&now),
        Duration::from_secs(10),
    );
    let router = diagnostics.observe(app(), "proxy");

    for _ in 0..5 {
        send(&router, "stale", "").await;
    }
    assert_eq!(written(&sink, 1).await.len(), 1, "one event per window");
    now.store(10_000, Ordering::SeqCst);
    send(&router, "stale", "").await;

    assert_eq!(
        data(&written(&sink, 2).await, "count"),
        [1, 5],
        "the second event covers the four held back plus itself"
    );
}

#[tokio::test]
async fn successes_are_not_recorded_and_classes_are_counted_apart() {
    let sink = Arc::new(MemorySink::default());
    let now = Arc::new(AtomicU64::new(0));
    let diagnostics = RequestDiagnostics::new(
        sink.clone(),
        "daemon".to_string(),
        clock_at(&now),
        Duration::from_secs(10),
    );
    let router = diagnostics.observe(app(), "api");
    assert_eq!(send(&router, "right-token", "").await, StatusCode::OK);
    assert!(written(&sink, 0).await.is_empty());
    send(&router, "stale", "").await;
    send(&router, "right-token", "body").await;
    assert_eq!(data(&written(&sink, 2).await, "class"), ["4xx", "5xx"]);
}

#[tokio::test]
async fn a_failing_sink_leaves_the_response_unchanged() {
    let sink = Arc::new(MemorySink {
        fail: true,
        ..MemorySink::default()
    });
    let now = Arc::new(AtomicU64::new(0));
    let diagnostics =
        RequestDiagnostics::new(sink, "daemon".to_string(), clock_at(&now), Duration::ZERO);
    let router = diagnostics.observe(app(), "api");
    assert_eq!(send(&router, "stale", "").await, StatusCode::UNAUTHORIZED);
}
