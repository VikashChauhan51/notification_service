use async_trait::async_trait;

use crate::database::DatabaseError;

pub(crate) mod postgres;

/// Provides a database readiness probe independent of business repositories.
#[async_trait]
pub trait HealthRepository: Send + Sync {
    /// Checks whether the backing database can execute a query.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError`] when the database is unavailable.
    async fn health_check(&self) -> Result<(), DatabaseError>;
}
