use notification_contracts::pagination::PaginationRequest;
use serde::Deserialize;
use uuid::Uuid;

use crate::common::errors::CommonHttpError;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListQuery {
    page: Option<u64>,
    page_size: Option<u64>,
    search: Option<String>,
}

pub struct ValidatedListRequest {
    pub tenant_id: Uuid,
    pub page: PaginationRequest,
    pub search: Option<String>,
}

impl ValidatedListRequest {
    pub fn validate(tenant_id: String, query: ListQuery) -> Result<Self, CommonHttpError> {
        let tenant_id = super::super::parse_uuid(&tenant_id, "tenantId")?;
        let page = PaginationRequest::new(query.page.unwrap_or(1), query.page_size.unwrap_or(20))
            .map_err(CommonHttpError::pagination)?;
        let search = query.search.filter(|value| !value.is_empty());

        Ok(Self {
            tenant_id,
            page,
            search,
        })
    }
}
