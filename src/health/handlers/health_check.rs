use axum::Json;

use crate::health::response::HealthResponse;

pub async fn handler() -> Json<HealthResponse> {
    Json(HealthResponse::healthy())
}
