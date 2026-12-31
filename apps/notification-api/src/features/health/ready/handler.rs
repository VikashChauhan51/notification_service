use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};

use crate::{
    features::health::{HealthResponse, HealthStatus},
    state::AppState,
};

#[utoipa::path(
    get,
    path = "/health/ready",
    responses(
        (status = 200, description = "The API and database are ready", body = HealthResponse),
        (status = 503, description = "The API is running but the database is unavailable", body = HealthResponse)
    )
)]
pub async fn ready(State(state): State<std::sync::Arc<AppState>>) -> Response {
    if state.health_repository.health_check().await.is_err() {
        tracing::warn!(
            error_code = "database_unavailable",
            "database readiness check failed"
        );
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(HealthResponse {
                status: HealthStatus::Degraded,
            }),
        )
            .into_response();
    }

    Json(HealthResponse {
        status: HealthStatus::Healthy,
    })
    .into_response()
}
