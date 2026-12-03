use std::{
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{SystemTime, UNIX_EPOCH},
};

const MAX_REQUESTS: usize = 3;
const WINDOW: i64 = 365 * 24 * 3600;

pub trait QuotaTracker: Send + Sync {
    fn can_request(&self, now: i64) -> bool;

    fn record(&self, now: i64);

    fn unrecord(&self, now: i64);
}

pub struct MemoryQuotaTracker {
    requests: Mutex<Vec<i64>>,
    clock: Arc<dyn Fn() -> i64 + Send + Sync>,
}

impl MemoryQuotaTracker {
    pub fn new() -> Self {
        Self::with_clock(Arc::new(unix_now))
    }

    pub fn with_clock(clock: Arc<dyn Fn() -> i64 + Send + Sync>) -> Self {
        Self {
            requests: Mutex::new(Vec::new()),
            clock,
        }
    }

    pub fn now(&self) -> i64 {
        (self.clock)()
    }

    fn lock(&self) -> MutexGuard<'_, Vec<i64>> {
        self.requests.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn expire(&self, times: &mut Vec<i64>, now: i64) {
        times.retain(|&t| t > now - WINDOW);
    }
}

impl Default for MemoryQuotaTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl QuotaTracker for MemoryQuotaTracker {
    fn can_request(&self, now: i64) -> bool {
        let mut times = self.lock();
        self.expire(&mut times, now);
        times.len() < MAX_REQUESTS
    }

    fn record(&self, now: i64) {
        let mut times = self.lock();
        self.expire(&mut times, now);
        times.push(now);
    }

    fn unrecord(&self, now: i64) {
        let mut times = self.lock();
        if let Some(last) = times.iter().rposition(|&t| t == now) {
            times.remove(last);
        }
    }
}

pub(crate) fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
