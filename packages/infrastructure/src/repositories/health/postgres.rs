use async_trait::async_trait;
use sqlx::PgPool;

use crate::database::DatabaseError;

use super::HealthRepository;

pub(crate) struct PostgresHealthRepository {
    pool: PgPool,
}

impl PostgresHealthRepository {
    pub(crate) fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl HealthRepository for PostgresHealthRepository {
    async fn health_check(&self) -> Result<(), DatabaseError> {
        sqlx::query("SELECT 1")
            .fetch_one(&self.pool)
            .await
            .map_err(DatabaseError::new)?;

        Ok(())
    }
}
