use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SubscriptionStatus {
    Active,
    Inactive,
    Suspended,
    Expired,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(transparent)]
pub struct ProtectedToken(String);

impl ProtectedToken {
    pub fn from_protected_value(value: impl Into<String>) -> Result<Self, &'static str> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err("protected token must not be empty");
        }
        Ok(Self(value))
    }
}

impl std::fmt::Debug for ProtectedToken {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("ProtectedToken([REDACTED])")
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Subscription {
    pub id: Uuid,
    pub tenant_id: String,
    pub r#type: String,
    pub origin: String,
    pub source: String,
    pub callback_url: String,
    pub opaque_token: Option<ProtectedToken>,
    pub has_opaque_token: bool,
    pub status: SubscriptionStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
}

impl Subscription {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.tenant_id.trim().is_empty()
            || self.r#type.trim().is_empty()
            || self.origin.trim().is_empty()
            || self.source.trim().is_empty()
            || self.callback_url.trim().is_empty()
        {
            return Err("subscription partition and required fields must not be empty");
        }
        if self.has_opaque_token != self.opaque_token.is_some() {
            return Err("hasOpaqueToken must match opaqueToken presence");
        }
        if self
            .expires_at
            .is_some_and(|expires_at| expires_at <= Utc::now())
        {
            return Err("subscription expiresAt must be in the future");
        }
        Ok(())
    }
}
