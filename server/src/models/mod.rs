use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub mod messages;

/// 명령 종류
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CommandType {
    /// 로컬 프로그램 실행
    LocalExec {
        program: String,
        args: Vec<String>,
        env: HashMap<String, String>,
    },
    /// SSH 원격 실행
    SshExec {
        host: String,
        port: u16,
        username: String,
        command: String,
        env: HashMap<String, String>,
    },
    /// REST API 호출
    RestApi {
        url: String,
        method: String,
        headers: HashMap<String, String>,
        body: Option<String>,
    },
}

/// 세션 상태
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum SessionStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

/// 작업 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobRequest {
    pub client_id: String,
    pub command: CommandType,
}

/// 작업 응답
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobResponse {
    pub session_id: String,
}

/// 세션 상태 응답
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionStatusResponse {
    pub session_id: String,
    pub status: SessionStatus,
    pub exit_code: Option<i32>,
    pub error: Option<String>,
}

/// 세션 로그 응답
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionLogsResponse {
    pub session_id: String,
    pub logs: String,
}

/// 관리자용 세션 정보
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminSessionInfo {
    pub session_id: String,
    pub client_id: String,
    pub status: SessionStatus,
    pub command: CommandType,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub exit_code: Option<i32>,
    pub error: Option<String>,
}
