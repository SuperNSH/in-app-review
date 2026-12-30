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
            return Ok(format!(
                "https://apps.apple.com/app/id{id}?action=write-review"
            ));
        }
        if let Some(id) = non_blank(options.microsoft_store_id.as_deref()) {
            return Ok(format!("https://www.microsoft.com/store/productId/{id}"));
        }
        if let Some(package) = non_blank(options.play_store_package.as_deref()) {
            return Ok(format!(
                "https://play.google.com/store/apps/details?id={package}"
            ));
        }
        Err(InAppReviewError::new(ErrorKind::InvalidArgument))
    }
}

fn non_blank(id: Option<&str>) -> Option<&str> {
    let id = id?.trim();
    (!id.is_empty()).then_some(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options(
        app_store_id: Option<&str>,
        microsoft_store_id: Option<&str>,
        play_store_package: Option<&str>,
    ) -> StoreListingOptions {
        StoreListingOptions {
            app_store_id: app_store_id.map(str::to_owned),
            microsoft_store_id: microsoft_store_id.map(str::to_owned),
            play_store_package: play_store_package.map(str::to_owned),
        }
    }

    #[test]
    fn web_has_no_review_flow() {
        let available = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(NativeBackend.is_available());
        assert_eq!(available, Ok(false));
        let refused = NativeBackend.start_review(Box::new(|_| {})).unwrap_err();
        assert_eq!(refused.kind(), ErrorKind::NotAvailable);
    }

    #[test]
    fn web_store_listing_builds_store_pages() {
        assert_eq!(
            NativeBackend
                .store_listing_url(&options(Some(" 123456789 "), None, None))
                .unwrap(),
            "https://apps.apple.com/app/id123456789?action=write-review"
        );
        assert_eq!(
            NativeBackend
                .store_listing_url(&options(None, Some("9NBLGGH42NBS"), None))
                .unwrap(),
            "https://www.microsoft.com/store/productId/9NBLGGH42NBS"
        );
        assert_eq!(
            NativeBackend
                .store_listing_url(&options(None, None, Some("com.example.app")))
                .unwrap(),
            "https://play.google.com/store/apps/details?id=com.example.app"
        );
    }

    #[test]
    fn web_store_listing_prefers_apple_then_microsoft_then_play() {
        assert_eq!(
            NativeBackend
                .store_listing_url(&options(
                    Some("123456789"),
                    Some("9NBLGGH42NBS"),
                    Some("com.example.app")
                ))
                .unwrap(),
            "https://apps.apple.com/app/id123456789?action=write-review"
        );
        assert_eq!(
            NativeBackend
                .store_listing_url(&options(
                    None,
                    Some("9NBLGGH42NBS"),
                    Some("com.example.app")
                ))
                .unwrap(),
            "https://www.microsoft.com/store/productId/9NBLGGH42NBS"
        );
    }

    #[test]
    fn web_store_listing_rejects_missing_or_blank_ids() {
        for blank in [
            options(None, None, None),
            options(Some("  "), Some("\t"), Some("\n")),
        ] {
            let refused = NativeBackend.store_listing_url(&blank).unwrap_err();
            assert_eq!(refused.kind(), ErrorKind::InvalidArgument);
        }
        assert_eq!(
            NativeBackend
                .store_listing_url(&options(Some(" "), None, Some("com.example.app")))
                .unwrap(),
            "https://play.google.com/store/apps/details?id=com.example.app"
        );
    }
}
