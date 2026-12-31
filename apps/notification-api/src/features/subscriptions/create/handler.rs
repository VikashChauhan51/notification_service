use axum::{
    Json,
    extract::{
        Path, State,
        rejection::{JsonRejection, PathRejection},
    },
    http::{HeaderValue, StatusCode, header::LOCATION},
    response::{IntoResponse, Response},
};
use chrono::Utc;
use notification_contracts::subscription::{CreateSubscriptionRequest, CreateSubscriptionResponse};
use uuid::Uuid;

use crate::{common::errors::CommonHttpError, state::AppState};

use super::{mapper, request::ValidatedCreateRequest};

#[utoipa::path(
    post,
    path = "/api/v1/tenants/{tenant_id}/subscriptions",
    params(
        ("tenant_id" = String, Path, description = "Tenant identifier"),
        ("traceparent" = String, Header, description = "W3C trace context")
    ),
    request_body = CreateSubscriptionRequest,
    responses(
        (status = 201, description = "Subscription created", body = CreateSubscriptionResponse),
        (status = 400, description = "Invalid request", body = crate::common::errors::ProblemDetails, content_type = "application/problem+json"),
        (status = 422, description = "Invalid request body", body = crate::common::errors::ProblemDetails, content_type = "application/problem+json"),
        (status = 500, description = "Persistence or encryption failure", body = crate::common::errors::ProblemDetails, content_type = "application/problem+json")
    ),
    tag = "Subscriptions"
)]
pub async fn create_subscription(
    State(state): State<std::sync::Arc<AppState>>,
    tenant_path: Result<Path<String>, PathRejection>,
    request_body: Result<Json<CreateSubscriptionRequest>, JsonRejection>,
) -> Result<Response, CommonHttpError> {
    let Path(tenant_path) = tenant_path.map_err(|_| CommonHttpError::invalid_path_parameters())?;
    let Json(body) = request_body.map_err(|rejection| {
        CommonHttpError::invalid_request_body(rejection.into_response().status())
    })?;
    let request = ValidatedCreateRequest::validate(tenant_path, body)?;
    let subscription = mapper::to_entity(request, &state.token_cipher, Uuid::new_v4(), Utc::now())?;

    let response = state
        .repository
        .create(&subscription)
        .await
        .map_err(CommonHttpError::database)?;
    let location = format!(
        "/api/v1/tenants/{}/subscriptions/{}",
        subscription.tenant_id, response.id
    );
    let mut http_response = (StatusCode::CREATED, Json(response)).into_response();
    http_response.headers_mut().insert(
        LOCATION,
        HeaderValue::from_str(&location).map_err(|_| CommonHttpError::internal())?,
    );

    Ok(http_response)
}
