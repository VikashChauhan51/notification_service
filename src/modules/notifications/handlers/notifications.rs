use axum::{
    Json,
    extract::{Path, Query, rejection::JsonRejection},
    http::StatusCode,
};
use chrono::{Duration, SecondsFormat, Utc};
use serde_json::json;
use uuid::Uuid;

use crate::{
    common::errors::{CommonHttpError, ProblemDetails},
    modules::notifications::models::{
        CreateNotificationRequest, CreateNotificationResponse, DeliveryResolutionStatus,
        ListNotificationsQuery, ListNotificationsResponse, NotificationApiStatus,
        NotificationResponse,
    },
};

#[utoipa::path(
    post,
    path = "/api/v1/{tenantId}/subjects/{subjectId}/notifications",
    params(
        ("tenantId" = String, Path, description = "Tenant that owns the notification"),
        ("subjectId" = String, Path, description = "Subject that the notification targets"),
        ("Idempotency-Key" = String, Header, description = "Unique key for idempotent creation")
    ),
    request_body = CreateNotificationRequest,
    responses(
        (status = 201, description = "Notification created.", body = CreateNotificationResponse),
        (status = 400, description = "The request body is invalid.", body = ProblemDetails, content_type = "application/problem+json")
    ),
    tag = "notifications",
    description = "Temporary stub: returns a representative response without persisting a notification."
)]
pub async fn create_notification(
    Path((tenant_id, subject_id)): Path<(String, String)>,
    payload: Result<Json<CreateNotificationRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<CreateNotificationResponse>), ProblemDetails> {
    let Json(request) = payload.map_err(|_| {
        ProblemDetails::from_error(
            CommonHttpError::BadRequest,
            "/api/v1/{tenantId}/subjects/{subjectId}/notifications",
        )
    })?;

    let now = Utc::now();
    let created_at = now.to_rfc3339_opts(SecondsFormat::Secs, true);
    Ok((
        StatusCode::CREATED,
        Json(CreateNotificationResponse {
            notification_id: Uuid::new_v4().to_string(),
            tenant_id,
            subject_id,
            origin: request.origin,
            source: "invoice-service".to_owned(),
            r#type: request.r#type,
            subject: request.subject,
            schema_version: request.schema_version,
            correlation_id: request.correlation_id,
            event_timestamp: request.event_timestamp,
            payload: request.payload,
            status: NotificationApiStatus::Available,
            created_at,
            expires_at: request.expires_at.unwrap_or_else(|| {
                (now + Duration::days(30)).to_rfc3339_opts(SecondsFormat::Secs, true)
            }),
            delivery_resolution_status: DeliveryResolutionStatus::Pending,
        }),
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/{tenantId}/subjects/{subjectId}/notifications/{notificationId}",
    params(
        ("tenantId" = String, Path, description = "Tenant that owns the notification"),
        ("subjectId" = String, Path, description = "Subject that the notification targets"),
        ("notificationId" = String, Path, description = "Notification identifier")
    ),
    responses(
        (status = 200, description = "Notification metadata and payload.", body = NotificationResponse),
        (status = 404, description = "Notification not found.", body = ProblemDetails, content_type = "application/problem+json")
    ),
    tag = "notifications",
    description = "Temporary stub: returns representative notification details."
)]
pub async fn get_notification(
    Path((tenant_id, subject_id, notification_id)): Path<(String, String, String)>,
) -> Json<NotificationResponse> {
    let now = Utc::now();
    Json(NotificationResponse {
        notification_id,
        tenant_id,
        subject_id,
        origin: "billing-portal".to_owned(),
        source: "invoice-service".to_owned(),
        r#type: "invoice.approved".to_owned(),
        subject: "Invoice approved".to_owned(),
        schema_version: 1,
        correlation_id: "CORRELATION-10001".to_owned(),
        event_timestamp: now.to_rfc3339_opts(SecondsFormat::Secs, true),
        payload: json!({"invoiceId": "INV-10001"}),
        status: NotificationApiStatus::Available,
        created_at: now.to_rfc3339_opts(SecondsFormat::Secs, true),
        expires_at: (now + Duration::days(30)).to_rfc3339_opts(SecondsFormat::Secs, true),
    })
}

#[utoipa::path(
    get,
    path = "/api/v1/{tenantId}/subjects/{subjectId}/notifications",
    params(
        ("tenantId" = String, Path, description = "Tenant that owns the notifications"),
        ("subjectId" = String, Path, description = "Subject that the notifications target"),
        ListNotificationsQuery
    ),
    responses(
        (status = 200, description = "A page of notifications.", body = ListNotificationsResponse)
    ),
    tag = "notifications",
    description = "Temporary stub: returns an empty page and does not query notification storage."
)]
pub async fn list_notifications(
    Path((_tenant_id, _subject_id)): Path<(String, String)>,
    Query(_filters): Query<ListNotificationsQuery>,
) -> Json<ListNotificationsResponse> {
    Json(ListNotificationsResponse {
        items: Vec::new(),
        next_page_token: None,
    })
}
