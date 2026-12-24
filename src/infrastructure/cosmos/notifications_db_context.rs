use azure_data_cosmos::CosmosClient;

use super::repository::{CosmosItemRepository, RepositoryResult};

pub const SUBSCRIPTIONS_CONTAINER: &str = "Subscriptions";
pub const NOTIFICATIONS_CONTAINER: &str = "Notifications";
pub const SUBSCRIPTION_DELIVERIES_CONTAINER: &str = "SubscriptionDeliveries";

pub struct CosmosNotificationsDbContext {
    pub(super) _client: CosmosClient,
    pub(super) subscriptions:
        CosmosItemRepository<crate::modules::notifications::models::Subscription>,
    pub(super) notifications:
        CosmosItemRepository<crate::modules::notifications::models::Notification>,
    pub(super) deliveries:
        CosmosItemRepository<crate::modules::notifications::models::SubscriptionDelivery>,
}

impl CosmosNotificationsDbContext {
    pub async fn connect(client: CosmosClient, database_name: &str) -> RepositoryResult<Self> {
        let database = client.database_client(database_name);
        let subscriptions = database
            .container_client(SUBSCRIPTIONS_CONTAINER, None)
            .await
            .map_err(super::error::storage_error)?;
        let notifications = database
            .container_client(NOTIFICATIONS_CONTAINER, None)
            .await
            .map_err(super::error::storage_error)?;
        let deliveries = database
            .container_client(SUBSCRIPTION_DELIVERIES_CONTAINER, None)
            .await
            .map_err(super::error::storage_error)?;

        Ok(Self {
            _client: client,
            subscriptions: CosmosItemRepository::new(subscriptions),
            notifications: CosmosItemRepository::new(notifications),
            deliveries: CosmosItemRepository::new(deliveries),
        })
    }
}
