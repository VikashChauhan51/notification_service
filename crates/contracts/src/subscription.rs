use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateSubscriptionRequest {
    pub origin: String,
    pub r#type: String,
    pub callback_url: String,
    #[schema(value_type = Option<String>)]
    pub opaque_token: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateSubscriptionResponse {
    #[schema(value_type = String)]
    pub subscription_id: Uuid,
    pub tenant_id: String,
    pub subject_id: String,
    pub origin: String,
    pub source: String,
    pub r#type: String,
    pub callback_url: String,
    pub has_opaque_token: bool,
    pub status: SubscriptionCreationStatus,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: DateTime<Utc>,
    pub verification: SubscriptionVerification,
}

#[derive(Clone, Copy, Debug, Serialize, ToSchema)]
#[serde(rename_all = "PascalCase")]
pub enum SubscriptionCreationStatus {
    PendingVerification,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SubscriptionVerification {
    #[schema(value_type = String, format = DateTime)]
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSubscriptionRequest {
    pub callback_url: Option<String>,
    #[schema(value_type = Option<String>)]
    pub opaque_token: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SubscriptionResponse {
    pub subscription_id: String,
    pub tenant_id: String,
    pub subject_id: String,
    pub origin: String,
    pub source: String,
    pub r#type: String,
    pub callback_url: String,
    pub has_opaque_token: bool,
    pub status: SubscriptionApiStatus,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: String,
    #[schema(value_type = String, format = DateTime)]
    pub updated_at: String,
    #[schema(value_type = Option<String>, format = DateTime)]
    pub expires_at: Option<String>,
}

#[derive(Clone, Copy, Debug, Serialize, ToSchema)]
#[serde(rename_all = "PascalCase")]
pub enum SubscriptionApiStatus {
    PendingVerification,
    Active,
    Paused,
    Disabled,
    VerificationExpired,
    CredentialInvalid,
}
