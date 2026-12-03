use std::sync::Arc;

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

#[class]
impl NativeInAppReview {
    pub fn new() -> NativeInAppReview {
        NativeInAppReview {
            review: InAppReview::new(native_backend(), Arc::new(HostOpener)),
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
        let options = options.unwrap_or_default();
        let options = StoreListingOptions {
            app_store_id: options.app_store_id,
            microsoft_store_id: options.microsoft_store_id,
        };
        review.open_store_listing(&options).await.map_err(into_js)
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
