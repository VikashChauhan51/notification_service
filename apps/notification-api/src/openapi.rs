use notification_contracts::{
    pagination::{PaginatedResponse, Pagination},
    subscription::{
        CreateSubscriptionRequest, CreateSubscriptionResponse, SubscriptionDetails,
        UpdateSubscriptionStatusRequest,
    },
};
use utoipa::OpenApi;

use crate::{
    common::errors::{ProblemDetails, ProblemFieldError},
    features::health::{HealthResponse, HealthStatus},
};

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Notification Service API",
        version = "1.0.0",
        description = "Tenant-scoped subscription management API."
    ),
    paths(
        crate::features::subscriptions::create::handler::create_subscription,
        crate::features::subscriptions::list::handler::list_subscriptions,
        crate::features::subscriptions::get_by_id::handler::get_subscription,
        crate::features::subscriptions::update_status::handler::update_subscription_status,
        crate::features::subscriptions::delete::handler::delete_subscription,
        crate::features::health::live::handler::live,
        crate::features::health::ready::handler::ready
    ),
    components(schemas(
        CreateSubscriptionRequest,
        CreateSubscriptionResponse,
        SubscriptionDetails,
        UpdateSubscriptionStatusRequest,
        Pagination,
        PaginatedResponse<SubscriptionDetails>,
        ProblemDetails,
        ProblemFieldError,
        HealthResponse,
        HealthStatus
    )),
    tags(
        (name = "Subscriptions", description = "Subscription management"),
        (name = "Health", description = "Operational health probes")
    )
)]
pub struct ApiDoc;
