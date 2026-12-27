---
title: Store listing
summary: Send the user to your store page when there is no in-app prompt to show.
---

## How it works

`openStoreListing` asks the backend for a URL and gives it to the opener. The default TSX opener is the host's `openUrl`, and the default backend builds the platform's URL:

| Platform | URL | Needs |
| --- | --- | --- |
| iOS, macOS | `itms-apps://itunes.apple.com/app/id…?action=write-review` | `appStoreId` |
| Android | `https://play.google.com/store/apps/details?id=…` with the app's package id | nothing |
| Windows | `ms-windows-store://pdp/?ProductId=…` | `microsoftStoreId` |
| Web | the Apple page, else the Microsoft one | either id |
| Linux | none: `ERR_IN_APP_REVIEW_NOT_AVAILABLE` | |

```tsx
import { InAppReview } from "nsh-in-app-review";

export function openListing() {
  return new InAppReview().openStoreListing({ appStoreId: "1234567890", microsoftStoreId: "9NBLGGH4R315" });
}
```

If your app's `nsh.json` has a `capabilities` block, its `"openUrl"` entry must allow the listing's scheme: `https`, `itms-apps` or `ms-windows-store`. Without the block, nothing is needed.

## Another store

To send users somewhere else, give `InAppReview` a backend with its own URL. The Rust side takes `StoreListingOptions` with `app_store_id` and `microsoft_store_id`.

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

The samples under "Another store" link to the App Store only.
