# nsh-in-app-review

Request the native in-app review prompt on iOS, macOS, Android and Windows, with a store-listing fallback, for [Native Shell](https://nsh.dev) apps in Rust and in TSX. The surface follows Flutter's [`in_app_review`](https://pub.dev/packages/in_app_review) and React Native's [`react-native-in-app-review`](https://github.com/MinaSamir11/react-native-in-app-review).

What it does:

- Reports whether an OS review flow exists here: Android asks the Play service, Windows answers true in a packaged (MSIX) app, Apple platforms always answer true because StoreKit has no availability check, and Linux and web answer false.
- Requests the flow, one at a time, with a client-side quota of three requests per rolling 365 days.
- Builds and opens the platform store listing through the embedding's URL opener.
- Reports failures with stable codes such as `ERR_IN_APP_REVIEW_NOT_AVAILABLE` or `ERR_IN_APP_REVIEW_IN_PROGRESS`.
- Answers `true` only for "handed over, no error" — never for "the OS showed the prompt". StoreKit has no callback, and Android's Play task finishes the same way whether the user completed or dismissed it. Windows alone says the user closed its dialog, as `ERR_IN_APP_REVIEW_CANCELLED`.

`docs/parity.md` lists each reference API and what it does here. `docs/decisions.md` says why each choice was made.

## Install

In the app's directory:

```sh
nsh add nsh-in-app-review
```

Needs NSH 0.11.1 or later.

The TSX imports are `nsh-in-app-review`, `nsh-in-app-review/rust` and `nsh-in-app-review/memory`.

## Try the demo

The demo in `examples/demo` shows the OS review flow on this device and the same API over a scripted in-memory backend, so the whole flow stays visible on every platform. Open it on the web at https://supernsh.github.io/in-app-review/, or download a build of the latest `master`:

| Platform | Download |
|---|---|
| macOS (Apple silicon) | [in-app-review-demo-macos-arm64.zip](https://github.com/SuperNSH/in-app-review/releases/latest/download/in-app-review-demo-macos-arm64.zip) |
| macOS (Intel) | [in-app-review-demo-macos-x86_64.zip](https://github.com/SuperNSH/in-app-review/releases/latest/download/in-app-review-demo-macos-x86_64.zip) |
| Linux x86_64 | [in-app-review-demo-linux-x86_64.tar.gz](https://github.com/SuperNSH/in-app-review/releases/latest/download/in-app-review-demo-linux-x86_64.tar.gz) |
| Linux arm64 | [in-app-review-demo-linux-arm64.tar.gz](https://github.com/SuperNSH/in-app-review/releases/latest/download/in-app-review-demo-linux-arm64.tar.gz) |
| Windows x86_64 | [in-app-review-demo-windows-x86_64.zip](https://github.com/SuperNSH/in-app-review/releases/latest/download/in-app-review-demo-windows-x86_64.zip) |
| Windows arm64 | [in-app-review-demo-windows-arm64.zip](https://github.com/SuperNSH/in-app-review/releases/latest/download/in-app-review-demo-windows-arm64.zip) |
| iOS simulator | [in-app-review-demo-ios-simulator.zip](https://github.com/SuperNSH/in-app-review/releases/latest/download/in-app-review-demo-ios-simulator.zip) |
| Android (arm64) | [in-app-review-demo-android.apk](https://github.com/SuperNSH/in-app-review/releases/latest/download/in-app-review-demo-android.apk) |
| Web (static site) | [in-app-review-demo-web.tar.gz](https://github.com/SuperNSH/in-app-review/releases/latest/download/in-app-review-demo-web.tar.gz) |

- **macOS:** the app is signed ad hoc, not notarized, and needs macOS 14 or later. Clear the browser quarantine before opening it: `xattr -dr com.apple.quarantine <the unzipped .app>`.
- **iOS simulator:** an arm64 simulator build, so it needs Xcode with an iOS simulator runtime on an Apple silicon Mac. Unzip and install it on a booted simulator with `xcrun simctl install booted <the unzipped .app>`, or drag the `.app` onto the simulator window.

## Install and use it in Rust

Add the crate to `Cargo.toml`:

```toml
[dependencies]
nsh-in-app-review = "0.6"
```

The service takes a `Backend` and a `UrlOpener` from the embedding. The NSH native module wires the platform backend and the host opener; a plain Rust embedding supplies its own.

```rust
use nsh_in_app_review::{InAppReview, StoreListingOptions};

async fn ask(review: &InAppReview) -> Result<bool, nsh_in_app_review::InAppReviewError> {
    if !review.is_available().await? {
        return Ok(false);
    }
    review.request_review().await
}

async fn open(review: &InAppReview, app_store_id: &str) -> Result<(), nsh_in_app_review::InAppReviewError> {
    let options = StoreListingOptions {
        app_store_id: Some(app_store_id.to_owned()),
        ..StoreListingOptions::default()
    };
    review.open_store_listing(&options).await
}
```

Match on `error.code()` for the five cases an app handles. `FakeBackend` and `FakeOpener` are the test doubles; `MemoryQuotaTracker` is the default quota. `InAppReview::with_quota` replaces it.

## Install and use it in TSX

After `nsh add nsh-in-app-review`, import as below. From a local checkout instead, add a path dependency in the app's `nsh.json`:

```json
{
  "name": "My app",
  "id": "com.example.app",
  "version": "0.1.0",
  "build": 1,
  "entry": "App.tsx",
  "dependencies": {
    "nsh-in-app-review": { "path": "path/to/in-app-review" }
  }
}
```

```tsx
import { InAppReview, asInAppReviewError } from "nsh-in-app-review";

const review = new InAppReview();

review.requestReview().then(
  (handedOver) => console.log(handedOver ? "handed to the OS" : "the quota refused"),
  (error: unknown) => console.log(asInAppReviewError(error).code),
);
```

The default TSX backend is the platform review flow and store listing. `memoryBackend()` and `fakeOpener()` from `nsh-in-app-review/memory` replace both in tests and demos. An app with a `capabilities` block in `nsh.json` needs `"openUrl"` to allow the listing's scheme: `https`, `itms-apps` or `ms-windows-store`.

`examples/demo` shows both paths. `examples/tsx-app` holds the TSX example and `nsh test` suite, and `examples/rust-app` holds the Rust example and headless test.

## Platforms

| Platform | Review prompt | Store listing |
|---|---|---|
| iOS, macOS | StoreKit `SKStoreReviewController` through `objc2-store-kit` | `itms-apps://` listing through the embedding's opener; needs `app_store_id` |
| Android | Google Play In-App Review over JNI; the app adds `com.google.android.play:review` (below) | Play listing of the app's package id |
| Windows, packaged | `Windows.Services.Store` `StoreContext.RequestRateAndReviewAppAsync` | Microsoft Store listing; needs `microsoft_store_id` |
| Windows, unpackaged | none; `is_available` is false | the same listing |
| Linux | none; `is_available` is false | none; `ERR_IN_APP_REVIEW_NOT_AVAILABLE` |
| Web | none; `is_available` is false | Apple, Microsoft or Google Play store page through the embedding's opener; needs `app_store_id`, `microsoft_store_id` or `play_store_package` |

### Android

NSH resolves no Maven dependencies, and Google's [terms](https://developer.android.com/guide/playcore#license) keep this crate from shipping the library, so run this once in the app's directory and commit the result:

```sh
cargo install nsh-native-deps
nsh-native-deps android add com.google.android.play:review:2.0.2
```

Without it, or without a Play Store, `isAvailable` answers `false`. Play shows the dialog only to an account that installed the app from Play, so [test from an internal test track](https://developer.android.com/guide/playcore/in-app-review/test). `nsh test --target android` does not include the app's libraries. For your own tests, the Cargo feature `fake-review-manager` swaps in Play's fake, which shows nothing and succeeds; never ship it.

### Windows

The dialog needs a packaged app (`nsh package --target windows --format msix`). It answers `true` when the user submits, `ERR_IN_APP_REVIEW_CANCELLED` when they close it, and `ERR_IN_APP_REVIEW_BACKEND` when the Store reports an error; Microsoft does not support it in an [elevated app](https://learn.microsoft.com/en-us/uwp/api/windows.services.store.storecontext.requestrateandreviewappasync). Unpackaged apps have no dialog: open the store listing instead.

Linux and web have no OS review prompt: no [XDG desktop portal](https://flatpak.github.io/xdg-desktop-portal/docs/api-reference.html) or Web API offers one.

On web, `open_store_listing` / `openStoreListing` builds an HTTPS page for the host's `openUrl`: `https://apps.apple.com/app/id{app_store_id}?action=write-review` (the App Store product page with Apple's write-review parameter, which only the App Store app acts on), `https://www.microsoft.com/store/productId/{microsoft_store_id}`, or `https://play.google.com/store/apps/details?id={play_store_package}`. The first non-blank id in that order wins, and none set is `ERR_IN_APP_REVIEW_INVALID_ARGUMENT`. Call it from a click or tap handler: browsers block a `window.open` that does not follow user input, and a blocked window fails with `ERR_IN_APP_REVIEW_BACKEND`.

Limits:

- **The prompt may show nothing.** The OS decides. `requestReview` resolving `true` means the request was handed over, not that a prompt appeared.
- **One flow at a time.** A second call while one runs rejects `ERR_IN_APP_REVIEW_IN_PROGRESS`.
- **The quota is client-side.** Three requests per rolling 365 days, shared by every `InAppReview` on the platform backend and kept in memory; the fourth answers `false` without touching the OS. Google's and Microsoft's own limits are invisible to the app.
- **Builds and passes tests in CI. Not yet tried on a real device.** No store account is involved, so no run has seen a review dialog.

## Layout

- `src/`: the Rust crate and native module — service, quota, errors, traits, fakes, and the platform bridges under `src/platform/`.
- `tsx/`: the TypeScript module (`index.ts`, `review.ts`, `errors.ts`, `options.ts`, `quota.ts`, `backend.ts`, `rust.ts`, `memory.ts`).
- `tests/`: Rust integration tests.
- `examples/demo/`: NSH demo app packaged for all nine targets.
- `examples/tsx-app/`: TSX example and pure `nsh test` suite.
- `examples/rust-app/`: Rust example and `nsh_testing::Headless` test.
- `examples/e2e/`: the app CI runs end to end.
- `docs/`: `brief.md`, `goals.md`, `decisions.md`, `parity.md`.

## What CI does, and what it does not

CI runs on every push to `master` and on pull requests:

- **Format**: `cargo fmt --all -- --check` for the root crate and `examples/rust-app`.
- **Rust** on Linux, macOS and Windows: Clippy with `-D warnings` over all targets and the test suite for `nsh-in-app-review` and `examples/rust-app`.
- **Package**: `scripts/publish-crates.sh verify` and `scripts/check-nsh-add.sh`, which installs the packaged `.crate` into a fresh TSX app with `nsh add --path` and checks all three exports.
- **Cross-check** for iOS, the iOS simulator, Android and wasm: Clippy for each target, which compiles each platform's code. The two iOS targets run in the macOS Rust job.
- **TypeScript**: `nsh check`, `nsh build` with no warnings, and `nsh test` in `examples/tsx-app`, plus `nsh check` in `examples/demo` and `examples/e2e`.
- **End to end**: `examples/e2e` runs on Android emulators, and on Windows unpackaged and as MSIX.
- **Demo**, on `master` only (or manual dispatch with `demo: true`): `examples/demo` is packaged for macOS, Linux and Windows (x86_64 and arm64), the iOS simulator, Android and web, and the `latest` release is replaced with those nine builds. The six that need no Mac are published first; the Apple ones follow.
- **Pages**, on `master` only: the demo's web build is deployed to GitHub Pages at https://supernsh.github.io/in-app-review/.

CI has no store account, opens no store page and never sees a review dialog. It compiles the Apple bridge and does not run its review request.

## Development

Nothing builds on a developer's machine. Compile, test and package in CI, and read the results with `gh run`. `cargo fmt` is the only local command the repo expects.

## License

MIT, as in [LICENSE](LICENSE).
