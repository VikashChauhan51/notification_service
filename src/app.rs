use axum::Router;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::{common::middleware::with_global_middleware, health, modules, openapi::ApiDoc};

pub fn create_app() -> Router {
    let app = Router::new()
        .merge(health::routes::routes())
        .nest("/api/v1", modules::notifications::routes::routes())
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()));

    with_global_middleware(app)
}
