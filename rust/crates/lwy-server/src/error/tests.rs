use super::*;
use axum::body::to_bytes;

#[tokio::test]
async fn answers_json_with_the_codes_status() {
    let response = ApiError::new(ErrorCode::NotFound, "unknown extension")
        .with_detail("lab")
        .into_response();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(response.headers()[header::CONTENT_TYPE], "application/json");
    let body = to_bytes(response.into_body(), 1024).await.unwrap();
    let body: ErrorBody = serde_json::from_slice(&body).unwrap();
    assert_eq!(body.code, ErrorCode::NotFound);
    assert_eq!(body.detail.as_deref(), Some("lab"));
}
