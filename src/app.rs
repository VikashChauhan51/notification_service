use axum::Router;

use crate::{common::middleware::with_global_error_handling, health, notification};

pub fn create_app() -> Router {
    let app = Router::new()
        .merge(health::routes::routes())
        .merge(notification::routes::routes());

    with_global_error_handling(app)
}
