use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Represents pagination metadata returned with a collection response.
///
/// Provides information about the current page, total available records,
/// and whether additional pages are available.
///
/// # Example
///
/// ```json
/// {
///   "page": 1,
///   "pageSize": 20,
///   "totalCount": 125,
///   "totalPages": 7,
///   "hasPreviousPage": false,
///   "hasNextPage": true
/// }
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Pagination {
    /// Current page number (1-based).
    pub page: u64,

    /// Maximum number of records requested per page.
    pub page_size: u64,

    /// Total number of matching records.
    pub total_count: u64,

    /// Total number of available pages.
    pub total_pages: u64,

    /// Indicates whether a previous page is available.
    pub has_previous_page: bool,

    /// Indicates whether a next page is available.
    pub has_next_page: bool,
}


/// Represents a paginated API response containing a collection of items.
///
/// # Example
///
/// ```json
/// {
///   "items": [],
///   "pagination": {
///     "page": 1,
///     "pageSize": 20,
///     "totalCount": 125,
///     "totalPages": 7,
///     "hasPreviousPage": false,
///     "hasNextPage": true
///   }
/// }
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PaginatedResponse<T> {
    /// Collection of items returned for the current page.
    pub items: Vec<T>,

    /// Pagination metadata.
    pub pagination: Pagination,
}
