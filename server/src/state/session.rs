use crate::models::{CommandType, SessionStatus};
use chrono::{DateTime, Utc};
use uuid::Uuid;

/// 세션 정보
#[derive(Debug, Clone)]
pub struct Session {
    pub session_id: String,
    pub client_id: String,
    pub command: CommandType,
    pub status: SessionStatus,
    pub created_at: DateTime<Utc>,
    pub exit_code: Option<i32>,
    pub error: Option<String>,
}

impl Session {
    pub fn new(client_id: String, command: CommandType) -> Self {
        Self {
            session_id: Uuid::new_v4().to_string(),
            client_id,
            command,
            status: SessionStatus::Pending,
            created_at: Utc::now(),
            exit_code: None,
            error: None,
        }
    }
}
