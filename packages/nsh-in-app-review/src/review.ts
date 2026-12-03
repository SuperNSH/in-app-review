import type { ReviewBackend, UrlOpener } from "./backend";
import { asInAppReviewError, inAppReviewError } from "./errors";
import type { StoreListingOptions } from "./options";
import { type QuotaTracker, memoryQuotaTracker, unixNow } from "./quota";
import { rustBackend, rustOpener } from "./rust";

export class InAppReview {
  private readonly backend: ReviewBackend;
  private readonly opener: UrlOpener;
  private readonly quota: QuotaTracker;

  private busy = false;

  constructor(options: { backend?: ReviewBackend; opener?: UrlOpener; quota?: QuotaTracker } = {}) {
    this.backend = options.backend ?? rustBackend();
    this.opener = options.opener ?? rustOpener();
    this.quota = options.quota ?? memoryQuotaTracker();
  }

  async isAvailable(): Promise<boolean> {
    try {
      return await this.backend.isAvailable();
    } catch (error) {
      throw asInAppReviewError(error);
    }
  }

  async requestReview(): Promise<boolean> {
    if (this.busy) throw inAppReviewError("ERR_IN_APP_REVIEW_IN_PROGRESS");
    if (!this.quota.canRequest(unixNow())) return false;
    let available: boolean;
    try {
      available = await this.backend.isAvailable();
    } catch (error) {
      throw asInAppReviewError(error);
    }
    if (!available) throw inAppReviewError("ERR_IN_APP_REVIEW_NOT_AVAILABLE");
    if (this.busy) throw inAppReviewError("ERR_IN_APP_REVIEW_IN_PROGRESS");
    this.busy = true;
    const now = unixNow();
    if (!this.quota.canRequest(now)) {
      this.busy = false;
      return false;
    }
    this.quota.record(now);
    let prompt: Promise<boolean>;
    try {
      prompt = this.backend.startReview();
    } catch (error) {
      this.busy = false;
      this.quota.unrecord(now);
      throw asInAppReviewError(error);
    }
    return new Promise<boolean>((resolve, reject) => {
      prompt.then(
        (value) => {
          this.busy = false;
          resolve(value);
        },
        (error) => {
          this.busy = false;
          reject(asInAppReviewError(error));
        },
      );
    });
  }

  async openStoreListing(options: StoreListingOptions = {}): Promise<void> {
    let url: string;
    try {
      url = await this.backend.storeListingUrl(options);
    } catch (error) {
      throw asInAppReviewError(error);
    }
    try {
      await this.opener.openUrl(url);
    } catch (error) {
      throw asInAppReviewError(error);
    }
  }
}
