//! **How many times this thread has cut a curve's net to a range by
//! [`SpanLocate::restrict_windows`](super::SpanLocate::restrict_windows)**
//! (test support), one for each channel: at `Interval`, whose door is
//! [`Span::restrict_windows`](super::Span::restrict_windows), and at every scalar that takes the trait's
//! own recurrence, `f64` among them. Each channel costs a pyramid, so a
//! reader that must not take one twice is pinned by the count and not by
//! a clock.
//!
//! `compose`'s decomposition enters at `Span::restrict_windows` too.
//!
//! It is not every restriction: a caller of `SpanRow::restrict` or
//! `CoeffWindow::restrict` itself (`geom`'s
//! `NurbsCurve3::span_enclosure`, `geom-brep`'s `ssi`) and
//! `split_restrict` are not counted, so a count of nothing says only that
//! this door was not entered.

use std::cell::Cell;

thread_local! {
    static TAKEN: Cell<u64> = const { Cell::new(0) };
}

pub(super) fn of(channels: usize) {
    TAKEN.with(|n| n.set(n.get() + u64::try_from(channels).unwrap_or(u64::MAX)));
}

/// The channels `f` cuts on this thread, and its answer.
pub fn taken_by<R>(f: impl FnOnce() -> R) -> (u64, R) {
    let before = TAKEN.with(Cell::get);
    let out = f();
    (TAKEN.with(Cell::get) - before, out)
}
