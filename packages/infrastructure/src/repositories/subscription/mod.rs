use crate::database::DatabaseError;
use async_trait::async_trait;
use notification_domain::entities::subscription::Subscription;
use uuid::Uuid;

mod postgres;

pub use postgres::{PostgresRepositoryError, PostgresSubscriptionRepository};

#[async_trait]
pub trait SubscriptionRepository: Send + Sync {
    /// Stores `opaque_token` as supplied. Callers must encrypt it before persistence.
    async fn create(&self, subscription: &Subscription) -> Result<(), DatabaseError>;

    /// Returns the stored token ciphertext; callers are responsible for decryption.
    async fn find_by_id(
        &self,
        tenant_id: Uuid,
        subscription_id: Uuid,
    ) -> Result<Option<Subscription>, DatabaseError>;
}
