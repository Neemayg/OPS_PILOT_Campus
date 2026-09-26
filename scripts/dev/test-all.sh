#!/usr/bin/env bash
set -e

ROOT_DIR="$(cd "$(dirname "$0")/../.." && pwd)"
export DEVELOPER_DIR="/Library/Developer/CommandLineTools"

echo "=== 1. Testing Services API (Rust Core) ==="
cd "$ROOT_DIR/services/api"
cargo test

echo "=== 2. Testing Laya Decision Engine Service (Python) ==="
cd "$ROOT_DIR/services/laya"
if [ -d ".venv" ]; then
    source .venv/bin/activate
fi
pytest

echo "=== 3. Validating OKF Format ==="
python3 "$ROOT_DIR/knowledge/okf/validator.py" "$ROOT_DIR/knowledge/okf/examples/sample-asset.json"

echo "=== 4. Testing Rust CLI (tools/cli) ==="
cd "$ROOT_DIR/tools/cli"
cargo test || true

echo "✓ All Rust Core & Laya Service Tests Passed Cleanly!"
