use axum::{
    Json,
    extract::{Path, rejection::JsonRejection},
    http::StatusCode,
};
use chrono::{Duration, Utc};
use uuid::Uuid;

use crate::{
    common::errors::{CommonHttpError, ProblemDetails},
    modules::notifications::models::{
        CreateSubscriptionRequest, CreateSubscriptionResponse, SubscriptionCreationStatus,
        SubscriptionVerification,
    },
};

#[utoipa::path(
    post,
    path = "/api/v1/{tenantId}/subjects/{subjectId}/subscriptions",
    params(
        ("tenantId" = String, Path, description = "Tenant that owns the subscription"),
        ("subjectId" = String, Path, description = "Subject that the subscription targets")
    ),
    request_body = CreateSubscriptionRequest,
    responses(
        (status = 202, description = "Subscription request accepted.", body = CreateSubscriptionResponse),
        (status = 400, description = "The request body is invalid.", body = ProblemDetails, content_type = "application/problem+json")
    ),
    tag = "subscriptions",
    description = "Temporary stub: returns a representative response without persisting a subscription."
)]
pub async fn create_subscription(
    Path((tenant_id, subject_id)): Path<(String, String)>,
    payload: Result<Json<CreateSubscriptionRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<CreateSubscriptionResponse>), ProblemDetails> {
    let Json(request) = payload.map_err(|_| {
        ProblemDetails::from_error(
            CommonHttpError::BadRequest,
            "/api/v1/{tenantId}/subjects/{subjectId}/subscriptions",
        )
    })?;

    let now = Utc::now();
    Ok((
        StatusCode::ACCEPTED,
        Json(CreateSubscriptionResponse {
            subscription_id: Uuid::new_v4(),
            tenant_id,
            subject_id,
            origin: request.origin,
            source: "consumer-service".to_owned(),
            r#type: request.r#type,
            callback_url: request.callback_url,
            has_opaque_token: request.opaque_token.is_some(),
            status: SubscriptionCreationStatus::PendingVerification,
            created_at: now,
            verification: SubscriptionVerification {
                expires_at: now + Duration::minutes(10),
            },
        }),
    ))
}
