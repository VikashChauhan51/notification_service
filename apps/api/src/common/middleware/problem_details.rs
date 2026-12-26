use axum::{
    Json, Router,
    body::{Body, to_bytes},
    http::{HeaderMap, HeaderValue, Request, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
};
use serde::Deserialize;

use crate::common::errors::{ProblemDetails, ProblemError};

const MAX_ERROR_BODY_SIZE: usize = 64 * 1024;

#[derive(Deserialize)]
struct ErrorResponse {
    errors: Option<Vec<ProblemError>>,
}

pub(super) fn apply(router: Router) -> Router {
    router.layer(middleware::from_fn(problem_details))
}

async fn problem_details(request: Request<Body>, next: Next) -> Response {
    let instance = request.uri().path().to_owned();
    let response = next.run(request).await;
    let status = response.status();

    if !(status.is_client_error() || status.is_server_error())
        || is_problem_details_response(&response)
    {
        return response;
    }

    let (parts, body) = response.into_parts();
    let errors = extract_errors(&parts.headers, body).await;
    let mut problem_response =
        Json(ProblemDetails::for_status(status, instance, errors)).into_response();
    *problem_response.status_mut() = status;

    for (name, value) in &parts.headers {
        if name != header::CONTENT_TYPE
            && name != header::CONTENT_LENGTH
            && name != header::CONTENT_ENCODING
            && name != header::TRANSFER_ENCODING
        {
            problem_response
                .headers_mut()
                .append(name.clone(), value.clone());
        }
    }

    problem_response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/problem+json"),
    );

    problem_response
}

async fn extract_errors(headers: &HeaderMap, body: Body) -> Option<Vec<ProblemError>> {
    if !is_json_response(headers) {
        return None;
    }

    let body = match to_bytes(body, MAX_ERROR_BODY_SIZE).await {
        Ok(body) => body,
        Err(_) => {
            tracing::warn!(
                event = "error_response_body_read_failed",
                "Could not read error response body"
            );
            return None;
        }
    };

    match serde_json::from_slice::<ErrorResponse>(&body) {
        Ok(response) => response.errors.filter(|errors| !errors.is_empty()),
        Err(_) => {
            tracing::debug!(
                event = "error_response_body_not_structured",
                "Error response did not contain structured errors"
            );
            None
        }
    }
}

fn is_json_response(headers: &HeaderMap) -> bool {
    headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .map(|media_type| {
            let media_type = media_type.trim();
            media_type.eq_ignore_ascii_case("application/json")
                || media_type.to_ascii_lowercase().ends_with("+json")
        })
        .unwrap_or(false)
}

fn is_problem_details_response(response: &Response) -> bool {
    response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .map(|media_type| {
            media_type
                .trim()
                .eq_ignore_ascii_case("application/problem+json")
        })
        .unwrap_or(false)
}
