#!/usr/bin/env bash
set -e

echo "Starting OpsPilot Laya Decision Engine Service (Founder A)..."
cd "$(dirname "$0")/../../services/laya"

if [ -d ".venv" ]; then
    source .venv/bin/activate
fi

exec uvicorn app.main:app --host 0.0.0.0 --port 8001 --reload
