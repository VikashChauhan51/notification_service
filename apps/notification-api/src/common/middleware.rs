use std::time::Instant;

use axum::{
    body::Body,
    extract::{MatchedPath, State},
    http::{HeaderMap, Request},
    middleware::Next,
    response::{IntoResponse, Response},
};
use opentelemetry::{global, propagation::Extractor};
use tracing::Instrument;
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::{common::errors::CommonHttpError, state::AppState};

const TRACEPARENT_HEADER: &str = "traceparent";

pub async fn with_required_traceparent(request: Request<Body>, next: Next) -> Response {
    let values = request.headers().get_all(TRACEPARENT_HEADER);
    let mut values = values.iter();
    let value = values.next().and_then(|value| value.to_str().ok());

    let Some(value) = value else {
        return CommonHttpError::missing_traceparent().into_response();
    };

    if values.next().is_some() || !is_valid_traceparent(value) {
        return CommonHttpError::invalid_traceparent().into_response();
    }

    let parent_context = global::get_text_map_propagator(|propagator| {
        propagator.extract(&HeaderMapExtractor(request.headers()))
    });
    let span = tracing::info_span!("business.request");
    if span.set_parent(parent_context).is_err() {
        tracing::warn!(
            error_code = "trace_parent_assignment_failed",
            "failed to assign the inbound trace context"
        );
    }

    next.run(request).instrument(span).await
}

pub async fn record_request_metrics(
    State(state): State<std::sync::Arc<AppState>>,
    request: Request<Body>,
    next: Next,
) -> Response {
    let method = request.method().as_str().to_owned();
    let route = request
        .extensions()
        .get::<MatchedPath>()
        .map(|matched| matched.as_str())
        .unwrap_or("unmatched")
        .to_owned();
    let span = tracing::info_span!(
        "http.request",
        method = %method,
        route = %route
    );
    let started_at = Instant::now();
    let response = next.run(request).instrument(span.clone()).await;
    let status_code = response.status().as_u16();
    let duration = started_at.elapsed();

    state
        .metrics
        .record_request(&method, &route, status_code, duration);

    {
        let _entered = span.enter();
        tracing::info!(
            status_code,
            duration_ms = duration.as_secs_f64() * 1000.0,
            "request completed"
        );
    }

    response
}

pub fn is_valid_traceparent(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 55 || bytes[2] != b'-' || bytes[35] != b'-' || bytes[52] != b'-' {
        return false;
    }

    let version = &bytes[..2];
    let trace_id = &bytes[3..35];
    let parent_id = &bytes[36..52];
    let trace_flags = &bytes[53..55];

    version == b"00"
        && is_lowercase_hex(trace_id)
        && trace_id.iter().any(|byte| *byte != b'0')
        && is_lowercase_hex(parent_id)
        && parent_id.iter().any(|byte| *byte != b'0')
        && is_lowercase_hex(trace_flags)
}

fn is_lowercase_hex(bytes: &[u8]) -> bool {
    bytes
        .iter()
        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(byte))
}

struct HeaderMapExtractor<'a>(&'a HeaderMap);

impl Extractor for HeaderMapExtractor<'_> {
    fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).and_then(|value| value.to_str().ok())
    }

    fn keys(&self) -> Vec<&str> {
        self.0.keys().map(|key| key.as_str()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::is_valid_traceparent;

    #[test]
    fn accepts_a_valid_w3c_version_zero_traceparent() {
        assert!(is_valid_traceparent(
            "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01"
        ));
    }

    #[test]
    fn rejects_zero_identifiers_and_invalid_format() {
        assert!(!is_valid_traceparent(
            "00-00000000000000000000000000000000-00f067aa0ba902b7-01"
        ));
        assert!(!is_valid_traceparent("not-a-traceparent"));
    }
}
