use thiserror::Error;

pub const MAX_DATABASE_PAGE_SIZE: u64 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DatabasePageRequest {
    page: u64,
    page_size: u64,
    offset: i64,
}

impl DatabasePageRequest {
    pub fn new(page: u64, page_size: u64) -> Result<Self, DatabasePaginationError> {
        if page == 0 {
            return Err(DatabasePaginationError::InvalidPage);
        }
        if page_size == 0 || page_size > MAX_DATABASE_PAGE_SIZE {
            return Err(DatabasePaginationError::InvalidPageSize);
        }

        let offset = (page - 1)
            .checked_mul(page_size)
            .filter(|offset| *offset <= i64::MAX as u64)
            .ok_or(DatabasePaginationError::OffsetTooLarge)?;

        Ok(Self {
            page,
            page_size,
            offset: offset as i64,
        })
    }

    pub fn page(self) -> u64 {
        self.page
    }

    pub fn page_size(self) -> u64 {
        self.page_size
    }

    pub(crate) fn offset(self) -> i64 {
        self.offset
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DatabasePaginationError {
    #[error("page must be greater than zero")]
    InvalidPage,
    #[error("page size must be between 1 and {MAX_DATABASE_PAGE_SIZE}")]
    InvalidPageSize,
    #[error("requested page offset is too large")]
    OffsetTooLarge,
}

#[derive(Debug, Clone)]
pub struct DatabasePage<T> {
    pub items: Vec<T>,
    pub page: u64,
    pub page_size: u64,
    pub total_count: u64,
}
