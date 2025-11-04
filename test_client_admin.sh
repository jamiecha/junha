#!/bin/bash

# 클라이언트 Admin API 테스트 스크립트

ADMIN_URL="http://localhost:3000"

echo "======================================"
echo "클라이언트 Admin API 테스트"
echo "======================================"
echo ""

# 1. 이력 조회 (지난 7일)
echo "1. GET /admin/history - 지난 7일간 명령 이력"
curl -s "${ADMIN_URL}/admin/history" | jq '.'
echo ""
echo ""

# 2. 현재 실행중인 명령 조회
echo "2. GET /admin/running - 현재 실행중인 명령"
curl -s "${ADMIN_URL}/admin/running" | jq '.'
echo ""
echo ""

# 3. 통계 정보 조회
echo "3. GET /admin/stats - 통계 정보"
curl -s "${ADMIN_URL}/admin/stats" | jq '.'
echo ""
echo ""

# 4. 특정 세션 로그 조회 (예시 - 실제 session_id로 교체 필요)
echo "4. GET /admin/logs/:session_id - 특정 세션 로그 조회"
echo "   (실제 session_id가 필요합니다)"
echo ""

# 5. 지난 1일간 이력 조회
echo "5. GET /admin/history?days=1 - 지난 1일간 명령 이력"
curl -s "${ADMIN_URL}/admin/history?days=1" | jq '.'
echo ""
echo ""

echo "======================================"
echo "테스트 완료"
echo "======================================"

