use std::sync::{Arc, LazyLock};

use nsh_core::prelude::*;

use crate::{
    InAppReview, StoreListingOptions,
    backend::{BackendFuture, UrlOpener},
    error::{ErrorKind, InAppReviewError},
    platform::native_backend,
};

#[derive(JsObject, Clone, Debug, Default)]
pub struct NativeStoreListingOptions {
    pub app_store_id: Option<String>,
    pub microsoft_store_id: Option<String>,
    pub play_store_package: Option<String>,
}

#[class]
pub struct NativeInAppReview {
    review: InAppReview,
}

struct HostOpener;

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

static REVIEW: LazyLock<InAppReview> =
    LazyLock::new(|| InAppReview::new(native_backend(), Arc::new(HostOpener)));

impl InAppReview {
    pub fn native() -> Self {
        REVIEW.clone()
    }
}

#[class]
impl NativeInAppReview {
    pub fn new() -> NativeInAppReview {
        NativeInAppReview {
            review: InAppReview::native(),
        }
    }

    pub async fn is_available(this: Instance<Self>) -> Result<bool, JsError> {
        let review = this.with(|native| native.review.clone());
        review.is_available().await.map_err(into_js)
    }

    pub async fn request_review(this: Instance<Self>) -> Result<bool, JsError> {
        let review = this.with(|native| native.review.clone());
        review.request_review().await.map_err(into_js)
    }

    pub async fn open_store_listing(
        this: Instance<Self>,
        options: Option<NativeStoreListingOptions>,
    ) -> Result<(), JsError> {
        let review = this.with(|native| native.review.clone());
        review
            .open_store_listing(&listing_options(options))
            .await
            .map_err(into_js)
    }

    pub async fn store_listing_url(
        this: Instance<Self>,
        options: Option<NativeStoreListingOptions>,
    ) -> Result<String, JsError> {
        let review = this.with(|native| native.review.clone());
        review
            .store_listing_url(&listing_options(options))
            .map_err(into_js)
    }
}

fn listing_options(options: Option<NativeStoreListingOptions>) -> StoreListingOptions {
    let options = options.unwrap_or_default();
    StoreListingOptions {
        app_store_id: options.app_store_id,
        microsoft_store_id: options.microsoft_store_id,
        play_store_package: options.play_store_package,
    }
}

impl Default for NativeInAppReview {
    fn default() -> Self {
        Self::new()
    }
}

fn into_js(error: InAppReviewError) -> JsError {
    JsError::Error(error.kind().message().to_owned()).with_code(error.code())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_native_instance_shares_one_flow_and_quota() {
        let first = NativeInAppReview::new();
        let second = NativeInAppReview::new();
        assert!(first.review.shares_state_with(&second.review));
        assert!(first.review.shares_state_with(&InAppReview::native()));
    }
}
