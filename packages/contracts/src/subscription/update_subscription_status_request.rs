use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Request contract for changing a subscription's status.
#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSubscriptionStatusRequest {
    /// New lifecycle status.
    pub status: String,
}
