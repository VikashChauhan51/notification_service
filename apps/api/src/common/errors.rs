use axum::{
    Json,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CommonHttpError {
    BadRequest,
    Unauthorized,
    Forbidden,
    NotFound,
    MethodNotAllowed,
    NotAcceptable,
    RequestTimeout,
    Conflict,
    Gone,
    PayloadTooLarge,
    UnsupportedMediaType,
    UnprocessableEntity,
    TooManyRequests,
    InternalServerError,
    BadGateway,
    ServiceUnavailable,
    GatewayTimeout,
}

impl CommonHttpError {
    pub fn status_code(self) -> StatusCode {
        match self {
            Self::BadRequest => StatusCode::BAD_REQUEST,
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::Forbidden => StatusCode::FORBIDDEN,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            Self::NotAcceptable => StatusCode::NOT_ACCEPTABLE,
            Self::RequestTimeout => StatusCode::REQUEST_TIMEOUT,
            Self::Conflict => StatusCode::CONFLICT,
            Self::Gone => StatusCode::GONE,
            Self::PayloadTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            Self::UnsupportedMediaType => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            Self::UnprocessableEntity => StatusCode::UNPROCESSABLE_ENTITY,
            Self::TooManyRequests => StatusCode::TOO_MANY_REQUESTS,
            Self::InternalServerError => StatusCode::INTERNAL_SERVER_ERROR,
            Self::BadGateway => StatusCode::BAD_GATEWAY,
            Self::ServiceUnavailable => StatusCode::SERVICE_UNAVAILABLE,
            Self::GatewayTimeout => StatusCode::GATEWAY_TIMEOUT,
        }
    }

    fn default_detail(self) -> &'static str {
        match self {
            Self::BadRequest => "The request could not be processed.",
            Self::Unauthorized => "Authentication is required to access this resource.",
            Self::Forbidden => "You do not have permission to access this resource.",
            Self::NotFound => "The requested resource was not found.",
            Self::MethodNotAllowed => "The request method is not supported for this resource.",
            Self::NotAcceptable => "The requested response format is not acceptable.",
            Self::RequestTimeout => "The request timed out.",
            Self::Conflict => "The request conflicts with the current resource state.",
            Self::Gone => "The requested resource is no longer available.",
            Self::PayloadTooLarge => "The request body is too large.",
            Self::UnsupportedMediaType => "The request media type is not supported.",
            Self::UnprocessableEntity => "The request content could not be processed.",
            Self::TooManyRequests => "Too many requests were received.",
            Self::InternalServerError => "The server encountered an unexpected condition.",
            Self::BadGateway => "An upstream service returned an invalid response.",
            Self::ServiceUnavailable => "The service is temporarily unavailable.",
            Self::GatewayTimeout => "An upstream service did not respond in time.",
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProblemDetails {
    #[serde(rename = "type")]
    pub type_uri: &'static str,
    pub title: String,
    #[schema(value_type = u16)]
    status: u16,
    pub detail: String,
    pub instance: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<ProblemError>>,
    #[serde(skip)]
    #[schema(ignore)]
    status_code: StatusCode,
}

#[derive(Clone, Debug, Deserialize, Serialize, ToSchema)]
pub struct ProblemError {
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    pub detail: String,
}

impl ProblemError {
    pub fn new(code: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            field: None,
            detail: detail.into(),
        }
    }

    pub fn with_field(mut self, field: impl Into<String>) -> Self {
        self.field = Some(field.into());
        self
    }
}

impl ProblemDetails {
    pub fn new(
        status: StatusCode,
        title: impl Into<String>,
        detail: impl Into<String>,
        instance: impl Into<String>,
    ) -> Self {
        Self {
            type_uri: "about:blank",
            title: title.into(),
            status: status.as_u16(),
            detail: detail.into(),
            instance: instance.into(),
            errors: None,
            status_code: status,
        }
    }

    pub fn status_code(&self) -> StatusCode {
        self.status_code
    }

    pub fn from_error(error: CommonHttpError, instance: impl Into<String>) -> Self {
        let status = error.status_code();
        let title = status.canonical_reason().unwrap_or("HTTP Error");
        Self::new(status, title, error.default_detail(), instance)
    }

    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = detail.into();
        self
    }

    pub fn with_errors(mut self, errors: Vec<ProblemError>) -> Self {
        self.errors = (!errors.is_empty()).then_some(errors);
        self
    }

    pub(crate) fn for_status(
        status: StatusCode,
        instance: String,
        errors: Option<Vec<ProblemError>>,
    ) -> Self {
        let (fallback_title, detail) = if status.is_client_error() {
            ("Client Error", "The request could not be processed.")
        } else {
            (
                "Server Error",
                "The server encountered an unexpected condition.",
            )
        };

        let mut problem = Self::new(
            status,
            status
                .canonical_reason()
                .unwrap_or(fallback_title)
                .to_owned(),
            detail,
            instance,
        );
        problem.errors = errors.filter(|errors| !errors.is_empty());
        problem
    }
}

impl IntoResponse for ProblemDetails {
    fn into_response(self) -> Response {
        let status = self.status_code;
        let mut response = (status, Json(self)).into_response();
        response.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/problem+json"),
        );
        response
    }
}
