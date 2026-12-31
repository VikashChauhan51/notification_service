use std::sync::Arc;

use axum::{Router, routing::get};

use crate::state::AppState;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/health/live", get(super::live::handler::live))
        .route("/health/ready", get(super::ready::handler::ready))
}
