use async_trait::async_trait;
use azure_data_cosmos::PartitionKey;
use uuid::Uuid;

use crate::modules::notifications::{
    models::Notification,
    repository::{NotificationRepository, RepositoryResult},
};

use super::{
    item_repository::CosmosDocument, notifications_db_context::CosmosNotificationsDbContext,
};

impl CosmosDocument for Notification {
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
        Notification::validate(self)
    }

    fn refresh_ttl(&mut self) {
        Notification::refresh_ttl(self);
    }
}

#[async_trait]
impl NotificationRepository for CosmosNotificationsDbContext {
    async fn create(&self, notification: &Notification) -> RepositoryResult<()> {
        self.notifications.create(notification).await
    }

    async fn find(
        &self,
        tenant_id: &str,
        source: &str,
        id: Uuid,
    ) -> RepositoryResult<Option<Notification>> {
        let id_text = id.to_string();
        let partition_key =
            PartitionKey::from((tenant_id.to_owned(), source.to_owned(), id_text.clone()));
        self.notifications.find(partition_key, &id_text).await
    }

    async fn replace(&self, notification: &Notification) -> RepositoryResult<()> {
        self.notifications.replace(notification).await
    }
}
