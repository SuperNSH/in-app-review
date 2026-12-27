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

    fn store_listing_url(
        &self,
        _options: &StoreListingOptions,
    ) -> Result<String, InAppReviewError> {
        Err(InAppReviewError::new(ErrorKind::NotAvailable))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_has_no_review_flow_or_store() {
        let available = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(NativeBackend.is_available());
        assert_eq!(available, Ok(false));
        let refused = NativeBackend.start_review(Box::new(|_| {})).unwrap_err();
        assert_eq!(refused.kind(), ErrorKind::NotAvailable);
        assert_eq!(
            NativeBackend
                .store_listing_url(&StoreListingOptions::default())
                .unwrap_err()
                .kind(),
            ErrorKind::NotAvailable
        );
    }
}
