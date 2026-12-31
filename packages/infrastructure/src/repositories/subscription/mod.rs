use crate::database::DatabaseError;
use crate::database::{DatabasePage, DatabasePageRequest};
use async_trait::async_trait;
use notification_domain::entities::subscription::Subscription;
use uuid::Uuid;

pub(crate) mod postgres;

#[async_trait]
/// Provides persistence operations for subscriptions.
///
/// Tenant IDs are used to scope listing and search operations. Operations that
/// address a single subscription use its primary key.
pub trait SubscriptionRepository: Send + Sync {
    /// Persists a subscription.
    ///
    /// The repository stores `opaque_token` exactly as supplied and does not
    /// encrypt or decrypt it. Callers must encrypt the token before persistence.
    ///
    /// # Arguments
    ///
    /// * `subscription` - Subscription data to persist.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError`] if the database operation fails.
    async fn create(&self, subscription: &Subscription) -> Result<(), DatabaseError>;

    /// Finds a subscription by its primary key.
    ///
    /// The returned `opaque_token`, if present, is the stored ciphertext.
    /// Callers are responsible for decrypting it.
    ///
    /// # Arguments
    ///
    /// * `subscription_id` - Primary key of the subscription.
    ///
    /// # Returns
    ///
    /// The subscription if one exists; otherwise, `None`.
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
    /// A page containing the matching subscriptions and total match count.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError`] if the database operation or row decoding fails.
    async fn list_by_tenant(
        &self,
        tenant_id: Uuid,
        page: DatabasePageRequest,
    ) -> Result<DatabasePage<Subscription>, DatabaseError>;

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
    /// A page containing the matching subscriptions and total match count.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError`] if the database operation or row decoding fails.
    async fn search_by_tenant(
        &self,
        tenant_id: Uuid,
        search_value: &str,
        page: DatabasePageRequest,
    ) -> Result<DatabasePage<Subscription>, DatabaseError>;

    /// Updates a subscription's status by its primary key.
    ///
    /// # Arguments
    ///
    /// * `subscription_id` - Primary key of the subscription to update.
    /// * `status` - New status value.
    ///
    /// # Returns
    ///
    /// The updated subscription if one exists; otherwise, `None`.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError`] if the database operation or row decoding fails.
    async fn update_status(
        &self,
        subscription_id: Uuid,
        status: &str,
    ) -> Result<Option<Subscription>, DatabaseError>;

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
