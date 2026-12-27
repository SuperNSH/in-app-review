#!/usr/bin/env bash
set -euo pipefail

apk="$1"
log="$2"
shift 2
package=dev.supernsh.inappreview.e2e

adb uninstall "$package" >/dev/null 2>&1 || true
adb install "$apk"
adb shell setprop debug.checkjni 1
adb logcat -G 4M
adb logcat -c
started="start-$$-$RANDOM"
adb shell log -t e2e "$started"
adb shell monkey -p "$package" -c android.intent.category.LAUNCHER 1
for _ in $(seq 120); do
  adb logcat -d | sed -n "/$started/,\$p" >"$log"
  if grep -q 'E2E done=true' "$log"; then
    break
  fi
  sleep 2
done

grep -E 'E2E |nsh  *:|PlayCore|ReviewService|JNI DETECTED|FATAL EXCEPTION|AndroidRuntime' "$log" || true

if grep -E 'JNI DETECTED ERROR' "$log"; then
  echo "the app broke a JNI rule" >&2
  exit 1
fi
if ! adb shell pidof "$package" >/dev/null; then
  echo "the app is no longer running" >&2
  exit 1
fi
for expected in 'E2E done=true' "$@"; do
  if ! grep -qF -- "$expected" "$log"; then
    echo "missing from the log: $expected" >&2
    exit 1
  fi
done
