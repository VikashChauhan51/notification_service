use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct ProblemDetails {
    #[serde(rename = "type")]
    pub type_uri: &'static str,
    pub title: String,
    pub status: u16,
    pub detail: &'static str,
    pub instance: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<ProblemError>>,
}

#[derive(Clone, Debug, Deserialize, Serialize, ToSchema)]
pub struct ProblemError {
    pub code: String,
    pub detail: String,
}

impl ProblemDetails {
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

        Self {
            type_uri: "about:blank",
            title: status
                .canonical_reason()
                .unwrap_or(fallback_title)
                .to_owned(),
            status: status.as_u16(),
            detail,
            instance,
            errors,
        }
    }
}
