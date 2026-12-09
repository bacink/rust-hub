use laravel::http::{IntoResponse, StatusCode};

#[tokio::test]
async fn health_returns_200() {
    let response = hub::routes::api::health().await.into_response();
    assert_eq!(response.status(), StatusCode::OK);
}
