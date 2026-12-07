use std::fmt;

#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorKind {
    NotAvailable,
    Cancelled,
    InProgress,
    Backend,
    InvalidArgument,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{}", .kind.message())]
pub struct InAppReviewError {
    kind: ErrorKind,
    status: Option<i64>,
}

impl InAppReviewError {
    pub fn new(kind: ErrorKind) -> Self {
        Self { kind, status: None }
    }

    #[must_use]
    pub fn with_status(mut self, status: i64) -> Self {
        self.status = Some(status);
        self
    }

    pub fn kind(&self) -> ErrorKind {
        self.kind
    }

    pub fn status(&self) -> Option<i64> {
        self.status
    }

    pub fn code(&self) -> &'static str {
        self.kind.code()
    }
}

impl ErrorKind {
    pub fn code(self) -> &'static str {
        match self {
            ErrorKind::NotAvailable => "ERR_IN_APP_REVIEW_NOT_AVAILABLE",
            ErrorKind::Cancelled => "ERR_IN_APP_REVIEW_CANCELLED",
            ErrorKind::InProgress => "ERR_IN_APP_REVIEW_IN_PROGRESS",
            ErrorKind::Backend => "ERR_IN_APP_REVIEW_BACKEND",
            ErrorKind::InvalidArgument => "ERR_IN_APP_REVIEW_INVALID_ARGUMENT",
        }
    }

    pub fn message(self) -> &'static str {
        match self {
            ErrorKind::NotAvailable => {
                "The platform has no in-app review flow here. Open the store listing instead."
            }
            ErrorKind::Cancelled => "The review flow was interrupted before it completed.",
            ErrorKind::InProgress => {
                "Another review flow is already running. Wait for it to finish."
            }
            ErrorKind::Backend => "The platform's review service or URL opener failed.",
            ErrorKind::InvalidArgument => {
                "The store id this platform requires is missing or empty."
            }
        }
    }
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}
