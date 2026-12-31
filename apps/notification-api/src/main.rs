use std::{error::Error, net::SocketAddr};

use notification_api::{bootstrap, config::ApiConfig, telemetry};
use tokio::net::TcpListener;
use tracing::{error, info, warn};

#[tokio::main]
async fn main() {
    if let Err(error) = run().await {
        error!(error = %error, "notification API stopped unexpectedly");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), Box<dyn Error + Send + Sync>> {
    let telemetry = telemetry::initialize()?;
    let server_result = run_server().await;
    telemetry.shutdown();
    server_result
}

async fn run_server() -> Result<(), Box<dyn Error + Send + Sync>> {
    let config = ApiConfig::from_env()?;
    let app = bootstrap::build_app_from_env().await?;
    let listener = TcpListener::bind(config.listen_address()).await?;
    let address: SocketAddr = listener.local_addr()?;

    info!(listen_addr = %address, "notification API listening on {address}");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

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
                            warn!(signal = "ctrl_c", "failed to listen for shutdown signal");
                        }
                    }
                    _ = terminate.recv() => {}
                }
            }
            Err(_) => {
                warn!(signal = "sigterm", "failed to listen for shutdown signal");
                if tokio::signal::ctrl_c().await.is_err() {
                    warn!(signal = "ctrl_c", "failed to listen for shutdown signal");
                }
            }
        }
    }

    #[cfg(not(unix))]
    if tokio::signal::ctrl_c().await.is_err() {
        warn!(signal = "ctrl_c", "failed to listen for shutdown signal");
    }
}
