---
title: Overview & Installation
summary: Ask iOS, macOS, Android and Windows for their in-app review prompt from TSX. Rust apps need their own backend.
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
| Android | Google Play In-App Review, once the app adds Google's library |
| Windows, packaged (MSIX) | `StoreContext.RequestRateAndReviewAppAsync` |
| Windows, unpackaged | None, `isAvailable` is `false` |
| Web, Linux | None, `isAvailable` is `false` |

Linux and web have no OS review prompt to call: no [XDG desktop portal](https://flatpak.github.io/xdg-desktop-portal/docs/api-reference.html) and no [Web API](https://developer.mozilla.org/en-US/docs/Web/API) offers one. The store listing is built in: see [Store listing](/in-app-review/latest/docs/guides/store-listing/).

## Platform setup

### Android

NSH resolves no Maven dependencies. Add Google's library once, in your app's directory, and commit the result:

```bash
cargo install nsh-native-deps
nsh-native-deps android add com.google.android.play:review:2.0.2
```

Without it `isAvailable` answers `false` and logcat says what to add. It is `false` with no Play Store too. Play shows the dialog only to an account that installed the app from Play, so [test from an internal test track](https://developer.android.com/guide/playcore/in-app-review/test). `nsh test --target android` runs apps without their `nsh.json` libraries, so the flow is unavailable there.

### Windows

Build with `nsh package --target windows --format msix` and publish to the Microsoft Store. The dialog answers `true` when the user submits, `ERR_IN_APP_REVIEW_CANCELLED` when they close it, and `ERR_IN_APP_REVIEW_BACKEND` when the Store reports an error. Microsoft does not support it in an [elevated app](https://learn.microsoft.com/en-us/uwp/api/windows.services.store.storecontext.requestrateandreviewappasync).

The folder and installer builds have no package identity. There `isAvailable` is `false`; open the store listing instead.

## Limits

- Builds and passes tests in CI. Not yet tried on a real device. No run has seen a review dialog.
- The built-in quota lives in memory and starts again from zero when the app restarts. Every `InAppReview` on the platform backend shares it.
- Apple platforms always report the flow as available, because StoreKit has no availability check.

See the [parity notes](https://github.com/SuperNSH/in-app-review/blob/master/docs/parity.md) for the mapping to the Flutter and React Native libraries.
