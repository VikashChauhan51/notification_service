use axum::Router;

use crate::{health, notification};

pub fn create_app() -> Router {
    Router::new()
        .merge(health::routes::routes())
        .merge(notification::routes::routes())
}
