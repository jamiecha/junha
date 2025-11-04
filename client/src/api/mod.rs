use crate::state::ClientState;
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Json},
};
use serde::Deserialize;
use tracing::error;

/// 이력 조회 쿼리 파라미터
#[derive(Debug, Deserialize)]
pub struct HistoryQuery {
    #[serde(default = "default_days")]
    days: i64,
}

fn default_days() -> i64 {
    7
}

/// GET /admin/history - 지난 N일간 명령 이력 조회
pub async fn get_history(
    State(state): State<ClientState>,
    Query(query): Query<HistoryQuery>,
) -> impl IntoResponse {
    let mut history = state.history_manager.get_recent_history(query.days);
    // 최신순 정렬
    history.sort_by(|a, b| b.start_time.cmp(&a.start_time));
    Json(history)
}

/// GET /admin/running - 현재 진행중인 명령 조회
pub async fn get_running(State(state): State<ClientState>) -> impl IntoResponse {
    let running = state.history_manager.get_running_commands();
    Json(running)
}

/// GET /admin/stats - 통계 정보 조회
pub async fn get_stats(
    State(state): State<ClientState>,
    Query(query): Query<HistoryQuery>,
) -> impl IntoResponse {
    let stats = state.history_manager.get_stats(query.days);
    Json(stats)
}

/// GET /admin/logs/:session_id - 특정 세션의 로그 조회
pub async fn get_logs(
    State(state): State<ClientState>,
    Path(session_id): Path<String>,
) -> impl IntoResponse {
    match state.log_manager.read_logs(&session_id) {
        Ok(logs) => (StatusCode::OK, Json(serde_json::json!({ "logs": logs }))).into_response(),
        Err(e) => {
            error!("Failed to read logs for session {}: {}", session_id, e);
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

