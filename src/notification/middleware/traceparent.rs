use axum::{
    Json, Router,
    body::Body,
    http::{HeaderValue, Request, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
};
use opentelemetry::{propagation::TextMapPropagator, trace::TraceContextExt};
use opentelemetry_http::HeaderExtractor;
use opentelemetry_sdk::propagation::TraceContextPropagator;

use crate::common::errors::{ProblemDetails, ProblemError};

pub(super) fn apply(routes: Router) -> Router {
    routes.route_layer(middleware::from_fn(require_traceparent))
}

async fn require_traceparent(request: Request<Body>, next: Next) -> Response {
    let error = if request.headers().get("traceparent").is_none() {
        Some((
            "traceparent.required",
            "The traceparent header is required for business API requests.",
        ))
    } else {
        let context = TraceContextPropagator::new().extract(&HeaderExtractor(request.headers()));
        (!context.span().span_context().is_valid()).then_some((
            "traceparent.invalid",
            "The traceparent header is not a valid W3C Trace Context value.",
        ))
    };

    if let Some((code, detail)) = error {
        return traceparent_error(request.uri().path(), code, detail);
    }

    next.run(request).await
}

fn traceparent_error(instance: &str, code: &str, detail: &str) -> Response {
    let status = StatusCode::BAD_REQUEST;
    let problem = ProblemDetails::for_status(
        status,
        instance.to_owned(),
        Some(vec![ProblemError {
            code: code.to_owned(),
            detail: detail.to_owned(),
        }]),
    );
    let mut response = (status, Json(problem)).into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/problem+json"),
    );
    response
}
