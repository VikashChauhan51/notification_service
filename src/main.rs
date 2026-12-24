#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let telemetry = notification_service::common::telemetry::init_telemetry()?;

    let app = notification_service::app::create_app();
    let address = "127.0.0.1:3000";
    let listener = tokio::net::TcpListener::bind(address).await?;

    tracing::info!(
        event = "server_started",
        "service.name" = notification_service::common::telemetry::service_name(),
        address,
        "HTTP server started"
    );

    let server_result = axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await;
    let telemetry_shutdown_result = telemetry.shutdown();

    server_result?;
    telemetry_shutdown_result?;
    Ok(())
}

async fn shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};

        match signal(SignalKind::terminate()) {
            Ok(mut terminate) => {
                tokio::select! {
                    result = tokio::signal::ctrl_c() => {
                        if result.is_err() {
                            tracing::error!(event = "shutdown_signal_failed");
                        }
                    }
                    _ = terminate.recv() => {}
                }
            }
            Err(_) => {
                tracing::error!(event = "terminate_signal_registration_failed");
                if tokio::signal::ctrl_c().await.is_err() {
                    tracing::error!(event = "shutdown_signal_failed");
                }
            }
        }
    }

    #[cfg(not(unix))]
    if tokio::signal::ctrl_c().await.is_err() {
        tracing::error!(event = "shutdown_signal_failed");
    }

    tracing::info!(event = "shutdown_signal_received");
}
