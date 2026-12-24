use std::time::Duration;

use axum::{
    Router,
    extract::MatchedPath,
    http::{HeaderMap, Request},
};
use opentelemetry::{Context, global, propagation::TextMapPropagator};
use opentelemetry_http::HeaderExtractor;
use tower_http::trace::TraceLayer;
use tracing::Span;
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::common::telemetry;

pub(super) fn apply(router: Router) -> Router {
    router.layer(
        TraceLayer::new_for_http()
            .make_span_with(|request: &Request<_>| {
                let route = request
                    .extensions()
                    .get::<MatchedPath>()
                    .map(MatchedPath::as_str)
                    .unwrap_or("unmatched");

                let span = tracing::info_span!(
                    "http.server.request",
                    otel.kind = "server",
                    "service.name" = telemetry::service_name(),
                    "http.request.method" = %request.method(),
                    "http.route" = route,
                );
                if telemetry::tracing_enabled() {
                    let parent_context = global::get_text_map_propagator(|propagator| {
                        extract_parent_context(request.headers(), propagator)
                    });
                    if span.set_parent(parent_context).is_err() {
                        tracing::debug!(event = "trace_parent_context_rejected");
                    }
                }
                span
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

fn extract_parent_context(headers: &HeaderMap, propagator: &dyn TextMapPropagator) -> Context {
    propagator.extract(&HeaderExtractor(headers))
}

#[cfg(test)]
mod tests {
    use axum::http::{HeaderMap, HeaderValue};
    use opentelemetry::trace::TraceContextExt;
    use opentelemetry_sdk::propagation::TraceContextPropagator;

    use super::extract_parent_context;

    #[test]
    fn extracts_w3c_traceparent_context() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "traceparent",
            HeaderValue::from_static("00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01"),
        );
        let propagator = TraceContextPropagator::new();

        let context = extract_parent_context(&headers, &propagator);
        let span = context.span();
        let span_context = span.span_context();

        assert_eq!(
            span_context.trace_id().to_string(),
            "4bf92f3577b34da6a3ce929d0e0e4736"
        );
        assert_eq!(span_context.span_id().to_string(), "00f067aa0ba902b7");
        assert!(span_context.is_sampled());
    }
}
