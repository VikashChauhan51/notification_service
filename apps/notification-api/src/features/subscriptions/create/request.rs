use notification_contracts::subscription::CreateSubscriptionRequest;
use uuid::Uuid;

use crate::common::errors::CommonHttpError;

pub struct ValidatedCreateRequest {
    pub tenant_id: Uuid,
    pub body: CreateSubscriptionRequest,
}

impl ValidatedCreateRequest {
    pub fn validate(
        tenant_id: String,
        body: CreateSubscriptionRequest,
    ) -> Result<Self, CommonHttpError> {
        Ok(Self {
            tenant_id: super::super::parse_uuid(&tenant_id, "tenantId")?,
            body,
        })
    }
}
