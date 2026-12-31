use axum::Json;

use crate::features::health::{HealthResponse, HealthStatus};

#[utoipa::path(
    get,
    path = "/health/live",
    responses((status = 200, description = "The API process is alive", body = HealthResponse))
)]
pub async fn live() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: HealthStatus::Healthy,
    })
}
