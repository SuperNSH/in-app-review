use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::sync::oneshot;

use crate::{
    backend::{Backend, ReviewDone, UrlOpener},
    error::{ErrorKind, InAppReviewError},
    options::StoreListingOptions,
    quota::{MemoryQuotaTracker, QuotaTracker, unix_now},
};

type Answer = Result<bool, InAppReviewError>;

#[derive(Default)]
struct Gate {
    busy: bool,
    waiting: Option<oneshot::Sender<Answer>>,
}

struct Shared {
    backend: Arc<dyn Backend>,
    opener: Arc<dyn UrlOpener>,
    quota: Arc<dyn QuotaTracker>,
    gate: Mutex<Gate>,
}

impl Shared {
    fn gate(&self) -> MutexGuard<'_, Gate> {
        self.gate.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn release(&self) {
        let mut gate = self.gate();
        gate.busy = false;
        gate.waiting = None;
    }
}

#[derive(Clone)]
pub struct InAppReview {
    shared: Arc<Shared>,
}

impl InAppReview {
    pub fn new(backend: Arc<dyn Backend>, opener: Arc<dyn UrlOpener>) -> Self {
        Self::with_quota(backend, opener, Arc::new(MemoryQuotaTracker::new()))
    }

    pub fn with_quota(
        backend: Arc<dyn Backend>,
        opener: Arc<dyn UrlOpener>,
        quota: Arc<dyn QuotaTracker>,
    ) -> Self {
        Self {
            shared: Arc::new(Shared {
                backend,
                opener,
                quota,
                gate: Mutex::new(Gate::default()),
            }),
        }
    }

    pub async fn is_available(&self) -> Result<bool, InAppReviewError> {
        self.shared.backend.is_available().await
    }

    pub async fn request_review(&self) -> Result<bool, InAppReviewError> {
        if self.shared.gate().busy {
            return Err(InAppReviewError::new(ErrorKind::InProgress));
        }
        if !self.shared.quota.can_request(unix_now()) {
            return Ok(false);
        }
        if !self.shared.backend.is_available().await? {
            return Err(InAppReviewError::new(ErrorKind::NotAvailable));
        }
        let (sender, receiver) = oneshot::channel();
        {
            let mut gate = self.shared.gate();
            if gate.busy {
                return Err(InAppReviewError::new(ErrorKind::InProgress));
            }
            gate.busy = true;
            gate.waiting = Some(sender);
        }
        let now = unix_now();
        if !self.shared.quota.can_request(now) {
            self.shared.release();
            return Ok(false);
        }
        self.shared.quota.record(now);
        let shared = Arc::clone(&self.shared);
        let done: ReviewDone = Box::new(move |answer| answered(&shared, answer));
        if let Err(error) = self.shared.backend.start_review(done) {
            self.shared.quota.unrecord(now);
            self.shared.release();
            return Err(error);
        }
        match receiver.await {
            Ok(answer) => answer,
            Err(_) => Err(InAppReviewError::new(ErrorKind::Backend)),
        }
    }

    pub async fn open_store_listing(
        &self,
        options: &StoreListingOptions,
    ) -> Result<(), InAppReviewError> {
        let url = self.store_listing_url(options)?;
        self.shared.opener.open_url(&url).await
    }

    pub(crate) fn store_listing_url(
        &self,
        options: &StoreListingOptions,
    ) -> Result<String, InAppReviewError> {
        self.shared.backend.store_listing_url(options)
    }

    #[cfg(test)]
    pub(crate) fn shares_state_with(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.shared, &other.shared)
    }
}

fn answered(shared: &Shared, answer: Answer) {
    let sender = {
        let mut gate = shared.gate();
        gate.busy = false;
        gate.waiting.take()
    };
    if let Some(sender) = sender {
        let _ = sender.send(answer);
    }
}
