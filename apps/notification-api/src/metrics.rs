use std::time::Duration;

use opentelemetry::{
    KeyValue, global,
    metrics::{Counter, Histogram},
};

#[derive(Clone)]
pub struct ApiMetrics {
    request_count: Counter<u64>,
    request_duration: Histogram<f64>,
}

impl ApiMetrics {
    pub fn new() -> Self {
        let meter = global::meter("notification-api");
        Self {
            request_count: meter
                .u64_counter("http.server.request.count")
                .with_description("Number of completed HTTP requests")
                .build(),
            request_duration: meter
                .f64_histogram("http.server.request.duration")
                .with_unit("s")
                .with_description("HTTP request duration")
                .build(),
        }
    }

    pub fn record_request(&self, method: &str, route: &str, status_code: u16, duration: Duration) {
        let attributes = [
            KeyValue::new("http.request.method", method.to_owned()),
            KeyValue::new("http.route", route.to_owned()),
            KeyValue::new("http.response.status_code", i64::from(status_code)),
        ];

        self.request_count.add(1, &attributes);
        self.request_duration
            .record(duration.as_secs_f64(), &attributes);
    }
}
