use crate::state::AppState;
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Json},
};

/// GET /admin/sessions - 모든 세션 목록 조회
pub async fn get_all_sessions(State(state): State<AppState>) -> impl IntoResponse {
    let sessions = state.get_all_sessions();
    (StatusCode::OK, Json(sessions)).into_response()
}
