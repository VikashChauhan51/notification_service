use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

/// Represents the response returned after successfully creating a notification subscription.
///
/// Contains the subscription details, including its unique identifier,
/// tenant information, callback endpoint, authentication configuration,
/// lifecycle timestamps, and current status.
///
/// The actual opaque authentication token is never returned.
///
/// # Example
///
/// ```json
/// {
///   "id": "550e8400-e29b-41d4-a716-446655440000",
///   "tenantId": "7d444840-9dc0-11d1-b245-5ffdce74fad2",
///   "origin": "my-service",
///   "type": "AuthorCreated",
///   "callbackUrl": "https://my-service.com/notifications",
///   "hasOpaqueToken": true,
///   "createdAt": "2026-12-31T08:30:00Z",
///   "updatedAt": "2026-12-31T08:30:00Z",
///   "status": "active"
/// }
/// ```
///
/// # Security
///
/// - The opaque authentication token is never included in the response.
/// - `hasOpaqueToken` only indicates whether an authentication token is configured.
/// - Callback URLs should not contain embedded credentials or sensitive query parameters.
#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateSubscriptionResponse {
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

    /// Indicates whether an opaque authentication token is configured.
    ///
    /// The actual token is never exposed.
    pub has_opaque_token: bool,

    /// UTC timestamp indicating when the subscription was created.
    #[schema(value_type = String, format = DateTime)]
    pub created_at: DateTime<Utc>,

    /// UTC timestamp indicating when the subscription was last updated.
    #[schema(value_type = String, format = DateTime)]
    pub updated_at: DateTime<Utc>,

    /// Current lifecycle status of the subscription.
    pub status: String,
}