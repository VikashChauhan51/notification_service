mod panic_handling;
mod problem_details;
mod request_metrics;
mod request_tracing;

use axum::Router;

pub fn with_global_middleware(router: Router) -> Router {
    let router = panic_handling::apply(router);
    let router = problem_details::apply(router);
    let router = request_metrics::apply(router);
    request_tracing::apply(router)
}

#[cfg(test)]
mod tests {
    use axum::{
        Json, Router,
        body::{Body, to_bytes},
        http::{Request, StatusCode},
        routing::get,
    };
    use serde_json::json;
    use tower::ServiceExt;

    use super::with_global_middleware;

    #[tokio::test]
    async fn converts_http_errors_to_problem_details() {
        let app = with_global_middleware(Router::new());
        let request = Request::builder()
            .uri("/missing?token=secret-value")
            .body(Body::empty())
            .unwrap();
        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(
            response.headers().get("content-type").unwrap(),
            "application/problem+json"
        );
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body = String::from_utf8(body.to_vec()).unwrap();
        assert!(body.contains("\"type\":\"about:blank\""));
        assert!(body.contains("\"status\":404"));
        assert!(body.contains("\"instance\":\"/missing\""));
        assert!(!body.contains("secret-value"));
    }

    #[tokio::test]
    async fn converts_handler_panics_to_internal_server_problem_details() {
        let app = with_global_middleware(Router::new().route("/panic", get(panic_handler)));
        let request = Request::builder()
            .uri("/panic")
            .body(Body::empty())
            .unwrap();
        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(
            response.headers().get("content-type").unwrap(),
            "application/problem+json"
        );
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body = String::from_utf8(body.to_vec()).unwrap();
        assert!(body.contains("\"status\":500"));
        assert!(body.contains("\"instance\":\"/panic\""));
        assert!(!body.contains("intentional panic"));
    }

    #[tokio::test]
    async fn maps_structured_response_errors_into_problem_details() {
        let app =
            with_global_middleware(Router::new().route("/invalid", get(validation_error_handler)));
        let request = Request::builder()
            .uri("/invalid")
            .body(Body::empty())
            .unwrap();
        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body = String::from_utf8(body.to_vec()).unwrap();
        assert!(body.contains("\"status\":400"));
        assert!(body.contains("\"code\":\"notification.recipient.required\""));
        assert!(body.contains("\"detail\":\"A recipient is required.\""));
    }

    async fn validation_error_handler() -> (StatusCode, Json<serde_json::Value>) {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "errors": [{
                    "code": "notification.recipient.required",
                    "detail": "A recipient is required."
                }]
            })),
        )
    }

    async fn panic_handler() {
        panic!("intentional panic for middleware test");
    }
}
