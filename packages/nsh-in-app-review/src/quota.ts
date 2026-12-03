const MAX_REQUESTS = 3;
const WINDOW = 365 * 24 * 3600;

export interface QuotaTracker {
  canRequest(now: number): boolean;

  record(now: number): void;

  unrecord(now: number): void;
}

export interface MemoryQuotaTracker extends QuotaTracker {
  now(): number;
}

export function memoryQuotaTracker(config: { now?: () => number } = {}): MemoryQuotaTracker {
  const clock = config.now ?? unixNow;
  let requests: number[] = [];
  const inside = (times: number[], at: number): number[] => times.filter((time) => time > at - WINDOW);
  return {
    now: () => clock(),
    canRequest: (at) => {
      requests = inside(requests, at);
      return requests.length < MAX_REQUESTS;
    },
    record: (at) => {
      requests = inside(requests, at);
      requests.push(at);
    },
    unrecord: (at) => {
      for (let index = requests.length - 1; index >= 0; index -= 1) {
        if (requests[index] === at) {
          requests.splice(index, 1);
          return;
        }
      }
    },
  };
}

export function unixNow(): number {
  return Math.floor(Date.now() / 1000);
}
