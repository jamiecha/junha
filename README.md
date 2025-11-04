# Junha - 원격 명령 실행 시스템

Axum 기반의 서버-클라이언트 구조로 웹소켓을 통해 원격 명령을 실행하고 로그를 수집하는 시스템입니다.

## 기능

### 서버
- **WebSocket 기반 클라이언트 연결 관리**
- **REST API를 통한 명령 실행 요청**
  - `POST /jobs` - 작업 실행 요청 (세션 ID 반환)
  - `GET /jobs/:session_id/status` - 작업 상태 조회
  - `GET /jobs/:session_id/logs` - 작업 로그 조회
- **Admin API** (별도 포트)
  - `GET /admin/sessions` - 모든 세션 목록 및 상태 조회
- **자동 로그 관리**
  - 로그 파일을 `logs/` 디렉토리에 저장
  - 7일 이상된 로그 자동 삭제

### 클라이언트
- **자동 재연결** - 연결 실패 시 30초마다 재시도
- **Heart beat** - 1분마다 서버에 상태 전송
- **다양한 명령 실행 지원**
  - 로컬 프로그램 실행 (stdout/stderr 실시간 스트리밍)
  - SSH 원격 명령 실행
  - REST API 호출

## 빌드

```bash
# 전체 워크스페이스 빌드
cargo build --workspace --release

# 개별 빌드
cargo build -p server --release
cargo build -p client --release
```

## 실행

### 서버 실행

```bash
cd server
cargo run --release
```

서버는 다음 포트에서 실행됩니다:
- **메인 서버**: `0.0.0.0:8080` (WebSocket 및 REST API)
- **Admin 서버**: `0.0.0.0:9090` (관리 API)

### 클라이언트 실행

```bash
# 기본 설정 (localhost:8080)
cd client
cargo run --release

# 환경변수로 설정
SERVER_URL=ws://your-server:8080/ws CLIENT_ID=my-client cargo run --release
```

환경변수:
- `SERVER_URL`: 서버 WebSocket URL (기본값: `ws://localhost:8080/ws`)
- `CLIENT_ID`: 클라이언트 ID (기본값: `{hostname}_{pid}`)

## API 사용 예제

### 1. 로컬 명령 실행

```bash
curl -X POST http://localhost:8080/jobs \
  -H "Content-Type: application/json" \
  -d '{
    "client_id": "my-client",
    "command": {
      "type": "local_exec",
      "program": "echo",
      "args": ["Hello, World!"],
      "env": {}
    }
  }'
```

응답:
```json
{
  "session_id": "550e8400-e29b-41d4-a716-446655440000"
}
```

### 2. 작업 상태 조회

```bash
curl http://localhost:8080/jobs/{session_id}/status
```

응답:
```json
{
  "session_id": "550e8400-e29b-41d4-a716-446655440000",
  "status": "completed",
  "exit_code": 0,
  "error": null
}
```

### 3. 작업 로그 조회

```bash
curl http://localhost:8080/jobs/{session_id}/logs
```

응답:
```json
{
  "session_id": "550e8400-e29b-41d4-a716-446655440000",
  "logs": "[2025-01-01 12:00:00.123] [STDOUT] Hello, World!\n"
}
```

### 4. SSH 명령 실행

```bash
curl -X POST http://localhost:8080/jobs \
  -H "Content-Type: application/json" \
  -d '{
    "client_id": "my-client",
    "command": {
      "type": "ssh_exec",
      "host": "remote-host.example.com",
      "port": 22,
      "username": "user",
      "command": "ls -la",
      "env": {}
    }
  }'
```

### 5. REST API 호출

```bash
curl -X POST http://localhost:8080/jobs \
  -H "Content-Type: application/json" \
  -d '{
    "client_id": "my-client",
    "command": {
      "type": "rest_api",
      "url": "https://api.example.com/endpoint",
      "method": "GET",
      "headers": {
        "Authorization": "Bearer token"
      },
      "body": null
    }
  }'
```

### 6. 모든 세션 조회 (Admin)

```bash
curl http://localhost:9090/admin/sessions
```

응답:
```json
[
  {
    "session_id": "550e8400-e29b-41d4-a716-446655440000",
    "client_id": "my-client",
    "status": "completed",
    "command": { ... },
    "created_at": "2025-01-01T12:00:00Z",
    "exit_code": 0,
    "error": null
  }
]
```

## 아키텍처

```
외부 시스템 → REST API (8080) → 서버 → WebSocket → 클라이언트 → 명령 실행
                                    ↓
                              로그 저장 (logs/)
                                    ↓
                              Admin API (9090)
```

## 세션 상태

- `pending`: 세션 생성됨, 실행 대기 중
- `running`: 명령 실행 중
- `completed`: 정상 완료
- `failed`: 실패

## 로그 관리

- 모든 로그는 `logs/{session_id}.log` 형식으로 저장됩니다
- 백그라운드 태스크가 1시간마다 7일 이상된 로그를 자동 삭제합니다
- 로그 형식: `[timestamp] [STDOUT|STDERR] message`

## 보안 고려사항

1. **SSH 인증**: 현재 SSH agent 인증만 지원합니다. 필요에 따라 비밀번호/키 기반 인증을 추가할 수 있습니다.
2. **API 인증**: 프로덕션 환경에서는 REST API에 인증/인가를 추가해야 합니다.
3. **명령 실행 권한**: 클라이언트가 실행하는 명령은 클라이언트 프로세스의 권한으로 실행됩니다.

## 개발

### 프로젝트 구조

```
junha/
├── server/
│   └── src/
│       ├── main.rs           # 서버 진입점
│       ├── api/              # REST API 핸들러
│       ├── websocket/        # WebSocket 핸들러
│       ├── models/           # 데이터 모델
│       ├── state/            # 상태 관리
│       └── log_manager/      # 로그 관리
└── client/
    └── src/
        ├── main.rs           # 클라이언트 진입점
        ├── websocket/        # WebSocket 클라이언트
        ├── executor/         # 명령 실행기
        └── models/           # 데이터 모델
```

## 라이선스

MIT

