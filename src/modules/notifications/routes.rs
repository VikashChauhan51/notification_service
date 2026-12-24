use axum::Router;

use crate::common::middleware::with_required_traceparent;

pub fn routes() -> Router {
    Router::new()
}

/// Applies business API request policies after its routes have been registered.
pub fn business_routes(routes: Router) -> Router {
    with_required_traceparent(routes)
}
