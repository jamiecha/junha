use crate::executor::{execute_command, ExecutionLog, ExecutionResult};
use crate::models::{ClientMessage, ServerMessage};
use crate::state::ClientState;
use futures_util::{SinkExt, StreamExt};
use tokio::sync::mpsc;
use tokio::time::{interval, sleep, Duration};
use tokio_tungstenite::{connect_async, tungstenite::Message};
use tracing::{error, info, warn};

const RECONNECT_INTERVAL: Duration = Duration::from_secs(30);
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(60);

/// WebSocket 클라이언트
pub struct WsClient {
    server_url: String,
    client_id: String,
    state: ClientState,
}

impl WsClient {
    pub fn new(server_url: String, client_id: String, state: ClientState) -> Self {
        Self {
            server_url,
            client_id,
            state,
        }
    }

    /// 클라이언트 실행
    pub async fn run(&self) {
        loop {
            info!("Connecting to server: {}", self.server_url);

            match self.connect_and_handle().await {
                Ok(_) => {
                    info!("Connection closed normally");
                }
                Err(e) => {
                    error!("Connection error: {}", e);
                }
            }

            warn!(
                "Reconnecting in {} seconds...",
                RECONNECT_INTERVAL.as_secs()
            );
            sleep(RECONNECT_INTERVAL).await;
        }
    }

    /// 서버 연결 및 처리
    async fn connect_and_handle(&self) -> Result<(), String> {
        // WebSocket 연결
        let (ws_stream, _) = connect_async(&self.server_url)
            .await
            .map_err(|e| format!("Failed to connect: {}", e))?;

        info!("Connected to server");

        let (mut write, mut read) = ws_stream.split();

        // 클라이언트 등록
        let register_msg = ClientMessage::Register {
            client_id: self.client_id.clone(),
        };
        let register_json = serde_json::to_string(&register_msg)
            .map_err(|e| format!("Failed to serialize register message: {}", e))?;

        write
            .send(Message::Text(register_json))
            .await
            .map_err(|e| format!("Failed to send register message: {}", e))?;

        info!("Registered with server as: {}", self.client_id);

        // 로그 전송용 채널
        let (log_tx, mut log_rx) = mpsc::unbounded_channel::<ClientMessage>();

        // Heart beat 태스크
        let client_id = self.client_id.clone();
        let heartbeat_tx = log_tx.clone();
        let heartbeat_task = tokio::spawn(async move {
            let mut ticker = interval(HEARTBEAT_INTERVAL);
            loop {
                ticker.tick().await;
                let heartbeat_msg = ClientMessage::Heartbeat {
                    client_id: client_id.clone(),
                };
                if heartbeat_tx.send(heartbeat_msg).is_err() {
                    break;
                }
            }
        });

        // 메시지 송신 태스크
        let send_task = tokio::spawn(async move {
            while let Some(msg) = log_rx.recv().await {
                match serde_json::to_string(&msg) {
                    Ok(json) => {
                        if write.send(Message::Text(json)).await.is_err() {
                            break;
                        }
                    }
                    Err(e) => {
                        error!("Failed to serialize message: {}", e);
                    }
                }
            }
        });

        // 메시지 수신 및 처리
        while let Some(msg) = read.next().await {
            let msg = msg.map_err(|e| format!("WebSocket error: {}", e))?;

            match msg {
                Message::Text(text) => match serde_json::from_str::<ServerMessage>(&text) {
                    Ok(server_msg) => {
                        self.handle_server_message(server_msg, log_tx.clone()).await;
                    }
                    Err(e) => {
                        error!("Failed to parse server message: {}", e);
                    }
                },
                Message::Close(_) => {
                    info!("Server closed connection");
                    break;
                }
                _ => {}
            }
        }

        heartbeat_task.abort();
        send_task.abort();

        Ok(())
    }

    /// 서버 메시지 처리
    async fn handle_server_message(
        &self,
        msg: ServerMessage,
        log_tx: mpsc::UnboundedSender<ClientMessage>,
    ) {
        match msg {
            ServerMessage::ExecuteCommand {
                session_id,
                command,
            } => {
                info!("Received command for session: {}", session_id);

                // 명령 이력 시작 기록
                self.state
                    .history_manager
                    .start_command(session_id.clone(), &command);

                // 명령 실행을 별도 태스크로 처리
                let state = self.state.clone();
                tokio::spawn(async move {
                    let (exec_log_tx, mut exec_log_rx) = mpsc::unbounded_channel::<ExecutionLog>();

                    // 로그 전송 및 파일 저장 태스크
                    let log_tx_clone = log_tx.clone();
                    let state_clone = state.clone();
                    let log_forward_task = tokio::spawn(async move {
                        while let Some(log) = exec_log_rx.recv().await {
                            let client_msg = match log {
                                ExecutionLog::Stdout(sid, data) => {
                                    // 로그 파일에 저장
                                    if let Err(e) = state_clone.log_manager.append_stdout(&sid, &data)
                                    {
                                        error!("Failed to save stdout log: {}", e);
                                    }
                                    ClientMessage::Stdout {
                                        session_id: sid,
                                        data,
                                    }
                                }
                                ExecutionLog::Stderr(sid, data) => {
                                    // 로그 파일에 저장
                                    if let Err(e) = state_clone.log_manager.append_stderr(&sid, &data)
                                    {
                                        error!("Failed to save stderr log: {}", e);
                                    }
                                    ClientMessage::Stderr {
                                        session_id: sid,
                                        data,
                                    }
                                }
                            };
                            if log_tx_clone.send(client_msg).is_err() {
                                break;
                            }
                        }
                    });

                    // 명령 실행
                    let result = execute_command(session_id.clone(), command, exec_log_tx).await;

                    // 로그 전송 태스크 완료 대기
                    log_forward_task.abort();

                    // 실행 결과 전송 및 이력 업데이트
                    let result_msg = match result {
                        ExecutionResult::Success(exit_code) => {
                            state
                                .history_manager
                                .complete_command(&session_id, exit_code);
                            ClientMessage::CommandComplete {
                                session_id,
                                exit_code,
                            }
                        }
                        ExecutionResult::Failed(error) => {
                            state
                                .history_manager
                                .fail_command(&session_id, error.clone());
                            ClientMessage::CommandFailed { session_id, error }
                        }
                    };

                    let _ = log_tx.send(result_msg);
                });
            }
            ServerMessage::Ping => {
                // Ping에 대한 Pong 응답
                let _ = log_tx.send(ClientMessage::Pong);
            }
        }
    }
}
