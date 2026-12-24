use axum::Json;

use crate::health::response::HealthResponse;

#[utoipa::path(
    get,
    path = "/health/live",
    tag = "health",
    responses(
        (status = 200, description = "Service liveness status", body = HealthResponse)
    )
)]
pub async fn handler() -> Json<HealthResponse> {
    tracing::trace!(
        event = "health_liveness_check",
        "Health liveness check requested"
    );
    Json(HealthResponse::healthy())
}
