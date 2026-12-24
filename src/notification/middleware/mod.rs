mod traceparent;

use axum::Router;

pub(super) fn apply_business_policies(routes: Router) -> Router {
    traceparent::apply(routes)
}
