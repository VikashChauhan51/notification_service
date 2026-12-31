use axum::{
    Json,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
};
use notification_contracts::{pagination::PaginatedResponse, subscription::SubscriptionDetails};

use crate::{common::errors::CommonHttpError, state::AppState};

use super::request::{ListQuery, ValidatedListRequest};

#[utoipa::path(
    get,
    path = "/api/v1/tenants/{tenant_id}/subscriptions",
    params(
        ("tenant_id" = String, Path, description = "Tenant identifier"),
        ("page" = Option<u64>, Query, description = "One-based page number"),
        ("pageSize" = Option<u64>, Query, description = "Page size, at most 100"),
        ("search" = Option<String>, Query, description = "Case-insensitive search on origin or type"),
        ("traceparent" = String, Header, description = "W3C trace context")
    ),
    responses(
        (status = 200, description = "Subscriptions returned", body = PaginatedResponse<SubscriptionDetails>),
        (status = 400, description = "Invalid tenant or pagination parameters", body = crate::common::errors::ProblemDetails, content_type = "application/problem+json"),
        (status = 500, description = "Persistence failure", body = crate::common::errors::ProblemDetails, content_type = "application/problem+json")
    ),
    tag = "Subscriptions"
)]
pub async fn list_subscriptions(
    State(state): State<std::sync::Arc<AppState>>,
    tenant_path: Result<Path<String>, PathRejection>,
    query: Result<Query<ListQuery>, QueryRejection>,
) -> Result<Json<PaginatedResponse<SubscriptionDetails>>, CommonHttpError> {
    let Path(tenant_path) = tenant_path.map_err(|_| CommonHttpError::invalid_path_parameters())?;
    let Query(query) = query.map_err(|_| CommonHttpError::invalid_query_parameters())?;
    let request = ValidatedListRequest::validate(tenant_path, query)?;

    let response = match request.search.as_deref() {
        Some(search) => {
            state
                .repository
                .search_by_tenant(request.tenant_id, search, request.page)
                .await
        }
        None => {
            state
                .repository
                .list_by_tenant(request.tenant_id, request.page)
                .await
        }
    }
    .map_err(CommonHttpError::database)?;

    Ok(Json(response))
}
