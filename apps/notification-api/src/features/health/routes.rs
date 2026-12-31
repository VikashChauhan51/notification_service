use std::sync::Arc;

use axum::{Router, routing::get};

use crate::state::AppState;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/health/live", get(super::handlers::live))
        .route("/health/ready", get(super::handlers::ready))
}
