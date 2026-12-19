//! Request diagnostics: failed responses become small `lwy-diag` events.
//!
//! The layer sees only the response status. It never reads a request's path, query, headers, or
//! body, so a token, an identifier in a URL, or a payload cannot reach the event by construction.
//! An event carries the host's static component name (`name`), the status class (`4xx` or `5xx`),
//! and how many such responses it covers. Successful responses are not recorded.
//!
//! Failures are coalesced per component and class: the first failure after a quiet window is
//! written at once, later ones inside the window only increase the count carried by the next
//! event. A web app polling with a stale token therefore adds at most one event per window
//! instead of filling the bounded stream. Counts still pending when traffic stops are not
//! written, so a count is a lower bound and a missing event does not prove success.
//!
//! Writing goes through the host's `EventSink` on Tokio's blocking pool, because a file sink
//! locks and may compact its stream; the response does not wait for it. A failed write is dropped
//! without console output, and writes of different windows may land in either order.

use axum::Router;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware::{self, Next};
use lwy_diag::{Event, EventSink};
use lwy_time::SharedClock;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

/// The event type of a request diagnostic.
pub const REQUEST_DIAGNOSTIC_EVENT: &str = "diagnostic.request";

/// The status classes that are recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StatusClass {
    /// 400-499: the request was refused (including a missing or wrong bearer).
    Client,
    /// 500-599: the server or an upstream failed.
    Server,
}

impl StatusClass {
    /// The class of `status`, or `None` for a response that is not a failure.
    pub fn of(status: StatusCode) -> Option<Self> {
        if status.is_client_error() {
            Some(Self::Client)
        } else if status.is_server_error() {
            Some(Self::Server)
        } else {
            None
        }
    }

    /// The wire label: `4xx` or `5xx`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Client => "4xx",
            Self::Server => "5xx",
        }
    }
}

#[derive(Default)]
struct Window {
    last_written_ms: Option<u64>,
    pending: u64,
}

/// Records failed responses of the routers it observes into a host event sink.
pub struct RequestDiagnostics<S> {
    sink: Arc<dyn EventSink<S>>,
    source: S,
    clock: SharedClock,
    window_ms: u64,
    windows: Arc<Mutex<HashMap<(&'static str, StatusClass), Window>>>,
}

impl<S: Clone> Clone for RequestDiagnostics<S> {
    fn clone(&self) -> Self {
        Self {
            sink: self.sink.clone(),
            source: self.source.clone(),
            clock: self.clock.clone(),
            window_ms: self.window_ms,
            windows: self.windows.clone(),
        }
    }
}

impl<S: Clone + Send + Sync + 'static> RequestDiagnostics<S> {
    /// `source` is the host's producer label for every event; `window` bounds how often one
    /// component and class is written; `clock` is the host's injected clock.
    pub fn new(
        sink: Arc<dyn EventSink<S>>,
        source: S,
        clock: SharedClock,
        window: Duration,
    ) -> Self {
        Self {
            sink,
            source,
            clock,
            window_ms: u64::try_from(window.as_millis()).unwrap_or(u64::MAX),
            windows: Arc::default(),
        }
    }

    /// `router` with every response observed under the static `component` name.
    ///
    /// Handler panics are caught before observation so they return a 500 `ErrorBody`
    /// (`check: "panic"`) and are counted under the `5xx` diagnostic window.
    pub fn observe(&self, router: Router, component: &'static str) -> Router {
        let diagnostics = self.clone();
        catch_panics(router).layer(middleware::from_fn(move |request: Request, next: Next| {
            let diagnostics = diagnostics.clone();
            async move {
                let response = next.run(request).await;
                diagnostics.record(component, response.status());
                response
            }
        }))
    }

    /// Count one response; write an event when its window allows.
    fn record(&self, component: &'static str, status: StatusCode) {
        let Some(class) = StatusClass::of(status) else {
            return;
        };
        let now = lwy_time::unix_millis(self.clock.now());
        let count = {
            let mut windows = self.windows.lock().unwrap_or_else(PoisonError::into_inner);
            let window = windows.entry((component, class)).or_default();
            window.pending += 1;
            let due = window
                .last_written_ms
                .is_none_or(|last| now.saturating_sub(last) >= self.window_ms);
            if !due {
                return;
            }
            window.last_written_ms = Some(now);
            std::mem::take(&mut window.pending)
        };
        let event = Event {
            ts: now.to_string(),
            source: self.source.clone(),
            event_type: REQUEST_DIAGNOSTIC_EVENT.to_string(),
            name: Some(component.to_string()),
            data: Some(serde_json::json!({ "class": class.as_str(), "count": count })),
            private: false,
        };
        // The sink takes a file lock and may compact the stream, so the write runs on the
        // blocking pool instead of the request's worker. Diagnostics never change the response
        // or print; a lost event is acceptable.
        let sink = self.sink.clone();
        tokio::task::spawn_blocking(move || {
            let _ = sink.write(&event);
        });
    }
}

/// Catch synchronous or asynchronous handler panics on `router`, returning a 500 `ErrorBody`
/// (`code: "internal"`, `check: "panic"`) instead of dropping the connection or poisoning workers.
pub fn catch_panics<S: Clone + Send + Sync + 'static>(router: Router<S>) -> Router<S> {
    use axum::response::IntoResponse;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::task::Poll;

    router.layer(middleware::from_fn(
        |request: Request, next: Next| async move {
            let mut fut = Box::pin(next.run(request));
            std::future::poll_fn(|cx| {
                match catch_unwind(AssertUnwindSafe(|| fut.as_mut().poll(cx))) {
                    Ok(poll) => poll,
                    Err(_) => Poll::Ready(
                        crate::ApiError::new(crate::ErrorCode::Internal, "internal server error")
                            .with_check("panic")
                            .into_response(),
                    ),
                }
            })
            .await
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, body::to_bytes, http::Request as HttpRequest, routing::get};
    use std::sync::Mutex;
    use tower::ServiceExt;

    #[derive(Default)]
    struct VecSink(Mutex<Vec<Event<String>>>);
    impl EventSink<String> for VecSink {
        fn write(&self, event: &Event<String>) -> Result<(), lwy_diag::EventError> {
            self.0.lock().unwrap().push(event.clone());
            Ok(())
        }
        fn read(&self, _limit: usize) -> Result<Vec<Event<String>>, lwy_diag::EventError> {
            Ok(self.0.lock().unwrap().clone())
        }
    }

    #[tokio::test]
    async fn panicking_handler_returns_500_panic_error_body_and_records_5xx_diagnostic() {
        let sink = Arc::new(VecSink::default());
        let clock: SharedClock = Arc::new(lwy_time::FixedClock::at_unix_seconds(1_700_000_000));
        let diag = RequestDiagnostics::new(
            sink.clone(),
            "test-node".to_owned(),
            clock,
            Duration::from_secs(60),
        );
        let app = diag.observe(
            Router::new().route(
                "/boom",
                get(|| async {
                    panic!("secret path /Users/alice/.lwy/token leaked");
                    #[allow(unreachable_code)]
                    "ok"
                }),
            ),
            "test-feature",
        );

        let resp = app
            .oneshot(HttpRequest::get("/boom").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let bytes = to_bytes(resp.into_body(), 4096).await.unwrap();
        let body: crate::ErrorBody = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body.code, crate::ErrorCode::Internal);
        assert_eq!(body.check.as_deref(), Some("panic"));
        assert!(!body.message.contains("alice"));
        assert!(body.detail.is_none());

        // Give the background spawn_blocking sink write a moment to settle.
        tokio::time::sleep(Duration::from_millis(25)).await;
        let events = sink.0.lock().unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].name.as_deref(), Some("test-feature"));
    }
}
