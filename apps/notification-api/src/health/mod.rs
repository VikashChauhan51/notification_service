pub mod handlers;

use std::sync::Arc;

use axum::{Router, routing::get};

use crate::state::AppState;

pub use handlers::HealthResponse;

pub fn root_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/health/live", get(handlers::live))
        .route("/health/ready", get(handlers::ready))
}
