//! **How many restrictions this thread has taken** (test support): a
//! restriction ([`super::blossom::restrict_window`]) costs a pyramid a
//! channel, so a reader that must not take one twice is pinned by the
//! count and not by a clock.

use std::cell::Cell;

thread_local! {
    static TAKEN: Cell<u64> = const { Cell::new(0) };
}

pub(super) fn one() {
    TAKEN.with(|n| n.set(n.get() + 1));
}

/// The restrictions `f` takes on this thread, and its answer.
pub fn taken_by<R>(f: impl FnOnce() -> R) -> (u64, R) {
    let before = TAKEN.with(Cell::get);
    let out = f();
    (TAKEN.with(Cell::get) - before, out)
}
