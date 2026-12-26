#!/bin/bash
# Signs the app with one fixed certificate, so macOS sees every version as the same app and keeps its permissions after an update.
# The certificate is self-made and free: it does not replace a paid Apple one, so the first start still has to be confirmed.
# It lives next to the update key, outside the project. Never lose, commit or share it: with a new one, everyone has to allow the app again.
set -euo pipefail
APP="$1"; D="${HIVE_LAB_KEYS:-$HOME/.config/bss-hive-lab}"; K="$D/mac-sign.key"; C="$D/mac-sign.crt"; T=$(mktemp -d); KC="$T/sign.keychain-db"; P=$(/usr/bin/openssl rand -hex 16)
trap 'security delete-keychain "$KC" 2>/dev/null || true; rm -rf "$T"' EXIT; umask 077
if [[ ! -f $K && ! -f $C ]]; then
  printf '[req]\ndistinguished_name=d\nx509_extensions=x\nprompt=no\n[d]\nCN=BSS Hive Lab\n[x]\nbasicConstraints=critical,CA:false\nkeyUsage=critical,digitalSignature\nextendedKeyUsage=critical,codeSigning\n' > "$T/c"
  /usr/bin/openssl req -x509 -newkey rsa:2048 -nodes -sha256 -days 9125 -config "$T/c" -keyout "$K" -out "$C" 2>/dev/null; echo "made a new signing certificate in $D"
fi
/usr/bin/openssl pkcs12 -export -inkey "$K" -in "$C" -out "$T/p12" -passout "pass:$P" -name "BSS Hive Lab"
# a keychain only for this one signature, deleted right after; the person's own keychains are not touched
# (codesign only looks in the keychain list of the home folder, so these commands get an empty home folder with a list of their own)
mkdir -p "$T/Library/Preferences" "$T/Library/Keychains"; export HOME="$T"
security create-keychain -p "$P" "$KC"; security unlock-keychain -p "$P" "$KC"; security import "$T/p12" -f pkcs12 -k "$KC" -P "$P" -T /usr/bin/codesign >/dev/null; security list-keychains -d user -s "$KC"; security set-key-partition-list -S apple-tool:,apple: -s -k "$P" "$KC" >/dev/null 2>&1
H=$(/usr/bin/openssl x509 -in "$C" -noout -fingerprint -sha1 | sed 's/.*=//; s/://g')
codesign --force --timestamp=none --keychain "$KC" --sign "$H" --identifier app.bss-hive-lab.server "$APP/Contents/MacOS/hive-lab"; codesign --force --timestamp=none --keychain "$KC" --sign "$H" "$APP"
codesign --verify --deep --strict "$APP"; codesign -d -r- "$APP" 2>&1 | grep -q 'identifier "app.bss-hive-lab" and certificate' || { echo "STOP: the signature is still tied to one version"; exit 1; }
