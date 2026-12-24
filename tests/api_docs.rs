use notification_service::openapi::{ApiDoc, BusinessTraceparentModifier};
use utoipa::{
    Modify, OpenApi,
    openapi::{
        RefOr, Required,
        path::{Operation, ParameterIn},
    },
};

#[test]
fn documents_health_routes_without_business_traceparent_requirement() {
    let document = ApiDoc::openapi();

    for path in ["/health", "/health/live", "/health/ready"] {
        let operation = document
            .paths
            .paths
            .get(path)
            .and_then(|path| path.get.as_ref())
            .expect("health operation should be documented");
        assert!(!has_traceparent_parameter(operation));
    }
}

#[test]
fn adds_required_traceparent_to_documented_business_operations_only() {
    let mut document = ApiDoc::openapi();
    let business_path = document
        .paths
        .paths
        .get("/health")
        .expect("health path should exist")
        .clone();
    document
        .paths
        .paths
        .insert("/api/v1/test".to_owned(), business_path);

    BusinessTraceparentModifier.modify(&mut document);

    let business_operation = document
        .paths
        .paths
        .get("/api/v1/test")
        .and_then(|path| path.get.as_ref())
        .expect("business operation should exist");
    let parameter = business_operation
        .parameters
        .as_ref()
        .and_then(|parameters| {
            parameters.iter().find_map(|parameter| match parameter {
                RefOr::T(parameter)
                    if parameter.name == "traceparent"
                        && parameter.parameter_in == ParameterIn::Header =>
                {
                    Some(parameter)
                }
                _ => None,
            })
        })
        .expect("business operation should require traceparent");
    assert!(matches!(parameter.required, Required::True));
    assert!(business_operation.responses.responses.contains_key("400"));
    let response = business_operation
        .responses
        .responses
        .get("400")
        .and_then(|response| match response {
            RefOr::T(response) => Some(response),
            RefOr::Ref(_) => None,
        })
        .expect("traceparent error response should be described");
    assert!(response.content.contains_key("application/problem+json"));

    let health_operation = document
        .paths
        .paths
        .get("/health")
        .and_then(|path| path.get.as_ref())
        .expect("health operation should remain documented");
    assert!(!has_traceparent_parameter(health_operation));
}

fn has_traceparent_parameter(operation: &Operation) -> bool {
    operation
        .parameters
        .as_ref()
        .map(|parameters| {
            parameters.iter().any(|parameter| {
                matches!(
                    parameter,
                    RefOr::T(parameter)
                        if parameter.name == "traceparent"
                            && parameter.parameter_in == ParameterIn::Header
                )
            })
        })
        .unwrap_or(false)
}
