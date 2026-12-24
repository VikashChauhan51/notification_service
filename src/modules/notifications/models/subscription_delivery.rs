use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum DeliveryState {
    Pending,
    InProgress,
    Completed,
    Failed,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubscriptionDelivery {
    pub id: Uuid,
    pub tenant_id: String,
    pub subscription_id: Uuid,
    pub notification_id: Uuid,
    pub state: DeliveryState,
    pub attempt_count: u32,
    pub max_attempts: u32,
    pub trace_parent: String,
    pub last_attempt_at: Option<DateTime<Utc>>,
    pub next_retry_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl SubscriptionDelivery {
    pub(crate) fn validate(&self) -> Result<(), &'static str> {
        if self.tenant_id.trim().is_empty() || self.trace_parent.trim().is_empty() {
            return Err("delivery partition and traceParent must not be empty");
        }
        if self.max_attempts == 0 || self.attempt_count > self.max_attempts {
            return Err("delivery attemptCount must not exceed a non-zero maxAttempts");
        }
        Ok(())
    }
}
