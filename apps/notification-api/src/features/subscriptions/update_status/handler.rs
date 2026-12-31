use axum::{
    Json,
    extract::{
        Path, State,
        rejection::{JsonRejection, PathRejection},
    },
    response::IntoResponse,
};
use notification_contracts::subscription::{SubscriptionDetails, UpdateSubscriptionStatusRequest};

use crate::{common::errors::CommonHttpError, state::AppState};

use super::request::ValidatedUpdateStatusRequest;

#[utoipa::path(
    patch,
    path = "/api/v1/tenants/{tenant_id}/subscriptions/{subscription_id}/status",
    params(
        ("tenant_id" = String, Path, description = "Tenant identifier"),
        ("subscription_id" = String, Path, description = "Subscription primary key"),
        ("traceparent" = String, Header, description = "W3C trace context")
    ),
    request_body = UpdateSubscriptionStatusRequest,
    responses(
        (status = 200, description = "Subscription status updated", body = SubscriptionDetails),
        (status = 400, description = "Invalid request", body = crate::common::errors::ProblemDetails, content_type = "application/problem+json"),
        (status = 404, description = "Subscription not found", body = crate::common::errors::ProblemDetails, content_type = "application/problem+json"),
        (status = 500, description = "Persistence failure", body = crate::common::errors::ProblemDetails, content_type = "application/problem+json")
    ),
    tag = "Subscriptions"
)]
pub async fn update_subscription_status(
    State(state): State<std::sync::Arc<AppState>>,
    path: Result<Path<(String, String)>, PathRejection>,
    request_body: Result<Json<UpdateSubscriptionStatusRequest>, JsonRejection>,
) -> Result<Json<SubscriptionDetails>, CommonHttpError> {
    let Path((tenant_id, subscription_id)) =
        path.map_err(|_| CommonHttpError::invalid_path_parameters())?;
    let Json(body) = request_body.map_err(|rejection| {
        CommonHttpError::invalid_request_body(rejection.into_response().status())
    })?;
    let request = ValidatedUpdateStatusRequest::validate(tenant_id, subscription_id, body)?;
    let subscription = state
        .repository
        .update_status(request.subscription_id, &request.status)
        .await
        .map_err(CommonHttpError::database)?
        .ok_or_else(CommonHttpError::subscription_not_found)?;

    Ok(Json(subscription))
}
