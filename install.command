#!/bin/bash
# Builds BSS Hive Lab on this Mac. Safe to run again after an update.
set -e
cd "$(dirname "$0")"
need() { command -v "$1" >/dev/null 2>&1 || { echo "Missing: $2"; exit 1; }; }
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
need cargo "Rust. Install it from https://rustup.rs and run this again."
need npm "Node.js. Install it from https://nodejs.org and run this again."
echo "1/3 Building the simulator"; cargo build --release -p hive-lab
echo "2/3 Building the app"; (cd ui && npm ci --no-audit --no-fund && npm run build)
echo "3/3 Running the tests"; set -o pipefail; if ! cargo test --release --workspace 2>&1 | grep -E "^test result|FAILED|panicked"; then echo "Some tests failed. The app may give wrong numbers until they are fixed."; fi
echo; echo "Done. Open the app with: Hive Lab.command"
