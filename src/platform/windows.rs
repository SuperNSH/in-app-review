use std::{future::ready, time::Duration};

use nsh_core::element::{blocking, spawn};
use nsh_platform_windows::presenting_window;
use windows::{
    Services::Store::{StoreContext, StoreRateAndReviewResult},
    Win32::{
        Foundation::APPMODEL_ERROR_NO_PACKAGE, Storage::Packaging::Appx::GetCurrentPackageFullName,
        UI::Shell::IInitializeWithWindow,
    },
    core::Interface,
};
use windows_future::{AsyncStatus, IAsyncOperation};

use super::outcome::{Finish, on_ui, poll_until, store_answer};
use crate::{
    backend::{Backend, BackendFuture, ReviewDone},
    error::{ErrorKind, InAppReviewError},
    options::StoreListingOptions,
};

pub(crate) struct NativeBackend;

type Asked = IAsyncOperation<StoreRateAndReviewResult>;

const POLL: Duration = Duration::from_millis(100);
const PROMPT_LIMIT: Duration = Duration::from_secs(600);

fn packaged() -> bool {
    let mut length = 0;
    // SAFETY: a null name with a zero length only asks for the length.
    unsafe { GetCurrentPackageFullName(&mut length, None) != APPMODEL_ERROR_NO_PACKAGE }
}

fn store_error(error: windows::core::Error) -> InAppReviewError {
    log::warn!("Windows.Services.Store failed: {error}");
    InAppReviewError::new(ErrorKind::Backend).with_status(i64::from(error.code().0))
}

fn ask() -> Result<Asked, InAppReviewError> {
    let Some(window) = presenting_window() else {
        log::warn!("no window can own the rating dialog");
        return Err(InAppReviewError::new(ErrorKind::Cancelled));
    };
    StoreContext::GetDefault()
        .and_then(|context| {
            let owned: IInitializeWithWindow = context.cast()?;
            // SAFETY: `presenting_window` returns a live window of this thread.
            unsafe { owned.Initialize(window) }?;
            context.RequestRateAndReviewAppAsync()
        })
        .map_err(store_error)
}

fn complete(asked: &Asked) -> Result<bool, InAppReviewError> {
    let finished = poll_until(PROMPT_LIMIT, POLL, || {
        Ok(asked.Status().map_err(store_error)? != AsyncStatus::Started)
    })?;
    if !finished {
        let _ = asked.Cancel();
        return Err(InAppReviewError::new(ErrorKind::Cancelled));
    }
    let result = asked.GetResults().map_err(store_error)?;
    let status = result.Status().map_err(store_error)?;
    let extended = result.ExtendedError().map_err(store_error)?;
    let answer = store_answer(status.0, extended.0);
    if answer.is_err() {
        log::warn!(
            "the Store answered status {} with {:#010x}",
            status.0,
            extended.0
        );
    }
    answer
}

async fn review() -> Result<bool, InAppReviewError> {
    let asked = on_ui(ask).await?;
    blocking(move || complete(&asked))
        .await
        .unwrap_or_else(|_| Err(InAppReviewError::new(ErrorKind::Backend)))
}

impl Backend for NativeBackend {
    fn is_available(&self) -> BackendFuture<'_, Result<bool, InAppReviewError>> {
        Box::pin(ready(Ok::<bool, InAppReviewError>(packaged())))
    }

    fn start_review(&self, done: ReviewDone) -> Result<(), InAppReviewError> {
        if !packaged() {
            return Err(InAppReviewError::new(ErrorKind::NotAvailable));
        }
        let finish = Finish::new(done);
        drop(spawn(async move {
            finish.answer(review().await);
        }));
        Ok(())
    }

    fn store_listing_url(&self, options: &StoreListingOptions) -> Result<String, InAppReviewError> {
        options
            .microsoft_store_id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .map(|id| format!("ms-windows-store://pdp/?ProductId={id}"))
            .ok_or_else(|| InAppReviewError::new(ErrorKind::InvalidArgument))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unpackaged_process_has_no_review_flow() {
        let available = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(NativeBackend.is_available());
        assert_eq!(available, Ok(false));
        let refused = NativeBackend.start_review(Box::new(|_| {})).unwrap_err();
        assert_eq!(refused.kind(), ErrorKind::NotAvailable);
    }
}
