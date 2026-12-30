---
title: Rust & TSX API
summary: Public exports of nsh-in-app-review in both languages.
---

## Rust exports (`nsh_in_app_review`)

- **Service:** `InAppReview` with `new(backend, opener)`, `with_quota(backend, opener, quota)`, `is_available`, `request_review` and `open_store_listing(&options)`.
- **Options:** `StoreListingOptions` with `app_store_id`, `microsoft_store_id` and `play_store_package`.
- **Traits:** `Backend` (`is_available`, `start_review`, `store_listing_url`), `UrlOpener` (`open_url`), `QuotaTracker` (`can_request`, `record`, `unrecord`).
- **Types:** `BackendFuture`, `ReviewDone`.
- **Quota:** `MemoryQuotaTracker` with `new`, `with_clock` and `now`.
- **Errors:** `InAppReviewError` (`new`, `with_status`, `kind`, `code`, `status`), `ErrorKind` (`code`, `message`).
- **Test doubles:** `FakeBackend`, `FakeOpener`.
- **TSX bridge:** `NativeInAppReview`, `NativeStoreListingOptions`.

## TSX exports (`"nsh-in-app-review"`)

- **Service:** `InAppReview`, built with `{ backend?, opener?, quota? }`, with `isAvailable`, `requestReview` and `openStoreListing`.
- **Types:** `ReviewBackend`, `UrlOpener`, `StoreListingOptions`, `QuotaTracker`, `MemoryQuotaTracker`.
- **Errors:** `InAppReviewError`, `InAppReviewErrorCode`, `inAppReviewError`, `asInAppReviewError`.
- **Backends:** `rustBackend`, `rustOpener`, `memoryBackend`, `fakeOpener` with types `MemoryBackend`, `MemoryBackendConfig`, `MemoryOpener`, `MemoryOpenerConfig`.
- **Quota:** `memoryQuotaTracker`.

## Subpaths

- `nsh-in-app-review/rust`: `rustBackend`, `rustOpener`.
- `nsh-in-app-review/memory`: `memoryBackend`, `fakeOpener`.

Sources: [tsx/index.ts](https://github.com/SuperNSH/in-app-review/blob/master/tsx/index.ts) and [src/lib.rs](https://github.com/SuperNSH/in-app-review/blob/master/src/lib.rs).
