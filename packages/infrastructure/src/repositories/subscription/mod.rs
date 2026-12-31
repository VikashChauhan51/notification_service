use crate::database::DatabaseError;
use async_trait::async_trait;
use notification_contracts::{
    pagination::{PaginatedResponse, PaginationRequest},
    subscription::{CreateSubscriptionResponse, SubscriptionDetails},
};
use notification_domain::entities::subscription::Subscription;
use uuid::Uuid;

pub(crate) mod postgres;

#[async_trait]
/// Provides persistence operations for subscriptions.
///
/// Tenant IDs are used to scope listing and search operations. Operations that
/// address a single subscription use its primary key.
pub trait SubscriptionRepository: Send + Sync {
    /// Checks whether the repository can reach its database.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError`] if the database cannot be reached.
    async fn health_check(&self) -> Result<(), DatabaseError>;

    /// Persists a validated subscription entity.
    ///
    /// Callers should run the entity's domain validation before calling this
    /// method.
    ///
    /// The entity's `opaque_token`, when present, must contain its encrypted
    /// value. This repository does not encrypt or decrypt tokens.
    ///
    /// # Arguments
    ///
    /// * `subscription` - Validated domain entity to persist.
    ///
    /// # Returns
    ///
    /// The created subscription response. The token value is never returned.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError`] if the database operation fails.
    async fn create(
        &self,
        subscription: &Subscription,
    ) -> Result<CreateSubscriptionResponse, DatabaseError>;

    /// Finds a subscription by its primary key.
    ///
    /// The returned entity contains the stored encrypted token, if configured.
    /// Callers are responsible for decrypting it before use.
    ///
    /// # Arguments
    ///
    /// * `subscription_id` - Primary key of the subscription.
    ///
    /// # Returns
    ///
    /// The domain entity if one exists; otherwise, `None`.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError`] if the database operation or row decoding fails.
    async fn find_by_id(
        &self,
        subscription_id: Uuid,
    ) -> Result<Option<Subscription>, DatabaseError>;

    /// Lists subscriptions belonging to a tenant.
    ///
    /// Results are ordered by creation time, newest first, and returned in the
    /// requested page.
    ///
    /// # Arguments
    ///
    /// * `tenant_id` - Tenant whose subscriptions will be listed.
    /// * `page` - Validated page number and page size.
    ///
    /// # Returns
    ///
    /// A paginated response containing subscription details and pagination metadata.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError`] if the database operation or row decoding fails.
    async fn list_by_tenant(
        &self,
        tenant_id: Uuid,
        page: PaginationRequest,
    ) -> Result<PaginatedResponse<SubscriptionDetails>, DatabaseError>;

    /// Searches a tenant's subscriptions by origin or notification type.
    ///
    /// Matching is case-insensitive and treats `search_value` as a literal
    /// substring. Results are ordered by creation time, newest first.
    ///
    /// # Arguments
    ///
    /// * `tenant_id` - Tenant whose subscriptions will be searched.
    /// * `search_value` - Substring to match against origin or notification type.
    /// * `page` - Validated page number and page size.
    ///
    /// # Returns
    ///
    /// A paginated response containing subscription details and pagination metadata.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError`] if the database operation or row decoding fails.
    async fn search_by_tenant(
        &self,
        tenant_id: Uuid,
        search_value: &str,
        page: PaginationRequest,
    ) -> Result<PaginatedResponse<SubscriptionDetails>, DatabaseError>;

    /// Updates a subscription's status by its primary key.
    ///
    /// # Arguments
    ///
    /// * `subscription_id` - Primary key of the subscription to update.
    /// * `status` - New status value.
    ///
    /// # Returns
    ///
    /// Updated subscription details if one exists; otherwise, `None`.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError`] if the database operation or row decoding fails.
    async fn update_status(
        &self,
        subscription_id: Uuid,
        status: &str,
    ) -> Result<Option<SubscriptionDetails>, DatabaseError>;

    /// Deletes a subscription by its primary key.
    ///
    /// # Arguments
    ///
    /// * `subscription_id` - Primary key of the subscription to delete.
    ///
    /// # Returns
    ///
    /// `true` if a subscription was deleted; otherwise, `false`.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError`] if the database operation fails.
    async fn delete(&self, subscription_id: Uuid) -> Result<bool, DatabaseError>;
}
