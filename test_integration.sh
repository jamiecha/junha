#!/bin/bash
# 통합 테스트 스크립트

set -e

echo "=== Junha 통합 테스트 ==="
echo

# 빌드
echo "1. 빌드 중..."
cargo build --workspace --release
echo "✓ 빌드 완료"
echo

# 서버 시작
echo "2. 서버 시작 중..."
cd server
cargo run --release &
SERVER_PID=$!
cd ..
echo "✓ 서버 시작됨 (PID: $SERVER_PID)"
sleep 3
echo

# 클라이언트 시작
echo "3. 클라이언트 시작 중..."
cd client
CLIENT_ID="test-client-$$"
SERVER_URL="ws://localhost:8080/ws" CLIENT_ID="$CLIENT_ID" cargo run --release &
CLIENT_PID=$!
cd ..
echo "✓ 클라이언트 시작됨 (PID: $CLIENT_PID)"
sleep 3
echo

# 테스트 1: echo 명령 실행
echo "4. 테스트 1: echo 명령 실행"
RESPONSE=$(curl -s -X POST http://localhost:8080/jobs \
  -H "Content-Type: application/json" \
  -d "{
    \"client_id\": \"$CLIENT_ID\",
    \"command\": {
      \"type\": \"local_exec\",
      \"program\": \"echo\",
      \"args\": [\"Hello from Junha!\"],
      \"env\": {}
    }
  }")

SESSION_ID=$(echo $RESPONSE | grep -o '"session_id":"[^"]*"' | cut -d'"' -f4)
echo "  세션 ID: $SESSION_ID"

# 명령 완료 대기
sleep 2

# 상태 확인
echo "  상태 확인 중..."
STATUS=$(curl -s http://localhost:8080/jobs/$SESSION_ID/status)
echo "  $STATUS"

# 로그 확인
echo "  로그 확인 중..."
LOGS=$(curl -s http://localhost:8080/jobs/$SESSION_ID/logs)
echo "  $LOGS"
echo "✓ 테스트 1 완료"
echo

# 테스트 2: Admin API 확인
echo "5. 테스트 2: Admin API 세션 목록 조회"
SESSIONS=$(curl -s http://localhost:9090/admin/sessions)
echo "  세션 수: $(echo $SESSIONS | grep -o 'session_id' | wc -l)"
echo "✓ 테스트 2 완료"
echo

# 정리
echo "6. 정리 중..."
kill $CLIENT_PID 2>/dev/null || true
kill $SERVER_PID 2>/dev/null || true
sleep 1
echo "✓ 정리 완료"
echo

echo "=== 모든 테스트 완료 ==="

