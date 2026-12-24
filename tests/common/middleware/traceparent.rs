use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
    routing::get,
};
use tower::ServiceExt;

use notification_service::{
    app::create_app, common::middleware::with_global_middleware,
    modules::notifications::routes::business_routes,
};

#[tokio::test]
async fn rejects_business_requests_without_traceparent() {
    let app = business_test_app();
    let request = Request::builder()
        .uri("/api/v1/test")
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        response.headers().get("content-type").unwrap(),
        "application/problem+json"
    );
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body = String::from_utf8(body.to_vec()).unwrap();
    assert!(body.contains("\"code\":\"traceparent.required\""));
    assert!(body.contains("traceparent header is required"));
}

#[tokio::test]
async fn rejects_business_requests_with_invalid_traceparent() {
    let app = business_test_app();
    let request = Request::builder()
        .uri("/api/v1/test")
        .header("traceparent", "not-a-traceparent")
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body = String::from_utf8(body.to_vec()).unwrap();
    assert!(body.contains("\"code\":\"traceparent.invalid\""));
}

#[tokio::test]
async fn accepts_business_requests_with_valid_traceparent() {
    let app = business_test_app();
    let request = Request::builder()
        .uri("/api/v1/test")
        .header(
            "traceparent",
            "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01",
        )
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn health_and_openapi_endpoints_do_not_require_traceparent() {
    let app = create_app();

    for path in ["/health/live", "/api-docs/openapi.json", "/swagger-ui/"] {
        let request = Request::builder().uri(path).body(Body::empty()).unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK, "path: {path}");
    }
}

fn business_test_app() -> Router {
    let routes = Router::new().route("/test", get(|| async { "ok" }));
    let app = Router::new().nest("/api/v1", business_routes(routes));
    with_global_middleware(app)
}
