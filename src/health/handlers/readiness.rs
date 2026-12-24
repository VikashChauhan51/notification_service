use axum::Json;

use crate::health::response::HealthResponse;

pub async fn handler() -> Json<HealthResponse> {
    tracing::trace!(
        event = "health_readiness_check",
        "Health readiness check requested"
    );
    Json(HealthResponse::healthy())
}
