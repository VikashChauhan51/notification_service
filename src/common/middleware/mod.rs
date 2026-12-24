mod panic_handling;
mod problem_details;
mod request_metrics;
mod request_tracing;
mod traceparent;

use axum::Router;

pub fn with_global_middleware(router: Router) -> Router {
    let router = panic_handling::apply(router);
    let router = problem_details::apply(router);
    let router = request_metrics::apply(router);
    request_tracing::apply(router)
}

pub fn with_required_traceparent(router: Router) -> Router {
    traceparent::apply(router)
}
