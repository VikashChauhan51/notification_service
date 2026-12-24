use std::time::Duration;

use axum::{Router, extract::MatchedPath, http::Request};
use tower_http::trace::TraceLayer;
use tracing::Span;

pub(super) fn apply(router: Router) -> Router {
    router.layer(
        TraceLayer::new_for_http()
            .make_span_with(|request: &Request<_>| {
                let route = request
                    .extensions()
                    .get::<MatchedPath>()
                    .map(MatchedPath::as_str)
                    .unwrap_or("unmatched");

                tracing::info_span!(
                    "http.request",
                    method = %request.method(),
                    route,
                )
            })
            .on_request(|_request: &Request<_>, _span: &Span| {
                tracing::debug!(event = "http_request_started");
            })
            .on_response(
                |response: &axum::response::Response, latency: Duration, _span: &Span| {
                    tracing::info!(
                        event = "http_request_completed",
                        status_code = response.status().as_u16(),
                        duration_ms = latency.as_millis() as u64,
                    );
                },
            )
            .on_failure(|_failure, latency: Duration, _span: &Span| {
                tracing::error!(
                    event = "http_request_failed",
                    duration_ms = latency.as_millis() as u64,
                );
            }),
    )
}
