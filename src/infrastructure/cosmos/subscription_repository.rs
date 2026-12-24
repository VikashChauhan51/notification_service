use async_trait::async_trait;
use azure_data_cosmos::PartitionKey;
use uuid::Uuid;

use crate::modules::notifications::{
    models::Subscription,
    repository::{RepositoryResult, SubscriptionRepository},
};

use super::{
    item_repository::CosmosDocument, notifications_db_context::CosmosNotificationsDbContext,
};

impl CosmosDocument for Subscription {
    fn id(&self) -> Uuid {
        self.id
    }

    fn partition_key(&self) -> PartitionKey {
        PartitionKey::from((
            self.tenant_id.clone(),
            self.source.clone(),
            self.id.to_string(),
        ))
    }

    fn validate(&self) -> Result<(), &'static str> {
        Subscription::validate(self)
    }

    fn refresh_ttl(&mut self) {
        Subscription::refresh_ttl(self);
    }
}

#[async_trait]
impl SubscriptionRepository for CosmosNotificationsDbContext {
    async fn create(&self, subscription: &Subscription) -> RepositoryResult<()> {
        self.subscriptions.create(subscription).await
    }

    async fn find(
        &self,
        tenant_id: &str,
        source: &str,
        id: Uuid,
    ) -> RepositoryResult<Option<Subscription>> {
        let id_text = id.to_string();
        let partition_key =
            PartitionKey::from((tenant_id.to_owned(), source.to_owned(), id_text.clone()));
        self.subscriptions.find(partition_key, &id_text).await
    }

    async fn replace(&self, subscription: &Subscription) -> RepositoryResult<()> {
        self.subscriptions.replace(subscription).await
    }
}
