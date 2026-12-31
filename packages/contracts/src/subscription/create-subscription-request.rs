use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Represents a request to create a new notification subscription.
///
/// A subscription registers an external service endpoint that will receive
/// notifications for a specific origin and notification type.
///
/// # Example
///
/// ```json
/// {
///   "origin": "my-service",
///   "type": "event-type",
///   "callbackUrl": "https://my-service.com/notifications",
///   "opaqueToken": "optional-token"
/// }
/// ```
#[derive(Clone, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateSubscriptionRequest {
    /// Identifies the originating service or application.
    pub origin: String,

    /// Specifies the notification type to subscribe to.
    pub r#type: String,

    /// The endpoint that will receive notifications.
    pub callback_url: String,

    /// Optional authentication token used to verify notification delivery.
    ///
    /// This value is sensitive and must never be included in logs or traces.
    #[schema(value_type = Option<String>)]
    pub opaque_token: Option<String>,
}

/// Provides a safe debug representation of the subscription request.
///
/// Sensitive fields are redacted to prevent accidental exposure in logs and diagnostic output.
impl std::fmt::Debug for CreateSubscriptionRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CreateSubscriptionRequest")
            .field("origin", &self.origin)
            .field("type", &self.r#type)
            .field("callback_url", &self.callback_url)
            .field(
                "opaque_token",
                &self.opaque_token.as_ref().map(|_| "[REDACTED]"),
            )
            .finish()
    }
}