use std::time::SystemTime;

use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Root};
use nsh_in_app_review::InAppReview;
use nsh_testing::Headless;

#[component]
pub fn AskingFourTimes() -> impl IntoElement {
    let answers = signal(String::new());
    drop(spawn(async move {
        let mut seen = Vec::new();
        for _ in 0..4 {
            seen.push(match InAppReview::native().request_review().await {
                Ok(ran) => ran.to_string(),
                Err(error) => error.code().to_owned(),
            });
        }
        answers.set(seen.join(" "));
    }));
    text(move || answers.get())
}

#[test]
fn the_platform_flow_answers_through_the_public_api() -> Result<(), String> {
    let config = EngineConfig {
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(Root::of::<AskingFourTimes>())
    };
    let mut app = Headless::start(config).map_err(|e| format!("the engine did not start: {e}"))?;
    let expected = if cfg!(target_os = "macos") {
        "ERR_IN_APP_REVIEW_CANCELLED ERR_IN_APP_REVIEW_CANCELLED ERR_IN_APP_REVIEW_CANCELLED false"
    } else {
        "ERR_IN_APP_REVIEW_NOT_AVAILABLE ERR_IN_APP_REVIEW_NOT_AVAILABLE ERR_IN_APP_REVIEW_NOT_AVAILABLE ERR_IN_APP_REVIEW_NOT_AVAILABLE"
    };
    app.wait_for(expected)
}
