use std::{sync::OnceLock, time::Duration};

use opentelemetry::{KeyValue, global, metrics::Histogram};

struct HttpServerMetrics {
    request_duration: Histogram<f64>,
}

static HTTP_SERVER_METRICS: OnceLock<HttpServerMetrics> = OnceLock::new();

pub fn record_http_request(method: &str, route: &str, status_code: u16, duration: Duration) {
    let metrics = HTTP_SERVER_METRICS.get_or_init(|| {
        let meter = global::meter(env!("CARGO_PKG_NAME"));
        HttpServerMetrics {
            request_duration: meter
                .f64_histogram("http.server.request.duration")
                .with_unit("s")
                .with_description("Duration of HTTP server requests.")
                .build(),
        }
    });
    let attributes = [
        KeyValue::new("http.request.method", method.to_owned()),
        KeyValue::new("http.route", route.to_owned()),
        KeyValue::new("http.response.status_code", i64::from(status_code)),
    ];

    metrics
        .request_duration
        .record(duration.as_secs_f64(), &attributes);
}
