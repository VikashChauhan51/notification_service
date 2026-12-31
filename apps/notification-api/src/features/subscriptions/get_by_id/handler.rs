use axum::{
    Json,
    extract::{Path, State, rejection::PathRejection},
};
use notification_contracts::subscription::CreateSubscriptionResponse;

use crate::{common::errors::CommonHttpError, state::AppState};

use super::{mapper, request::ValidatedGetRequest};

#[utoipa::path(
    get,
    path = "/api/v1/tenants/{tenant_id}/subscriptions/{subscription_id}",
    params(
        ("tenant_id" = String, Path, description = "Tenant identifier"),
        ("subscription_id" = String, Path, description = "Subscription primary key"),
        ("traceparent" = String, Header, description = "W3C trace context")
    ),
    responses(
        (status = 200, description = "Subscription returned", body = CreateSubscriptionResponse),
        (status = 400, description = "Invalid identifier", body = crate::common::errors::ProblemDetails, content_type = "application/problem+json"),
        (status = 404, description = "Subscription not found", body = crate::common::errors::ProblemDetails, content_type = "application/problem+json"),
        (status = 500, description = "Persistence failure", body = crate::common::errors::ProblemDetails, content_type = "application/problem+json")
    ),
    tag = "Subscriptions"
)]
pub async fn get_subscription(
    State(state): State<std::sync::Arc<AppState>>,
    path: Result<Path<(String, String)>, PathRejection>,
) -> Result<Json<CreateSubscriptionResponse>, CommonHttpError> {
    let Path((tenant_id, subscription_id)) =
        path.map_err(|_| CommonHttpError::invalid_path_parameters())?;
    let request = ValidatedGetRequest::validate(tenant_id, subscription_id)?;
    let subscription = state
        .repository
        .find_by_id(request.subscription_id)
        .await
        .map_err(CommonHttpError::database)?
        .ok_or_else(CommonHttpError::subscription_not_found)?;

    Ok(Json(mapper::to_response(subscription)))
}
