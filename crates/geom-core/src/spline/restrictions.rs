//! **How many channels of a curve's net this thread has cut to a range by
//! [`SpanLocate::restrict_windows`](super::SpanLocate::restrict_windows)**
//! (test support): at `Interval`, whose door is
//! `Span::bernstein_rows`, which `compose`'s decomposition enters too,
//! and at every scalar that takes the trait's own recurrence, `f64` among
//! them. Each channel costs a pyramid, so a reader that must not take one
//! twice is pinned by the count and not by a clock.
//!
//! It is not every restriction. What is cut through `SpanRow`, `SpanChannels`
//! or `CoeffWindow` itself is not counted, a derivative's cut
//! (`restrict_derivative`, `restrict_with_derivative`) included: `geom`'s
//! `NurbsCurve3::span_enclosure` and `span_deriv`, and `geom-brep`'s `ssi`.
//! Nor is `split_restrict`. So a count of nothing says only that this door was
//! not entered.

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
