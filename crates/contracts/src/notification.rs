use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::{IntoParams, ToSchema};

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateNotificationRequest {
    pub origin: String,
    pub r#type: String,
    pub subject: String,
    pub schema_version: u32,
    pub correlation_id: String,
    #[schema(value_type = String, format = DateTime)]
    pub event_timestamp: String,
    #[schema(value_type = Object)]
    pub payload: Value,
    #[schema(value_type = Option<String>, format = DateTime)]
    pub expires_at: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateNotificationResponse {
    pub notification_id: String,
    pub tenant_id: String,
    pub subject_id: String,
    pub origin: String,
    pub source: String,
    pub r#type: String,
    pub subject: String,
    pub schema_version: u32,
    pub correlation_id: String,
    #[schema(value_type = String, format = DateTime)]
    pub event_timestamp: String,
    #[schema(value_type = Object)]
    pub payload: Value,
    pub status: NotificationApiStatus,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: String,
    #[schema(value_type = String, format = DateTime)]
    pub expires_at: String,
    pub delivery_resolution_status: DeliveryResolutionStatus,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct NotificationResponse {
    pub notification_id: String,
    pub tenant_id: String,
    pub subject_id: String,
    pub origin: String,
    pub source: String,
    pub r#type: String,
    pub subject: String,
    pub schema_version: u32,
    pub correlation_id: String,
    #[schema(value_type = String, format = DateTime)]
    pub event_timestamp: String,
    #[schema(value_type = Object)]
    pub payload: Value,
    pub status: NotificationApiStatus,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: String,
    #[schema(value_type = String, format = DateTime)]
    pub expires_at: String,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct NotificationSummary {
    pub notification_id: String,
    pub tenant_id: String,
    pub subject_id: String,
    pub origin: String,
    pub source: String,
    pub r#type: String,
    pub subject: String,
    pub schema_version: u32,
    pub correlation_id: String,
    #[schema(value_type = String, format = DateTime)]
    pub event_timestamp: String,
    #[schema(value_type = Object)]
    pub payload: Value,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: String,
    #[schema(value_type = String, format = DateTime)]
    pub expires_at: String,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ListNotificationsResponse {
    pub items: Vec<NotificationSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page_token: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub struct ListNotificationsQuery {
    pub r#type: Option<String>,
    pub source: Option<String>,
    pub origin: Option<String>,
    #[param(value_type = String, format = DateTime)]
    pub after: Option<String>,
    #[param(value_type = String, format = DateTime)]
    pub before: Option<String>,
    pub limit: Option<u32>,
    pub page_token: Option<String>,
}

#[derive(Clone, Copy, Debug, Serialize, ToSchema)]
#[serde(rename_all = "PascalCase")]
pub enum NotificationApiStatus {
    Available,
    Expired,
    Deleted,
}

#[derive(Clone, Copy, Debug, Serialize, ToSchema)]
#[serde(rename_all = "PascalCase")]
pub enum DeliveryResolutionStatus {
    Pending,
}
