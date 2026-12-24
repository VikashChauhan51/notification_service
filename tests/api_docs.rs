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
fn documents_create_subscription_request_response_and_business_traceparent() {
    let document = ApiDoc::openapi();
    let operation = document
        .paths
        .paths
        .get("/api/v1/{tenantId}/subjects/{subjectId}/subscriptions")
        .and_then(|path| path.post.as_ref())
        .expect("create subscription operation should be documented");

    assert!(operation.request_body.is_some());
    assert!(operation.responses.responses.contains_key("202"));
    assert!(has_traceparent_parameter(operation));
    let schemas = &document
        .components
        .as_ref()
        .expect("subscription schemas should be documented")
        .schemas;
    for schema in [
        "CreateSubscriptionRequest",
        "CreateSubscriptionResponse",
        "SubscriptionCreationStatus",
        "SubscriptionVerification",
    ] {
        assert!(schemas.contains_key(schema), "{schema} schema should exist");
    }
}

#[test]
fn documents_all_public_notification_operations_and_schemas() {
    let document = ApiDoc::openapi();
    let operations = [
        (
            "/api/v1/{tenantId}/subjects/{subjectId}/notifications",
            "post",
        ),
        (
            "/api/v1/{tenantId}/subjects/{subjectId}/notifications",
            "get",
        ),
        (
            "/api/v1/{tenantId}/subjects/{subjectId}/notifications/{notificationId}",
            "get",
        ),
        (
            "/api/v1/{tenantId}/subjects/{subjectId}/subscriptions",
            "post",
        ),
        (
            "/api/v1/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}",
            "get",
        ),
        (
            "/api/v1/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}",
            "patch",
        ),
        (
            "/api/v1/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}",
            "delete",
        ),
        (
            "/api/v1/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}/pause",
            "post",
        ),
        (
            "/api/v1/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}/resume",
            "post",
        ),
        (
            "/api/v1/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}/deliveries/{deliveryId}",
            "get",
        ),
    ];

    for (path, method) in operations {
        let item = document
            .paths
            .paths
            .get(path)
            .unwrap_or_else(|| panic!("{path} should be documented"));
        let operation = match method {
            "get" => item.get.as_ref(),
            "post" => item.post.as_ref(),
            "patch" => item.patch.as_ref(),
            "delete" => item.delete.as_ref(),
            _ => unreachable!(),
        }
        .unwrap_or_else(|| panic!("{method} {path} should be documented"));
        assert!(has_traceparent_parameter(operation), "{method} {path}");
    }

    let schemas = &document
        .components
        .as_ref()
        .expect("notification schemas should be documented")
        .schemas;
    for schema in [
        "CreateNotificationRequest",
        "CreateNotificationResponse",
        "NotificationResponse",
        "NotificationSummary",
        "ListNotificationsResponse",
        "UpdateSubscriptionRequest",
        "SubscriptionResponse",
        "DeliveryResponse",
    ] {
        assert!(schemas.contains_key(schema), "{schema} schema should exist");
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
