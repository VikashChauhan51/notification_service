use uuid::Uuid;

use crate::common::errors::CommonHttpError;

pub struct ValidatedGetRequest {
    pub subscription_id: Uuid,
}

impl ValidatedGetRequest {
    pub fn validate(tenant_id: String, subscription_id: String) -> Result<Self, CommonHttpError> {
        super::super::parse_uuid(&tenant_id, "tenantId")?;
        Ok(Self {
            subscription_id: super::super::parse_uuid(&subscription_id, "subscriptionId")?,
        })
    }
}
