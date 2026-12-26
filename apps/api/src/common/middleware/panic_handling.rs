use axum::{Router, body::Body, http::StatusCode, response::Response};
use tower_http::catch_panic::CatchPanicLayer;

pub(super) fn apply(router: Router) -> Router {
    router.layer(CatchPanicLayer::custom(|_| {
        tracing::error!("Unhandled panic in request handler");
        let mut response = Response::new(Body::empty());
        *response.status_mut() = StatusCode::INTERNAL_SERVER_ERROR;
        response
    }))
}
