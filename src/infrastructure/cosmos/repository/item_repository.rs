use std::marker::PhantomData;

use azure_core::http::StatusCode;
use azure_data_cosmos::{ContainerClient, PartitionKey};
use serde::{Serialize, de::DeserializeOwned};
use uuid::Uuid;

use super::{RepositoryError, RepositoryResult};

use super::super::error::map_cosmos_error;

pub(in crate::infrastructure::cosmos) trait CosmosDocument:
    Clone + Serialize + DeserializeOwned + Send + Sync + 'static
{
    fn id(&self) -> Uuid;
    fn partition_key(&self) -> PartitionKey;
    fn validate(&self) -> Result<(), &'static str>;
    fn refresh_ttl(&mut self);
}

pub(in crate::infrastructure::cosmos) struct CosmosItemRepository<T> {
    container: ContainerClient,
    marker: PhantomData<T>,
}

impl<T> CosmosItemRepository<T>
where
    T: CosmosDocument,
{
    pub(in crate::infrastructure::cosmos) fn new(container: ContainerClient) -> Self {
        Self {
            container,
            marker: PhantomData,
        }
    }

    pub(super) async fn create(&self, document: &T) -> RepositoryResult<()> {
        let mut document = document.clone();
        validate_and_prepare(&mut document)?;
        let id = document.id().to_string();
        self.container
            .create_item(document.partition_key(), &id, document, None)
            .await
            .map(|_| ())
            .map_err(map_cosmos_error)
    }

    pub(super) async fn find(
        &self,
        partition_key: PartitionKey,
        id: &str,
    ) -> RepositoryResult<Option<T>> {
        match self.container.read_item(partition_key, id, None).await {
            Ok(response) => response.into_model().map(Some).map_err(map_cosmos_error),
            Err(error) if error.status().status_code() == StatusCode::NotFound => Ok(None),
            Err(error) => Err(map_cosmos_error(error)),
        }
    }

    pub(super) async fn replace(&self, document: &T) -> RepositoryResult<()> {
        let mut document = document.clone();
        validate_and_prepare(&mut document)?;
        let id = document.id().to_string();
        self.container
            .replace_item(document.partition_key(), &id, document, None)
            .await
            .map(|_| ())
            .map_err(map_cosmos_error)
    }
}

fn validate_and_prepare<T: CosmosDocument>(document: &mut T) -> RepositoryResult<()> {
    document
        .validate()
        .map_err(RepositoryError::InvalidDocument)?;
    document.refresh_ttl();
    Ok(())
}
