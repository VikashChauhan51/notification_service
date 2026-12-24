use axum::Json;

use crate::health::response::HealthResponse;

#[utoipa::path(
    get,
    path = "/health",
    tag = "health",
    responses(
        (status = 200, description = "Overall service health", body = HealthResponse)
    )
)]
pub async fn handler() -> Json<HealthResponse> {
    tracing::trace!(event = "health_check", "Health check requested");
    Json(HealthResponse::healthy())
}
