use serde::{Deserialize, Serialize};
use std::{error::Error, fmt};
use utoipa::ToSchema;

pub const MAX_PAGE_SIZE: u64 = 100;

/// Validated request parameters for a one-based paginated query.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaginationRequest {
    page: u64,
    page_size: u64,
    offset: u64,
}

impl PaginationRequest {
    /// Creates a page request after validating its number, size, and offset.
    pub fn new(page: u64, page_size: u64) -> Result<Self, PaginationRequestError> {
        if page == 0 {
            return Err(PaginationRequestError::InvalidPage);
        }
        if page_size == 0 || page_size > MAX_PAGE_SIZE {
            return Err(PaginationRequestError::InvalidPageSize);
        }

        let offset = (page - 1)
            .checked_mul(page_size)
            .ok_or(PaginationRequestError::OffsetTooLarge)?;

        Ok(Self {
            page,
            page_size,
            offset,
        })
    }

    /// Returns the one-based page number.
    pub fn page(self) -> u64 {
        self.page
    }

    /// Returns the maximum number of records requested per page.
    pub fn page_size(self) -> u64 {
        self.page_size
    }

    /// Returns the zero-based offset for the requested page.
    pub fn offset(self) -> u64 {
        self.offset
    }
}

/// Validation errors for [`PaginationRequest`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaginationRequestError {
    InvalidPage,
    InvalidPageSize,
    OffsetTooLarge,
}

impl fmt::Display for PaginationRequestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPage => f.write_str("page must be greater than zero"),
            Self::InvalidPageSize => {
                write!(f, "page size must be between 1 and {MAX_PAGE_SIZE}")
            }
            Self::OffsetTooLarge => f.write_str("requested page offset is too large"),
        }
    }
}

impl Error for PaginationRequestError {}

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

impl Pagination {
    /// Builds pagination metadata for a request and its total matching count.
    pub fn from_request(request: PaginationRequest, total_count: u64) -> Self {
        let page_size = request.page_size();
        let total_pages = total_count / page_size + u64::from(total_count % page_size != 0);

        Self {
            page: request.page(),
            page_size,
            total_count,
            total_pages,
            has_previous_page: request.page() > 1,
            has_next_page: request.page() < total_pages,
        }
    }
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
