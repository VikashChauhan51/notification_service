pub mod errors;
pub(crate) mod postgres;

use std::sync::Arc;

use sqlx::{PgPool, postgres::PgPoolOptions};

use crate::repositories::{
    HealthRepository, SubscriptionRepository, health::postgres::PostgresHealthRepository,
    subscription::postgres::PostgresSubscriptionRepository,
};
use postgres::PostgresConfig;

pub use errors::{DatabaseError, DatabaseInitializationError};

/// Repository adapters backed by the same PostgreSQL connection pool.
pub struct DatabaseRepositories {
    pub subscription: Arc<dyn SubscriptionRepository>,
    pub health: Arc<dyn HealthRepository>,
}

/// Builds the service repositories using one shared PostgreSQL connection pool.
pub async fn build_repositories_from_env()
-> Result<DatabaseRepositories, DatabaseInitializationError> {
    let pool = connect_pool_from_env().await?;
    Ok(DatabaseRepositories {
        subscription: Arc::new(PostgresSubscriptionRepository::new(pool.clone())),
        health: Arc::new(PostgresHealthRepository::new(pool)),
    })
}

pub async fn build_subscription_repository_from_env()
-> Result<Arc<dyn SubscriptionRepository>, DatabaseInitializationError> {
    let pool = connect_pool_from_env().await?;
    let repository = PostgresSubscriptionRepository::new(pool);

    Ok(Arc::new(repository))
}

async fn connect_pool_from_env() -> Result<PgPool, DatabaseInitializationError> {
    let config = PostgresConfig::from_env().map_err(DatabaseInitializationError::new)?;
    PgPoolOptions::new()
        .max_connections(config.max_connections())
        .connect(config.database_url())
        .await
        .map_err(DatabaseInitializationError::new)
}
