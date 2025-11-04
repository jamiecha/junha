use crate::models::ServerCommandType;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tracing::{error, info};

const HISTORY_FILE: &str = "client_history.json";

/// 명령 실행 상태
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum CommandStatus {
    Running,
    Completed,
    Failed,
}

/// 명령 이력
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandHistory {
    pub session_id: String,
    pub command_type: String,
    pub command_detail: String,
    pub status: CommandStatus,
    pub start_time: DateTime<Utc>,
    pub end_time: Option<DateTime<Utc>>,
    pub exit_code: Option<i32>,
    pub error: Option<String>,
}

impl CommandHistory {
    pub fn new(session_id: String, command: &ServerCommandType) -> Self {
        let (command_type, command_detail) = match command {
            ServerCommandType::LocalExec { program, args, .. } => {
                let detail = if args.is_empty() {
                    program.clone()
                } else {
                    format!("{} {}", program, args.join(" "))
                };
                ("local_exec".to_string(), detail)
            }
            ServerCommandType::SshExec {
                host,
                username,
                command,
                ..
            } => {
                let detail = format!("{}@{}: {}", username, host, command);
                ("ssh_exec".to_string(), detail)
            }
            ServerCommandType::RestApi { method, url, .. } => {
                let detail = format!("{} {}", method, url);
                ("rest_api".to_string(), detail)
            }
        };

        Self {
            session_id,
            command_type,
            command_detail,
            status: CommandStatus::Running,
            start_time: Utc::now(),
            end_time: None,
            exit_code: None,
            error: None,
        }
    }

    pub fn complete(&mut self, exit_code: i32) {
        self.status = CommandStatus::Completed;
        self.end_time = Some(Utc::now());
        self.exit_code = Some(exit_code);
    }

    pub fn fail(&mut self, error: String) {
        self.status = CommandStatus::Failed;
        self.end_time = Some(Utc::now());
        self.error = Some(error);
    }
}

/// 이력 관리자
#[derive(Clone)]
pub struct HistoryManager {
    history_file: PathBuf,
    histories: Arc<Mutex<Vec<CommandHistory>>>,
}

impl HistoryManager {
    pub fn new() -> io::Result<Self> {
        let history_file = PathBuf::from(HISTORY_FILE);
        let histories = if history_file.exists() {
            let content = fs::read_to_string(&history_file)?;
            match serde_json::from_str(&content) {
                Ok(h) => h,
                Err(e) => {
                    error!("Failed to parse history file: {}, starting fresh", e);
                    Vec::new()
                }
            }
        } else {
            Vec::new()
        };

        Ok(Self {
            history_file,
            histories: Arc::new(Mutex::new(histories)),
        })
    }

    /// 새 명령 시작 기록
    pub fn start_command(&self, session_id: String, command: &ServerCommandType) {
        let history = CommandHistory::new(session_id, command);
        let mut histories = self.histories.lock().unwrap();
        histories.push(history);
        drop(histories);
        if let Err(e) = self.save() {
            error!("Failed to save history: {}", e);
        }
    }

    /// 명령 완료 기록
    pub fn complete_command(&self, session_id: &str, exit_code: i32) {
        let mut histories = self.histories.lock().unwrap();
        if let Some(history) = histories.iter_mut().find(|h| h.session_id == session_id) {
            history.complete(exit_code);
        }
        drop(histories);
        if let Err(e) = self.save() {
            error!("Failed to save history: {}", e);
        }
    }

    /// 명령 실패 기록
    pub fn fail_command(&self, session_id: &str, error: String) {
        let mut histories = self.histories.lock().unwrap();
        if let Some(history) = histories.iter_mut().find(|h| h.session_id == session_id) {
            history.fail(error);
        }
        drop(histories);
        if let Err(e) = self.save() {
            error!("Failed to save history: {}", e);
        }
    }

    /// 지난 N일간의 이력 조회
    pub fn get_recent_history(&self, days: i64) -> Vec<CommandHistory> {
        let cutoff_time = Utc::now() - Duration::days(days);
        let histories = self.histories.lock().unwrap();
        histories
            .iter()
            .filter(|h| h.start_time >= cutoff_time)
            .cloned()
            .collect()
    }

    /// 현재 실행중인 명령 조회
    pub fn get_running_commands(&self) -> Vec<CommandHistory> {
        let histories = self.histories.lock().unwrap();
        histories
            .iter()
            .filter(|h| h.status == CommandStatus::Running)
            .cloned()
            .collect()
    }

    /// 통계 정보 조회
    pub fn get_stats(&self, days: i64) -> HistoryStats {
        let recent = self.get_recent_history(days);
        let total = recent.len();
        let completed = recent
            .iter()
            .filter(|h| h.status == CommandStatus::Completed)
            .count();
        let failed = recent
            .iter()
            .filter(|h| h.status == CommandStatus::Failed)
            .count();
        let running = recent
            .iter()
            .filter(|h| h.status == CommandStatus::Running)
            .count();

        HistoryStats {
            total,
            completed,
            failed,
            running,
            success_rate: if total > 0 {
                (completed as f64 / total as f64) * 100.0
            } else {
                0.0
            },
        }
    }

    /// 이력을 파일에 저장
    fn save(&self) -> io::Result<()> {
        let histories = self.histories.lock().unwrap();
        let json = serde_json::to_string_pretty(&*histories)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

        let mut file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&self.history_file)?;

        file.write_all(json.as_bytes())?;
        Ok(())
    }

    /// 오래된 이력 정리 (7일 이상)
    #[allow(dead_code)]
    pub fn cleanup_old_history(&self) -> usize {
        let cutoff_time = Utc::now() - Duration::days(7);
        let mut histories = self.histories.lock().unwrap();
        let original_len = histories.len();
        histories.retain(|h| h.start_time >= cutoff_time);
        let removed = original_len - histories.len();

        if removed > 0 {
            drop(histories);
            if let Err(e) = self.save() {
                error!("Failed to save history after cleanup: {}", e);
            }
            info!("Cleaned up {} old history entries", removed);
        }

        removed
    }
}

impl Default for HistoryManager {
    fn default() -> Self {
        Self::new().expect("Failed to create HistoryManager")
    }
}

/// 통계 정보
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryStats {
    pub total: usize,
    pub completed: usize,
    pub failed: usize,
    pub running: usize,
    pub success_rate: f64,
}

