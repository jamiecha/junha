mod api;
mod executor;
mod history;
mod log_manager;
mod models;
mod state;
mod websocket;

use api::{get_history, get_logs, get_running, get_stats};
use axum::{
    routing::get,
    Router,
};
use history::HistoryManager;
use log_manager::LogManager;
use state::ClientState;
use std::env;
use tokio::net::TcpListener;
use tower_http::trace::TraceLayer;
use tracing::info;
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

    let admin_port = env::var("ADMIN_PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse::<u16>()
        .unwrap_or(3000);

    info!("Starting client with ID: {}", client_id);
    info!("Connecting to server: {}", server_url);
    info!("Admin server will listen on port: {}", admin_port);

    // 로그 매니저 생성
    let log_manager = LogManager::new().expect("Failed to create LogManager");

    // 백그라운드 로그 정리 태스크 시작
    log_manager.clone().start_cleanup_task();

    // 이력 매니저 생성
    let history_manager = HistoryManager::new().expect("Failed to create HistoryManager");

    // 공유 상태 생성
    let state = ClientState::new(log_manager, history_manager);

    // WebSocket 클라이언트 생성
    let ws_client = WsClient::new(server_url, client_id, state.clone());

    // Admin API 라우터 구성
    let admin_app = Router::new()
        .route("/admin/history", get(get_history))
        .route("/admin/running", get(get_running))
        .route("/admin/stats", get(get_stats))
        .route("/admin/logs/:session_id", get(get_logs))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    // Admin 서버 리스너 생성
    let admin_listener = TcpListener::bind(format!("0.0.0.0:{}", admin_port))
        .await
        .expect("Failed to bind admin server");
    info!("Admin server listening on 0.0.0.0:{}", admin_port);

    // WebSocket 클라이언트와 Admin 서버를 동시에 실행
    tokio::select! {
        _ = ws_client.run() => {
            info!("WebSocket client stopped");
        }
        result = axum::serve(admin_listener, admin_app) => {
            if let Err(e) = result {
                eprintln!("Admin server error: {}", e);
            }
        }
    }
}
