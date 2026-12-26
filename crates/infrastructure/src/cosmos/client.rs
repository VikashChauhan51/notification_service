use std::{
    env,
    env::VarError,
    error::Error,
    io::{self, ErrorKind},
    sync::Arc,
};

use azure_core::credentials::TokenCredential;
use azure_data_cosmos::{
    AccountEndpoint, AccountReference, CosmosClient, CosmosClientBuilder, RoutingStrategy,
    options::Region,
};

pub struct CosmosClientConfig {
    pub endpoint: String,
    pub database_name: String,
    pub preferred_region: String,
}

impl CosmosClientConfig {
    pub fn from_env() -> Result<Self, Box<dyn Error + Send + Sync>> {
        Ok(Self {
            endpoint: required_env("COSMOS_ENDPOINT")?,
            database_name: optional_env("COSMOS_DATABASE", "Notifications")?,
            preferred_region: required_env("COSMOS_REGION")?,
        })
    }

    pub async fn build_client(
        &self,
        credential: Arc<dyn TokenCredential>,
    ) -> Result<CosmosClient, Box<dyn Error + Send + Sync>> {
        let endpoint: AccountEndpoint = self.endpoint.parse()?;
        let account = AccountReference::with_credential(endpoint, credential);

        Ok(CosmosClientBuilder::new()
            .build(
                account,
                RoutingStrategy::ProximityTo(Region::new(self.preferred_region.clone())),
            )
            .await?)
    }
}

fn required_env(name: &str) -> Result<String, io::Error> {
    match env::var(name) {
        Ok(value) if !value.trim().is_empty() => Ok(value),
        Ok(_) => Err(io::Error::new(
            ErrorKind::InvalidInput,
            format!("{name} must not be empty"),
        )),
        Err(VarError::NotPresent) => Err(io::Error::new(
            ErrorKind::NotFound,
            format!("{name} is required"),
        )),
        Err(VarError::NotUnicode(_)) => Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("{name} must be valid Unicode"),
        )),
    }
}

fn optional_env(name: &str, default: &str) -> Result<String, io::Error> {
    match env::var(name) {
        Ok(value) if !value.trim().is_empty() => Ok(value),
        Ok(_) => Err(io::Error::new(
            ErrorKind::InvalidInput,
            format!("{name} must not be empty"),
        )),
        Err(VarError::NotPresent) => Ok(default.to_owned()),
        Err(VarError::NotUnicode(_)) => Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("{name} must be valid Unicode"),
        )),
    }
}
