//! MEASUREMENT ONLY (branch `newverbs/thread-scale-probe`, never merged):
//! wall-time spans added up by name, over every thread.
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::Instant;

static SPANS: Mutex<BTreeMap<&'static str, (u64, u64)>> = Mutex::new(BTreeMap::new());

/// A running span; its drop adds it.
#[derive(Debug)]
pub struct Span(&'static str, Instant);

/// Starts `name`.
#[must_use]
pub fn span(name: &'static str) -> Span {
    Span(name, Instant::now())
}

impl Drop for Span {
    fn drop(&mut self) {
        let ns = u64::try_from(self.1.elapsed().as_nanos()).unwrap_or(u64::MAX);
        if let Ok(mut spans) = SPANS.lock() {
            let e = spans.entry(self.0).or_default();
            e.0 += ns;
            e.1 += 1;
        }
    }
}

/// Every span since the last call: name, nanoseconds, count.
pub fn take() -> Vec<(&'static str, u64, u64)> {
    SPANS.lock().map_or_else(
        |_| Vec::new(),
        |mut spans| {
            core::mem::take(&mut *spans)
                .into_iter()
                .map(|(k, (ns, n))| (k, ns, n))
                .collect()
        },
    )
}
