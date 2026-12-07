#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

version=$(cargo metadata --no-deps --format-version 1 | jq -er '.packages[] | select(.name == "nsh-in-app-review") | .version')
package=$PWD/target/package/nsh-in-app-review-$version
if [ ! -d "$package" ]; then
  [ -f "$package.crate" ] || { echo "missing $package.crate; run scripts/publish-crates.sh verify first" >&2; exit 1; }
  tar xzf "$package.crate" -C target/package
fi

app=$(mktemp -d)
trap 'rm -rf "$app"' EXIT
cd "$app"
echo '{ "name": "consumer", "id": "dev.supernsh.consumer", "entry": "App.tsx" }' > nsh.json
cat > App.tsx <<'TSX'
import { mount, Text } from "nsh";
import { fakeOpener, InAppReview } from "nsh-in-app-review";
import { memoryBackend } from "nsh-in-app-review/memory";
import { rustBackend } from "nsh-in-app-review/rust";

const review = new InAppReview({ backend: memoryBackend(), opener: fakeOpener() });
const label = `${typeof review.requestReview}:${typeof rustBackend}`;

mount(() => <Text>{label}</Text>);
TSX
nsh init .
nsh add --path "$package"
nsh check
grep -q 'isAvailable(): Promise<boolean>' .nsh/types/nsh-in-app-review/native.d.ts
grep -q 'requestReview(): Promise<boolean>' .nsh/types/nsh-in-app-review/native.d.ts
grep -q 'openStoreListing(options?: NativeStoreListingOptions | null): Promise<void>' .nsh/types/nsh-in-app-review/native.d.ts
nsh build
sed -i.bak 's/rustBackend/rustBackendd/g' App.tsx
if nsh check > check.log 2>&1; then echo "nsh check accepted a misspelled import" >&2; exit 1; fi
grep -q "rustBackendd" check.log
