use axum::Router;

use super::middleware;

pub fn routes() -> Router {
    Router::new()
}

/// Applies business API request policies after its routes have been registered.
pub fn business_routes(routes: Router) -> Router {
    middleware::apply_business_policies(routes)
}
