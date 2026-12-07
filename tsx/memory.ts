import type { ReviewBackend, UrlOpener } from "./backend";
import { inAppReviewError, isInAppReviewErrorCode, type InAppReviewErrorCode } from "./errors";
import type { StoreListingOptions } from "./options";

export interface MemoryBackendConfig {
  available?: boolean | InAppReviewErrorCode;
  listingUrl?: string | InAppReviewErrorCode;
}

export interface MemoryBackend extends ReviewBackend {
  finishPrompt(answer: boolean | InAppReviewErrorCode): boolean;

  promptPending(): boolean;

  prompts(): number;

  lastUrl(): string | undefined;

  setAvailable(answer: boolean | InAppReviewErrorCode): void;

  failNextPrompt(error: InAppReviewErrorCode): void;

  setListingUrl(answer: string | InAppReviewErrorCode): void;
}

export function memoryBackend(config: MemoryBackendConfig = {}): MemoryBackend {
  let available: boolean | InAppReviewErrorCode = config.available ?? true;
  let listingUrl: string | InAppReviewErrorCode =
    config.listingUrl ?? "https://example.com/store-listing";
  let nextStartError: InAppReviewErrorCode | undefined;
  let waiting: ((answer: boolean | InAppReviewErrorCode) => void) | null = null;
  let prompts = 0;
  let last: string | undefined;

  return {
    isAvailable: async () => {
      if (typeof available === "boolean") return available;
      throw inAppReviewError(available);
    },
    startReview: () => {
      if (nextStartError !== undefined) {
        const error = inAppReviewError(nextStartError);
        nextStartError = undefined;
        throw error;
      }
      prompts += 1;
      return new Promise<boolean>((resolve, reject) => {
        waiting?.("ERR_IN_APP_REVIEW_BACKEND");
        waiting = (answer) => {
          if (typeof answer === "boolean") resolve(answer);
          else reject(inAppReviewError(answer));
        };
      });
    },
    storeListingUrl: async (_options: StoreListingOptions) => {
      if (isInAppReviewErrorCode(listingUrl)) throw inAppReviewError(listingUrl);
      last = listingUrl;
      return listingUrl;
    },
    finishPrompt: (answer) => {
      const done = waiting;
      waiting = null;
      done?.(answer);
      return done !== null;
    },
    promptPending: () => waiting !== null,
    prompts: () => prompts,
    lastUrl: () => last,
    setAvailable: (answer) => {
      available = answer;
    },
    failNextPrompt: (error) => {
      nextStartError = error;
    },
    setListingUrl: (answer) => {
      listingUrl = answer;
    },
  };
}

export interface MemoryOpenerConfig {
  openError?: InAppReviewErrorCode;
}

export interface MemoryOpener extends UrlOpener {
  setOpenResult(answer?: InAppReviewErrorCode): void;

  failNextOpen(): void;

  lastOpened(): string | undefined;
}

export function fakeOpener(config: MemoryOpenerConfig = {}): MemoryOpener {
  let openError = config.openError;
  let nextOpenError: InAppReviewErrorCode | undefined;
  let last: string | undefined;

  return {
    openUrl: async (url: string) => {
      last = url;
      const error = nextOpenError ?? openError;
      nextOpenError = undefined;
      if (error !== undefined) throw inAppReviewError(error);
    },
    setOpenResult: (answer) => {
      openError = answer;
    },
    failNextOpen: () => {
      nextOpenError = "ERR_IN_APP_REVIEW_BACKEND";
    },
    lastOpened: () => last,
  };
}
