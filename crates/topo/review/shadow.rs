//! Review: `shadow.rs` with its rows and the review's fuzz, alone, so that
//! they build without the rest of the crate.
#![allow(dead_code, clippy::unwrap_used)]
static REVIEW_MUTANT: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(u32::MAX);
fn review_mutant() -> u32 {
    use core::sync::atomic::Ordering::Relaxed;
    let on = REVIEW_MUTANT.load(Relaxed);
    if on != u32::MAX {
        return on;
    }
    let on = std::env::var("RV_MUT").ok().and_then(|x| x.parse().ok()).unwrap_or(0);
    REVIEW_MUTANT.store(on, Relaxed);
    on
}
#[path = "../src/shadow.rs"]
mod shadow;
