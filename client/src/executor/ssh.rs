use super::{ExecutionLog, ExecutionResult, Executor};
use ssh2::Session;
use std::collections::HashMap;
use std::io::Read;
use std::net::TcpStream;
use tokio::sync::mpsc;
use tracing::{error, info};

/// SSH 원격 실행기
pub struct SshExecutor {
    host: String,
    port: u16,
    username: String,
    command: String,
    env: HashMap<String, String>,
}

impl SshExecutor {
    pub fn new(
        host: String,
        port: u16,
        username: String,
        command: String,
        env: HashMap<String, String>,
    ) -> Self {
        Self {
            host,
            port,
            username,
            command,
            env,
        }
    }
}

impl Executor for SshExecutor {
    async fn execute(
        &self,
        session_id: String,
        log_sender: mpsc::UnboundedSender<ExecutionLog>,
    ) -> ExecutionResult {
        info!(
            "Executing SSH command on {}@{}:{}: {}",
            self.username, self.host, self.port, self.command
        );

        // SSH는 동기 작업이므로 blocking task로 실행
        let host = self.host.clone();
        let port = self.port;
        let username = self.username.clone();
        let command = self.command.clone();
        let env = self.env.clone();
        let session_id_clone = session_id.clone();

        tokio::task::spawn_blocking(move || {
            // TCP 연결
            let tcp = match TcpStream::connect(format!("{}:{}", host, port)) {
                Ok(tcp) => tcp,
                Err(e) => {
                    error!("Failed to connect to SSH host: {}", e);
                    return ExecutionResult::Failed(format!("Failed to connect: {}", e));
                }
            };

            // SSH 세션 생성
            let mut sess = match Session::new() {
                Ok(sess) => sess,
                Err(e) => {
                    error!("Failed to create SSH session: {}", e);
                    return ExecutionResult::Failed(format!("Failed to create session: {}", e));
                }
            };

            sess.set_tcp_stream(tcp);

            // 핸드셰이크
            if let Err(e) = sess.handshake() {
                error!("SSH handshake failed: {}", e);
                return ExecutionResult::Failed(format!("Handshake failed: {}", e));
            }

            // 인증 (여기서는 agent 인증 시도)
            if let Err(e) = sess.userauth_agent(&username) {
                error!("SSH authentication failed: {}", e);
                return ExecutionResult::Failed(format!("Authentication failed: {}", e));
            }

            if !sess.authenticated() {
                error!("SSH authentication unsuccessful");
                return ExecutionResult::Failed("Authentication unsuccessful".to_string());
            }

            // 채널 열기
            let mut channel = match sess.channel_session() {
                Ok(channel) => channel,
                Err(e) => {
                    error!("Failed to open SSH channel: {}", e);
                    return ExecutionResult::Failed(format!("Failed to open channel: {}", e));
                }
            };

            // 환경변수 설정
            for (key, value) in env.iter() {
                // 일부 SSH 서버는 환경변수 설정을 허용하지 않을 수 있음
                let _ = channel.setenv(key, value);
            }

            // 명령 실행
            if let Err(e) = channel.exec(&command) {
                error!("Failed to execute command: {}", e);
                return ExecutionResult::Failed(format!("Failed to execute: {}", e));
            }

            // stdout 읽기
            let mut stdout_data = String::new();
            if let Err(e) = channel.read_to_string(&mut stdout_data) {
                error!("Failed to read stdout: {}", e);
                return ExecutionResult::Failed(format!("Failed to read stdout: {}", e));
            }

            // stdout를 줄 단위로 전송
            for line in stdout_data.lines() {
                if log_sender
                    .send(ExecutionLog::Stdout(
                        session_id_clone.clone(),
                        line.to_string(),
                    ))
                    .is_err()
                {
                    break;
                }
            }

            // stderr 읽기
            let mut stderr_data = String::new();
            if let Err(e) = channel.stderr().read_to_string(&mut stderr_data) {
                error!("Failed to read stderr: {}", e);
            } else if !stderr_data.is_empty() {
                for line in stderr_data.lines() {
                    if log_sender
                        .send(ExecutionLog::Stderr(
                            session_id_clone.clone(),
                            line.to_string(),
                        ))
                        .is_err()
                    {
                        break;
                    }
                }
            }

            // 종료 코드 가져오기
            if let Err(e) = channel.wait_close() {
                error!("Failed to close channel: {}", e);
            }

            let exit_code = channel.exit_status().unwrap_or(-1);
            info!("SSH command exited with code: {}", exit_code);

            ExecutionResult::Success(exit_code)
        })
        .await
        .unwrap_or_else(|e| {
            error!("SSH task panicked: {}", e);
            ExecutionResult::Failed(format!("Task panicked: {}", e))
        })
    }
}
