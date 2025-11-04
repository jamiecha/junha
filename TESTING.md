# 테스트 가이드

## 빌드 확인

프로젝트가 정상적으로 빌드되는지 확인:

```bash
cargo build --workspace --release
```

## 수동 테스트

### 1. 서버와 클라이언트 시작

**터미널 1 - 서버 실행:**
```bash
cd server
RUST_LOG=info cargo run --release
```

예상 출력:
```
Main server listening on 0.0.0.0:8080
Admin server listening on 0.0.0.0:9090
```

**터미널 2 - 클라이언트 실행:**
```bash
cd client
RUST_LOG=info cargo run --release
```

예상 출력:
```
Starting client with ID: hostname_12345
Connecting to server: ws://localhost:8080/ws
Connected to server
Registered with server as: hostname_12345
```

### 2. 로컬 명령 실행 테스트

**터미널 3:**
```bash
# CLIENT_ID를 터미널 2의 클라이언트 ID로 변경
./examples/test_local_exec.sh hostname_12345
```

예상 결과:
- 세션 ID가 반환됨
- 상태가 "completed"로 표시됨
- 로그에 `ls -la` 명령의 결과가 표시됨

### 3. REST API 호출 테스트

```bash
./examples/test_rest_api.sh hostname_12345
```

예상 결과:
- JSONPlaceholder API의 응답이 로그에 표시됨
- HTTP 상태 코드 200이 exit_code로 반환됨

### 4. Admin API 테스트

```bash
./examples/check_admin.sh
```

예상 결과:
- 지금까지 실행된 모든 세션의 목록이 표시됨

## 자동 테스트 스크립트

전체 통합 테스트를 자동으로 실행:

```bash
./test_integration.sh
```

이 스크립트는:
1. 프로젝트 빌드
2. 서버 시작
3. 클라이언트 시작
4. echo 명령 실행 테스트
5. Admin API 테스트
6. 정리 및 종료

## 기능별 테스트 시나리오

### WebSocket 재연결 테스트

1. 서버와 클라이언트를 시작
2. 서버를 강제 종료 (Ctrl+C)
3. 클라이언트가 30초마다 재연결 시도하는지 확인
4. 서버를 다시 시작
5. 클라이언트가 자동으로 재연결되는지 확인

### Heart beat 테스트

1. 서버와 클라이언트를 시작
2. 1분간 대기
3. 서버 로그에서 Heart beat 메시지 확인
4. 클라이언트가 여전히 연결되어 있는지 확인

### 로그 관리 테스트

1. 여러 개의 작업을 실행하여 로그 파일 생성
2. `logs/` 디렉토리에 세션별 로그 파일이 생성되었는지 확인
3. 로그 파일을 수동으로 7일 이전 날짜로 변경
4. 1시간 대기 (또는 코드에서 interval을 짧게 변경)
5. 오래된 로그가 자동으로 삭제되는지 확인

### 환경변수 주입 테스트

```bash
curl -X POST http://localhost:8080/jobs \
  -H "Content-Type: application/json" \
  -d '{
    "client_id": "your-client-id",
    "command": {
      "type": "local_exec",
      "program": "bash",
      "args": ["-c", "echo $MY_VAR"],
      "env": {"MY_VAR": "Hello from env!"}
    }
  }'
```

로그에서 "Hello from env!"가 출력되는지 확인

### 동시 실행 테스트

여러 터미널에서 동시에 여러 작업을 요청:

```bash
# 터미널 A
curl -X POST http://localhost:8080/jobs -H "Content-Type: application/json" -d '...'

# 터미널 B
curl -X POST http://localhost:8080/jobs -H "Content-Type: application/json" -d '...'

# 터미널 C
curl -X POST http://localhost:8080/jobs -H "Content-Type: application/json" -d '...'
```

모든 작업이 정상적으로 처리되는지 확인

## 성능 테스트

### 로그 스트리밍 성능

대용량 출력을 생성하는 명령 실행:

```bash
curl -X POST http://localhost:8080/jobs \
  -H "Content-Type: application/json" \
  -d '{
    "client_id": "your-client-id",
    "command": {
      "type": "local_exec",
      "program": "seq",
      "args": ["1", "10000"],
      "env": {}
    }
  }'
```

모든 라인이 정상적으로 로그에 기록되는지 확인

## 에러 처리 테스트

### 존재하지 않는 클라이언트

```bash
curl -X POST http://localhost:8080/jobs \
  -H "Content-Type: application/json" \
  -d '{
    "client_id": "non-existent-client",
    "command": {
      "type": "local_exec",
      "program": "echo",
      "args": ["test"],
      "env": {}
    }
  }'
```

예상 결과: 400 Bad Request with error message

### 실패하는 명령

```bash
curl -X POST http://localhost:8080/jobs \
  -H "Content-Type: application/json" \
  -d '{
    "client_id": "your-client-id",
    "command": {
      "type": "local_exec",
      "program": "false",
      "args": [],
      "env": {}
    }
  }'
```

상태를 확인하면 exit_code가 0이 아닌 값으로 표시되어야 함

### 존재하지 않는 세션 조회

```bash
curl http://localhost:8080/jobs/non-existent-session-id/status
```

예상 결과: 404 Not Found

## 검증 체크리스트

- [ ] 서버가 8080, 9090 포트에서 시작됨
- [ ] 클라이언트가 서버에 연결됨
- [ ] 로컬 명령 실행이 정상 동작함
- [ ] stdout/stderr가 실시간으로 로그에 기록됨
- [ ] REST API 호출이 정상 동작함
- [ ] Admin API로 세션 목록 조회 가능
- [ ] 로그 파일이 `logs/` 디렉토리에 생성됨
- [ ] 세션 상태가 올바르게 업데이트됨
- [ ] 클라이언트 재연결이 정상 동작함
- [ ] Heart beat가 정상 동작함
- [ ] 환경변수 주입이 정상 동작함

## 알려진 제한사항

1. **SSH 인증**: 현재 SSH agent 인증만 지원합니다. SSH 키나 비밀번호 기반 인증이 필요한 경우 `client/src/executor/ssh.rs`를 수정해야 합니다.

2. **SSH 환경변수**: 일부 SSH 서버는 클라이언트가 설정하는 환경변수를 허용하지 않을 수 있습니다.

3. **로그 크기**: 매우 큰 로그를 생성하는 명령의 경우 메모리 사용량이 증가할 수 있습니다.

4. **동시 실행**: 각 세션은 독립적으로 실행되지만, 시스템 리소스에 따라 동시 실행 개수가 제한될 수 있습니다.

