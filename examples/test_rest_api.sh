#!/bin/bash
# REST API 호출 테스트

CLIENT_ID=${1:-"test-client"}

echo "REST API 호출 테스트 (Client ID: $CLIENT_ID)"
echo

# 작업 실행 - JSONPlaceholder API 호출
RESPONSE=$(curl -s -X POST http://localhost:8080/jobs \
  -H "Content-Type: application/json" \
  -d "{
    \"client_id\": \"$CLIENT_ID\",
    \"command\": {
      \"type\": \"rest_api\",
      \"url\": \"https://jsonplaceholder.typicode.com/posts/1\",
      \"method\": \"GET\",
      \"headers\": {},
      \"body\": null
    }
  }")

echo "응답: $RESPONSE"
SESSION_ID=$(echo $RESPONSE | grep -o '"session_id":"[^"]*"' | cut -d'"' -f4)
echo "세션 ID: $SESSION_ID"
echo

# 상태 확인
echo "잠시 후 상태 확인..."
sleep 2

curl -s http://localhost:8080/jobs/$SESSION_ID/status | jq '.'
echo

# 로그 확인
echo "로그 확인..."
curl -s http://localhost:8080/jobs/$SESSION_ID/logs | jq '.'

