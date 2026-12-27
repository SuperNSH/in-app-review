use std::future::ready;

use nsh_core::element::spawn;
use objc2::MainThreadMarker;

use super::outcome::{Finish, on_ui};
use crate::{
    backend::{Backend, BackendFuture, ReviewDone},
    error::{ErrorKind, InAppReviewError},
    options::StoreListingOptions,
};

pub(crate) struct NativeBackend;

fn cancelled(reason: &str) -> InAppReviewError {
    log::warn!("{reason}");
    InAppReviewError::new(ErrorKind::Cancelled)
}

fn ask() -> Result<bool, InAppReviewError> {
    match MainThreadMarker::new() {
        Some(marker) => show(marker),
        None => Err(cancelled("no main thread can show the review prompt")),
    }
}

#[cfg(target_os = "ios")]
#[allow(deprecated)]
fn show(marker: MainThreadMarker) -> Result<bool, InAppReviewError> {
    use objc2::{ClassType, msg_send};
    use objc2_ui_kit::{UIApplication, UISceneActivationState, UIWindowScene};

    let scene = UIApplication::sharedApplication(marker)
        .connectedScenes()
        .iter()
        .filter_map(|scene| scene.downcast::<UIWindowScene>().ok())
        .find(|scene| scene.activationState() == UISceneActivationState::ForegroundActive)
        .ok_or_else(|| cancelled("no active window scene can show the review prompt"))?;
    let controller = objc2_store_kit::SKStoreReviewController::class();
    // SAFETY: `requestReviewInScene:` takes a window scene, returns nothing and runs on the main thread.
    unsafe {
        let _: () = msg_send![controller, requestReviewInScene: &*scene];
    }
    Ok(true)
}

#[cfg(not(target_os = "ios"))]
#[allow(deprecated)]
fn show(_marker: MainThreadMarker) -> Result<bool, InAppReviewError> {
    // SAFETY: a class method without arguments, called on the main thread.
    unsafe { objc2_store_kit::SKStoreReviewController::requestReview() };
    Ok(true)
}

impl Backend for NativeBackend {
    fn is_available(&self) -> BackendFuture<'_, Result<bool, InAppReviewError>> {
        Box::pin(ready(Ok::<bool, InAppReviewError>(true)))
    }

    fn start_review(&self, done: ReviewDone) -> Result<(), InAppReviewError> {
        let finish = Finish::new(done);
        drop(spawn(async move {
            finish.answer(on_ui(ask).await);
        }));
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
