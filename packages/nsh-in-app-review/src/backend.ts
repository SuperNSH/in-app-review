import type { StoreListingOptions } from "./options";

export interface ReviewBackend {
  isAvailable(): Promise<boolean>;

  startReview(): Promise<boolean>;

  storeListingUrl(options: StoreListingOptions): Promise<string>;
}

export interface UrlOpener {
  openUrl(url: string): Promise<void>;
}
