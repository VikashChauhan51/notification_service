use std::sync::Arc;

use axum::{Router, middleware::from_fn_with_state};
use thiserror::Error;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    common::errors::CommonHttpError,
    common::middleware::record_request_metrics,
    crypto::{TokenCipher, TokenCipherError},
    features::{health, subscriptions},
    openapi::ApiDoc,
    state::AppState,
};

#[derive(Debug, Error)]
pub enum AppInitializationError {
    #[error("database initialization failed")]
    Database(#[from] notification_infrastructure::DatabaseInitializationError),
    #[error("callback token encryption configuration is invalid")]
    TokenEncryption(#[from] TokenCipherError),
}

pub async fn build_app_from_env() -> Result<Router, AppInitializationError> {
    let token_cipher = TokenCipher::from_env()?;
    let repositories = notification_infrastructure::build_repositories_from_env().await?;

    Ok(build_app(Arc::new(AppState::new(
        repositories.subscription,
        repositories.health,
        token_cipher,
    ))))
}

pub fn build_app(state: Arc<AppState>) -> Router {
    Router::new()
        .merge(health::routes::routes())
        .nest("/api/v1", subscriptions::routes::routes())
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .fallback(route_not_found)
        .method_not_allowed_fallback(method_not_allowed)
        .layer(from_fn_with_state(state.clone(), record_request_metrics))
        .with_state(state)
}

async fn route_not_found() -> CommonHttpError {
    CommonHttpError::route_not_found()
}

async fn method_not_allowed() -> CommonHttpError {
    CommonHttpError::method_not_allowed()
}
