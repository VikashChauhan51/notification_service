use axum::{body::to_bytes, http::StatusCode, response::IntoResponse};

use notification_service::common::errors::{CommonHttpError, ProblemDetails, ProblemError};

#[test]
fn common_http_errors_have_standard_status_and_safe_default_details() {
    let problem = ProblemDetails::from_error(CommonHttpError::UnprocessableEntity, "/orders");

    assert_eq!(problem.status_code(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(problem.title, "Unprocessable Entity");
    assert_eq!(
        problem.detail,
        "The request content could not be processed."
    );
    assert_eq!(problem.instance, "/orders");
}

#[tokio::test]
async fn problem_details_support_custom_fields_and_create_problem_response() {
    let problem = ProblemDetails::new(
        StatusCode::TOO_MANY_REQUESTS,
        "Request limit reached",
        "Retry after the current window.",
        "/notifications",
    )
    .with_errors(vec![ProblemError {
        code: "rate_limit.exceeded".to_owned(),
        detail: "The request limit has been reached.".to_owned(),
    }]);

    let response = problem.into_response();
    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(
        response.headers().get("content-type").unwrap(),
        "application/problem+json"
    );
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(body["title"], "Request limit reached");
    assert_eq!(body["detail"], "Retry after the current window.");
    assert_eq!(body["errors"][0]["code"], "rate_limit.exceeded");
}
