use std::sync::Arc;

use axum::{
    Router,
    middleware::from_fn,
    routing::{get, patch},
};

use crate::{
    common::middleware::with_required_traceparent,
    features::subscriptions::{
        create::create_subscription, delete::delete_subscription, get_by_id::get_subscription,
        list::list_subscriptions, update_status::update_subscription_status,
    },
    state::AppState,
};

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/tenants/{tenant_id}/subscriptions",
            get(list_subscriptions).post(create_subscription),
        )
        .route(
            "/tenants/{tenant_id}/subscriptions/{subscription_id}",
            get(get_subscription).delete(delete_subscription),
        )
        .route(
            "/tenants/{tenant_id}/subscriptions/{subscription_id}/status",
            patch(update_subscription_status),
        )
        .route_layer(from_fn(with_required_traceparent))
}
