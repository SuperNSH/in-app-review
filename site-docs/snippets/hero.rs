use nsh_in_app_review::{InAppReview, InAppReviewError};

pub async fn ask(review: &InAppReview) -> Result<bool, InAppReviewError> {
    review.request_review().await
}
