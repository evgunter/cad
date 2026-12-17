//! MEASUREMENT ONLY (embedcorner/thin-face-cap-measure, not for merge):
//! where `CAD_TRACE` is set, each departure's two presentations are
//! tallied by face pair and by each face's exit (a `present_plane`
//! `Unpresented` exit is named by its source line), with the smallest
//! cell seen at that key; each certificate outcome is tallied too.
#![allow(missing_docs, clippy::all, clippy::pedantic, clippy::nursery)]

use std::collections::BTreeMap;
use std::sync::Mutex;

thread_local! {
    static LAST: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Per key: count, and the smallest cell of each face seen there
/// `((u lo, u hi), (v lo, v hi))` by the cell's larger side.
pub static TALLY: Mutex<BTreeMap<String, (u64, String)>> = Mutex::new(BTreeMap::new());

pub fn on() -> bool {
    std::env::var_os("CAD_TRACE").is_some()
}

pub fn mark(line: u32) {
    LAST.with(|c| c.set(line));
}

pub fn take() -> u32 {
    LAST.with(|c| c.replace(0))
}

pub fn note(key: String, sample: impl FnOnce() -> (f64, String)) {
    if !on() {
        return;
    }
    let mut t = TALLY.lock().unwrap();
    let e = t.entry(key).or_insert((0, String::new()));
    e.0 += 1;
    let (size, s) = sample();
    let old: f64 =
        e.1.split_once(' ')
            .and_then(|(a, _)| a.parse().ok())
            .unwrap_or(f64::INFINITY);
    if size < old {
        e.1 = format!("{size:e} {s}");
    }
}

pub fn drain() -> Vec<(String, u64, String)> {
    let mut t = TALLY.lock().unwrap();
    let out = t
        .iter()
        .map(|(k, (n, s))| (k.clone(), *n, s.clone()))
        .collect();
    t.clear();
    out
}
