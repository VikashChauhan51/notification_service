use notification_infrastructure::{
    DatabasePageRequest, DatabasePaginationError, MAX_DATABASE_PAGE_SIZE,
};

#[test]
fn creates_one_based_page_request_with_bounded_page_size() {
    let request = DatabasePageRequest::new(2, MAX_DATABASE_PAGE_SIZE).unwrap();

    assert_eq!(request.page(), 2);
    assert_eq!(request.page_size(), MAX_DATABASE_PAGE_SIZE);
}

#[test]
fn rejects_invalid_page_and_page_size() {
    assert_eq!(
        DatabasePageRequest::new(0, 20),
        Err(DatabasePaginationError::InvalidPage)
    );
    assert_eq!(
        DatabasePageRequest::new(1, 0),
        Err(DatabasePaginationError::InvalidPageSize)
    );
    assert_eq!(
        DatabasePageRequest::new(1, MAX_DATABASE_PAGE_SIZE + 1),
        Err(DatabasePaginationError::InvalidPageSize)
    );
}

#[test]
fn rejects_page_offsets_outside_postgres_range() {
    assert_eq!(
        DatabasePageRequest::new(u64::MAX, 2),
        Err(DatabasePaginationError::OffsetTooLarge)
    );
}
