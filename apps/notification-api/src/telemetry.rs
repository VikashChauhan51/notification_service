use std::env::{self, VarError};

use opentelemetry::{global, trace::TracerProvider};
use opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge;
use opentelemetry_otlp::{Protocol, WithExportConfig};
use opentelemetry_sdk::{
    Resource, logs::SdkLoggerProvider, metrics::SdkMeterProvider,
    propagation::TraceContextPropagator, trace::SdkTracerProvider,
};
use thiserror::Error;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Debug, Error)]
pub enum TelemetryError {
    #[error("RUST_LOG is not valid Unicode")]
    InvalidFilterEncoding,
    #[error("RUST_LOG contains an invalid tracing filter")]
    InvalidFilter,
    #[error("OTEL_EXPORTER_OTLP_ENDPOINT is not valid Unicode")]
    InvalidEndpointEncoding,
    #[error("failed to configure an OpenTelemetry exporter")]
    ExporterConfiguration,
    #[error("failed to install the tracing subscriber")]
    SubscriberInitialization,
}

pub struct TelemetryGuard {
    tracer_provider: SdkTracerProvider,
    meter_provider: SdkMeterProvider,
    logger_provider: SdkLoggerProvider,
}

impl TelemetryGuard {
    pub fn shutdown(self) {
        if self.tracer_provider.shutdown().is_err() {
            tracing::warn!(signal = "traces", "telemetry shutdown reported an error");
        }
        if self.meter_provider.shutdown().is_err() {
            tracing::warn!(signal = "metrics", "telemetry shutdown reported an error");
        }
        if self.logger_provider.shutdown().is_err() {
            tracing::warn!(signal = "logs", "telemetry shutdown reported an error");
        }
    }
}

pub fn initialize() -> Result<TelemetryGuard, TelemetryError> {
    let filter = match env::var("RUST_LOG") {
        Ok(filter) => EnvFilter::try_new(filter).map_err(|_| TelemetryError::InvalidFilter)?,
        Err(VarError::NotPresent) => EnvFilter::new("info"),
        Err(VarError::NotUnicode(_)) => return Err(TelemetryError::InvalidFilterEncoding),
    };
    let endpoint = match env::var("OTEL_EXPORTER_OTLP_ENDPOINT") {
        Ok(endpoint) => Some(endpoint),
        Err(VarError::NotPresent) => None,
        Err(VarError::NotUnicode(_)) => return Err(TelemetryError::InvalidEndpointEncoding),
    };
    let resource = Resource::builder()
        .with_service_name("notification-api")
        .build();

    let tracer_provider = if let Some(endpoint) = endpoint.as_ref() {
        let exporter = opentelemetry_otlp::SpanExporter::builder()
            .with_http()
            .with_protocol(Protocol::HttpBinary)
            .with_endpoint(endpoint)
            .build()
            .map_err(|_| TelemetryError::ExporterConfiguration)?;
        SdkTracerProvider::builder()
            .with_resource(resource.clone())
            .with_batch_exporter(exporter)
            .build()
    } else {
        SdkTracerProvider::builder()
            .with_resource(resource.clone())
            .build()
    };

    let meter_provider = if let Some(endpoint) = endpoint.as_ref() {
        let exporter = opentelemetry_otlp::MetricExporter::builder()
            .with_http()
            .with_protocol(Protocol::HttpBinary)
            .with_endpoint(endpoint)
            .build()
            .map_err(|_| TelemetryError::ExporterConfiguration)?;
        SdkMeterProvider::builder()
            .with_resource(resource.clone())
            .with_periodic_exporter(exporter)
            .build()
    } else {
        SdkMeterProvider::builder()
            .with_resource(resource.clone())
            .build()
    };

    let logger_provider = if let Some(endpoint) = endpoint.as_ref() {
        let exporter = opentelemetry_otlp::LogExporter::builder()
            .with_http()
            .with_protocol(Protocol::HttpBinary)
            .with_endpoint(endpoint)
            .build()
            .map_err(|_| TelemetryError::ExporterConfiguration)?;
        SdkLoggerProvider::builder()
            .with_resource(resource)
            .with_batch_exporter(exporter)
            .build()
    } else {
        SdkLoggerProvider::builder().with_resource(resource).build()
    };

    global::set_tracer_provider(tracer_provider.clone());
    global::set_meter_provider(meter_provider.clone());
    global::set_text_map_propagator(TraceContextPropagator::new());

    let tracer = tracer_provider.tracer("notification-api");
    let telemetry_log_layer = OpenTelemetryTracingBridge::new(&logger_provider);
    let telemetry_trace_layer = tracing_opentelemetry::layer().with_tracer(tracer);

    tracing_subscriber::registry()
        .with(filter)
        .with(
            tracing_subscriber::fmt::layer()
                .json()
                .with_current_span(true)
                .with_span_list(true),
        )
        .with(telemetry_log_layer)
        .with(telemetry_trace_layer)
        .try_init()
        .map_err(|_| TelemetryError::SubscriberInitialization)?;

    Ok(TelemetryGuard {
        tracer_provider,
        meter_provider,
        logger_provider,
    })
}
