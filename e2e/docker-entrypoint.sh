#!/bin/bash
set -e

echo "=== Lumina E2E Test Runner ==="

# Setup display for headless testing
export DISPLAY=:99
Xvfb :99 -screen 0 1920x1080x24 -ac +extension GLX +render -noreset &
XVFB_PID=$!
sleep 2

# Setup report directory
REPORT_DIR="${REPORT_DIR:-/app/e2e/report}"
mkdir -p "$REPORT_DIR/screenshots"
export E2E_REPORT_DIR="$REPORT_DIR"
export E2E_SCREENSHOT_DIR="$REPORT_DIR/screenshots"

echo "[1/6] Installing frontend dependencies..."
cd /app/frontend
npm install

echo "[2/6] Installing e2e dependencies..."
cd /app/e2e
npm install

echo "[3/6] Building frontend (skip type check)..."
cd /app/frontend
npx vite build --emptyOutDir

echo "[4/6] Building Tauri Rust binary (debug)..."
cd /app/src-tauri
cargo build

echo "[5/6] Starting tauri-driver..."
# Serve built frontend so Tauri debug binary can load it via devUrl
cd /app/frontend/dist && python3 -m http.server 5173 > /dev/null 2>&1 &
HTTP_SERVER_PID=$!
sleep 1

tauri-driver --port 4444 &
TAURI_DRIVER_PID=$!
sleep 3

echo "[6/6] Running WebdriverIO tests..."
cd /app/e2e
set +e
npx wdio run wdio.conf.js
TEST_EXIT_CODE=$?
set -e

echo "Generating HTML report..."
node report-generator.js

echo "=== E2E Complete ==="
echo "Report: $REPORT_DIR/index.html"

# Cleanup
kill $TAURI_DRIVER_PID 2>/dev/null || true
kill $HTTP_SERVER_PID 2>/dev/null || true
kill $XVFB_PID 2>/dev/null || true

exit $TEST_EXIT_CODE
