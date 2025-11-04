use crate::history::{CommandHistory, HistoryManager};
use crate::log_manager::LogManager;
use dashmap::DashMap;
use std::sync::Arc;

/// 클라이언트 전역 상태
#[derive(Clone)]
pub struct ClientState {
    /// 로그 매니저
    pub log_manager: LogManager,
    /// 이력 매니저
    pub history_manager: HistoryManager,
    /// 현재 실행중인 명령 (session_id -> CommandHistory)
    #[allow(dead_code)]
    pub running_commands: Arc<DashMap<String, CommandHistory>>,
}

impl ClientState {
    pub fn new(log_manager: LogManager, history_manager: HistoryManager) -> Self {
        Self {
            log_manager,
            history_manager,
            running_commands: Arc::new(DashMap::new()),
        }
    }
}

