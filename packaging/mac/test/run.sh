#!/bin/bash
# Tests the account reader on a drawn game. Usage: packaging/mac/test/run.sh [full|window|gear|stops] [file for the pages it read]
set -euo pipefail
cd "$(dirname "$0")/../../.."; O=${TMPDIR:-/tmp}/hive-lab-game-test; mkdir -p "$O"; F=(); S=/Library/Developer/CommandLineTools/usr/include/swift/module.modulemap
if [[ -f $S && -f ${S%/*}/bridging.modulemap ]]; then : > "$O/empty.modulemap"; echo "{\"version\":0,\"case-sensitive\":\"false\",\"roots\":[{\"type\":\"file\",\"name\":\"$S\",\"external-contents\":\"$O/empty.modulemap\"}]}" > "$O/overlay.yaml"; F=(-vfsoverlay "$O/overlay.yaml" -Xcc -ivfsoverlay -Xcc "$O/overlay.yaml"); fi
if [[ ! -x $O/test || packaging/mac/game.swift -nt $O/test || packaging/mac/test/main.swift -nt $O/test ]]; then swiftc -O -swift-version 5 ${F[@]+"${F[@]}"} -target "$(uname -m)-apple-macos12.0" packaging/mac/game.swift packaging/mac/test/main.swift -o "$O/test"; fi
"$O/test" "$@"
