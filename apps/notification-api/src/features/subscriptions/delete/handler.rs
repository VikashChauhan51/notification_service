use axum::{
    extract::{Path, State, rejection::PathRejection},
    http::StatusCode,
};

use crate::{common::errors::CommonHttpError, state::AppState};

use super::request::ValidatedDeleteRequest;

#[utoipa::path(
    delete,
    path = "/api/v1/tenants/{tenant_id}/subscriptions/{subscription_id}",
    params(
        ("tenant_id" = String, Path, description = "Tenant identifier"),
        ("subscription_id" = String, Path, description = "Subscription primary key"),
        ("traceparent" = String, Header, description = "W3C trace context")
    ),
    responses(
        (status = 204, description = "Subscription deleted"),
        (status = 400, description = "Invalid identifier", body = crate::common::errors::ProblemDetails, content_type = "application/problem+json"),
        (status = 404, description = "Subscription not found", body = crate::common::errors::ProblemDetails, content_type = "application/problem+json"),
        (status = 500, description = "Persistence failure", body = crate::common::errors::ProblemDetails, content_type = "application/problem+json")
    ),
    tag = "Subscriptions"
)]
pub async fn delete_subscription(
    State(state): State<std::sync::Arc<AppState>>,
    path: Result<Path<(String, String)>, PathRejection>,
) -> Result<StatusCode, CommonHttpError> {
    let Path((tenant_id, subscription_id)) =
        path.map_err(|_| CommonHttpError::invalid_path_parameters())?;
    let request = ValidatedDeleteRequest::validate(tenant_id, subscription_id)?;
    let deleted = state
        .repository
        .delete(request.subscription_id)
        .await
        .map_err(CommonHttpError::database)?;
    if !deleted {
        return Err(CommonHttpError::subscription_not_found());
    }

    Ok(StatusCode::NO_CONTENT)
}
