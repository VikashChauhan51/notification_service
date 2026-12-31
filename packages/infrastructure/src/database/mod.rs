pub mod errors;
pub(crate) mod postgres;

use std::sync::Arc;

use crate::repositories::{
    SubscriptionRepository, subscription::postgres::PostgresSubscriptionRepository,
};

pub use errors::{DatabaseError, DatabaseInitializationError};

pub async fn build_subscription_repository_from_env()
-> Result<Arc<dyn SubscriptionRepository>, DatabaseInitializationError> {
    let repository = PostgresSubscriptionRepository::connect_from_env()
        .await
        .map_err(DatabaseInitializationError::new)?;

    Ok(Arc::new(repository))
}
