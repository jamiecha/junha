mod executor;
mod models;
mod websocket;

use std::env;
use websocket::WsClient;

#[tokio::main]
async fn main() {
    // 트레이싱 초기화
    tracing_subscriber::fmt::init();

    // 환경변수 또는 기본값으로 설정
    let server_url =
        env::var("SERVER_URL").unwrap_or_else(|_| "ws://localhost:8080/ws".to_string());

    let client_id = env::var("CLIENT_ID").unwrap_or_else(|_| {
        use std::process;
        let hostname = hostname::get()
            .unwrap_or_else(|_| std::ffi::OsString::from("unknown"))
            .to_string_lossy()
            .to_string();
        format!("{}_{}", hostname, process::id())
    });

    tracing::info!("Starting client with ID: {}", client_id);
    tracing::info!("Connecting to server: {}", server_url);

    let client = WsClient::new(server_url, client_id);
    client.run().await;
}
