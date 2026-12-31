use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    errors::{ErrorCodes, ValidationError, ValidationErrors},
    validation::Validate,
};

/// Represents a subscription to a notification event entity for database persistence.
/// This struct encapsulates the necessary information to manage and track subscriptions, including identifiers, origin, type, callback URL, authentication token, timestamps, and status.
/// The `Subscription` struct is designed to be serialized and deserialized using Serde, with field names following the camelCase convention. It implements the `Validate` trait to ensure that required fields are present and valid, providing detailed validation errors when necessary.
/// # Example
/// ```rust
/// use chrono::Utc;
/// use notification_domain::entities::subscription::Subscription;
/// use uuid::Uuid;
/// let subscription = Subscription {
///     id: Uuid::new_v4(),
///     tenant_id: Uuid::new_v4(),
///     origin: "orders".to_string(),
///     r#type: "order.created".to_string(),
///     callback_url: "https://example.com/notifications".to_string(),
///     opaque_token: None,
///     created_at: Utc::now(),
///     updated_at: None,
///     status: "active".to_string(),
/// };
/// ```
///   
#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Subscription {
    /// Unique identifier assigned to the subscription.
    pub id: Uuid,

    /// Unique identifier of the tenant that owns the subscription.
    pub tenant_id: Uuid,

    /// Originating service or application associated with the subscription.
    pub origin: String,

    /// Notification event type subscribed to.
    pub r#type: String,

    /// Callback endpoint where notifications will be delivered.
    pub callback_url: String,

    /// Optional authentication token used to verify notification delivery.
    pub opaque_token: Option<String>,

    /// UTC timestamp indicating when the subscription was created.
    pub created_at: DateTime<Utc>,

    /// UTC timestamp indicating when the subscription was last updated.
    pub updated_at: Option<DateTime<Utc>>,

    /// Current status of the subscription.
    pub status: String,
}

impl std::fmt::Debug for Subscription {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Subscription")
            .field("id", &self.id)
            .field("tenant_id", &self.tenant_id)
            .field("origin", &self.origin)
            .field("type", &self.r#type)
            .field("callback_url", &self.callback_url)
            .field(
                "opaque_token",
                &self.opaque_token.as_ref().map(|_| "[REDACTED]"),
            )
            .field("created_at", &self.created_at)
            .field("updated_at", &self.updated_at)
            .field("status", &self.status)
            .finish()
    }
}

impl Validate for Subscription {
    fn validate(&self) -> Result<(), ValidationErrors> {
        let mut errors = Vec::new();

        // Validate that the subscription ID is not nil (empty).
        if self.id == Uuid::nil() {
            errors.push(ValidationError {
                code: ErrorCodes::REQUIRED.to_string(),
                field: "id".to_string(),
                message: "ID is required.".to_string(),
            });
        }

        // Validate that the tenant ID is not nil (empty).
        if self.tenant_id == Uuid::nil() {
            errors.push(ValidationError {
                code: ErrorCodes::REQUIRED.to_string(),
                field: "tenant_id".to_string(),
                message: "Tenant ID is required.".to_string(),
            });
        }

        // Validate that the origin is not empty or whitespace.
        if self.origin.trim().is_empty() {
            errors.push(ValidationError {
                code: ErrorCodes::REQUIRED.to_string(),
                field: "origin".to_string(),
                message: "Origin is required.".to_string(),
            });
        }

        // Validate that the type is not empty or whitespace.
        if self.r#type.trim().is_empty() {
            errors.push(ValidationError {
                code: ErrorCodes::REQUIRED.to_string(),
                field: "type".to_string(),
                message: "Type is required.".to_string(),
            });
        }

        // Validate that the callback URL is not empty or whitespace.
        if self.callback_url.trim().is_empty() {
            errors.push(ValidationError {
                code: ErrorCodes::REQUIRED.to_string(),
                field: "callback_url".to_string(),
                message: "Callback URL is required.".to_string(),
            });
        }

        if !errors.is_empty() {
            return Err(ValidationErrors { errors });
        }

        Ok(())
    }
}
