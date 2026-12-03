mod backend;
mod error;
mod fake;
mod native;
mod options;
mod platform;
mod quota;
mod review;

use nsh_core::prelude::*;

pub use backend::{Backend, BackendFuture, ReviewDone, UrlOpener};
pub use error::{ErrorKind, InAppReviewError};
pub use fake::{FakeBackend, FakeOpener};
pub use native::{NativeInAppReview, NativeStoreListingOptions};
pub use options::StoreListingOptions;
pub use quota::{MemoryQuotaTracker, QuotaTracker};
pub use review::InAppReview;

#[native_module("nsh-in-app-review/native")]
fn native(registry: &mut Registry) {
    registry.class::<NativeInAppReview>();
}
