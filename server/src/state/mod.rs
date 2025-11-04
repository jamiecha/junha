use crate::log_manager::LogManager;
use crate::models::{AdminSessionInfo, CommandType, SessionStatus};
use dashmap::DashMap;
use std::sync::Arc;
use tokio::sync::mpsc;

pub mod session;

pub use session::*;

/// 클라이언트 연결 정보
#[derive(Debug)]
pub struct ClientConnection {
    pub client_id: String,
    pub sender: mpsc::UnboundedSender<String>,
}

/// 애플리케이션 공유 상태
#[derive(Clone)]
pub struct AppState {
    /// 연결된 클라이언트들 (client_id -> ClientConnection)
    pub clients: Arc<DashMap<String, ClientConnection>>,
    /// 세션 정보 (session_id -> Session)
    pub sessions: Arc<DashMap<String, Session>>,
    /// 로그 매니저
    pub log_manager: LogManager,
}

impl AppState {
    pub fn new(log_manager: LogManager) -> Self {
        Self {
            clients: Arc::new(DashMap::new()),
            sessions: Arc::new(DashMap::new()),
            log_manager,
        }
    }

    /// 클라이언트 등록
    pub fn register_client(&self, client_id: String, sender: mpsc::UnboundedSender<String>) {
        self.clients
            .insert(client_id.clone(), ClientConnection { client_id, sender });
    }

    /// 클라이언트 연결 해제
    pub fn unregister_client(&self, client_id: &str) {
        self.clients.remove(client_id);
    }

    /// 클라이언트에게 메시지 전송
    pub fn send_to_client(&self, client_id: &str, message: String) -> Result<(), String> {
        if let Some(client) = self.clients.get(client_id) {
            client
                .sender
                .send(message)
                .map_err(|e| format!("Failed to send message: {}", e))?;
            Ok(())
        } else {
            Err(format!("Client {} not found", client_id))
        }
    }

    /// 새 세션 생성
    pub fn create_session(&self, client_id: String, command: CommandType) -> String {
        let session = Session::new(client_id, command);
        let session_id = session.session_id.clone();
        self.sessions.insert(session_id.clone(), session);
        session_id
    }

    /// 세션 상태 업데이트
    pub fn update_session_status(&self, session_id: &str, status: SessionStatus) {
        if let Some(mut session) = self.sessions.get_mut(session_id) {
            session.status = status;
        }
    }

    /// 세션 완료 처리
    pub fn complete_session(&self, session_id: &str, exit_code: i32) {
        if let Some(mut session) = self.sessions.get_mut(session_id) {
            session.status = SessionStatus::Completed;
            session.exit_code = Some(exit_code);
        }
    }

    /// 세션 실패 처리
    pub fn fail_session(&self, session_id: &str, error: String) {
        if let Some(mut session) = self.sessions.get_mut(session_id) {
            session.status = SessionStatus::Failed;
            session.error = Some(error);
        }
    }

    /// 세션 정보 가져오기
    pub fn get_session(&self, session_id: &str) -> Option<Session> {
        self.sessions.get(session_id).map(|s| s.clone())
    }

    /// 모든 세션 정보 가져오기 (관리자용)
    pub fn get_all_sessions(&self) -> Vec<AdminSessionInfo> {
        self.sessions
            .iter()
            .map(|entry| {
                let session = entry.value();
                AdminSessionInfo {
                    session_id: session.session_id.clone(),
                    client_id: session.client_id.clone(),
                    status: session.status.clone(),
                    command: session.command.clone(),
                    created_at: session.created_at,
                    exit_code: session.exit_code,
                    error: session.error.clone(),
                }
            })
            .collect()
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new(LogManager::default())
    }
}
