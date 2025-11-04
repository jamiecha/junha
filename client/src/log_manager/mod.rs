use chrono::{DateTime, Duration, Utc};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::PathBuf;
use tokio::time;
use tracing::{error, info};

const LOG_DIR: &str = "client_logs";
const LOG_RETENTION_DAYS: i64 = 7;

/// 로그 매니저
#[derive(Clone)]
pub struct LogManager {
    log_dir: PathBuf,
}

impl LogManager {
    pub fn new() -> io::Result<Self> {
        let log_dir = PathBuf::from(LOG_DIR);
        fs::create_dir_all(&log_dir)?;
        Ok(Self { log_dir })
    }

    /// 세션 로그 파일 경로 가져오기
    pub fn get_log_path(&self, session_id: &str) -> PathBuf {
        self.log_dir.join(format!("{}.log", session_id))
    }

    /// 로그 추가 (stdout)
    pub fn append_stdout(&self, session_id: &str, data: &str) -> io::Result<()> {
        self.append_log(session_id, "STDOUT", data)
    }

    /// 로그 추가 (stderr)
    pub fn append_stderr(&self, session_id: &str, data: &str) -> io::Result<()> {
        self.append_log(session_id, "STDERR", data)
    }

    /// 로그 추가 (내부 구현)
    fn append_log(&self, session_id: &str, log_type: &str, data: &str) -> io::Result<()> {
        let log_path = self.get_log_path(session_id);
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(log_path)?;

        let timestamp = Utc::now().format("%Y-%m-%d %H:%M:%S%.3f");
        writeln!(file, "[{}] [{}] {}", timestamp, log_type, data)?;
        Ok(())
    }

    /// 세션 로그 읽기
    pub fn read_logs(&self, session_id: &str) -> io::Result<String> {
        let log_path = self.get_log_path(session_id);
        if log_path.exists() {
            fs::read_to_string(log_path)
        } else {
            Ok(String::new())
        }
    }

    /// 오래된 로그 파일 삭제
    pub fn cleanup_old_logs(&self) -> io::Result<usize> {
        let cutoff_time = Utc::now() - Duration::days(LOG_RETENTION_DAYS);
        let mut deleted_count = 0;

        if !self.log_dir.exists() {
            return Ok(0);
        }

        for entry in fs::read_dir(&self.log_dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("log") {
                if let Ok(metadata) = entry.metadata() {
                    if let Ok(modified) = metadata.modified() {
                        let modified_time: DateTime<Utc> = modified.into();
                        if modified_time < cutoff_time {
                            match fs::remove_file(&path) {
                                Ok(_) => {
                                    info!("Deleted old log file: {:?}", path);
                                    deleted_count += 1;
                                }
                                Err(e) => {
                                    error!("Failed to delete log file {:?}: {}", path, e);
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(deleted_count)
    }

    /// 백그라운드에서 주기적으로 오래된 로그 삭제
    pub fn start_cleanup_task(self) {
        tokio::spawn(async move {
            let mut interval = time::interval(time::Duration::from_secs(3600)); // 1시간마다
            loop {
                interval.tick().await;
                match self.cleanup_old_logs() {
                    Ok(count) => {
                        if count > 0 {
                            info!("Cleaned up {} old log files", count);
                        }
                    }
                    Err(e) => {
                        error!("Failed to cleanup old logs: {}", e);
                    }
                }
            }
        });
    }
}

impl Default for LogManager {
    fn default() -> Self {
        Self::new().expect("Failed to create LogManager")
    }
}

