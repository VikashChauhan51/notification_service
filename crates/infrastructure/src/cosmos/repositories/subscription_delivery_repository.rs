use async_trait::async_trait;
use azure_data_cosmos::PartitionKey;
use uuid::Uuid;

use notification_application::shared::{RepositoryResult, SubscriptionDeliveryRepository};
use notification_domain::SubscriptionDelivery;

use super::super::notifications_db_context::CosmosNotificationsDbContext;
use super::item_repository::CosmosDocument;

impl CosmosDocument for SubscriptionDelivery {
    fn id(&self) -> Uuid {
        self.id
    }

    fn partition_key(&self) -> PartitionKey {
        PartitionKey::from((
            self.tenant_id.clone(),
            self.subscription_id.to_string(),
            self.id.to_string(),
        ))
    }

    fn validate(&self) -> Result<(), &'static str> {
        SubscriptionDelivery::validate(self)
    }

    fn refresh_ttl(&mut self) {}
}

#[async_trait]
impl SubscriptionDeliveryRepository for CosmosNotificationsDbContext {
    async fn create(&self, delivery: &SubscriptionDelivery) -> RepositoryResult<()> {
        self.deliveries.create(delivery).await
    }

    async fn find(
        &self,
        tenant_id: &str,
        subscription_id: Uuid,
        id: Uuid,
    ) -> RepositoryResult<Option<SubscriptionDelivery>> {
        let id_text = id.to_string();
        let subscription_id_text = subscription_id.to_string();
        let partition_key =
            PartitionKey::from((tenant_id.to_owned(), subscription_id_text, id_text.clone()));
        self.deliveries.find(partition_key, &id_text).await
    }

    async fn replace(&self, delivery: &SubscriptionDelivery) -> RepositoryResult<()> {
        self.deliveries.replace(delivery).await
    }
}
