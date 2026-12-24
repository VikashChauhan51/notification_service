#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    notification_service::common::telemetry::init_tracing()?;

    let app = notification_service::app::create_app();
    let address = "127.0.0.1:3000";
    let listener = tokio::net::TcpListener::bind(address).await?;

    tracing::info!(event = "server_started", address, "HTTP server started");

    axum::serve(listener, app).await?;
    Ok(())
}
