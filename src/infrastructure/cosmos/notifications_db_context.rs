use azure_data_cosmos::CosmosClient;

use crate::modules::notifications::repository::RepositoryResult;

pub const SUBSCRIPTIONS_CONTAINER: &str = "Subscriptions";
pub const NOTIFICATIONS_CONTAINER: &str = "Notifications";
pub const SUBSCRIPTION_DELIVERIES_CONTAINER: &str = "SubscriptionDeliveries";

pub struct CosmosNotificationsDbContext {
    pub(super) _client: CosmosClient,
    pub(super) subscriptions: super::item_repository::CosmosItemRepository<
        crate::modules::notifications::models::Subscription,
    >,
    pub(super) notifications: super::item_repository::CosmosItemRepository<
        crate::modules::notifications::models::Notification,
    >,
    pub(super) deliveries: super::item_repository::CosmosItemRepository<
        crate::modules::notifications::models::SubscriptionDelivery,
    >,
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
            subscriptions: super::item_repository::CosmosItemRepository::new(subscriptions),
            notifications: super::item_repository::CosmosItemRepository::new(notifications),
            deliveries: super::item_repository::CosmosItemRepository::new(deliveries),
        })
    }
}
