pub mod admin;

use crate::models::{
    JobRequest, JobResponse, SessionLogsResponse, SessionStatus, SessionStatusResponse,
};
use crate::state::AppState;
use crate::websocket::send_command_to_client;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Json},
};
use tracing::{error, info};

/// POST /jobs - 작업 요청
pub async fn create_job(
    State(state): State<AppState>,
    Json(request): Json<JobRequest>,
) -> impl IntoResponse {
    info!("Received job request for client: {}", request.client_id);

    // 클라이언트가 연결되어 있는지 확인
    if !state.clients.contains_key(&request.client_id) {
        error!("Client {} not connected", request.client_id);
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "error": format!("Client {} not connected", request.client_id)
            })),
        )
            .into_response();
    }

    // 세션 생성
    let session_id = state.create_session(request.client_id.clone(), request.command.clone());
    info!("Created session: {}", session_id);

    // 세션 상태를 Running으로 변경
    state.update_session_status(&session_id, SessionStatus::Running);

    // 클라이언트에게 명령 전송
    match send_command_to_client(
        &state,
        &request.client_id,
        session_id.clone(),
        request.command,
    )
    .await
    {
        Ok(_) => {
            info!(
                "Command sent to client {} for session {}",
                request.client_id, session_id
            );
            (StatusCode::CREATED, Json(JobResponse { session_id })).into_response()
        }
        Err(e) => {
            error!("Failed to send command to client: {}", e);
            state.fail_session(&session_id, e.clone());
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": e
                })),
            )
                .into_response()
        }
    }
}

/// GET /jobs/:session_id/status - 세션 상태 조회
pub async fn get_job_status(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> impl IntoResponse {
    match state.get_session(&session_id) {
        Some(session) => (
            StatusCode::OK,
            Json(SessionStatusResponse {
                session_id: session.session_id,
                status: session.status,
                exit_code: session.exit_code,
                error: session.error,
            }),
        )
            .into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "error": format!("Session {} not found", session_id)
            })),
        )
            .into_response(),
    }
}

/// GET /jobs/:session_id/logs - 세션 로그 조회
pub async fn get_job_logs(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> impl IntoResponse {
    match state.log_manager.read_logs(&session_id) {
        Ok(logs) => (
            StatusCode::OK,
            Json(SessionLogsResponse { session_id, logs }),
        )
            .into_response(),
        Err(e) => {
            error!("Failed to read logs: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": format!("Failed to read logs: {}", e)
                })),
            )
                .into_response()
        }
    }
}
