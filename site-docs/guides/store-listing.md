---
title: Store listing
summary: Send the user to your store page when there is no in-app prompt to show.
---

## How it works

`openStoreListing` asks the backend for a URL and gives it to the opener. The default TSX opener is the host's `openUrl`, and the default backend builds the App Store, Play or Microsoft Store URL from your ids. `StoreListingOptions` takes `appStoreId` / `app_store_id`, `microsoftStoreId` / `microsoft_store_id` and, for the web Google Play listing, `playStorePackage` / `play_store_package`.

If your app's `nsh.json` has a `capabilities` block, its `"openUrl"` entry must allow the listing's scheme: `https`, `itms-apps` or `ms-windows-store`. Without the block, nothing is needed.

```tsx
import { InAppReview } from "nsh-in-app-review";

export function openListing() {
  return new InAppReview().openStoreListing({ appStoreId: "1234567890", microsoftStoreId: "9NBLGGH4R315" });
}
```

## On the web

A browser has no review prompt, so on the web the store listing is the whole feature. `openStoreListing` hands an HTTPS page to `openUrl`, which opens a browser tab or window:

- `appStoreId` opens `https://apps.apple.com/app/id{appStoreId}?action=write-review`, the App Store product page with Apple's write-review parameter. The App Store app acts on the parameter; elsewhere it is the product page.
- `microsoftStoreId` opens `https://www.microsoft.com/store/productId/{microsoftStoreId}`.
- `playStorePackage` opens `https://play.google.com/store/apps/details?id={playStorePackage}`, the Google Play listing. Google documents no link that opens the Play review form directly.

When more than one is set, the first non-blank in the order above wins. With none set, the call fails with `ERR_IN_APP_REVIEW_INVALID_ARGUMENT`. Call `openStoreListing` from a click or tap handler: browsers block a `window.open` that does not follow user input, and a blocked window fails with `ERR_IN_APP_REVIEW_BACKEND`.

```tsx
const review = new InAppReview();

export function openPlayListing() {
  return review.openStoreListing({ playStorePackage: "com.example.app" });
}
```

## Another store

To send users somewhere else, give `InAppReview` a backend with its own URL.

```tsx
import {
  InAppReview,
  inAppReviewError,
  type ReviewBackend,
} from "nsh-in-app-review";
import { rustBackend } from "nsh-in-app-review/rust";

const platformBackend = rustBackend();

const backend: ReviewBackend = {
  isAvailable: () => platformBackend.isAvailable(),
  startReview: () => platformBackend.startReview(),
  storeListingUrl: async ({ appStoreId }) => {
    if (!appStoreId) throw inAppReviewError("ERR_IN_APP_REVIEW_INVALID_ARGUMENT");
    return "https://apps.apple.com/app/id" + appStoreId + "?action=write-review";
  },
};

const review = new InAppReview({ backend });

export function openListing() {
  return review.openStoreListing({ appStoreId: "1234567890" });
}
```

```rust
use std::{future::ready, sync::Arc};

use nsh_in_app_review::{
    Backend, BackendFuture, ErrorKind, InAppReview, InAppReviewError, ReviewDone,
    StoreListingOptions, UrlOpener,
};

pub struct ListingOnly;

impl Backend for ListingOnly {
    fn is_available(&self) -> BackendFuture<'_, Result<bool, InAppReviewError>> {
        Box::pin(ready(Ok(false)))
    }

    fn start_review(&self, _done: ReviewDone) -> Result<(), InAppReviewError> {
        Err(InAppReviewError::new(ErrorKind::NotAvailable))
    }

    fn store_listing_url(
        &self,
        options: &StoreListingOptions,
    ) -> Result<String, InAppReviewError> {
        options
            .app_store_id
            .as_deref()
            .map(|id| format!("https://apps.apple.com/app/id{id}?action=write-review"))
            .ok_or_else(|| InAppReviewError::new(ErrorKind::InvalidArgument))
    }
}

pub struct HostOpener;

impl UrlOpener for HostOpener {
    fn open_url(&self, url: &str) -> BackendFuture<'_, Result<(), InAppReviewError>> {
        let answer = nsh_core::element::open_url(url.to_owned());
        Box::pin(async move {
            answer
                .await
                .then_some(())
                .ok_or_else(|| InAppReviewError::new(ErrorKind::Backend))
        })
    }
}

pub async fn open_listing() -> Result<(), InAppReviewError> {
    let review = InAppReview::new(Arc::new(ListingOnly), Arc::new(HostOpener));
    let options = StoreListingOptions {
        app_store_id: Some("1234567890".to_owned()),
        ..StoreListingOptions::default()
    };
    review.open_store_listing(&options).await
}
```

The Rust sample needs `nsh-core` as a direct dependency of your crate.
