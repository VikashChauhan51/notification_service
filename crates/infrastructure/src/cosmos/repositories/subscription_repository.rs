use async_trait::async_trait;
use azure_data_cosmos::PartitionKey;
use uuid::Uuid;

use notification_application::shared::{RepositoryResult, SubscriptionRepository};
use notification_domain::Subscription;

use super::super::notifications_db_context::CosmosNotificationsDbContext;
use super::item_repository::CosmosDocument;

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
        Subscription::validate(self).map_err(|errors| {
            errors
                .first()
                .map(|error| match error.error_code.as_str() {
                    "SUBSCRIPTION.TENANT_ID.REQUIRED" => "subscription tenantId must not be empty",
                    "SUBSCRIPTION.TYPE.REQUIRED" => "subscription type must not be empty",
                    "SUBSCRIPTION.ORIGIN.REQUIRED" => "subscription origin must not be empty",
                    "SUBSCRIPTION.SOURCE.REQUIRED" => "subscription source must not be empty",
                    "SUBSCRIPTION.CALLBACK_URL.REQUIRED" => {
                        "subscription callbackUrl must not be empty"
                    }
                    "SUBSCRIPTION.OPAQUE_TOKEN.MISMATCH" => {
                        "hasOpaqueToken must match opaqueToken presence"
                    }
                    "SUBSCRIPTION.EXPIRES_AT.PAST" => {
                        "subscription expiresAt must be in the future"
                    }
                    _ => "subscription document is invalid",
                })
                .unwrap_or("subscription document is invalid")
        })
    }

    fn refresh_ttl(&mut self) {}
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
