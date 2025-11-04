pub mod local;
pub mod rest;
pub mod ssh;

use crate::models::ServerCommandType;
use tokio::sync::mpsc;

/// 명령 실행 결과
pub enum ExecutionResult {
    Success(i32),
    Failed(String),
}

/// 명령 실행기 트레이트
pub trait Executor {
    async fn execute(
        &self,
        session_id: String,
        log_sender: mpsc::UnboundedSender<ExecutionLog>,
    ) -> ExecutionResult;
}

/// 실행 로그 타입
#[derive(Debug, Clone)]
pub enum ExecutionLog {
    Stdout(String, String), // (session_id, data)
    Stderr(String, String), // (session_id, data)
}

/// 명령 실행
pub async fn execute_command(
    session_id: String,
    command: ServerCommandType,
    log_sender: mpsc::UnboundedSender<ExecutionLog>,
) -> ExecutionResult {
    match command {
        ServerCommandType::LocalExec { program, args, env } => {
            let executor = local::LocalExecutor::new(program, args, env);
            executor.execute(session_id, log_sender).await
        }
        ServerCommandType::SshExec {
            host,
            port,
            username,
            command,
            env,
        } => {
            let executor = ssh::SshExecutor::new(host, port, username, command, env);
            executor.execute(session_id, log_sender).await
        }
        ServerCommandType::RestApi {
            url,
            method,
            headers,
            body,
        } => {
            let executor = rest::RestExecutor::new(url, method, headers, body);
            executor.execute(session_id, log_sender).await
        }
    }
}
