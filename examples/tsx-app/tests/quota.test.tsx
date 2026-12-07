import { expect, test } from "nsh/test";
import {
  InAppReview,
  memoryBackend,
  memoryQuotaTracker,
  type MemoryQuotaTracker,
  type ReviewBackend,
} from "nsh-in-app-review";

const WINDOW = 365 * 24 * 3600;

async function until(ready: () => boolean): Promise<void> {
  for (let turn = 0; turn < 100 && !ready(); turn += 1) await Promise.resolve();
  if (!ready()) throw new Error("the wait never ended");
}

function fullQuota(): MemoryQuotaTracker {
  const quota = memoryQuotaTracker();
  const now = quota.now();
  quota.record(now);
  quota.record(now);
  quota.record(now);
  return quota;
}

test("quota allows three requests per 365 days", async () => {
  const quota = memoryQuotaTracker();
  const now = quota.now();
  for (const day of [0, 1, 2]) {
    expect(quota.canRequest(now + day * 24 * 3600)).toBe(true);
    quota.record(now + day * 24 * 3600);
  }
  expect(quota.canRequest(now + 100)).toBe(false);

  const backend = memoryBackend();
  const review = new InAppReview({ backend });
  for (let request = 0; request < 3; request += 1) {
    const flow = review.requestReview();
    await until(() => backend.promptPending());
    backend.finishPrompt(true);
    expect(await flow).toBe(true);
  }
  expect(backend.prompts()).toBe(3);
});

test("quota suppresses the fourth request", async () => {
  const backend = memoryBackend();
  const review = new InAppReview({ backend });
  for (let request = 0; request < 3; request += 1) {
    const flow = review.requestReview();
    await until(() => backend.promptPending());
    backend.finishPrompt(true);
    expect(await flow).toBe(true);
  }
  expect(await review.requestReview()).toBe(false);
  expect(backend.prompts()).toBe(3);
});

test("quota frees a slot after 365 days", async () => {
  const quota = memoryQuotaTracker();
  const now = quota.now();
  quota.record(now - 100);
  quota.record(now - 50);
  quota.record(now - 10);
  expect(quota.canRequest(now)).toBe(false);
  const later = now - 100 + WINDOW + 1;
  expect(quota.canRequest(later)).toBe(true);
  quota.record(later);
  expect(quota.canRequest(later + 1)).toBe(false);

  const backend = memoryBackend();
  const old = memoryQuotaTracker();
  const at = old.now();
  for (let seed = 0; seed < 3; seed += 1) old.record(at - WINDOW - 1);
  const review = new InAppReview({ backend, quota: old });
  const flow = review.requestReview();
  await until(() => backend.promptPending());
  backend.finishPrompt(true);
  expect(await flow).toBe(true);
  expect(backend.prompts()).toBe(1);
});

test("quota is checked before any backend call", async () => {
  const memory = memoryBackend();
  let availabilityReads = 0;
  const backend: ReviewBackend = {
    ...memory,
    isAvailable: async () => {
      availabilityReads += 1;
      return memory.isAvailable();
    },
  };
  const review = new InAppReview({ backend, quota: fullQuota() });
  expect(await review.requestReview()).toBe(false);
  expect(availabilityReads).toBe(0);
  expect(memory.prompts()).toBe(0);
});

test("a failed hand over consumes no quota", async () => {
  const backend = memoryBackend();
  const quota = memoryQuotaTracker();
  const at = quota.now();
  quota.record(at - 1000);
  quota.record(at - 500);
  const review = new InAppReview({ backend, quota });
  backend.failNextPrompt("ERR_IN_APP_REVIEW_BACKEND");
  await expect(review.requestReview()).rejects.toMatchObject({ code: "ERR_IN_APP_REVIEW_BACKEND" });
  expect(backend.prompts()).toBe(0);

  const flow = review.requestReview();
  await until(() => backend.promptPending());
  backend.finishPrompt(true);
  expect(await flow).toBe(true);
  expect(backend.prompts()).toBe(1);
  expect(quota.canRequest(quota.now())).toBe(false);
});
