use crate::shared::ValidationError;

use super::Subscription;

impl Subscription {
    pub fn validate(&self) -> Result<(), Vec<ValidationError>> {
        let mut errors = Vec::new();

        if self.tenant_id.trim().is_empty() {
            errors.push(ValidationError::new(
                "SUBSCRIPTION.TENANT_ID.REQUIRED",
                "tenantId",
                "Tenant ID is required.",
            ));
        }
        if self.r#type.trim().is_empty() {
            errors.push(ValidationError::new(
                "SUBSCRIPTION.TYPE.REQUIRED",
                "type",
                "Subscription type is required.",
            ));
        }
        if self.origin.trim().is_empty() {
            errors.push(ValidationError::new(
                "SUBSCRIPTION.ORIGIN.REQUIRED",
                "origin",
                "Subscription origin is required.",
            ));
        }
        if self.source.trim().is_empty() {
            errors.push(ValidationError::new(
                "SUBSCRIPTION.SOURCE.REQUIRED",
                "source",
                "Subscription source is required.",
            ));
        }
        if self.callback_url.trim().is_empty() {
            errors.push(ValidationError::new(
                "SUBSCRIPTION.CALLBACK_URL.REQUIRED",
                "callbackUrl",
                "Callback URL is required.",
            ));
        }
        if self.has_opaque_token != self.opaque_token.is_some() {
            errors.push(ValidationError::new(
                "SUBSCRIPTION.OPAQUE_TOKEN.MISMATCH",
                "opaqueToken",
                "Opaque token presence does not match hasOpaqueToken.",
            ));
        }
        if self
            .expires_at
            .is_some_and(|expires_at| expires_at <= chrono::Utc::now())
        {
            errors.push(ValidationError::new(
                "SUBSCRIPTION.EXPIRES_AT.PAST",
                "expiresAt",
                "Subscription expiry must be in the future.",
            ));
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}
