use super::{ExecutionLog, ExecutionResult, Executor};
use reqwest::Method;
use std::collections::HashMap;
use std::str::FromStr;
use tokio::sync::mpsc;
use tracing::{error, info};

/// REST API 호출 실행기
pub struct RestExecutor {
    url: String,
    method: String,
    headers: HashMap<String, String>,
    body: Option<String>,
}

impl RestExecutor {
    pub fn new(
        url: String,
        method: String,
        headers: HashMap<String, String>,
        body: Option<String>,
    ) -> Self {
        Self {
            url,
            method,
            headers,
            body,
        }
    }
}

impl Executor for RestExecutor {
    async fn execute(
        &self,
        session_id: String,
        log_sender: mpsc::UnboundedSender<ExecutionLog>,
    ) -> ExecutionResult {
        info!("Executing REST API call: {} {}", self.method, self.url);

        // HTTP 메소드 파싱
        let method = match Method::from_str(&self.method.to_uppercase()) {
            Ok(m) => m,
            Err(e) => {
                error!("Invalid HTTP method: {}", e);
                return ExecutionResult::Failed(format!("Invalid HTTP method: {}", e));
            }
        };

        // 요청 빌더 생성
        let client = reqwest::Client::new();
        let mut request_builder = client.request(method, &self.url);

        // 헤더 추가
        for (key, value) in self.headers.iter() {
            request_builder = request_builder.header(key, value);
        }

        // 바디 추가
        if let Some(body) = &self.body {
            request_builder = request_builder.body(body.clone());
        }

        // 요청 정보 로그
        let request_info = format!(
            "Request: {} {}\nHeaders: {:?}\nBody: {:?}",
            self.method, self.url, self.headers, self.body
        );
        let _ = log_sender.send(ExecutionLog::Stdout(session_id.clone(), request_info));

        // 요청 전송
        match request_builder.send().await {
            Ok(response) => {
                let status = response.status();
                let status_code = status.as_u16() as i32;

                // 응답 정보 로그
                let response_info = format!("Response Status: {}", status);
                let _ = log_sender.send(ExecutionLog::Stdout(session_id.clone(), response_info));

                // 응답 헤더 로그
                let headers_info = format!("Response Headers: {:?}", response.headers());
                let _ = log_sender.send(ExecutionLog::Stdout(session_id.clone(), headers_info));

                // 응답 바디 읽기
                match response.text().await {
                    Ok(body) => {
                        let body_info = format!("Response Body:\n{}", body);
                        let _ =
                            log_sender.send(ExecutionLog::Stdout(session_id.clone(), body_info));
                        info!("REST API call completed with status: {}", status_code);
                        ExecutionResult::Success(status_code)
                    }
                    Err(e) => {
                        error!("Failed to read response body: {}", e);
                        let error_msg = format!("Failed to read response body: {}", e);
                        let _ = log_sender
                            .send(ExecutionLog::Stderr(session_id.clone(), error_msg.clone()));
                        ExecutionResult::Failed(error_msg)
                    }
                }
            }
            Err(e) => {
                error!("REST API call failed: {}", e);
                let error_msg = format!("Request failed: {}", e);
                let _ =
                    log_sender.send(ExecutionLog::Stderr(session_id.clone(), error_msg.clone()));
                ExecutionResult::Failed(error_msg)
            }
        }
    }
}
