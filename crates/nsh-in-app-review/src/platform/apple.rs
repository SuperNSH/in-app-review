use std::future::ready;

use crate::{
    backend::{Backend, BackendFuture, ReviewDone},
    error::{ErrorKind, InAppReviewError},
    options::StoreListingOptions,
};

pub(crate) struct NativeBackend;

#[allow(deprecated)]
fn request_review() {
    unsafe { objc2_store_kit::SKStoreReviewController::requestReview() };
}

impl Backend for NativeBackend {
    fn is_available(&self) -> BackendFuture<'_, Result<bool, InAppReviewError>> {
        Box::pin(ready(Ok::<bool, InAppReviewError>(true)))
    }

    fn start_review(&self, done: ReviewDone) -> Result<(), InAppReviewError> {
        request_review();
        done(Ok(true));
        Ok(())
    }

    fn store_listing_url(&self, options: &StoreListingOptions) -> Result<String, InAppReviewError> {
        let id = options
            .app_store_id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .ok_or_else(|| InAppReviewError::new(ErrorKind::InvalidArgument))?;
        Ok(format!(
            "itms-apps://itunes.apple.com/app/id{id}?action=write-review"
        ))
    }
}
