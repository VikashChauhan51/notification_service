use notification_domain::{
    DeliveryState, Notification, NotificationStatus, ProtectedToken, Subscription,
    SubscriptionDelivery, SubscriptionStatus,
};
use serde_json::json;

#[test]
fn subscription_uses_camel_case_fields_and_redacts_protected_tokens() {
    let value = json!({
        "id": "550e8400-e29b-41d4-a716-446655440001",
        "tenantId": "tenant-001",
        "type": "AuthorCreated",
        "origin": "AuthorManagement",
        "source": "CourseLibrary",
        "callbackUrl": "https://example.com/notifications",
        "opaqueToken": "ciphertext-value",
        "hasOpaqueToken": true,
        "status": "active",
        "createdAt": "2026-12-24T08:00:00Z",
        "updatedAt": "2026-12-24T08:00:00Z",
        "expiresAt": null
    });

    let subscription: Subscription = serde_json::from_value(value).unwrap();
    let serialized = serde_json::to_value(&subscription).unwrap();

    assert_eq!(serialized["tenantId"], "tenant-001");
    assert_eq!(serialized["hasOpaqueToken"], true);
    assert_eq!(serialized["status"], "active");
    assert_eq!(
        format!("{:?}", subscription.opaque_token.unwrap()),
        "ProtectedToken([REDACTED])"
    );
}

#[test]
fn notification_serializes_utc_dates_and_dynamic_payload() {
    let value = json!({
        "id": "550e8400-e29b-41d4-a716-446655440002",
        "tenantId": "tenant-001",
        "subjectId": "author-001",
        "origin": "AuthorManagement",
        "source": "CourseLibrary",
        "type": "AuthorCreated",
        "subject": "New author created",
        "schemaVersion": 1,
        "correlationId": "550e8400-e29b-41d4-a716-446655440003",
        "eventTimestamp": "2026-12-24T08:00:00Z",
        "payload": {"authorId": "author-001", "name": "Sample"},
        "status": "pending",
        "createdAt": "2026-12-24T08:00:00Z",
        "expiresAt": "2027-01-24T08:00:00Z"
    });

    let notification: Notification = serde_json::from_value(value).unwrap();
    let serialized = serde_json::to_value(notification).unwrap();

    assert_eq!(serialized["schemaVersion"], 1);
    assert_eq!(serialized["status"], "pending");
    assert_eq!(serialized["eventTimestamp"], "2026-12-24T08:00:00Z");
    assert_eq!(serialized["payload"]["authorId"], "author-001");
    assert!(serialized.get("ttl").is_none());
}

#[test]
fn delivery_state_serializes_using_kebab_case() {
    let delivery: SubscriptionDelivery = serde_json::from_value(json!({
        "id": "550e8400-e29b-41d4-a716-446655440004",
        "tenantId": "tenant-001",
        "subscriptionId": "550e8400-e29b-41d4-a716-446655440001",
        "notificationId": "550e8400-e29b-41d4-a716-446655440002",
        "state": "in-progress",
        "attemptCount": 1,
        "maxAttempts": 5,
        "traceParent": "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01",
        "lastAttemptAt": null,
        "nextRetryAt": null,
        "completedAt": null,
        "lastError": null,
        "createdAt": "2026-12-24T08:00:00Z",
        "updatedAt": "2026-12-24T08:00:00Z"
    }))
    .unwrap();
    let serialized = serde_json::to_value(delivery).unwrap();

    assert_eq!(serialized["state"], "in-progress");
    assert_eq!(
        serialized["traceParent"],
        "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01"
    );
}

#[test]
fn protected_token_rejects_empty_values_and_status_enums_match_contract() {
    assert!(ProtectedToken::from_protected_value("  ").is_err());
    assert_eq!(
        serde_json::to_value(SubscriptionStatus::Suspended).unwrap(),
        "suspended"
    );
    assert_eq!(
        serde_json::to_value(NotificationStatus::Processing).unwrap(),
        "processing"
    );
    assert_eq!(
        serde_json::to_value(DeliveryState::Completed).unwrap(),
        "completed"
    );
}

#[test]
fn subscription_validation_returns_structured_domain_errors() {
    use chrono::Utc;
    use uuid::Uuid;

    let subscription = Subscription {
        id: Uuid::nil(),
        tenant_id: " ".to_owned(),
        r#type: " ".to_owned(),
        origin: " ".to_owned(),
        source: " ".to_owned(),
        callback_url: " ".to_owned(),
        opaque_token: None,
        has_opaque_token: true,
        status: SubscriptionStatus::Active,
        created_at: Utc::now(),
        updated_at: Utc::now(),
        expires_at: Some(Utc::now() - chrono::Duration::seconds(1)),
    };

    let errors = subscription.validate().expect_err("invalid subscription");

    assert!(errors.iter().any(|error| {
        error.error_code == "SUBSCRIPTION.TENANT_ID.REQUIRED"
            && error.field == "tenantId"
            && !error.message.is_empty()
    }));
    assert!(
        errors
            .iter()
            .any(|error| { error.error_code == "SUBSCRIPTION.OPAQUE_TOKEN.MISMATCH" })
    );
    assert!(
        errors
            .iter()
            .any(|error| { error.error_code == "SUBSCRIPTION.EXPIRES_AT.PAST" })
    );
}
