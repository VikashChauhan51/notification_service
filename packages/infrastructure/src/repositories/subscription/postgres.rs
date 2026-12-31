use async_trait::async_trait;
use chrono::{DateTime, Utc};
use notification_contracts::{
    pagination::{PaginatedResponse, Pagination, PaginationRequest},
    subscription::{CreateSubscriptionResponse, SubscriptionDetails},
};
use notification_domain::entities::subscription::Subscription;
use sqlx::{
    PgPool, Row,
    postgres::{PgPoolOptions, PgRow},
};
use thiserror::Error;
use uuid::Uuid;

use super::SubscriptionRepository;
use crate::database::DatabaseError;
use crate::database::postgres::{PostgresConfig, PostgresConfigurationError};

#[derive(Debug, Error)]
pub(crate) enum PostgresRepositoryError {
    #[error(transparent)]
    Configuration(#[from] PostgresConfigurationError),
    #[error("PostgreSQL connection failed")]
    Connection(#[source] sqlx::Error),
}

pub(crate) struct PostgresSubscriptionRepository {
    pool: PgPool,
}

impl PostgresSubscriptionRepository {
    pub(crate) async fn connect(config: PostgresConfig) -> Result<Self, PostgresRepositoryError> {
        let pool = PgPoolOptions::new()
            .max_connections(config.max_connections())
            .connect(config.database_url())
            .await
            .map_err(PostgresRepositoryError::Connection)?;

        Ok(Self { pool })
    }

    pub(crate) async fn connect_from_env() -> Result<Self, PostgresRepositoryError> {
        Self::connect(PostgresConfig::from_env()?).await
    }
}

#[async_trait]
impl SubscriptionRepository for PostgresSubscriptionRepository {
    async fn health_check(&self) -> Result<(), DatabaseError> {
        sqlx::query("SELECT 1")
            .execute(&self.pool)
            .await
            .map_err(DatabaseError::new)?;

        Ok(())
    }

    async fn create(
        &self,
        subscription: &Subscription,
    ) -> Result<CreateSubscriptionResponse, DatabaseError> {
        let row = sqlx::query(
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
            RETURNING
                id,
                tenant_id,
                origin,
                notification_type,
                callback_url,
                opaque_token_ciphertext,
                created_at,
                updated_at,
                status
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
        .fetch_one(&self.pool)
        .await
        .map_err(DatabaseError::new)?;

        create_response_from_row(row)
    }

    async fn find_by_id(
        &self,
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
            WHERE id = $1
            "#,
        )
        .bind(subscription_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(DatabaseError::new)?;

        let Some(row) = row else {
            return Ok(None);
        };

        subscription_from_row(row).map(Some)
    }

    async fn list_by_tenant(
        &self,
        tenant_id: Uuid,
        page: PaginationRequest,
    ) -> Result<PaginatedResponse<SubscriptionDetails>, DatabaseError> {
        load_subscription_page(&self.pool, tenant_id, None, page).await
    }

    async fn search_by_tenant(
        &self,
        tenant_id: Uuid,
        search_value: &str,
        page: PaginationRequest,
    ) -> Result<PaginatedResponse<SubscriptionDetails>, DatabaseError> {
        load_subscription_page(&self.pool, tenant_id, Some(search_value), page).await
    }

    async fn update_status(
        &self,
        subscription_id: Uuid,
        status: &str,
    ) -> Result<Option<SubscriptionDetails>, DatabaseError> {
        let row = sqlx::query(
            r#"
            UPDATE subscriptions
            SET status = $1, updated_at = NOW()
            WHERE id = $2
            RETURNING
                id,
                origin,
                notification_type,
                status
            "#,
        )
        .bind(status)
        .bind(subscription_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(DatabaseError::new)?;

        row.map(subscription_details_from_row).transpose()
    }

    async fn delete(&self, subscription_id: Uuid) -> Result<bool, DatabaseError> {
        let result = sqlx::query("DELETE FROM subscriptions WHERE id = $1")
            .bind(subscription_id)
            .execute(&self.pool)
            .await
            .map_err(DatabaseError::new)?;

        Ok(result.rows_affected() > 0)
    }
}

async fn load_subscription_page(
    pool: &PgPool,
    tenant_id: Uuid,
    search_value: Option<&str>,
    page: PaginationRequest,
) -> Result<PaginatedResponse<SubscriptionDetails>, DatabaseError> {
    let total_count: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM subscriptions
        WHERE tenant_id = $1
          AND (
              $2::TEXT IS NULL
              OR strpos(lower(origin), lower($2)) > 0
              OR strpos(lower(notification_type), lower($2)) > 0
          )
        "#,
    )
    .bind(tenant_id)
    .bind(search_value)
    .fetch_one(pool)
    .await
    .map_err(DatabaseError::new)?;

    let rows = sqlx::query(
        r#"
        SELECT
            id,
            origin,
            notification_type,
            status
        FROM subscriptions
        WHERE tenant_id = $1
          AND (
              $2::TEXT IS NULL
              OR strpos(lower(origin), lower($2)) > 0
              OR strpos(lower(notification_type), lower($2)) > 0
          )
        ORDER BY created_at DESC, id
        LIMIT $3 OFFSET $4
        "#,
    )
    .bind(tenant_id)
    .bind(search_value)
    .bind(page.page_size() as i64)
    .bind(i64::try_from(page.offset()).map_err(DatabaseError::new)?)
    .fetch_all(pool)
    .await
    .map_err(DatabaseError::new)?;

    let items = rows
        .into_iter()
        .map(subscription_details_from_row)
        .collect::<Result<Vec<_>, _>>()?;
    let total_count = u64::try_from(total_count).map_err(DatabaseError::new)?;

    Ok(PaginatedResponse {
        items,
        pagination: Pagination::from_request(page, total_count),
    })
}

fn create_response_from_row(row: PgRow) -> Result<CreateSubscriptionResponse, DatabaseError> {
    Ok(CreateSubscriptionResponse {
        id: row.try_get("id").map_err(DatabaseError::new)?,
        tenant_id: row.try_get("tenant_id").map_err(DatabaseError::new)?,
        origin: row.try_get("origin").map_err(DatabaseError::new)?,
        r#type: row
            .try_get("notification_type")
            .map_err(DatabaseError::new)?,
        callback_url: row.try_get("callback_url").map_err(DatabaseError::new)?,
        has_opaque_token: row
            .try_get("has_opaque_token")
            .map_err(DatabaseError::new)?,
        created_at: row
            .try_get::<DateTime<Utc>, _>("created_at")
            .map_err(DatabaseError::new)?,
        updated_at: row
            .try_get::<Option<DateTime<Utc>>, _>("updated_at")
            .map_err(DatabaseError::new)?,
        status: row.try_get("status").map_err(DatabaseError::new)?,
    })
}

fn subscription_from_row(row: PgRow) -> Result<Subscription, DatabaseError> {
    let encrypted_token: Option<Vec<u8>> = row
        .try_get("opaque_token_ciphertext")
        .map_err(DatabaseError::new)?;
    let opaque_token = encrypted_token
        .map(String::from_utf8)
        .transpose()
        .map_err(DatabaseError::new)?;

    Ok(Subscription {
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
    })
}

fn subscription_details_from_row(row: PgRow) -> Result<SubscriptionDetails, DatabaseError> {
    Ok(SubscriptionDetails {
        id: row.try_get("id").map_err(DatabaseError::new)?,
        origin: row.try_get("origin").map_err(DatabaseError::new)?,
        r#type: row
            .try_get("notification_type")
            .map_err(DatabaseError::new)?,
        status: row.try_get("status").map_err(DatabaseError::new)?,
    })
}
