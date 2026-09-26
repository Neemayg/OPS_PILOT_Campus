#!/usr/bin/env bash
set -e

echo "Starting OpsPilot FastAPI Backend Service (Founder A)..."
cd "$(dirname "$0")/../../services/api"

if [ -d ".venv" ]; then
    source .venv/bin/activate
fi

exec uvicorn app.main:app --host 0.0.0.0 --port 8000 --reload
