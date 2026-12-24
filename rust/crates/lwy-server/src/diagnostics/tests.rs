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
