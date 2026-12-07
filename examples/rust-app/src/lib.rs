use std::sync::Arc;

use nsh_base::theme;
use nsh_core::element::desktop::window;
use nsh_core::prelude::*;
use nsh_in_app_review::{FakeBackend, FakeOpener, InAppReview};

#[native_module("rust-app/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[component]
pub fn App() -> impl IntoElement {
    window().id("main").content(|| {
        screen(InAppReview::new(
            Arc::new(FakeBackend::new()),
            Arc::new(FakeOpener::new()),
        ))
    })
}

pub fn screen(review: InAppReview) -> impl IntoElement {
    let owner = Owner::current();
    let status = signal("idle".to_owned());
    let pending = stored(None::<Spawned<()>>);
    let request = {
        let review = review.clone();
        move || {
            let review = review.clone();
            status.set("requesting".to_owned());
            let task = owner.run(|| {
                spawn(async move {
                    match review.request_review().await {
                        Ok(true) => status.set("the review flow ran".to_owned()),
                        Ok(false) => status.set("the quota refused".to_owned()),
                        Err(error) => status.set(error.code().to_owned()),
                    }
                })
            });
            drop(pending.replace(Some(task)));
        }
    };
    view()
        .flex_1()
        .items_center()
        .justify_center()
        .gap_6()
        .bg(move || theme().background)
        .text_color(move || theme().foreground)
        .child(text("nsh-in-app-review"))
        .child(text(move || status.get()))
        .child(
            view()
                .test_id("request")
                .role(AccessibilityRole::Button)
                .label("Request a review")
                .on_press(request)
                .child(text("Request a review")),
        )
}
