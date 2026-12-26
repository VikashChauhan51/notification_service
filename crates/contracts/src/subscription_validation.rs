use super::request_validation::RequestValidationError;
use super::{CreateSubscriptionRequest, UpdateSubscriptionRequest};
use url::Url;

impl CreateSubscriptionRequest {
    pub fn validate(&self) -> Result<(), Vec<RequestValidationError>> {
        let mut errors = Vec::new();

        if self.origin.trim().is_empty() {
            errors.push(RequestValidationError::new(
                "SUBSCRIPTION_REQUEST.ORIGIN.REQUIRED",
                "origin",
                "Origin is required.",
            ));
        }
        if self.r#type.trim().is_empty() {
            errors.push(RequestValidationError::new(
                "SUBSCRIPTION_REQUEST.TYPE.REQUIRED",
                "type",
                "Subscription type is required.",
            ));
        }
        if self.callback_url.trim().is_empty() {
            errors.push(RequestValidationError::new(
                "SUBSCRIPTION_REQUEST.CALLBACK_URL.REQUIRED",
                "callbackUrl",
                "Callback URL is required.",
            ));
        } else if !is_absolute_http_url(&self.callback_url) {
            errors.push(RequestValidationError::new(
                "SUBSCRIPTION_REQUEST.CALLBACK_URL.INVALID",
                "callbackUrl",
                "Callback URL must be an absolute HTTP or HTTPS URL.",
            ));
        }
        if self
            .opaque_token
            .as_ref()
            .is_some_and(|token| token.trim().is_empty())
        {
            errors.push(RequestValidationError::new(
                "SUBSCRIPTION_REQUEST.OPAQUE_TOKEN.INVALID",
                "opaqueToken",
                "Opaque token must not be empty.",
            ));
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

impl UpdateSubscriptionRequest {
    pub fn validate(&self) -> Result<(), Vec<RequestValidationError>> {
        let mut errors = Vec::new();

        if self.callback_url.is_none() && self.opaque_token.is_none() {
            errors.push(RequestValidationError::new(
                "SUBSCRIPTION_REQUEST.UPDATE.EMPTY",
                "body",
                "At least one subscription field must be supplied.",
            ));
        }
        if let Some(callback_url) = self.callback_url.as_deref()
            && (callback_url.trim().is_empty() || !is_absolute_http_url(callback_url))
        {
            errors.push(RequestValidationError::new(
                "SUBSCRIPTION_REQUEST.CALLBACK_URL.INVALID",
                "callbackUrl",
                "Callback URL must be an absolute HTTP or HTTPS URL.",
            ));
        }
        if self
            .opaque_token
            .as_ref()
            .is_some_and(|token| token.trim().is_empty())
        {
            errors.push(RequestValidationError::new(
                "SUBSCRIPTION_REQUEST.OPAQUE_TOKEN.INVALID",
                "opaqueToken",
                "Opaque token must not be empty.",
            ));
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

fn is_absolute_http_url(value: &str) -> bool {
    Url::parse(value)
        .ok()
        .is_some_and(|url| matches!(url.scheme(), "http" | "https") && url.has_host())
}
