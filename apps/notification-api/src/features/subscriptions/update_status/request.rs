use notification_contracts::subscription::UpdateSubscriptionStatusRequest;
use uuid::Uuid;

use crate::common::errors::CommonHttpError;

pub struct ValidatedUpdateStatusRequest {
    pub subscription_id: Uuid,
    pub status: String,
}

impl ValidatedUpdateStatusRequest {
    pub fn validate(
        tenant_id: String,
        subscription_id: String,
        body: UpdateSubscriptionStatusRequest,
    ) -> Result<Self, CommonHttpError> {
        super::super::parse_uuid(&tenant_id, "tenantId")?;
        let status = body.status.trim();
        if status.is_empty() {
            return Err(CommonHttpError::status_validation(
                "Status must not be empty.",
            ));
        }

        Ok(Self {
            subscription_id: super::super::parse_uuid(&subscription_id, "subscriptionId")?,
            status: status.to_owned(),
        })
    }
}
