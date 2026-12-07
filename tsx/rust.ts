import { openUrl } from "nsh";
import { NativeInAppReview } from "nsh-in-app-review/native";
import type { ReviewBackend, UrlOpener } from "./backend";
import { asInAppReviewError, inAppReviewError } from "./errors";
import type { StoreListingOptions } from "./options";

export function rustBackend(): ReviewBackend {
  return new RustBackend();
}

export function rustOpener(): UrlOpener {
  return { openUrl: (url) => openOutside(url) };
}

class RustBackend implements ReviewBackend {
  private readonly native = new NativeInAppReview();

  isAvailable(): Promise<boolean> {
    return this.settle(() => this.native.isAvailable());
  }

  startReview(): Promise<boolean> {
    return this.settle(() => this.native.requestReview());
  }

  storeListingUrl(_options: StoreListingOptions): Promise<string> {
    return Promise.reject(inAppReviewError("ERR_IN_APP_REVIEW_NOT_AVAILABLE"));
  }

  private async settle<T>(operation: () => Promise<T>): Promise<T> {
    try {
      return await operation();
    } catch (error) {
      throw asInAppReviewError(error);
    }
  }
}

async function openOutside(url: string): Promise<void> {
  let opened: boolean;
  try {
    opened = (await openUrl(url)).opened;
  } catch (error) {
    throw asInAppReviewError(error);
  }
  if (!opened) throw inAppReviewError("ERR_IN_APP_REVIEW_BACKEND");
}
