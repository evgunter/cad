//! STAGE-1 MEASUREMENT SWITCH. Does not ship.
//!
//! `Off` is the shipped behaviour. `Lift` admits a projected net image
//! on an analytic arm and reads today's `Pcurve::speed_bound`.
//! `Sampled` admits it and sizes its chords from the image's sampled
//! per-axis speed (certifies nothing: it forces a sane chord count so
//! the arm past the chord pass can be read). `Adaptive` sizes them from
//! the probe's adaptive chart-map bound.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, Ordering};

static MODE: AtomicU8 = AtomicU8::new(0);
static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Off,
    Lift,
    Sampled,
    Adaptive,
}

pub fn set(mode: Mode) {
    MODE.store(mode as u8, Ordering::SeqCst);
}

#[must_use]
pub fn mode() -> Mode {
    match MODE.load(Ordering::SeqCst) {
        0 => Mode::Off,
        1 => Mode::Lift,
        2 => Mode::Sampled,
        _ => Mode::Adaptive,
    }
}

pub fn note(line: String) {
    if let Ok(mut log) = LOG.lock() {
        log.push(line);
    }
}

#[must_use]
pub fn drain() -> Vec<String> {
    LOG.lock().map(|mut l| std::mem::take(&mut *l)).unwrap_or_default()
}
