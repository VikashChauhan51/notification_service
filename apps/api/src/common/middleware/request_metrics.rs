use std::time::Instant;

use axum::{
    Router,
    body::Body,
    extract::MatchedPath,
    http::Request,
    middleware::{self, Next},
    response::Response,
};

use crate::common::metrics::record_http_request;

pub(super) fn apply(router: Router) -> Router {
    router.layer(middleware::from_fn(record_request_metrics))
}

async fn record_request_metrics(request: Request<Body>, next: Next) -> Response {
    let method = request.method().as_str().to_owned();
    let route = request
        .extensions()
        .get::<MatchedPath>()
        .map(MatchedPath::as_str)
        .unwrap_or("unmatched")
        .to_owned();
    let start = Instant::now();
    let response = next.run(request).await;

    record_http_request(&method, &route, response.status().as_u16(), start.elapsed());
    response
}
