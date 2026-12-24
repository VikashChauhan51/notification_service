use axum::Json;

use crate::health::response::HealthResponse;

pub async fn handler() -> Json<HealthResponse> {
    tracing::trace!(event = "health_check", "Health check requested");
    Json(HealthResponse::healthy())
}
