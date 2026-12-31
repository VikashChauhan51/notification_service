use notification_contracts::pagination::{
    MAX_PAGE_SIZE, Pagination, PaginationRequest, PaginationRequestError,
};

#[test]
fn validates_one_based_page_request_and_page_size() {
    assert_eq!(
        PaginationRequest::new(0, 20),
        Err(PaginationRequestError::InvalidPage)
    );
    assert_eq!(
        PaginationRequest::new(1, 0),
        Err(PaginationRequestError::InvalidPageSize)
    );
    assert_eq!(
        PaginationRequest::new(1, MAX_PAGE_SIZE + 1),
        Err(PaginationRequestError::InvalidPageSize)
    );

    let request = PaginationRequest::new(2, MAX_PAGE_SIZE).unwrap();
    assert_eq!(request.page(), 2);
    assert_eq!(request.page_size(), MAX_PAGE_SIZE);
    assert_eq!(request.offset(), MAX_PAGE_SIZE);
}

#[test]
fn rejects_offsets_that_overflow() {
    assert_eq!(
        PaginationRequest::new(u64::MAX, 2),
        Err(PaginationRequestError::OffsetTooLarge)
    );
}

#[test]
fn calculates_pagination_metadata() {
    let request = PaginationRequest::new(2, 20).unwrap();
    let pagination = Pagination::from_request(request, 41);

    assert_eq!(pagination.page, 2);
    assert_eq!(pagination.page_size, 20);
    assert_eq!(pagination.total_count, 41);
    assert_eq!(pagination.total_pages, 3);
    assert!(pagination.has_previous_page);
    assert!(pagination.has_next_page);
}
