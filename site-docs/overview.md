---
title: Overview & Installation
summary: Ask iOS and macOS for their in-app review prompt from TSX. Rust apps need their own backend.
---

## What it is

`nsh-in-app-review` asks the operating system to show its review prompt. It has three calls: is a review flow available here, request it, and open the store listing. The names follow Flutter's `in_app_review`.

The system decides whether a prompt appears. `true` from a request means it was handed over without an error. It does not mean the user saw anything.

## Installation

```bash
# TSX
nsh add nsh-in-app-review

# Rust
cargo add nsh-in-app-review
```

TSX imports come from `nsh-in-app-review`, `nsh-in-app-review/rust` and `nsh-in-app-review/memory`.

## Quick start

The built-in prompt is TSX only: `new InAppReview()` uses it. The Rust crate does not give your code its platform backend, so it shows no prompt on its own. You write a `Backend` and a `UrlOpener` and pass them to `InAppReview::new`. The Rust sample takes the finished service as an argument.

```tsx
import { signal, Text, View } from "nsh";
import { asInAppReviewError, InAppReview } from "nsh-in-app-review";

const review = new InAppReview();
const status = signal("not asked");

export function RateButton() {
  const ask = () => {
    review.requestReview().then(
      (handedOver) => status.set(handedOver ? "handed to the OS" : "quota used up"),
      (error: unknown) => status.set(asInAppReviewError(error).code),
    );
  };

  return (
    <View class="flex-1 gap-3 p-4">
      <Text>{status()}</Text>
      <Text role="button" onPress={ask}>Rate this app</Text>
    </View>
  );
}
```

```rust
use nsh_in_app_review::{InAppReview, InAppReviewError};

pub async fn ask(review: &InAppReview) -> Result<bool, InAppReviewError> {
    review.request_review().await
}
```

## Platform support

| Platform | Built-in prompt in TSX |
| --- | --- |
| iOS, macOS | StoreKit `SKStoreReviewController` |
| Android | Google Play In-App Review, does not work yet |
| Windows, Web, Linux | None, `isAvailable` is `false` |

No platform has a built-in store listing. Supply a backend that returns the URL. See [Store listing](/in-app-review/latest/docs/guides/store-listing/).

## Platform setup

- **Android is not a supported target yet.** Nothing works there by default. The prompt code passes the application context to `launchReviewFlow`, which needs an Activity. The built-in TSX backend has no listing URL, and Rust has no built-in backend. If you still build for Android, the app must bundle `com.google.android.play:review`. Without it `isAvailable` answers `false`. To add it, run this in your app's directory with the version you want:

```bash
cargo install nsh-native-deps
nsh-native-deps android add com.google.android.play:review:<version>
```

## Limits

- Do not rely on the Android review prompt. The code passes the application context to `launchReviewFlow`, which needs an Activity. `isAvailable` can still answer `true`.
- No prompt or store page has been opened by this code on a device or emulator. CI compiles the platform bridges.
- With the default TSX backend, `openStoreListing` always fails with `ERR_IN_APP_REVIEW_NOT_AVAILABLE`.
- The built-in quota lives in memory. It starts again from zero when the app restarts, and each `InAppReview` you create has its own count.
- Apple platforms always report the flow as available, because StoreKit has no availability check.

See the [parity notes](https://github.com/SuperNSH/in-app-review/blob/master/docs/parity.md) for the mapping to the Flutter and React Native libraries.
