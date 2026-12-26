use std::{
    env,
    env::VarError,
    error::Error,
    io,
    sync::OnceLock,
    sync::atomic::{AtomicBool, Ordering},
};

use axum::http::HeaderMap;
use opentelemetry::{Context, KeyValue, global, trace::TracerProvider as _};
use opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge;
use opentelemetry_http::HeaderExtractor;
use opentelemetry_otlp::{LogExporter, MetricExporter, SpanExporter};
use opentelemetry_sdk::{
    Resource, logs::SdkLoggerProvider, metrics::SdkMeterProvider,
    propagation::TraceContextPropagator, trace::SdkTracerProvider,
};
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

type InitResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

static TRACING_ENABLED: AtomicBool = AtomicBool::new(false);
static SERVICE_NAME: OnceLock<String> = OnceLock::new();

pub struct Telemetry {
    logger_provider: Option<SdkLoggerProvider>,
    meter_provider: Option<SdkMeterProvider>,
    tracer_provider: Option<SdkTracerProvider>,
}

impl Telemetry {
    pub fn shutdown(self) -> InitResult<()> {
        let mut failed_signals = Vec::new();

        if let Some(provider) = self.tracer_provider {
            if provider.shutdown().is_err() {
                failed_signals.push("traces");
            }
        }
        if let Some(provider) = self.meter_provider {
            if provider.shutdown().is_err() {
                failed_signals.push("metrics");
            }
        }
        if let Some(provider) = self.logger_provider {
            if provider.shutdown().is_err() {
                failed_signals.push("logs");
            }
        }

        if failed_signals.is_empty() {
            Ok(())
        } else {
            Err(io::Error::other(format!(
                "OpenTelemetry shutdown failed for signals: {}",
                failed_signals.join(", ")
            ))
            .into())
        }
    }
}

pub fn init_telemetry() -> InitResult<Telemetry> {
    let filter = env_filter()?;
    let enabled = sdk_enabled()?;
    let service_name = configured_service_name()?;
    SERVICE_NAME
        .set(service_name.clone())
        .map_err(|_| io::Error::other("Telemetry has already been initialized"))?;
    let resource = Resource::builder()
        .with_service_name(service_name)
        .with_attribute(KeyValue::new("service.version", env!("CARGO_PKG_VERSION")))
        .build();

    let tracer_provider = if enabled && signal_endpoint_is_configured("TRACES") {
        let exporter = SpanExporter::builder().with_http().build()?;
        let provider = SdkTracerProvider::builder()
            .with_batch_exporter(exporter)
            .with_resource(resource.clone())
            .build();
        global::set_tracer_provider(provider.clone());
        Some(provider)
    } else {
        None
    };

    let logger_provider = if enabled && signal_endpoint_is_configured("LOGS") {
        let exporter = LogExporter::builder().with_http().build()?;
        Some(
            SdkLoggerProvider::builder()
                .with_batch_exporter(exporter)
                .with_resource(resource.clone())
                .build(),
        )
    } else {
        None
    };

    let meter_provider = if enabled && signal_endpoint_is_configured("METRICS") {
        let exporter = MetricExporter::builder().with_http().build()?;
        let provider = SdkMeterProvider::builder()
            .with_periodic_exporter(exporter)
            .with_resource(resource)
            .build();
        global::set_meter_provider(provider.clone());
        Some(provider)
    } else {
        None
    };

    TRACING_ENABLED.store(tracer_provider.is_some(), Ordering::Release);
    global::set_text_map_propagator(TraceContextPropagator::new());

    let tracing_layer = tracer_provider.as_ref().map(|provider| {
        tracing_opentelemetry::layer().with_tracer(provider.tracer(env!("CARGO_PKG_NAME")))
    });
    let logging_layer = logger_provider
        .as_ref()
        .map(OpenTelemetryTracingBridge::new);
    let json_layer = tracing_subscriber::fmt::layer()
        .json()
        .with_target(true)
        .with_current_span(true);

    tracing_subscriber::registry()
        .with(filter)
        .with(tracing_layer)
        .with(logging_layer)
        .with(json_layer)
        .try_init()?;

    Ok(Telemetry {
        logger_provider,
        meter_provider,
        tracer_provider,
    })
}

pub(crate) fn tracing_enabled() -> bool {
    TRACING_ENABLED.load(Ordering::Acquire)
}

pub fn service_name() -> &'static str {
    SERVICE_NAME
        .get()
        .map(String::as_str)
        .unwrap_or(env!("CARGO_PKG_NAME"))
}

pub fn extract_parent_context(headers: &HeaderMap) -> Context {
    global::get_text_map_propagator(|propagator| propagator.extract(&HeaderExtractor(headers)))
}

fn env_filter() -> InitResult<EnvFilter> {
    match env::var("RUST_LOG") {
        Ok(directives) => Ok(EnvFilter::try_new(directives)?),
        Err(VarError::NotPresent) => Ok(EnvFilter::new("info")),
        Err(error) => Err(Box::new(error)),
    }
}

fn sdk_enabled() -> InitResult<bool> {
    match env::var("OTEL_SDK_DISABLED") {
        Ok(value) if value.eq_ignore_ascii_case("true") => Ok(false),
        Ok(value) if value.eq_ignore_ascii_case("false") => Ok(true),
        Ok(_) => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "OTEL_SDK_DISABLED must be true or false",
        )
        .into()),
        Err(VarError::NotPresent) => Ok(true),
        Err(error) => Err(Box::new(error)),
    }
}

fn configured_service_name() -> InitResult<String> {
    match env::var("OTEL_SERVICE_NAME") {
        Ok(name) if !name.trim().is_empty() => Ok(name),
        Ok(_) => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "OTEL_SERVICE_NAME must not be empty",
        )
        .into()),
        Err(VarError::NotPresent) => Ok(env!("CARGO_PKG_NAME").to_owned()),
        Err(error) => Err(Box::new(error)),
    }
}

fn signal_endpoint_is_configured(signal: &str) -> bool {
    let signal_endpoint = format!("OTEL_EXPORTER_OTLP_{signal}_ENDPOINT");
    env::var_os(signal_endpoint).is_some() || env::var_os("OTEL_EXPORTER_OTLP_ENDPOINT").is_some()
}
