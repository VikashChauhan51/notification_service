use chrono::Utc;
use notification_domain::{Validate, entities::subscription::Subscription};
use uuid::Uuid;

fn valid_subscription() -> Subscription {
    let now = Utc::now();
    Subscription {
        id: Uuid::new_v4(),
        tenant_id: Uuid::new_v4(),
        origin: "orders".to_string(),
        r#type: "order.created".to_string(),
        callback_url: "https://example.com/notifications".to_string(),
        opaque_token: None,
        created_at: now,
        updated_at: None,
        status: "active".to_string(),
    }
}

#[test]
fn validates_subscription_with_required_values() {
    assert!(valid_subscription().validate().is_ok());
}

#[test]
fn reports_all_missing_required_values() {
    let mut subscription = valid_subscription();
    subscription.id = Uuid::nil();
    subscription.tenant_id = Uuid::nil();
    subscription.origin = "  ".to_string();
    subscription.r#type.clear();
    subscription.callback_url = " ".to_string();

    let errors = subscription.validate().unwrap_err();
    let fields: Vec<_> = errors
        .errors
        .iter()
        .map(|error| error.field.as_str())
        .collect();

    assert_eq!(fields, ["id", "tenantId", "origin", "type", "callbackUrl"]);
}

#[test]
fn does_not_serialize_callback_token() {
    let mut subscription = valid_subscription();
    subscription.opaque_token = Some("callback-secret".to_string());

    let serialized = serde_json::to_string(&subscription).unwrap();

    assert!(!serialized.contains("callback-secret"));
    assert!(!serialized.contains("opaqueToken"));
}
