//! **How many times this thread has entered `blossom::restrict_window`**
//! (test support), the door a curve's net is cut to a range by. Each entry
//! costs a pyramid, so a reader that must not take one twice is pinned by
//! the count and not by a clock.
//!
//! It is not every restriction: a caller of `SpanRow::restrict` or
//! `CoeffWindow::restrict` itself (`compose`, `geom-brep`'s `ssi`) and
//! `split_restrict` are not counted, so a count of nothing says only that
//! this door was not entered.

use std::cell::Cell;

thread_local! {
    static TAKEN: Cell<u64> = const { Cell::new(0) };
}

pub(super) fn one() {
    TAKEN.with(|n| n.set(n.get() + 1));
}

/// Probe: this thread's count so far.
pub fn total() -> u64 {
    TAKEN.with(Cell::get)
}

/// The entries `f` makes on this thread, and its answer.
pub fn taken_by<R>(f: impl FnOnce() -> R) -> (u64, R) {
    let before = TAKEN.with(Cell::get);
    let out = f();
    (TAKEN.with(Cell::get) - before, out)
}
