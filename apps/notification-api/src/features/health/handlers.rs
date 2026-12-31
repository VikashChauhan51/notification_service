use axum::{Json, extract::State};
use serde::Serialize;
use utoipa::ToSchema;

use crate::{common::errors::CommonHttpError, state::AppState};

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct HealthResponse {
    pub status: &'static str,
}

#[utoipa::path(
    get,
    path = "/health/live",
    responses((status = 200, description = "The API process is alive", body = HealthResponse))
)]
pub async fn live() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

#[utoipa::path(
    get,
    path = "/health/ready",
    responses(
        (status = 200, description = "The API and database are ready", body = HealthResponse),
        (status = 503, description = "The database is unavailable", body = crate::common::errors::ProblemDetails, content_type = "application/problem+json")
    )
)]
pub async fn ready(
    State(state): State<std::sync::Arc<AppState>>,
) -> Result<Json<HealthResponse>, CommonHttpError> {
    state
        .repository
        .health_check()
        .await
        .map_err(|_| CommonHttpError::readiness_failed())?;

    Ok(Json(HealthResponse { status: "ready" }))
}
