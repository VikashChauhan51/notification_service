use async_trait::async_trait;
use chrono::{DateTime, Utc};
use notification_domain::entities::subscription::Subscription;
use sqlx::{PgPool, Row, postgres::PgPoolOptions};
use thiserror::Error;
use uuid::Uuid;

use super::SubscriptionRepository;
use crate::database::{
    DatabaseError,
    postgres::{PostgresConfig, PostgresConfigurationError},
};

#[derive(Debug, Error)]
pub enum PostgresRepositoryError {
    #[error(transparent)]
    Configuration(#[from] PostgresConfigurationError),
    #[error("PostgreSQL connection failed")]
    Connection(#[source] sqlx::Error),
}

pub struct PostgresSubscriptionRepository {
    pool: PgPool,
}

impl PostgresSubscriptionRepository {
    pub async fn connect(config: PostgresConfig) -> Result<Self, PostgresRepositoryError> {
        let pool = PgPoolOptions::new()
            .max_connections(config.max_connections())
            .connect(config.database_url())
            .await
            .map_err(PostgresRepositoryError::Connection)?;

        Ok(Self { pool })
    }

    pub async fn connect_from_env() -> Result<Self, PostgresRepositoryError> {
        Self::connect(PostgresConfig::from_env()?).await
    }

    pub fn from_pool(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SubscriptionRepository for PostgresSubscriptionRepository {
    async fn create(&self, subscription: &Subscription) -> Result<(), DatabaseError> {
        sqlx::query(
            r#"
            INSERT INTO subscriptions (
                id,
                tenant_id,
                origin,
                notification_type,
                callback_url,
                opaque_token_ciphertext,
                created_at,
                updated_at,
                status
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            "#,
        )
        .bind(subscription.id)
        .bind(subscription.tenant_id)
        .bind(&subscription.origin)
        .bind(&subscription.r#type)
        .bind(&subscription.callback_url)
        .bind(
            subscription
                .opaque_token
                .as_ref()
                .map(|token| token.as_bytes().to_vec()),
        )
        .bind(subscription.created_at)
        .bind(subscription.updated_at)
        .bind(&subscription.status)
        .execute(&self.pool)
        .await
        .map_err(DatabaseError::new)?;

        Ok(())
    }

    async fn find_by_id(
        &self,
        tenant_id: Uuid,
        subscription_id: Uuid,
    ) -> Result<Option<Subscription>, DatabaseError> {
        let row = sqlx::query(
            r#"
            SELECT
                id,
                tenant_id,
                origin,
                notification_type,
                callback_url,
                opaque_token_ciphertext,
                created_at,
                updated_at,
                status
            FROM subscriptions
            WHERE tenant_id = $1 AND id = $2
            "#,
        )
        .bind(tenant_id)
        .bind(subscription_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(DatabaseError::new)?;

        let Some(row) = row else {
            return Ok(None);
        };

        let encrypted_token: Option<Vec<u8>> = row
            .try_get("opaque_token_ciphertext")
            .map_err(DatabaseError::new)?;
        let opaque_token = encrypted_token
            .map(String::from_utf8)
            .transpose()
            .map_err(DatabaseError::new)?;

        Ok(Some(Subscription {
            id: row.try_get("id").map_err(DatabaseError::new)?,
            tenant_id: row.try_get("tenant_id").map_err(DatabaseError::new)?,
            origin: row.try_get("origin").map_err(DatabaseError::new)?,
            r#type: row
                .try_get("notification_type")
                .map_err(DatabaseError::new)?,
            callback_url: row.try_get("callback_url").map_err(DatabaseError::new)?,
            opaque_token,
            created_at: row
                .try_get::<DateTime<Utc>, _>("created_at")
                .map_err(DatabaseError::new)?,
            updated_at: row
                .try_get::<Option<DateTime<Utc>>, _>("updated_at")
                .map_err(DatabaseError::new)?,
            status: row.try_get("status").map_err(DatabaseError::new)?,
        }))
    }
}
