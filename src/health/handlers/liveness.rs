use axum::Json;

use crate::health::response::HealthResponse;

pub async fn handler() -> Json<HealthResponse> {
    tracing::trace!(
        event = "health_liveness_check",
        "Health liveness check requested"
    );
    Json(HealthResponse::healthy())
}
