use axum::Json;

use crate::health::response::HealthResponse;

#[utoipa::path(
    get,
    path = "/health/ready",
    tag = "health",
    responses(
        (status = 200, description = "Service readiness status", body = HealthResponse)
    )
)]
pub async fn handler() -> Json<HealthResponse> {
    tracing::trace!(
        event = "health_readiness_check",
        "Health readiness check requested"
    );
    Json(HealthResponse::healthy())
}
