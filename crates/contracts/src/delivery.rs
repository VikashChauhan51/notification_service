use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DeliveryResponse {
    pub delivery_id: String,
    pub tenant_id: String,
    pub subscription_id: String,
    pub notification_id: String,
    pub status: DeliveryApiStatus,
    pub attempt_count: u32,
    #[schema(value_type = String, format = DateTime)]
    pub next_retry_at: Option<String>,
    pub last_failure_category: Option<String>,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: String,
    #[schema(value_type = String, format = DateTime)]
    pub updated_at: String,
}

#[derive(Clone, Copy, Debug, Serialize, ToSchema)]
#[serde(rename_all = "PascalCase")]
pub enum DeliveryApiStatus {
    RetryScheduled,
}
