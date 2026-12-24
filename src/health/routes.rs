use axum::{Json, Router, routing::get};
use serde::Serialize;

pub fn routes() -> Router {
    Router::new()
        .route("/health", get(health_check))
        .route("/health/live", get(liveness))
        .route("/health/ready", get(readiness))
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Unhealthy,
}

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: HealthStatus,
}

fn healthy_response() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: HealthStatus::Healthy,
    })
}

async fn health_check() -> Json<HealthResponse> {
    healthy_response()
}

async fn liveness() -> Json<HealthResponse> {
    healthy_response()
}

async fn readiness() -> Json<HealthResponse> {
    healthy_response()
}
