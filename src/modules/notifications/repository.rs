use async_trait::async_trait;
use uuid::Uuid;

use super::models::{Notification, Subscription, SubscriptionDelivery};

pub mod error;
pub use error::RepositoryError;

pub type RepositoryResult<T> = Result<T, RepositoryError>;

#[async_trait]
pub trait SubscriptionRepository: Send + Sync {
    async fn create(&self, subscription: &Subscription) -> RepositoryResult<()>;

    async fn find(
        &self,
        tenant_id: &str,
        source: &str,
        id: Uuid,
    ) -> RepositoryResult<Option<Subscription>>;

    async fn replace(&self, subscription: &Subscription) -> RepositoryResult<()>;
}

#[async_trait]
pub trait NotificationRepository: Send + Sync {
    async fn create(&self, notification: &Notification) -> RepositoryResult<()>;

    async fn find(
        &self,
        tenant_id: &str,
        source: &str,
        id: Uuid,
    ) -> RepositoryResult<Option<Notification>>;

    async fn replace(&self, notification: &Notification) -> RepositoryResult<()>;
}

#[async_trait]
pub trait SubscriptionDeliveryRepository: Send + Sync {
    async fn create(&self, delivery: &SubscriptionDelivery) -> RepositoryResult<()>;

    async fn find(
        &self,
        tenant_id: &str,
        subscription_id: Uuid,
        id: Uuid,
    ) -> RepositoryResult<Option<SubscriptionDelivery>>;

    async fn replace(&self, delivery: &SubscriptionDelivery) -> RepositoryResult<()>;
}
