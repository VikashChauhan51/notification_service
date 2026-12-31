use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};

use async_trait::async_trait;
use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header::CONTENT_TYPE},
};
use notification_api::{bootstrap::build_app, crypto::TokenCipher, state::AppState};
use notification_contracts::{
    pagination::{PaginatedResponse, Pagination, PaginationRequest},
    subscription::{CreateSubscriptionRequest, CreateSubscriptionResponse, SubscriptionDetails},
};
use notification_domain::entities::subscription::Subscription;
use notification_infrastructure::{DatabaseError, HealthRepository, SubscriptionRepository};
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

const VALID_TRACEPARENT: &str = "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01";

#[derive(Default)]
struct FakeRepository {
    created: Mutex<Option<Subscription>>,
    list_calls: AtomicUsize,
    searches: Mutex<Vec<String>>,
}

#[async_trait]
impl SubscriptionRepository for FakeRepository {
    async fn create(
        &self,
        subscription: &Subscription,
    ) -> Result<CreateSubscriptionResponse, DatabaseError> {
        *self.created.lock().unwrap() = Some(subscription.clone());
        Ok(CreateSubscriptionResponse {
            id: subscription.id,
            tenant_id: subscription.tenant_id,
            origin: subscription.origin.clone(),
            r#type: subscription.r#type.clone(),
            callback_url: subscription.callback_url.clone(),
            has_opaque_token: subscription.opaque_token.is_some(),
            created_at: subscription.created_at,
            updated_at: subscription.updated_at,
            status: subscription.status.clone(),
        })
    }

    async fn find_by_id(
        &self,
        subscription_id: Uuid,
    ) -> Result<Option<Subscription>, DatabaseError> {
        Ok(self
            .created
            .lock()
            .unwrap()
            .as_ref()
            .filter(|subscription| subscription.id == subscription_id)
            .cloned())
    }

    async fn list_by_tenant(
        &self,
        _tenant_id: Uuid,
        page: PaginationRequest,
    ) -> Result<PaginatedResponse<SubscriptionDetails>, DatabaseError> {
        self.list_calls.fetch_add(1, Ordering::Relaxed);
        Ok(empty_page(page))
    }

    async fn search_by_tenant(
        &self,
        _tenant_id: Uuid,
        search_value: &str,
        page: PaginationRequest,
    ) -> Result<PaginatedResponse<SubscriptionDetails>, DatabaseError> {
        self.searches.lock().unwrap().push(search_value.to_owned());
        Ok(empty_page(page))
    }

    async fn update_status(
        &self,
        subscription_id: Uuid,
        status: &str,
    ) -> Result<Option<SubscriptionDetails>, DatabaseError> {
        let mut created = self.created.lock().unwrap();
        let Some(subscription) = created
            .as_mut()
            .filter(|subscription| subscription.id == subscription_id)
        else {
            return Ok(None);
        };
        subscription.status = status.to_owned();
        Ok(Some(SubscriptionDetails {
            id: subscription.id,
            origin: subscription.origin.clone(),
            r#type: subscription.r#type.clone(),
            status: subscription.status.clone(),
        }))
    }

    async fn delete(&self, subscription_id: Uuid) -> Result<bool, DatabaseError> {
        let mut created = self.created.lock().unwrap();
        if created
            .as_ref()
            .is_some_and(|subscription| subscription.id == subscription_id)
        {
            *created = None;
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

struct FakeHealthRepository {
    available: bool,
}

#[async_trait]
impl HealthRepository for FakeHealthRepository {
    async fn health_check(&self) -> Result<(), DatabaseError> {
        if self.available {
            Ok(())
        } else {
            Err(DatabaseError::new(std::io::Error::other(
                "database unavailable",
            )))
        }
    }
}

fn empty_page(page: PaginationRequest) -> PaginatedResponse<SubscriptionDetails> {
    PaginatedResponse {
        items: Vec::new(),
        pagination: Pagination::from_request(page, 0),
    }
}

fn test_app(repository: Arc<FakeRepository>, cipher: TokenCipher) -> axum::Router {
    build_app(Arc::new(AppState::new(
        repository,
        Arc::new(FakeHealthRepository { available: true }),
        cipher,
    )))
}

fn business_request(method: &str, uri: &str, body: Body) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header("traceparent", VALID_TRACEPARENT)
        .header(CONTENT_TYPE, "application/json")
        .body(body)
        .unwrap()
}

async fn response_json(response: axum::response::Response) -> Value {
    let bytes = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn create_validates_and_encrypts_the_token_without_returning_it() {
    let repository = Arc::new(FakeRepository::default());
    let cipher = TokenCipher::new([19; 32]);
    let app = test_app(repository.clone(), cipher.clone());
    let tenant_id = Uuid::new_v4();
    let request_body = CreateSubscriptionRequest {
        origin: "orders".to_owned(),
        r#type: "order.created".to_owned(),
        callback_url: "https://callback.example/events".to_owned(),
        opaque_token: Some("private-callback-token".to_owned()),
    };
    let body = Body::from(serde_json::to_vec(&request_body).unwrap());
    let response = app
        .clone()
        .oneshot(business_request(
            "POST",
            &format!("/api/v1/tenants/{tenant_id}/subscriptions"),
            body,
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::CREATED);
    assert!(response.headers().contains_key("location"));
    let body = response_json(response).await;
    assert_eq!(body["hasOpaqueToken"], true);
    assert!(body.get("opaqueToken").is_none());

    let stored = repository.created.lock().unwrap().clone().unwrap();
    let encrypted = stored.opaque_token.as_deref().unwrap();
    assert_ne!(encrypted, "private-callback-token");
    assert_eq!(
        cipher
            .decrypt(encrypted, stored.tenant_id, stored.id, stored.created_at)
            .unwrap(),
        "private-callback-token"
    );

    let get_response = app
        .clone()
        .oneshot(business_request(
            "GET",
            &format!("/api/v1/tenants/{tenant_id}/subscriptions/{}", stored.id),
            Body::empty(),
        ))
        .await
        .unwrap();
    assert_eq!(get_response.status(), StatusCode::OK);
    let get_body = response_json(get_response).await;
    assert_eq!(get_body["hasOpaqueToken"], true);
    assert!(get_body.get("opaqueToken").is_none());

    let status_response = app
        .clone()
        .oneshot(business_request(
            "PATCH",
            &format!(
                "/api/v1/tenants/{tenant_id}/subscriptions/{}/status",
                stored.id
            ),
            Body::from(r#"{"status":"inactive"}"#),
        ))
        .await
        .unwrap();
    assert_eq!(status_response.status(), StatusCode::OK);
    assert_eq!(response_json(status_response).await["status"], "inactive");

    let delete_response = app
        .oneshot(business_request(
            "DELETE",
            &format!("/api/v1/tenants/{tenant_id}/subscriptions/{}", stored.id),
            Body::empty(),
        ))
        .await
        .unwrap();
    assert_eq!(delete_response.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn invalid_domain_entity_returns_problem_details_without_persisting() {
    let repository = Arc::new(FakeRepository::default());
    let app = test_app(repository.clone(), TokenCipher::new([23; 32]));
    let tenant_id = Uuid::new_v4();
    let body = Body::from(
        serde_json::to_vec(&json!({
            "origin": " ",
            "type": "order.created",
            "callbackUrl": "https://callback.example/events",
            "opaqueToken": null
        }))
        .unwrap(),
    );
    let response = app
        .oneshot(business_request(
            "POST",
            &format!("/api/v1/tenants/{tenant_id}/subscriptions"),
            body,
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        response.headers().get(CONTENT_TYPE).unwrap(),
        "application/problem+json"
    );
    let problem = response_json(response).await;
    assert_eq!(problem["code"], "validation_failed");
    assert_eq!(problem["errors"][0]["field"], "origin");
    assert!(repository.created.lock().unwrap().is_none());
}

#[tokio::test]
async fn business_routes_require_valid_traceparent() {
    let app = test_app(
        Arc::new(FakeRepository::default()),
        TokenCipher::new([31; 32]),
    );
    let tenant_id = Uuid::new_v4();
    let response = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/v1/tenants/{tenant_id}/subscriptions"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        response.headers().get(CONTENT_TYPE).unwrap(),
        "application/problem+json"
    );
    assert_eq!(response_json(response).await["code"], "missing_traceparent");
}

#[tokio::test]
async fn list_route_uses_contract_pagination_and_search() {
    let repository = Arc::new(FakeRepository::default());
    let app = test_app(repository.clone(), TokenCipher::new([29; 32]));
    let tenant_id = Uuid::new_v4();
    let response = app
        .oneshot(business_request(
            "GET",
            &format!(
                "/api/v1/tenants/{tenant_id}/subscriptions?page=2&pageSize=10&search=order.created"
            ),
            Body::empty(),
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let page = response_json(response).await;
    assert_eq!(page["pagination"]["page"], 2);
    assert_eq!(page["pagination"]["pageSize"], 10);
    assert_eq!(
        repository.searches.lock().unwrap().as_slice(),
        ["order.created"]
    );
    assert_eq!(repository.list_calls.load(Ordering::Relaxed), 0);
}

#[tokio::test]
async fn delete_reports_a_missing_subscription_as_problem_details() {
    let app = test_app(
        Arc::new(FakeRepository::default()),
        TokenCipher::new([37; 32]),
    );
    let tenant_id = Uuid::new_v4();
    let subscription_id = Uuid::new_v4();
    let response = app
        .oneshot(business_request(
            "DELETE",
            &format!("/api/v1/tenants/{tenant_id}/subscriptions/{subscription_id}"),
            Body::empty(),
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(
        response.headers().get(CONTENT_TYPE).unwrap(),
        "application/problem+json"
    );
    assert_eq!(
        response_json(response).await["code"],
        "subscription_not_found"
    );
}

#[tokio::test]
async fn health_and_openapi_routes_are_exempt_from_traceparent() {
    let app = test_app(
        Arc::new(FakeRepository::default()),
        TokenCipher::new([41; 32]),
    );

    let health = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/health/live")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(health.status(), StatusCode::OK);
    assert_eq!(response_json(health).await["status"], "healthy");

    let readiness = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/health/ready")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(readiness.status(), StatusCode::OK);
    assert_eq!(response_json(readiness).await["status"], "healthy");

    let openapi = app
        .oneshot(
            Request::builder()
                .uri("/api-docs/openapi.json")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(openapi.status(), StatusCode::OK);
    let document = response_json(openapi).await;
    let health_status_values = document["components"]["schemas"]["HealthStatus"]["enum"]
        .as_array()
        .unwrap();
    for status in ["healthy", "unhealthy", "degraded"] {
        assert!(health_status_values.iter().any(|value| value == status));
    }
    let list_path = &document["paths"]["/api/v1/tenants/{tenant_id}/subscriptions"]["get"];
    assert!(list_path.is_object());
    assert!(
        list_path["parameters"]
            .as_array()
            .unwrap()
            .iter()
            .any(|parameter| {
                parameter["name"] == "traceparent"
                    && parameter["in"] == "header"
                    && parameter["required"] == true
            })
    );
}

#[tokio::test]
async fn readiness_returns_degraded_health_when_database_is_unavailable() {
    let app = build_app(Arc::new(AppState::new(
        Arc::new(FakeRepository::default()),
        Arc::new(FakeHealthRepository { available: false }),
        TokenCipher::new([43; 32]),
    )));

    let response = app
        .oneshot(
            Request::builder()
                .uri("/health/ready")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(response_json(response).await["status"], "degraded");
}
