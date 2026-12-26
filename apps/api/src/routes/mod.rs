use axum::Router;

use crate::common::middleware::with_required_traceparent;

use super::handlers::{deliveries, notifications, subscriptions};

pub fn routes() -> Router {
    business_routes(
        Router::new()
            .route(
                "/{tenantId}/subjects/{subjectId}/notifications",
                axum::routing::post(notifications::create_notification)
                    .get(notifications::list_notifications),
            )
            .route(
                "/{tenantId}/subjects/{subjectId}/notifications/{notificationId}",
                axum::routing::get(notifications::get_notification),
            )
            .route(
                "/{tenantId}/subjects/{subjectId}/subscriptions",
                axum::routing::post(subscriptions::create_subscription),
            )
            .route(
                "/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}",
                axum::routing::get(subscriptions::get_subscription)
                    .patch(subscriptions::update_subscription)
                    .delete(subscriptions::delete_subscription),
            )
            .route(
                "/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}/pause",
                axum::routing::post(subscriptions::pause_subscription),
            )
            .route(
                "/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}/resume",
                axum::routing::post(subscriptions::resume_subscription),
            )
            .route(
                "/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}/deliveries/{deliveryId}",
                axum::routing::get(deliveries::get_delivery),
            ),
    )
}

/// Applies business API request policies after its routes have been registered.
pub fn business_routes(routes: Router) -> Router {
    with_required_traceparent(routes)
}
