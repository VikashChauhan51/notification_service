use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use notification_api::bootstrap::create_app;
use serde_json::Value;
use tower::ServiceExt;

#[tokio::test]
async fn create_subscription_returns_documented_stub_without_echoing_opaque_token() {
    let response = create_app()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/tenant-1/subjects/subject-1/subscriptions")
                .header(
                    "traceparent",
                    "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01",
                )
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{
                        "origin": "billing-portal",
                        "type": "invoice.approved",
                        "callbackUrl": "https://consumer.example.com/hooks/notifications",
                        "opaqueToken": "must-not-be-returned"
                    }"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::ACCEPTED);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE).unwrap(),
        "application/json"
    );

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let response: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(response["tenantId"], "tenant-1");
    assert_eq!(response["subjectId"], "subject-1");
    assert_eq!(response["origin"], "billing-portal");
    assert_eq!(response["source"], "consumer-service");
    assert_eq!(response["type"], "invoice.approved");
    assert_eq!(
        response["callbackUrl"],
        "https://consumer.example.com/hooks/notifications"
    );
    assert_eq!(response["hasOpaqueToken"], true);
    assert_eq!(response["status"], "PendingVerification");
    assert!(response["verification"]["expiresAt"].is_string());
    assert!(response.get("opaqueToken").is_none());
    assert!(
        !body
            .windows("must-not-be-returned".len())
            .any(|window| window == b"must-not-be-returned")
    );
}

#[tokio::test]
async fn create_subscription_rejects_missing_traceparent() {
    let response = create_app()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/tenant-1/subjects/subject-1/subscriptions")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"origin":"billing-portal","type":"invoice.approved","callbackUrl":"https://consumer.example.com"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE).unwrap(),
        "application/problem+json"
    );
}

#[tokio::test]
async fn create_subscription_returns_structured_request_validation_errors() {
    let response = create_app()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/tenant-1/subjects/subject-1/subscriptions")
                .header(
                    "traceparent",
                    "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01",
                )
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{
                        "origin": "",
                        "type": "",
                        "callbackUrl": "not-a-url",
                        "opaqueToken": ""
                    }"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let response: Value = serde_json::from_slice(&body).unwrap();
    let errors = response["errors"].as_array().unwrap();

    assert!(errors.iter().any(|error| {
        error["code"] == "SUBSCRIPTION_REQUEST.ORIGIN.REQUIRED" && error["field"] == "origin"
    }));
    assert!(errors.iter().any(|error| {
        error["code"] == "SUBSCRIPTION_REQUEST.CALLBACK_URL.INVALID"
            && error["field"] == "callbackUrl"
    }));
}
