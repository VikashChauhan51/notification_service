use axum::{
    Json,
    http::{HeaderValue, StatusCode, header::CONTENT_TYPE},
    response::{IntoResponse, Response},
};
use notification_contracts::pagination::PaginationRequestError;
use notification_domain::errors::ValidationErrors;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProblemDetails {
    #[serde(rename = "type")]
    pub type_uri: String,
    pub title: String,
    pub status: u16,
    pub detail: String,
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<ProblemFieldError>>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProblemFieldError {
    pub code: String,
    pub field: String,
    pub message: String,
}

pub struct CommonHttpError {
    status: StatusCode,
    title: &'static str,
    detail: &'static str,
    code: &'static str,
    errors: Option<Vec<ProblemFieldError>>,
    authenticate: Option<&'static str>,
}

impl CommonHttpError {
    pub fn validation(errors: ValidationErrors) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            title: "Bad Request",
            detail: "One or more request fields are invalid.",
            code: "validation_failed",
            errors: Some(
                errors
                    .errors
                    .into_iter()
                    .map(|error| ProblemFieldError {
                        code: error.code,
                        field: error.field,
                        message: error.message,
                    })
                    .collect(),
            ),
            authenticate: None,
        }
    }

    pub fn pagination(error: PaginationRequestError) -> Self {
        let field = match error {
            PaginationRequestError::InvalidPage => "page",
            PaginationRequestError::InvalidPageSize => "pageSize",
            PaginationRequestError::OffsetTooLarge => "page",
        };
        let code = match error {
            PaginationRequestError::InvalidPage => "invalid_page",
            PaginationRequestError::InvalidPageSize => "invalid_page_size",
            PaginationRequestError::OffsetTooLarge => "page_offset_too_large",
        };
        let message = match error {
            PaginationRequestError::InvalidPage => "Page must be greater than zero.",
            PaginationRequestError::InvalidPageSize => "Page size must be between 1 and 100.",
            PaginationRequestError::OffsetTooLarge => "The requested page offset is too large.",
        };

        Self {
            status: StatusCode::BAD_REQUEST,
            title: "Bad Request",
            detail: "The pagination parameters are invalid.",
            code: "invalid_pagination",
            errors: Some(vec![ProblemFieldError {
                code: code.to_owned(),
                field: field.to_owned(),
                message: message.to_owned(),
            }]),
            authenticate: None,
        }
    }

    pub fn invalid_uuid(field: &'static str) -> Self {
        Self::bad_request(
            "invalid_identifier",
            "A path identifier is not a valid UUID.",
            Some(ProblemFieldError {
                code: "invalid_format".to_owned(),
                field: field.to_owned(),
                message: "A valid UUID is required.".to_owned(),
            }),
        )
    }

    pub fn invalid_request_body(status: StatusCode) -> Self {
        match status {
            StatusCode::UNSUPPORTED_MEDIA_TYPE => Self::unsupported_media_type(),
            StatusCode::UNPROCESSABLE_ENTITY => Self {
                status,
                title: "Unprocessable Content",
                detail: "The request body could not be processed.",
                code: "invalid_request_body",
                errors: None,
                authenticate: None,
            },
            _ => Self::bad_request("invalid_request_body", "The request body is invalid.", None),
        }
    }

    pub fn invalid_path_parameters() -> Self {
        Self::bad_request(
            "invalid_path_parameters",
            "One or more path parameters are invalid.",
            None,
        )
    }

    pub fn invalid_query_parameters() -> Self {
        Self::bad_request(
            "invalid_query_parameters",
            "One or more query parameters are invalid.",
            None,
        )
    }

    pub fn unsupported_media_type() -> Self {
        Self {
            status: StatusCode::UNSUPPORTED_MEDIA_TYPE,
            title: "Unsupported Media Type",
            detail: "The request must use application/json.",
            code: "unsupported_media_type",
            errors: None,
            authenticate: None,
        }
    }

    pub fn missing_traceparent() -> Self {
        Self::bad_request(
            "missing_traceparent",
            "The traceparent header is required.",
            None,
        )
    }

    pub fn invalid_traceparent() -> Self {
        Self::bad_request(
            "invalid_traceparent",
            "The traceparent header is not a valid W3C trace context.",
            None,
        )
    }

    pub fn subscription_not_found() -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            title: "Not Found",
            detail: "The subscription was not found.",
            code: "subscription_not_found",
            errors: None,
            authenticate: None,
        }
    }

    pub fn route_not_found() -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            title: "Not Found",
            detail: "The requested resource was not found.",
            code: "route_not_found",
            errors: None,
            authenticate: None,
        }
    }

    pub fn method_not_allowed() -> Self {
        Self {
            status: StatusCode::METHOD_NOT_ALLOWED,
            title: "Method Not Allowed",
            detail: "The HTTP method is not supported for this resource.",
            code: "method_not_allowed",
            errors: None,
            authenticate: None,
        }
    }

    pub fn database(_error: notification_infrastructure::DatabaseError) -> Self {
        tracing::error!(
            error_code = "database_operation_failed",
            "subscription repository operation failed"
        );
        Self::internal()
    }

    pub fn readiness_failed() -> Self {
        tracing::warn!(
            error_code = "database_unavailable",
            "database readiness check failed"
        );
        Self {
            status: StatusCode::SERVICE_UNAVAILABLE,
            title: "Service Unavailable",
            detail: "The service is not ready to handle requests.",
            code: "service_not_ready",
            errors: None,
            authenticate: None,
        }
    }

    pub fn token_encryption_failed() -> Self {
        tracing::error!(
            error_code = "token_encryption_failed",
            "callback token encryption failed"
        );
        Self::internal()
    }

    pub fn unauthorized() -> Self {
        Self {
            status: StatusCode::UNAUTHORIZED,
            title: "Unauthorized",
            detail: "Authentication is required.",
            code: "unauthorized",
            errors: None,
            authenticate: Some("Bearer"),
        }
    }

    pub fn internal() -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            title: "Internal Server Error",
            detail: "The request could not be completed.",
            code: "internal_error",
            errors: None,
            authenticate: None,
        }
    }

    pub fn status_validation(message: &'static str) -> Self {
        Self::bad_request(
            "validation_failed",
            "The subscription status is invalid.",
            Some(ProblemFieldError {
                code: "required".to_owned(),
                field: "status".to_owned(),
                message: message.to_owned(),
            }),
        )
    }

    fn bad_request(
        code: &'static str,
        detail: &'static str,
        error: Option<ProblemFieldError>,
    ) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            title: "Bad Request",
            detail,
            code,
            errors: error.map(|error| vec![error]),
            authenticate: None,
        }
    }
}

impl IntoResponse for CommonHttpError {
    fn into_response(self) -> Response {
        let problem = ProblemDetails {
            type_uri: "about:blank".to_owned(),
            title: self.title.to_owned(),
            status: self.status.as_u16(),
            detail: self.detail.to_owned(),
            code: self.code.to_owned(),
            errors: self.errors,
        };
        let mut response = (self.status, Json(problem)).into_response();
        response.headers_mut().insert(
            CONTENT_TYPE,
            HeaderValue::from_static("application/problem+json"),
        );

        if let Some(challenge) = self.authenticate {
            response.headers_mut().insert(
                axum::http::header::WWW_AUTHENTICATE,
                HeaderValue::from_static(challenge),
            );
        }

        response
    }
}
