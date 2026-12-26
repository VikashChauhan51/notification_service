use axum::{
    Router,
    body::Body,
    http::Request,
    middleware::{self, Next},
    response::{IntoResponse, Response},
};
use opentelemetry::{propagation::TextMapPropagator, trace::TraceContextExt};
use opentelemetry_http::HeaderExtractor;
use opentelemetry_sdk::propagation::TraceContextPropagator;

use crate::common::errors::{CommonHttpError, ProblemDetails, ProblemError};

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
    let error = CommonHttpError::BadRequest;
    ProblemDetails::from_error(error, instance)
        .with_detail(detail)
        .with_errors(vec![ProblemError {
            code: code.to_owned(),
            detail: detail.to_owned(),
        }])
        .into_response()
}
