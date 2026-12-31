use notification_api::common::middleware::is_valid_traceparent;

#[test]
fn accepts_a_valid_w3c_version_zero_traceparent() {
    assert!(is_valid_traceparent(
        "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01"
    ));
}

#[test]
fn rejects_zero_identifiers_and_invalid_format() {
    assert!(!is_valid_traceparent(
        "00-00000000000000000000000000000000-00f067aa0ba902b7-01"
    ));
    assert!(!is_valid_traceparent("not-a-traceparent"));
}
