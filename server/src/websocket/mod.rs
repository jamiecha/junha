use crate::models::messages::{ClientMessage, ServerCommandType, ServerMessage};
use crate::models::CommandType;
use crate::state::AppState;
use axum::{
    extract::{
        ws::{Message, WebSocket},
        State, WebSocketUpgrade,
    },
    response::Response,
};
use futures_util::{SinkExt, StreamExt};
use tokio::sync::mpsc;
use tracing::{error, info, warn};

/// WebSocket 연결 핸들러
pub async fn ws_handler(ws: WebSocketUpgrade, State(state): State<AppState>) -> Response {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

/// WebSocket 소켓 처리
async fn handle_socket(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();
    let (tx, mut rx) = mpsc::unbounded_channel::<String>();

    let mut client_id: Option<String> = None;

    // 송신 태스크
    let send_task = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if sender.send(Message::Text(msg)).await.is_err() {
                break;
            }
        }
    });

    // 수신 태스크
    while let Some(msg) = receiver.next().await {
        let msg = match msg {
            Ok(msg) => msg,
            Err(e) => {
                error!("WebSocket error: {}", e);
                break;
            }
        };

        match msg {
            Message::Text(text) => match serde_json::from_str::<ClientMessage>(&text) {
                Ok(client_msg) => {
                    match handle_client_message(client_msg, &mut client_id, &state, &tx).await {
                        Ok(_) => {}
                        Err(e) => {
                            error!("Failed to handle client message: {}", e);
                        }
                    }
                }
                Err(e) => {
                    error!("Failed to parse client message: {}", e);
                }
            },
            Message::Close(_) => {
                info!("Client closed connection");
                break;
            }
            _ => {}
        }
    }

    // 연결 종료 시 클라이언트 등록 해제
    if let Some(cid) = client_id {
        state.unregister_client(&cid);
        info!("Client {} disconnected", cid);
    }

    send_task.abort();
}

/// 클라이언트 메시지 처리
async fn handle_client_message(
    msg: ClientMessage,
    client_id: &mut Option<String>,
    state: &AppState,
    tx: &mpsc::UnboundedSender<String>,
) -> Result<(), String> {
    match msg {
        ClientMessage::Register { client_id: cid } => {
            info!("Client registered: {}", cid);
            state.register_client(cid.clone(), tx.clone());
            *client_id = Some(cid);
        }
        ClientMessage::Stdout { session_id, data } => {
            if let Err(e) = state.log_manager.append_stdout(&session_id, &data) {
                error!("Failed to write stdout log: {}", e);
            }
        }
        ClientMessage::Stderr { session_id, data } => {
            if let Err(e) = state.log_manager.append_stderr(&session_id, &data) {
                error!("Failed to write stderr log: {}", e);
            }
        }
        ClientMessage::CommandComplete {
            session_id,
            exit_code,
        } => {
            info!(
                "Session {} completed with exit code {}",
                session_id, exit_code
            );
            state.complete_session(&session_id, exit_code);
        }
        ClientMessage::CommandFailed { session_id, error } => {
            warn!("Session {} failed: {}", session_id, error);
            state.fail_session(&session_id, error);
        }
        ClientMessage::Pong => {
            // Pong 수신 (특별한 처리 불필요)
        }
        ClientMessage::Heartbeat { client_id: _cid } => {
            // Heart beat 수신 - Ping 응답
            let ping_msg = ServerMessage::Ping;
            let ping_json = serde_json::to_string(&ping_msg).map_err(|e| e.to_string())?;
            tx.send(ping_json).map_err(|e| e.to_string())?;
        }
    }

    Ok(())
}

/// 클라이언트에게 명령 전송
pub async fn send_command_to_client(
    state: &AppState,
    client_id: &str,
    session_id: String,
    command: CommandType,
) -> Result<(), String> {
    // CommandType을 ServerCommandType으로 변환
    let server_command = match command {
        CommandType::LocalExec { program, args, env } => {
            ServerCommandType::LocalExec { program, args, env }
        }
        CommandType::SshExec {
            host,
            port,
            username,
            command,
            env,
        } => ServerCommandType::SshExec {
            host,
            port,
            username,
            command,
            env,
        },
        CommandType::RestApi {
            url,
            method,
            headers,
            body,
        } => ServerCommandType::RestApi {
            url,
            method,
            headers,
            body,
        },
    };

    let msg = ServerMessage::ExecuteCommand {
        session_id,
        command: server_command,
    };

    let json = serde_json::to_string(&msg).map_err(|e| e.to_string())?;
    state.send_to_client(client_id, json)?;

    Ok(())
}
