#!/usr/bin/env bash
set -e

echo "Building OpsPilot Rust CLI (Founder A)..."
cd "$(dirname "$0")/../../tools/cli"

cargo build --release
echo "✓ OpsPilot CLI binary built successfully at target/release/opspilot"
