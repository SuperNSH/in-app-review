use std::{future::Future, pin::Pin};

use crate::{error::InAppReviewError, options::StoreListingOptions};

pub type BackendFuture<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;

pub type ReviewDone = Box<dyn FnOnce(Result<bool, InAppReviewError>) + Send>;

pub trait Backend: Send + Sync {
    fn is_available(&self) -> BackendFuture<'_, Result<bool, InAppReviewError>>;

    fn start_review(&self, done: ReviewDone) -> Result<(), InAppReviewError>;

    fn store_listing_url(&self, options: &StoreListingOptions) -> Result<String, InAppReviewError>;
}

pub trait UrlOpener: Send + Sync {
    fn open_url(&self, url: &str) -> BackendFuture<'_, Result<(), InAppReviewError>>;
}
