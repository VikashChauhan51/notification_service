use axum::{Router, routing::get};

use super::handlers::{health_check, liveness, readiness};

pub fn routes() -> Router {
    Router::new()
        .route("/health", get(health_check::handler))
        .route("/health/live", get(liveness::handler))
        .route("/health/ready", get(readiness::handler))
}
