use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 서버 → 클라이언트 메시지
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    /// 명령 실행 요청
    ExecuteCommand {
        session_id: String,
        command: ServerCommandType,
    },
    /// Ping (Heart beat 응답)
    Ping,
}

/// 서버가 클라이언트에 전달하는 명령 타입
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "cmd_type", rename_all = "snake_case")]
pub enum ServerCommandType {
    LocalExec {
        program: String,
        args: Vec<String>,
        env: HashMap<String, String>,
    },
    SshExec {
        host: String,
        port: u16,
        username: String,
        command: String,
        env: HashMap<String, String>,
    },
    RestApi {
        url: String,
        method: String,
        headers: HashMap<String, String>,
        body: Option<String>,
    },
}

/// 클라이언트 → 서버 메시지
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    /// 클라이언트 등록 (연결 시 첫 메시지)
    Register { client_id: String },
    /// 표준 출력
    Stdout { session_id: String, data: String },
    /// 표준 에러
    Stderr { session_id: String, data: String },
    /// 명령 완료
    CommandComplete { session_id: String, exit_code: i32 },
    /// 명령 실패
    CommandFailed { session_id: String, error: String },
    /// Pong (Ping 응답)
    Pong,
    /// Heart beat
    Heartbeat { client_id: String },
}
