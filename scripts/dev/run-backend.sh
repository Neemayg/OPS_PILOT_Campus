#!/usr/bin/env bash
set -e

echo "Starting OpsPilot Rust Core Backend Service (Founder A)..."
cd "$(dirname "$0")/../../services/api"

export DEVELOPER_DIR="/Library/Developer/CommandLineTools"
exec cargo run --release
