#!/usr/bin/env bash
set -euo pipefail

out="$1"
bundle=dev.supernsh.inappreview.e2e
expected=(
  'E2E available=true'
  'E2E listing=itms-apps://itunes.apple.com/app/id1234567890?action=write-review'
  'E2E request1=true'
  'E2E request2=true'
  'E2E request3=true'
  'E2E request4=false'
  'E2E done=true'
)

await_done() {
  for _ in $(seq 120); do
    if grep -q 'E2E done=true' "$1"; then
      break
    fi
    sleep 2
  done
  cat "$1"
}

check() {
  for line in "${expected[@]}"; do
    if ! grep -qF -- "$line" "$1"; then
      echo "missing from the log: $line" >&2
      exit 1
    fi
  done
}

echo "--- macOS"
apps=("$out"/macos/*.app)
binary=$(/usr/libexec/PlistBuddy -c 'Print CFBundleExecutable' "${apps[0]}/Contents/Info.plist")
"${apps[0]}/Contents/MacOS/$binary" >"$out/macos.log" 2>&1 &
app=$!
await_done "$out/macos.log"
if ! kill "$app"; then
  echo "the app is no longer running" >&2
  exit 1
fi
check "$out/macos.log"

echo "--- iOS simulator"
device=$(xcrun simctl list devices available --json |
  jq -r '[.devices | to_entries[] | select(.key | test("SimRuntime.iOS")) | .value[] | select(.name | startswith("iPhone"))] | last | .udid')
xcrun simctl boot "$device"
xcrun simctl bootstatus "$device" -b
apps=("$out"/ios/*.app)
xcrun simctl install "$device" "${apps[0]}"
xcrun simctl launch --console-pty "$device" "$bundle" >"$out/ios.log" 2>&1 &
await_done "$out/ios.log"
xcrun simctl terminate "$device" "$bundle"
check "$out/ios.log"
