use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum NotificationStatus {
    Pending,
    Processing,
    Completed,
    Failed,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Notification {
    pub id: Uuid,
    pub tenant_id: String,
    pub subject_id: String,
    pub origin: String,
    pub source: String,
    pub r#type: String,
    pub subject: String,
    pub schema_version: u32,
    pub correlation_id: Uuid,
    pub event_timestamp: DateTime<Utc>,
    pub payload: Value,
    pub status: NotificationStatus,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    #[serde(rename = "ttl", skip_serializing_if = "Option::is_none", default)]
    pub(crate) ttl_seconds: Option<i32>,
}

impl Notification {
    pub(crate) fn refresh_ttl(&mut self) {
        self.ttl_seconds = Some(seconds_until_expiry(self.expires_at));
    }

    pub(crate) fn validate(&self) -> Result<(), &'static str> {
        if self.tenant_id.trim().is_empty()
            || self.subject_id.trim().is_empty()
            || self.origin.trim().is_empty()
            || self.source.trim().is_empty()
            || self.r#type.trim().is_empty()
            || self.subject.trim().is_empty()
        {
            return Err("notification partition and required fields must not be empty");
        }
        if self.schema_version == 0 {
            return Err("notification schemaVersion must be greater than zero");
        }
        if self.expires_at <= Utc::now() {
            return Err("notification expiresAt must be in the future");
        }
        Ok(())
    }
}

fn seconds_until_expiry(expires_at: DateTime<Utc>) -> i32 {
    let seconds = (expires_at - Utc::now()).num_seconds().max(1);
    i32::try_from(seconds).unwrap_or(i32::MAX)
}
