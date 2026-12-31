use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

/// Essential details of a notification subscription.
///
/// This structure provides a summary of a subscription, including its
/// unique identifier, originating service, notification type, and
/// current status.
///
/// It is typically used when returning subscription information through
/// API responses.
///
/// # JSON Example
///
/// ```json
/// {
///     "id": "550e8400-e29b-41d4-a716-446655440000",
///     "origin": "author-service",
///     "type": "AuthorCreated",
///     "status": "active"
/// }
/// ```
///
/// # Fields
///
/// - `id`: Unique identifier of the subscription.
/// - `origin`: Service or application that owns the subscription.
/// - `type`: Notification event type associated with the subscription.
/// - `status`: Current lifecycle status of the subscription.
#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SubscriptionDetails {
    /// Unique identifier assigned to the subscription.
    ///
    /// This identifier uniquely distinguishes the subscription from
    /// other subscriptions.
    pub id: Uuid,

    /// Identifies the originating service or application.
    ///
    /// The origin identifies the service associated with the subscription
    /// and helps distinguish subscriptions belonging to different sources.
    pub origin: String,

    /// Specifies the notification type to subscribe to.
    ///
    /// Identifies the event type for which the subscription receives
    /// notifications, such as `AuthorCreated` or `AuthorUpdated`.
    pub r#type: String,

    /// Current status of the subscription.
    ///
    /// Indicates the subscription's current lifecycle state,
    /// such as `active`, `inactive`, or `suspended`.
    pub status: String,
}
