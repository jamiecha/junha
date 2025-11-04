#!/bin/bash
# Admin API 테스트

echo "전체 세션 목록 조회"
echo

curl -s http://localhost:9090/admin/sessions | jq '.'

