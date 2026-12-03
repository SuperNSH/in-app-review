use std::future::ready;

use crate::{
    backend::{Backend, BackendFuture, ReviewDone},
    error::{ErrorKind, InAppReviewError},
    options::StoreListingOptions,
};

pub(crate) struct NativeBackend;

impl Backend for NativeBackend {
    fn is_available(&self) -> BackendFuture<'_, Result<bool, InAppReviewError>> {
        Box::pin(ready(Ok::<bool, InAppReviewError>(false)))
    }

    fn start_review(&self, _done: ReviewDone) -> Result<(), InAppReviewError> {
        Err(InAppReviewError::new(ErrorKind::NotAvailable))
    }

    fn store_listing_url(&self, options: &StoreListingOptions) -> Result<String, InAppReviewError> {
        if let Some(id) = non_blank(options.app_store_id.as_deref()) {
            return Ok(format!("https://apps.apple.com/app/id{id}"));
        }
        if let Some(id) = non_blank(options.microsoft_store_id.as_deref()) {
            return Ok(format!("https://www.microsoft.com/store/productId/{id}"));
        }
        Err(InAppReviewError::new(ErrorKind::InvalidArgument))
    }
}

fn non_blank(id: Option<&str>) -> Option<&str> {
    let id = id?.trim();
    (!id.is_empty()).then_some(id)
}
