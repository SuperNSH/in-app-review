use std::sync::{Arc, OnceLock};
use std::time::{Duration, SystemTime};

use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Root};
use nsh_in_app_review::{FakeBackend, FakeOpener, InAppReview};
use nsh_testing::Headless;

static BACKEND: OnceLock<FakeBackend> = OnceLock::new();

fn backend() -> FakeBackend {
    BACKEND.get_or_init(FakeBackend::new).clone()
}

#[component]
pub fn TestApp() -> impl IntoElement {
    rust_app::screen(InAppReview::new(
        Arc::new(backend()),
        Arc::new(FakeOpener::new()),
    ))
}

#[test]
fn request_review_reaches_the_fake_prompt_and_completes() -> Result<(), String> {
    let backend = backend();
    let config = EngineConfig {
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(Root::of::<TestApp>())
    };
    let mut app = Headless::start(config).map_err(|e| format!("the engine did not start: {e}"))?;
    app.wait_for("idle")?;

    app.press("id:request").map_err(|e| e.to_string())?;
    app.wait_for("requesting")?;
    for _ in 0..100 {
        if backend.prompt_pending() {
            break;
        }
        app.wait(Duration::from_millis(10))?;
    }
    assert!(backend.prompt_pending(), "the prompt never started");
    assert!(backend.finish_prompt(Ok(true)));
    app.wait_for("the review flow ran")?;
    Ok(())
}
