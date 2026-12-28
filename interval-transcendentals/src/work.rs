//! **How much interval arithmetic this thread has done**: one for each
//! sum, difference, product, quotient, square root, power and
//! transcendental, whatever its operands, a poisoned one included.
//! Selections and sign changes (`neg`, `abs`, `min_i`, `max_i`, `hull`,
//! `floor`, `intersection`) are not counted.
//!
//! It only grows and nothing here reads it: what a stretch of work did is
//! the difference of two readings on its own thread, and the bookkeeping
//! that makes something of that is the caller's (`geom_core::work`).

use std::cell::Cell;

std::thread_local! {
    static DONE: Cell<u64> = const { Cell::new(0) };
}

/// One operation done.
#[inline]
pub(crate) fn one() {
    DONE.with(|n| n.set(n.get().wrapping_add(1)));
}

/// The operations this thread has done, modulo 2^64.
#[must_use]
#[inline]
pub fn operations() -> u64 {
    DONE.with(Cell::get)
}

#[cfg(test)]
mod tests {
    use super::operations;
    use crate::DInterval;

    /// An operation written as another counts once, and a selection not
    /// at all. Red where `mul_nonneg` or `scale_pow2` counts beside the
    /// product it hands its operands to.
    #[test]
    fn each_operation_counts_one() {
        let (a, b) = (
            DInterval::from_bounds(1.0, 2.0),
            DInterval::from_bounds(-3.0, 5.0),
        );
        let count = |f: &dyn Fn() -> DInterval| {
            let before = operations();
            let _ = std::hint::black_box(f());
            operations() - before
        };
        let one: [(&str, &dyn Fn() -> DInterval); 18] = [
            ("add", &|| a + b),
            ("sub", &|| a - b),
            ("mul", &|| a * b),
            ("div", &|| b / a),
            ("mul_nonneg on two corners", &|| b.mul_nonneg(a)),
            ("mul_nonneg handed on", &|| a.mul_nonneg(b)),
            ("scale_pow2", &|| a.scale_pow2(0.5)),
            ("sqrt", &|| a.sqrt()),
            ("powi", &|| b.powi(3)),
            ("powi of a reciprocal", &|| a.powi(-2)),
            ("sin", &|| a.sin()),
            ("cos", &|| a.cos()),
            ("tan", &|| a.tan()),
            ("asin", &|| a.asin()),
            ("acos", &|| a.acos()),
            ("atan", &|| a.atan()),
            ("atan2", &|| a.atan2(b)),
            ("a poisoned sum", &|| DInterval::nai() + a),
        ];
        for (name, f) in one {
            assert_eq!(count(f), 1, "{name}");
        }
        for f in [&|| -a, &|| a.hull(b), &|| b.abs()] as [&dyn Fn() -> DInterval; 3] {
            assert_eq!(count(f), 0);
        }
    }
}
