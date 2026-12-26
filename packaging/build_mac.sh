#!/bin/bash
# Builds "BSS Hive Lab.app" (Apple silicon + Intel, macOS 12 or later) and the disk image people download, into dist/.
set -euo pipefail
cd "$(dirname "$0")/.."; V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1); B=dist/mac; APP="$B/BSS Hive Lab.app"; export MACOSX_DEPLOYMENT_TARGET=12.0; mkdir -p $B
cargo build --release -p hive-lab # the version that signs the files for the update button
(cd ui && npx tsc --noEmit && npx vite build >/dev/null)
python3 packaging/stage.py dist/stage
# --remap-path-prefix keeps this computer's folder names out of the program
export RUSTFLAGS="--remap-path-prefix=$HOME/.cargo=/cargo --remap-path-prefix=$PWD=/src --remap-path-prefix=$HOME=/home"
for t in aarch64-apple-darwin x86_64-apple-darwin; do cargo build --release -p hive-lab --features packaged --target $t --target-dir dist/build; done
# Some Command Line Tools installs keep a stale module map that stops every Swift build. Hide it for this build only.
F=(); S=/Library/Developer/CommandLineTools/usr/include/swift/module.modulemap
if [[ -f $S && -f ${S%/*}/bridging.modulemap ]]; then : > $B/empty.modulemap; echo "{\"version\":0,\"case-sensitive\":\"false\",\"roots\":[{\"type\":\"file\",\"name\":\"$S\",\"external-contents\":\"$PWD/$B/empty.modulemap\"}]}" > $B/overlay.yaml; F=(-vfsoverlay $B/overlay.yaml -Xcc -ivfsoverlay -Xcc $B/overlay.yaml); fi
for a in arm64 x86_64; do swiftc -O -swift-version 5 ${F[@]+"${F[@]}"} -target $a-apple-macos12.0 -file-prefix-map "$PWD=/src" packaging/mac/main.swift packaging/mac/game.swift -o $B/shell-$a; done
rm -rf "$APP"; mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
lipo -create $B/shell-arm64 $B/shell-x86_64 -output "$APP/Contents/MacOS/BSS Hive Lab"
lipo -create dist/build/{aarch64,x86_64}-apple-darwin/release/hive-lab -output "$APP/Contents/MacOS/hive-lab"
strip -x "$APP/Contents/MacOS/BSS Hive Lab" "$APP/Contents/MacOS/hive-lab" 2>/dev/null
cp -R dist/stage/data dist/stage/ui dist/stage/LICENSES.txt "$APP/Contents/Resources/"; cp packaging/icon/icon.icns "$APP/Contents/Resources/"
sed "s/@V@/$V/g" packaging/mac/Info.plist > "$APP/Contents/Info.plist"; plutil -lint "$APP/Contents/Info.plist" >/dev/null
for f in "$APP/Contents/MacOS/"*; do if strings -a "$f" | grep -i -m3 -e "$(basename "$HOME")" -e "$HOME"; then echo "STOP: this computer's name is inside $f"; exit 1; fi; done
# no paid Apple certificate, so macOS asks people to confirm the first start; see sign.sh for why it is still signed
packaging/mac/sign.sh "$APP"
T=$(mktemp -d); ditto "$APP" "$T/BSS Hive Lab.app"; ln -s /Applications "$T/Applications"; cp dist/stage/README.txt "$T/Read me first.txt"; target/release/hive-lab sign-update "$T/BSS Hive Lab.app" mac "$V" packaging/whats-new.txt "$T/.update.json"; D="dist/BSS-Hive-Lab-$V-Mac.dmg"; rm -f "$D"
hdiutil create -quiet -volname "BSS Hive Lab" -srcfolder "$T" -format UDZO "$D"; rm -rf "$T"; ls -lh "$D"; lipo -archs "$APP/Contents/MacOS/hive-lab" "$APP/Contents/MacOS/BSS Hive Lab" 2>/dev/null || true
