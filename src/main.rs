#[tokio::main]
async fn main() {
    let app = notification_service::app::create_app();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("failed to bind to 127.0.0.1:3000");

    axum::serve(listener, app).await.expect("server failed");
}
