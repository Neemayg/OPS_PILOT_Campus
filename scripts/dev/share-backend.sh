#!/usr/bin/env bash
# Share the Rust backend running on this laptop with the Vercel-hosted app
# (and phones / other people) through a free Cloudflare quick tunnel.
#
# Usage:
#   scripts/dev/share-backend.sh [https://your-app.vercel.app]
#
# Requirements: the backend running on http://localhost:8000
# (scripts/dev/run-backend.sh) and `cloudflared` (brew install cloudflared).
# Keep this terminal open: closing it closes the tunnel. The tunnel address
# changes every time you start it.
set -euo pipefail

PORT="${PORT:-8000}"
WEB_URL="${1:-${OPSPILOT_WEB_URL:-}}"

if ! command -v cloudflared >/dev/null 2>&1; then
  echo "cloudflared is not installed. Run: brew install cloudflared" >&2
  exit 1
fi

if ! curl -sf "http://localhost:${PORT}/health" >/dev/null; then
  echo "No backend answering on http://localhost:${PORT}." >&2
  echo "Start it first:  scripts/dev/run-backend.sh" >&2
  exit 1
fi

LOG="$(mktemp -t opspilot-tunnel)"
cleanup() { [[ -n "${PID:-}" ]] && kill "$PID" 2>/dev/null || true; rm -f "$LOG"; }
trap cleanup EXIT INT TERM

echo "Opening a public tunnel to http://localhost:${PORT} ..."
cloudflared tunnel --no-autoupdate --url "http://localhost:${PORT}" >"$LOG" 2>&1 &
PID=$!

URL=""
for _ in $(seq 1 60); do
  URL="$(grep -oE 'https://[a-z0-9-]+\.trycloudflare\.com' "$LOG" | head -1 || true)"
  [[ -n "$URL" ]] && break
  if ! kill -0 "$PID" 2>/dev/null; then
    echo "cloudflared exited unexpectedly:" >&2
    cat "$LOG" >&2
    exit 1
  fi
  sleep 1
done

if [[ -z "$URL" ]]; then
  echo "Timed out waiting for the tunnel address. Log:" >&2
  cat "$LOG" >&2
  exit 1
fi

# Wait until Cloudflare has published the new hostname BEFORE this Mac looks
# it up: an early lookup gets cached as "not found" by macOS for a while.
HOST="${URL#https://}"
IP=""
for _ in $(seq 1 60); do
  IP="$(dig +short @1.1.1.1 "$HOST" A 2>/dev/null | grep -E '^[0-9.]+$' | head -1 || true)"
  [[ -n "$IP" ]] && break
  sleep 1
done
# Check the tunnel reaches the backend without touching the system DNS cache.
for _ in $(seq 1 30); do
  if [[ -n "$IP" ]] && curl -sf --resolve "${HOST}:443:${IP}" "${URL}/health" >/dev/null; then
    READY=1; break
  fi
  sleep 1
done
sleep 5  # let the record settle in public resolvers
if [[ -z "${READY:-}" ]]; then
  echo "Warning: the tunnel did not answer yet; it may take a few more seconds." >&2
fi

echo
echo "  Backend public address : ${URL}"
if [[ -n "$WEB_URL" ]]; then
  echo "  Open / share this link : ${WEB_URL%/}/login?api=${URL}"
else
  echo "  Open your Vercel app and add  ?api=${URL}  to the login URL,"
  echo "  or paste the address into 'Backend connection' on the login page."
fi
echo
echo "Keep this window open while you use the app. Press Ctrl+C to stop sharing."
wait "$PID"
