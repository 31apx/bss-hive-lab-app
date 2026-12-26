#!/bin/bash
# Builds "BSS Hive Lab.exe" (64-bit Windows 10/11) on a Mac and zips it with its files, into dist/. Needs once:
#   python3 -m venv .tools/venv && .tools/venv/bin/pip install ziglang cargo-zigbuild && rustup target add x86_64-pc-windows-gnu
set -euo pipefail
cd "$(dirname "$0")/.."; V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1); export PATH="$PWD/.tools/venv/bin:$PATH"; T=x86_64-pc-windows-gnu; mkdir -p dist/win
cargo build --release -p hive-lab # the version that signs the files for the update button
[[ -f dist/stage/README.txt ]] || { (cd ui && npx vite build >/dev/null); python3 packaging/stage.py dist/stage; }
sed -e "s/@V@/$V/" -e "s/@C@/${V//./,},0/" packaging/windows/app.rc > packaging/windows/.app.rc; (cd packaging/windows && python3 -m ziglang rc /:auto-includes none /fo "$OLDPWD/dist/win/app.res" .app.rc); rm packaging/windows/.app.rc; export HIVE_LAB_RES="$PWD/dist/win/app.res"
export RUSTFLAGS="--remap-path-prefix=$HOME/.cargo=/cargo --remap-path-prefix=$PWD=/src --remap-path-prefix=$HOME=/home"
cargo zigbuild --release -p hive-lab --features packaged --target $T --target-dir dist/build
P="dist/win/BSS Hive Lab"; rm -rf "$P"; mkdir -p "$P"; cp dist/build/$T/release/hive-lab.exe "$P/BSS Hive Lab.exe"; cp -R dist/stage/data dist/stage/ui dist/stage/LICENSES.txt "$P/"; sed 's/$/'$'\r''/' dist/stage/README.txt > "$P/Read me first.txt"
if strings -a "$P/BSS Hive Lab.exe" | grep -i -m3 -e "$(basename "$HOME")" -e "$HOME"; then echo "STOP: this computer's name is inside the program"; exit 1; fi
target/release/hive-lab sign-update "$P" windows "$V" packaging/whats-new.txt "$P/update.json"
Z="dist/BSS-Hive-Lab-$V-Windows.zip"; rm -f "$Z"; (cd dist/win && zip -qr -X "../../$Z" "BSS Hive Lab" -x '*.DS_Store'); ls -lh "$Z"; file "$P/BSS Hive Lab.exe"
