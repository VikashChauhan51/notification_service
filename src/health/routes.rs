use axum::{Json, Router, routing::get};

use super::response::{HealthResponse};

pub fn routes() -> Router {
    Router::new()
        .route("/health", get(health_check))
        .route("/health/live", get(liveness))
        .route("/health/ready", get(readiness))
}

async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse::healthy())
}

async fn liveness() -> Json<HealthResponse> {
    Json(HealthResponse::healthy()) 
}

async fn readiness() -> Json<HealthResponse> {
    Json(HealthResponse::healthy())
}
