#!/bin/bash
# Puts the current downloads into the private pre-release and tests the Windows one on a real Windows machine at GitHub.
set -euo pipefail
cd "$(dirname "$0")/.."; V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1); F=("dist/BSS-Hive-Lab-$V-Windows.zip" "dist/BSS-Hive-Lab-$V-Mac.dmg")
gh release view "v$V" >/dev/null 2>&1 && gh release upload "v$V" "${F[@]}" --clobber || gh release create "v$V" "${F[@]}" --prerelease --title "BSS Hive Lab $V" --notes-file packaging/whats-new.txt
B=$(git branch --show-current); gh workflow run windows.yml --ref "$B"; gh workflow run reader.yml --ref "$B" -f tag="v$V" # the first one also runs all source tests; the second one reads a drawn game with the same download
