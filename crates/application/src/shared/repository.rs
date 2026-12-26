use std::{
    error::Error,
    fmt::{Display, Formatter},
};

use async_trait::async_trait;
use uuid::Uuid;

use notification_domain::{Notification, Subscription, SubscriptionDelivery};

#[derive(Debug)]
pub enum RepositoryError {
    InvalidDocument(&'static str),
    NotFound,
    Conflict,
    Throttled,
    Storage(Box<dyn Error + Send + Sync>),
}

impl Display for RepositoryError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidDocument(detail) => formatter.write_str(detail),
            Self::NotFound => formatter.write_str("the document was not found"),
            Self::Conflict => formatter.write_str("the document conflicts with existing data"),
            Self::Throttled => formatter.write_str("the database request was throttled"),
            Self::Storage(_) => formatter.write_str("the database operation failed"),
        }
    }
}

impl Error for RepositoryError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Storage(source) => Some(source.as_ref()),
            Self::InvalidDocument(_) | Self::NotFound | Self::Conflict | Self::Throttled => None,
        }
    }
}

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
