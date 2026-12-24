use utoipa::{
    Modify, OpenApi,
    openapi::{
        RefOr, Required,
        path::{Operation, Parameter, ParameterBuilder, ParameterIn},
        response::ResponseBuilder,
        schema::{ObjectBuilder, Ref, SchemaType, Type},
    },
};

use crate::{
    common::errors::{ProblemDetails, ProblemError},
    health::{
        handlers::{health_check, liveness, readiness},
        response::{HealthResponse, HealthStatus},
    },
    modules::notifications::{
        handlers::{deliveries, notifications, subscriptions},
        models::{
            CreateNotificationRequest, CreateNotificationResponse, CreateSubscriptionRequest,
            CreateSubscriptionResponse, DeliveryApiStatus, DeliveryResolutionStatus,
            DeliveryResponse, ListNotificationsResponse, NotificationApiStatus,
            NotificationResponse, NotificationSummary, SubscriptionApiStatus,
            SubscriptionCreationStatus, SubscriptionResponse, SubscriptionVerification,
            UpdateSubscriptionRequest,
        },
    },
};

#[derive(OpenApi)]
#[openapi(
    paths(
        health_check::handler,
        liveness::handler,
        readiness::handler,
        notifications::create_notification,
        notifications::get_notification,
        notifications::list_notifications,
        subscriptions::create_subscription,
        subscriptions::get_subscription,
        subscriptions::update_subscription,
        subscriptions::pause_subscription,
        subscriptions::resume_subscription,
        subscriptions::delete_subscription,
        deliveries::get_delivery
    ),
    components(schemas(
        HealthResponse,
        HealthStatus,
        CreateNotificationRequest,
        CreateNotificationResponse,
        NotificationResponse,
        NotificationSummary,
        ListNotificationsResponse,
        NotificationApiStatus,
        DeliveryResolutionStatus,
        CreateSubscriptionRequest,
        CreateSubscriptionResponse,
        UpdateSubscriptionRequest,
        SubscriptionResponse,
        SubscriptionApiStatus,
        SubscriptionCreationStatus,
        SubscriptionVerification,
        DeliveryResponse,
        DeliveryApiStatus,
        ProblemDetails,
        ProblemError
    )),
    tags(
        (name = "health", description = "Health probe endpoints"),
        (name = "notifications", description = "Notification endpoints"),
        (name = "subscriptions", description = "Notification subscription endpoints"),
        (name = "deliveries", description = "Subscription delivery endpoints")
    ),
    modifiers(&BusinessTraceparentModifier)
)]
pub struct ApiDoc;

pub struct BusinessTraceparentModifier;

impl Modify for BusinessTraceparentModifier {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let parameter = RefOr::T(
            ParameterBuilder::new()
                .name("traceparent")
                .parameter_in(ParameterIn::Header)
                .required(Required::True)
                .description(Some(
                    "Required W3C Trace Context header for business API requests.",
                ))
                .schema(Some(
                    ObjectBuilder::new()
                        .schema_type(SchemaType::Type(Type::String))
                        .build(),
                ))
                .build(),
        );

        for (path, path_item) in &mut openapi.paths.paths {
            if path != "/api/v1" && !path.starts_with("/api/v1/") {
                continue;
            }

            add_parameter(&mut path_item.get, &parameter);
            add_parameter(&mut path_item.put, &parameter);
            add_parameter(&mut path_item.post, &parameter);
            add_parameter(&mut path_item.delete, &parameter);
            add_parameter(&mut path_item.options, &parameter);
            add_parameter(&mut path_item.head, &parameter);
            add_parameter(&mut path_item.patch, &parameter);
            add_parameter(&mut path_item.trace, &parameter);
            add_parameter(&mut path_item.query, &parameter);
            add_bad_request_response(&mut path_item.get);
            add_bad_request_response(&mut path_item.put);
            add_bad_request_response(&mut path_item.post);
            add_bad_request_response(&mut path_item.delete);
            add_bad_request_response(&mut path_item.options);
            add_bad_request_response(&mut path_item.head);
            add_bad_request_response(&mut path_item.patch);
            add_bad_request_response(&mut path_item.trace);
            add_bad_request_response(&mut path_item.query);
            for operation in path_item.additional_operations.values_mut() {
                add_operation_parameter(operation, &parameter);
                add_operation_bad_request_response(operation);
            }
        }
    }
}

fn add_parameter(operation: &mut Option<Operation>, parameter: &RefOr<Parameter>) {
    if let Some(operation) = operation {
        add_operation_parameter(operation, parameter);
    }
}

fn add_operation_parameter(operation: &mut Operation, parameter: &RefOr<Parameter>) {
    let parameters = operation.parameters.get_or_insert_with(Vec::new);
    let exists = parameters.iter().any(|existing| {
        matches!(
            existing,
            RefOr::T(existing)
                if existing.name == "traceparent"
                    && existing.parameter_in == ParameterIn::Header
        )
    });

    if !exists {
        parameters.push(parameter.clone());
    }
}

fn add_bad_request_response(operation: &mut Option<Operation>) {
    if let Some(operation) = operation {
        add_operation_bad_request_response(operation);
    }
}

fn add_operation_bad_request_response(operation: &mut Operation) {
    operation
        .responses
        .responses
        .entry("400".to_owned())
        .or_insert_with(|| {
            RefOr::T(
                ResponseBuilder::new()
                    .description("Missing or invalid traceparent header.")
                    .content_ref(
                        "application/problem+json",
                        Ref::from_schema_name("ProblemDetails"),
                    )
                    .build(),
            )
        });
}
