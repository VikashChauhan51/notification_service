use notification_contracts::subscription::CreateSubscriptionResponse;
use notification_domain::entities::subscription::Subscription;

pub fn to_response(subscription: Subscription) -> CreateSubscriptionResponse {
    CreateSubscriptionResponse {
        id: subscription.id,
        tenant_id: subscription.tenant_id,
        origin: subscription.origin,
        r#type: subscription.r#type,
        callback_url: subscription.callback_url,
        has_opaque_token: subscription.opaque_token.is_some(),
        created_at: subscription.created_at,
        updated_at: subscription.updated_at,
        status: subscription.status,
    }
}

#[cfg(test)]
mod tests {
    use super::to_response;
    use chrono::{TimeZone, Utc};
    use notification_domain::entities::subscription::Subscription;
    use uuid::Uuid;

    #[test]
    fn response_never_exposes_the_token() {
        let response = to_response(Subscription {
            id: Uuid::new_v4(),
            tenant_id: Uuid::new_v4(),
            origin: "orders".to_owned(),
            r#type: "order.created".to_owned(),
            callback_url: "https://callback.example".to_owned(),
            opaque_token: Some("encrypted-value".to_owned()),
            created_at: Utc.timestamp_micros(1_735_000_000_000_000).unwrap(),
            updated_at: None,
            status: "active".to_owned(),
        });

        let json = serde_json::to_value(response).unwrap();
        assert_eq!(json["hasOpaqueToken"], true);
        assert!(json.get("opaqueToken").is_none());
    }
}
