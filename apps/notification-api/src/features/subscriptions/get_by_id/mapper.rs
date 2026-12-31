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
