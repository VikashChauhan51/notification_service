use axum::{Json, extract::Path};
use chrono::{Duration, SecondsFormat, Utc};

use crate::modules::notifications::models::{DeliveryApiStatus, DeliveryResponse};

#[utoipa::path(
    get,
    path = "/api/v1/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}/deliveries/{deliveryId}",
    params(
        ("tenantId" = String, Path, description = "Tenant that owns the delivery"),
        ("subjectId" = String, Path, description = "Subject that the subscription targets"),
        ("subscriptionId" = String, Path, description = "Subscription identifier"),
        ("deliveryId" = String, Path, description = "Delivery identifier")
    ),
    responses(
        (status = 200, description = "Delivery status.", body = DeliveryResponse),
        (status = 404, description = "Delivery not found.")
    ),
    tag = "deliveries",
    description = "Temporary stub: returns representative delivery status."
)]
pub async fn get_delivery(
    Path((tenant_id, _subject_id, subscription_id, delivery_id)): Path<(
        String,
        String,
        String,
        String,
    )>,
) -> Json<DeliveryResponse> {
    let now = Utc::now();
    Json(DeliveryResponse {
        delivery_id,
        tenant_id,
        subscription_id,
        notification_id: "NOTIFICATION-10001".to_owned(),
        status: DeliveryApiStatus::RetryScheduled,
        attempt_count: 1,
        next_retry_at: Some(
            (now + Duration::seconds(90)).to_rfc3339_opts(SecondsFormat::Secs, true),
        ),
        last_failure_category: Some("HTTP_503".to_owned()),
        created_at: now.to_rfc3339_opts(SecondsFormat::Secs, true),
        updated_at: now.to_rfc3339_opts(SecondsFormat::Secs, true),
    })
}
