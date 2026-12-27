use std::time::Duration;

use crate::{
    backend::ReviewDone,
    error::{ErrorKind, InAppReviewError},
};

pub(crate) struct Finish(Option<ReviewDone>);

impl Finish {
    pub(crate) fn new(done: ReviewDone) -> Self {
        Self(Some(done))
    }

    pub(crate) fn answer(mut self, answer: Result<bool, InAppReviewError>) {
        if let Some(done) = self.0.take() {
            done(answer);
        }
    }
}

impl Drop for Finish {
    fn drop(&mut self) {
        if let Some(done) = self.0.take() {
            done(Err(InAppReviewError::new(ErrorKind::Cancelled)));
        }
    }
}

#[cfg(any(target_os = "android", target_os = "windows", test))]
pub(crate) fn poll_until(
    limit: Duration,
    every: Duration,
    mut ready: impl FnMut() -> Result<bool, InAppReviewError>,
) -> Result<bool, InAppReviewError> {
    let deadline = std::time::Instant::now() + limit;
    loop {
        if ready()? {
            return Ok(true);
        }
        if std::time::Instant::now() >= deadline {
            return Ok(false);
        }
        std::thread::sleep(every);
    }
}

#[cfg(any(target_os = "android", test))]
pub(crate) fn play_failure(code: Option<i32>) -> InAppReviewError {
    const PLAY_STORE_NOT_FOUND: i32 = -1;
    let kind = match code {
        Some(PLAY_STORE_NOT_FOUND) => ErrorKind::NotAvailable,
        _ => ErrorKind::Backend,
    };
    let error = InAppReviewError::new(kind);
    match code {
        Some(code) => error.with_status(i64::from(code)),
        None => error,
    }
}

#[cfg(any(target_os = "windows", test))]
pub(crate) fn store_answer(status: i32, extended: i32) -> Result<bool, InAppReviewError> {
    const SUCCEEDED: i32 = 0;
    const CANCELED_BY_USER: i32 = 1;
    match status {
        SUCCEEDED => Ok(true),
        CANCELED_BY_USER => Err(InAppReviewError::new(ErrorKind::Cancelled)),
        _ => Err(InAppReviewError::new(ErrorKind::Backend).with_status(i64::from(extended))),
    }
}

#[cfg(any(target_os = "android", target_os = "windows", target_vendor = "apple"))]
pub(crate) async fn on_ui<T: Send + 'static>(
    call: impl FnOnce() -> Result<T, InAppReviewError> + Send + 'static,
) -> Result<T, InAppReviewError> {
    const LIMIT: Duration = Duration::from_secs(30);
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    drop(nsh_core::element::run_on_main_thread(move || {
        let _ = sender.send(call());
    }));
    nsh_core::element::blocking(move || receiver.recv_timeout(LIMIT))
        .await
        .map_err(|_| InAppReviewError::new(ErrorKind::Backend))?
        .map_err(|_| InAppReviewError::new(ErrorKind::Cancelled))?
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;

    type Answer = Result<bool, InAppReviewError>;

    fn finisher() -> (Finish, mpsc::Receiver<Answer>) {
        let (sender, receiver) = mpsc::channel();
        let done: ReviewDone = Box::new(move |answer| sender.send(answer).unwrap());
        (Finish::new(done), receiver)
    }

    #[test]
    fn a_finished_flow_answers_once() {
        let (finish, answers) = finisher();
        finish.answer(Ok(true));
        assert_eq!(answers.iter().collect::<Vec<_>>(), vec![Ok(true)]);
    }

    #[test]
    fn a_dropped_flow_answers_cancelled() {
        let (finish, answers) = finisher();
        drop(finish);
        assert_eq!(
            answers.iter().collect::<Vec<_>>(),
            vec![Err(InAppReviewError::new(ErrorKind::Cancelled))]
        );
    }

    #[test]
    fn a_wait_stops_at_its_limit() {
        let short = Duration::from_millis(5);
        assert_eq!(poll_until(short, short, || Ok(false)), Ok(false));
        assert_eq!(poll_until(short, short, || Ok(true)), Ok(true));
        let failed = InAppReviewError::new(ErrorKind::Backend);
        assert_eq!(
            poll_until(short, short, || Err(failed.clone())),
            Err(failed.clone())
        );
    }

    #[test]
    fn play_errors_keep_their_code() {
        let no_store = play_failure(Some(-1));
        assert_eq!(no_store.kind(), ErrorKind::NotAvailable);
        assert_eq!(no_store.status(), Some(-1));
        let internal = play_failure(Some(-100));
        assert_eq!(internal.kind(), ErrorKind::Backend);
        assert_eq!(internal.status(), Some(-100));
        assert_eq!(play_failure(None).status(), None);
    }

    #[test]
    fn store_statuses_map_to_one_answer_each() {
        assert_eq!(store_answer(0, 0), Ok(true));
        assert_eq!(
            store_answer(1, 0),
            Err(InAppReviewError::new(ErrorKind::Cancelled))
        );
        for status in [2, 3, 99] {
            assert_eq!(
                store_answer(status, -7),
                Err(InAppReviewError::new(ErrorKind::Backend).with_status(-7))
            );
        }
    }
}
