pub mod errors;
pub mod pagination;
pub(crate) mod postgres;

use std::sync::Arc;

use crate::repositories::{
    SubscriptionRepository, subscription::postgres::PostgresSubscriptionRepository,
};

pub use errors::{DatabaseError, DatabaseInitializationError};
pub use pagination::{
    DatabasePage, DatabasePageRequest, DatabasePaginationError, MAX_DATABASE_PAGE_SIZE,
};

pub async fn build_subscription_repository_from_env()
-> Result<Arc<dyn SubscriptionRepository>, DatabaseInitializationError> {
    let repository = PostgresSubscriptionRepository::connect_from_env()
        .await
        .map_err(DatabaseInitializationError::new)?;

    Ok(Arc::new(repository))
}
