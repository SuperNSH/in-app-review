#!/usr/bin/env bash
set -euo pipefail

out="$1"
here="$(dirname "$0")"
listing='E2E listing=https://play.google.com/store/apps/details?id=dev.supernsh.inappreview.e2e'
missing='com.google.android.play:review is not in the app'
refused='=ERR_IN_APP_REVIEW_NOT_AVAILABLE'

"$here/e2e-android.sh" "$out"/missing/*.apk "$out/missing.log" \
  'E2E available=false' "E2E request1$refused" "E2E request4$refused" "$listing" "$missing"

"$here/e2e-android.sh" "$out"/play/*.apk "$out/play.log" \
  'E2E available=false' "E2E request1$refused" "E2E request4$refused" "$listing" \
  'Play in-app review failed: com.google.android.play.core.review.ReviewException'
if grep -qF "$missing" "$out/play.log"; then
  echo "the Play library did not reach the app" >&2
  exit 1
fi

"$here/e2e-android.sh" "$out"/fake/*.apk "$out/fake.log" \
  'E2E available=true' 'E2E request1=true' 'E2E request2=true' 'E2E request3=true' \
  'E2E request4=false' "$listing"
