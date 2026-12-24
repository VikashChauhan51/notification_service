use axum::Router;

use crate::common::middleware::with_required_traceparent;

use super::handlers::subscriptions;

pub fn routes() -> Router {
    business_routes(Router::new().route(
        "/{tenantId}/subjects/{subjectId}/subscriptions",
        axum::routing::post(subscriptions::create_subscription),
    ))
}

/// Applies business API request policies after its routes have been registered.
pub fn business_routes(routes: Router) -> Router {
    with_required_traceparent(routes)
}
