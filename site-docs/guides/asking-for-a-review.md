---
title: Asking for a review
summary: What each answer means, how the quota counts, and how to test without a device.
---

## What a request does

`requestReview` (`request_review` in Rust) runs these steps in order.

1. If a flow is already running, it fails with `ERR_IN_APP_REVIEW_IN_PROGRESS`.
2. If the quota is used up, it answers `false` and does not touch the system.
3. If the platform has no review flow, it fails with `ERR_IN_APP_REVIEW_NOT_AVAILABLE`.
4. It records the request and starts the flow.

A request that fails to start gives its slot back. A flow that starts and then fails still counts. One request runs at a time on the platform backend, across every `InAppReview`.

## Keep the quota across launches

The default tracker allows three requests in any 365 days and keeps them in memory. To keep the count after a restart, pass your own tracker. It gets Unix time in seconds.

In TSX, the default backend also keeps its own in-memory limit of three in 365 days. Your tracker can lower that limit but cannot raise it.

```tsx
import { InAppReview, type QuotaTracker } from "nsh-in-app-review";

const YEAR = 365 * 24 * 3600;

export function reviewWithHistory(times: number[], save: (times: number[]) => void) {
  let history = [...times];
  const quota: QuotaTracker = {
    canRequest: (now) => history.filter((time) => time > now - YEAR).length < 3,
    record: (now) => {
      history = [...history, now];
      save(history);
    },
    unrecord: (now) => {
      const index = history.lastIndexOf(now);
      if (index >= 0) history.splice(index, 1);
      save(history);
    },
  };
  return new InAppReview({ quota });
}
```

```rust
use std::sync::{Arc, Mutex};

use nsh_in_app_review::{Backend, InAppReview, QuotaTracker, UrlOpener};

const YEAR: i64 = 365 * 24 * 3600;

pub struct History {
    pub times: Mutex<Vec<i64>>,
}

impl QuotaTracker for History {
    fn can_request(&self, now: i64) -> bool {
        let times = self.times.lock().unwrap();
        times.iter().filter(|&&time| time > now - YEAR).count() < 3
    }

    fn record(&self, now: i64) {
        self.times.lock().unwrap().push(now);
    }

    fn unrecord(&self, now: i64) {
        let mut times = self.times.lock().unwrap();
        if let Some(index) = times.iter().rposition(|&time| time == now) {
            times.remove(index);
        }
    }
}

pub fn review_with_history(
    backend: Arc<dyn Backend>,
    opener: Arc<dyn UrlOpener>,
    history: Arc<History>,
) -> InAppReview {
    InAppReview::with_quota(backend, opener, history)
}
```

The Rust sample keeps the list in memory. Saving and loading it is up to you.

## Error codes

| Code | Meaning |
| --- | --- |
| `ERR_IN_APP_REVIEW_NOT_AVAILABLE` | No review flow or no listing here |
| `ERR_IN_APP_REVIEW_IN_PROGRESS` | A flow is already running |
| `ERR_IN_APP_REVIEW_BACKEND` | The review service or the URL opener failed |
| `ERR_IN_APP_REVIEW_INVALID_ARGUMENT` | A required store id is missing or empty |
| `ERR_IN_APP_REVIEW_CANCELLED` | The flow was interrupted: the user closed the Windows dialog, no window could show it, it stayed open past ten minutes, or the calling surface went away |

## Test without a device

The scripted backend holds each prompt open until the test finishes it.

```tsx
import { InAppReview } from "nsh-in-app-review";
import { memoryBackend } from "nsh-in-app-review/memory";

export async function scriptedReview() {
  const backend = memoryBackend();
  const review = new InAppReview({ backend });
  const answer = review.requestReview();
  await Promise.resolve();
  await Promise.resolve();
  backend.finishPrompt(true);
  return answer;
}
```

```rust
use std::sync::Arc;

use nsh_in_app_review::{FakeBackend, FakeOpener, InAppReview};

pub fn scripted() -> (InAppReview, FakeBackend) {
    let backend = FakeBackend::new();
    let review = InAppReview::new(Arc::new(backend.clone()), Arc::new(FakeOpener::new()));
    (review, backend)
}
```

In Rust, call `finish_prompt(Ok(true))` on the backend once `prompt_pending()` is true.
