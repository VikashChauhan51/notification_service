use axum::{
    body::{Body, to_bytes},
    http::{Method, Request, Response, StatusCode, header},
};
use notification_api::bootstrap::create_app;
use serde_json::Value;
use tower::ServiceExt;

const TRACEPARENT: &str = "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01";

async fn send(method: Method, uri: &str, payload: Option<&str>) -> Response<Body> {
    let mut request = Request::builder()
        .method(method)
        .uri(uri)
        .header("traceparent", TRACEPARENT);
    if payload.is_some() {
        request = request.header(header::CONTENT_TYPE, "application/json");
    }
    let body = payload
        .map(|payload| Body::from(payload.to_owned()))
        .unwrap_or_else(Body::empty);
    create_app()
        .oneshot(request.body(body).unwrap())
        .await
        .unwrap()
}

async fn json_body(response: Response<Body>) -> Value {
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&body).unwrap()
}

#[tokio::test]
async fn notification_create_get_and_list_routes_return_stub_shapes() {
    let response = send(
        Method::POST,
        "/api/v1/tenant-1/subjects/subject-1/notifications",
        Some(
            r#"{
                "origin": "billing-portal",
                "type": "invoice.approved",
                "subject": "Invoice approved",
                "schemaVersion": 1,
                "correlationId": "CORRELATION-10001",
                "eventTimestamp": "2026-12-24T08:00:00Z",
                "payload": {"invoiceId": "INV-10001"},
                "expiresAt": "2027-01-24T08:00:00Z"
            }"#,
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let created = json_body(response).await;
    assert_eq!(created["tenantId"], "tenant-1");
    assert_eq!(created["subjectId"], "subject-1");
    assert_eq!(created["source"], "invoice-service");
    assert_eq!(created["status"], "Available");
    assert_eq!(created["deliveryResolutionStatus"], "Pending");
    assert_eq!(created["payload"]["invoiceId"], "INV-10001");

    let response = send(
        Method::GET,
        "/api/v1/tenant-1/subjects/subject-1/notifications/NOTIFICATION-10001",
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let notification = json_body(response).await;
    assert_eq!(notification["notificationId"], "NOTIFICATION-10001");
    assert_eq!(notification["status"], "Available");

    let response = send(
        Method::GET,
        "/api/v1/tenant-1/subjects/subject-1/notifications?type=invoice.approved&limit=10",
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let page = json_body(response).await;
    assert_eq!(page["items"], serde_json::json!([]));
    assert!(page.get("nextPageToken").is_none());
}

#[tokio::test]
async fn subscription_management_stubs_return_documented_statuses() {
    let base = "/api/v1/tenant-1/subjects/subject-1/subscriptions/sub-1";
    let response = send(Method::GET, base, None).await;
    assert_eq!(response.status(), StatusCode::OK);
    let subscription = json_body(response).await;
    assert_eq!(subscription["subscriptionId"], "sub-1");
    assert_eq!(subscription["status"], "Active");
    assert!(subscription.get("opaqueToken").is_none());

    let response = send(
        Method::PATCH,
        base,
        Some(
            r#"{
                "callbackUrl": "https://consumer.example.com/hooks/v2/notifications",
                "opaqueToken": "must-not-be-returned"
            }"#,
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let subscription = json_body(response).await;
    assert_eq!(
        subscription["callbackUrl"],
        "https://consumer.example.com/hooks/v2/notifications"
    );
    assert_eq!(subscription["hasOpaqueToken"], true);
    assert!(subscription.get("opaqueToken").is_none());

    for action in ["pause", "resume"] {
        let response = send(Method::POST, &format!("{base}/{action}"), None).await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    let response = send(Method::DELETE, base, None).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn delivery_status_stub_returns_documented_shape() {
    let response = send(
        Method::GET,
        "/api/v1/tenant-1/subjects/subject-1/subscriptions/sub-1/deliveries/delivery-1",
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let delivery = json_body(response).await;
    assert_eq!(delivery["deliveryId"], "delivery-1");
    assert_eq!(delivery["subscriptionId"], "sub-1");
    assert_eq!(delivery["status"], "RetryScheduled");
    assert_eq!(delivery["attemptCount"], 1);
    assert_eq!(delivery["lastFailureCategory"], "HTTP_503");
}
