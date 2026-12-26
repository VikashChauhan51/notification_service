use axum::{
    Json,
    extract::{Path, rejection::JsonRejection},
    http::StatusCode,
};
use chrono::{Duration, Utc};
use uuid::Uuid;

use notification_contracts::{
    CreateSubscriptionRequest, CreateSubscriptionResponse, SubscriptionApiStatus,
    SubscriptionCreationStatus, SubscriptionResponse, SubscriptionVerification,
    UpdateSubscriptionRequest,
};

use crate::common::errors::{CommonHttpError, ProblemDetails, ProblemError};

#[utoipa::path(
    post,
    path = "/api/v1/{tenantId}/subjects/{subjectId}/subscriptions",
    params(
        ("tenantId" = String, Path, description = "Tenant that owns the subscription"),
        ("subjectId" = String, Path, description = "Subject that the subscription targets"),
        ("Idempotency-Key" = String, Header, description = "Unique key for idempotent creation")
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
    request.validate().map_err(|errors| {
        ProblemDetails::from_error(
            CommonHttpError::UnprocessableEntity,
            "/api/v1/{tenantId}/subjects/{subjectId}/subscriptions",
        )
        .with_detail("The subscription request contains invalid fields.")
        .with_errors(
            errors
                .into_iter()
                .map(|error| {
                    ProblemError::new(error.error_code, error.message).with_field(error.field)
                })
                .collect(),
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

#[utoipa::path(
    get,
    path = "/api/v1/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}",
    params(
        ("tenantId" = String, Path, description = "Tenant that owns the subscription"),
        ("subjectId" = String, Path, description = "Subject that the subscription targets"),
        ("subscriptionId" = String, Path, description = "Subscription identifier")
    ),
    responses(
        (status = 200, description = "Subscription metadata without the callback token.", body = SubscriptionResponse),
        (status = 404, description = "Subscription not found.", body = ProblemDetails, content_type = "application/problem+json")
    ),
    tag = "subscriptions",
    description = "Temporary stub: returns representative subscription metadata."
)]
pub async fn get_subscription(
    Path((tenant_id, subject_id, subscription_id)): Path<(String, String, String)>,
) -> Json<SubscriptionResponse> {
    Json(stub_subscription_response(
        tenant_id,
        subject_id,
        subscription_id,
        "https://consumer.example.com/hooks/notifications".to_owned(),
        false,
        SubscriptionApiStatus::Active,
    ))
}

#[utoipa::path(
    patch,
    path = "/api/v1/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}",
    params(
        ("tenantId" = String, Path, description = "Tenant that owns the subscription"),
        ("subjectId" = String, Path, description = "Subject that the subscription targets"),
        ("subscriptionId" = String, Path, description = "Subscription identifier"),
        ("If-Match" = String, Header, description = "ETag of the subscription being updated")
    ),
    request_body = UpdateSubscriptionRequest,
    responses(
        (status = 200, description = "Updated subscription metadata.", body = SubscriptionResponse),
        (status = 400, description = "The request body is invalid.", body = ProblemDetails, content_type = "application/problem+json")
    ),
    tag = "subscriptions",
    description = "Temporary stub: returns representative updated metadata without persisting changes."
)]
pub async fn update_subscription(
    Path((tenant_id, subject_id, subscription_id)): Path<(String, String, String)>,
    payload: Result<Json<UpdateSubscriptionRequest>, JsonRejection>,
) -> Result<Json<SubscriptionResponse>, ProblemDetails> {
    let Json(request) = payload.map_err(|_| {
        ProblemDetails::from_error(
            CommonHttpError::BadRequest,
            "/api/v1/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}",
        )
    })?;
    request.validate().map_err(|errors| {
        ProblemDetails::from_error(
            CommonHttpError::UnprocessableEntity,
            "/api/v1/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}",
        )
        .with_detail("The subscription update contains invalid fields.")
        .with_errors(
            errors
                .into_iter()
                .map(|error| {
                    ProblemError::new(error.error_code, error.message).with_field(error.field)
                })
                .collect(),
        )
    })?;

    Ok(Json(stub_subscription_response(
        tenant_id,
        subject_id,
        subscription_id,
        request
            .callback_url
            .unwrap_or_else(|| "https://consumer.example.com/hooks/notifications".to_owned()),
        request.opaque_token.is_some(),
        SubscriptionApiStatus::PendingVerification,
    )))
}

#[utoipa::path(
    post,
    path = "/api/v1/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}/pause",
    params(
        ("tenantId" = String, Path, description = "Tenant that owns the subscription"),
        ("subjectId" = String, Path, description = "Subject that the subscription targets"),
        ("subscriptionId" = String, Path, description = "Subscription identifier")
    ),
    responses((status = 200, description = "Subscription paused.")),
    tag = "subscriptions",
    description = "Temporary stub: acknowledges the pause request without changing subscription state."
)]
pub async fn pause_subscription(
    Path((_tenant_id, _subject_id, _subscription_id)): Path<(String, String, String)>,
) -> StatusCode {
    StatusCode::OK
}

#[utoipa::path(
    post,
    path = "/api/v1/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}/resume",
    params(
        ("tenantId" = String, Path, description = "Tenant that owns the subscription"),
        ("subjectId" = String, Path, description = "Subject that the subscription targets"),
        ("subscriptionId" = String, Path, description = "Subscription identifier")
    ),
    responses((status = 200, description = "Subscription resumed.")),
    tag = "subscriptions",
    description = "Temporary stub: acknowledges the resume request without changing subscription state."
)]
pub async fn resume_subscription(
    Path((_tenant_id, _subject_id, _subscription_id)): Path<(String, String, String)>,
) -> StatusCode {
    StatusCode::OK
}

#[utoipa::path(
    delete,
    path = "/api/v1/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}",
    params(
        ("tenantId" = String, Path, description = "Tenant that owns the subscription"),
        ("subjectId" = String, Path, description = "Subject that the subscription targets"),
        ("subscriptionId" = String, Path, description = "Subscription identifier")
    ),
    responses((status = 204, description = "Subscription deleted.")),
    tag = "subscriptions",
    description = "Temporary stub: acknowledges deletion without changing subscription state."
)]
pub async fn delete_subscription(
    Path((_tenant_id, _subject_id, _subscription_id)): Path<(String, String, String)>,
) -> StatusCode {
    StatusCode::NO_CONTENT
}

fn stub_subscription_response(
    tenant_id: String,
    subject_id: String,
    subscription_id: String,
    callback_url: String,
    has_opaque_token: bool,
    status: SubscriptionApiStatus,
) -> SubscriptionResponse {
    let now = Utc::now().to_rfc3339();
    SubscriptionResponse {
        subscription_id,
        tenant_id,
        subject_id,
        origin: "billing-portal".to_owned(),
        source: "consumer-service".to_owned(),
        r#type: "invoice.approved".to_owned(),
        callback_url,
        has_opaque_token,
        status,
        created_at: now.clone(),
        updated_at: now,
        expires_at: None,
    }
}
