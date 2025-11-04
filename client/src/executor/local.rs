use super::{ExecutionLog, ExecutionResult, Executor};
use std::collections::HashMap;
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::mpsc;
use tracing::{error, info};

/// 로컬 프로그램 실행기
pub struct LocalExecutor {
    program: String,
    args: Vec<String>,
    env: HashMap<String, String>,
}

impl LocalExecutor {
    pub fn new(program: String, args: Vec<String>, env: HashMap<String, String>) -> Self {
        Self { program, args, env }
    }
}

impl Executor for LocalExecutor {
    async fn execute(
        &self,
        session_id: String,
        log_sender: mpsc::UnboundedSender<ExecutionLog>,
    ) -> ExecutionResult {
        info!("Executing local command: {} {:?}", self.program, self.args);

        // 프로세스 생성
        let mut child = match Command::new(&self.program)
            .args(&self.args)
            .envs(&self.env)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(child) => child,
            Err(e) => {
                error!("Failed to spawn process: {}", e);
                return ExecutionResult::Failed(format!("Failed to spawn process: {}", e));
            }
        };

        // stdout과 stderr를 가져옴
        let stdout = child.stdout.take().expect("Failed to take stdout");
        let stderr = child.stderr.take().expect("Failed to take stderr");

        let session_id_clone = session_id.clone();
        let log_sender_clone = log_sender.clone();

        // stdout 읽기 태스크
        let stdout_task = tokio::spawn(async move {
            let reader = BufReader::new(stdout);
            let mut lines = reader.lines();
            while let Ok(Some(line)) = lines.next_line().await {
                if log_sender_clone
                    .send(ExecutionLog::Stdout(session_id_clone.clone(), line))
                    .is_err()
                {
                    break;
                }
            }
        });

        let session_id_clone = session_id.clone();
        let log_sender_clone = log_sender.clone();

        // stderr 읽기 태스크
        let stderr_task = tokio::spawn(async move {
            let reader = BufReader::new(stderr);
            let mut lines = reader.lines();
            while let Ok(Some(line)) = lines.next_line().await {
                if log_sender_clone
                    .send(ExecutionLog::Stderr(session_id_clone.clone(), line))
                    .is_err()
                {
                    break;
                }
            }
        });

        // 프로세스 종료 대기
        let status = match child.wait().await {
            Ok(status) => status,
            Err(e) => {
                error!("Failed to wait for process: {}", e);
                return ExecutionResult::Failed(format!("Failed to wait for process: {}", e));
            }
        };

        // stdout/stderr 태스크 완료 대기
        let _ = tokio::join!(stdout_task, stderr_task);

        match status.code() {
            Some(code) => {
                info!("Process exited with code: {}", code);
                ExecutionResult::Success(code)
            }
            None => {
                error!("Process terminated by signal");
                ExecutionResult::Failed("Process terminated by signal".to_string())
            }
        }
    }
}
