#!/bin/bash
# Starts BSS Hive Lab and opens it in your browser. Close this window to stop it.
cd "$(dirname "$0")"
if [ ! -x target/release/hive-lab ] || [ ! -f ui/dist/index.html ]; then ./install.command || { read -r -p "Press Return to close."; exit 1; }; fi
exec ./target/release/hive-lab serve --open
