mod api;
mod log_manager;
mod models;
mod state;
mod websocket;

use api::admin::get_all_sessions;
use api::{create_job, get_job_logs, get_job_status};
use axum::{
    routing::{get, post},
    Router,
};
use log_manager::LogManager;
use state::AppState;
use tokio::net::TcpListener;
use tower_http::trace::TraceLayer;
use tracing::info;
use websocket::ws_handler;

#[tokio::main]
async fn main() {
    // 트레이싱 초기화
    tracing_subscriber::fmt::init();

    // 로그 매니저 생성
    let log_manager = LogManager::new().expect("Failed to create LogManager");

    // 백그라운드 로그 정리 태스크 시작
    log_manager.clone().start_cleanup_task();

    // 공유 상태 생성
    let state = AppState::new(log_manager);

    // 메인 서버 라우터 (포트 8080)
    let main_app = Router::new()
        .route("/ws", get(ws_handler))
        .route("/jobs", post(create_job))
        .route("/jobs/:session_id/status", get(get_job_status))
        .route("/jobs/:session_id/logs", get(get_job_logs))
        .layer(TraceLayer::new_for_http())
        .with_state(state.clone());

    // 관리자 서버 라우터 (포트 9090)
    let admin_app = Router::new()
        .route("/admin/sessions", get(get_all_sessions))
        .layer(TraceLayer::new_for_http())
        .with_state(state.clone());

    // 메인 서버 시작
    let main_listener = TcpListener::bind("0.0.0.0:8080")
        .await
        .expect("Failed to bind main server to port 8080");
    info!("Main server listening on 0.0.0.0:8080");

    // 관리자 서버 시작
    let admin_listener = TcpListener::bind("0.0.0.0:9090")
        .await
        .expect("Failed to bind admin server to port 9090");
    info!("Admin server listening on 0.0.0.0:9090");

    // 두 서버를 동시에 실행
    tokio::select! {
        result = axum::serve(main_listener, main_app) => {
            if let Err(e) = result {
                eprintln!("Main server error: {}", e);
            }
        }
        result = axum::serve(admin_listener, admin_app) => {
            if let Err(e) = result {
                eprintln!("Admin server error: {}", e);
            }
        }
    }
}
