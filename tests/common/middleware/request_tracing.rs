use axum::http::{HeaderMap, HeaderValue};
use opentelemetry::{global, trace::TraceContextExt};
use opentelemetry_sdk::propagation::TraceContextPropagator;

use notification_service::common::telemetry::extract_parent_context;

#[test]
fn extracts_w3c_traceparent_context() {
    global::set_text_map_propagator(TraceContextPropagator::new());

    let mut headers = HeaderMap::new();
    headers.insert(
        "traceparent",
        HeaderValue::from_static("00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01"),
    );

    let context = extract_parent_context(&headers);
    let span = context.span();
    let span_context = span.span_context();

    assert_eq!(
        span_context.trace_id().to_string(),
        "4bf92f3577b34da6a3ce929d0e0e4736"
    );
    assert_eq!(span_context.span_id().to_string(), "00f067aa0ba902b7");
    assert!(span_context.is_sampled());
}
