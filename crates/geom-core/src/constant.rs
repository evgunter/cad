//! **A constant of the model enters by where it comes from** (the crate
//! README, DL5.2, the table's last row). Two of its doors live here: the
//! one a number written in the source enters by ([`Lit`], [`lit!`](crate::lit)) and
//! the one an integer enters by ([`Integer`]). A band enters as
//! [`BandWidth`](crate::BandWidth), on the tolerance type, and an
//! authored value through the document's parameter door.
//!
//! What each holds by type, and what it does not:
//!
//! - a [`Lit`] is built only from a [`Constant`]'s associated `const`
//!   and has no arithmetic, so a run can pick one and cannot make one;
//! - an [`Integer`] is an integer type and nothing else. An integer cast
//!   from a computed float is still an integer: the type does not see
//!   that, and no gate does;
//! - a [`BandWidth`](crate::BandWidth) is built only from a
//!   [`Band`](crate::Band) or the run's tolerance, and a `Band` built
//!   or padded from a computed `f64` (`Band::new`, `Band::padded`)
//!   yields a width of that number: nothing holds that;
//! - the authored doors (`editor_core::expr::authored`,
//!   `pncad::authoring::real`) take an `f64` and check nothing. Their
//!   callers are a pinned list (`scripts/gates/from-f64-allowlist.sh`).
//!
//! What each is at every scalar ([`Real::lit`], [`Real::integer`],
//! [`Real::count_ratio`]):
//!
//! - `f64`: the number;
//! - an enclosure scalar: its point;
//! - [`Sym`](crate::Sym): a literal, the claim that it is the same
//!   number at every valuation of the document's unknowns. A number in
//!   the source is. An integer is: a count of the structure the run
//!   selected, which a symbolic identity is stated over, or a rational's
//!   part;
//! - a dual: a zero tangent, the derivative of a number that no
//!   parameter moves.
//!
//! A runtime `f64` has no way in:
//!
//! ```compile_fail,E0435
//! fn computed(x: f64) -> geom_core::Lit {
//!     geom_core::lit!(x)
//! }
//! ```
//!
//! ```compile_fail,E0015
//! fn read() -> f64 {
//!     0.5
//! }
//! let _ = geom_core::lit!(read());
//! ```
//!
//! ```compile_fail,E0423
//! let _ = geom_core::Lit(0.5);
//! ```
//!
//! ```compile_fail,E0277
//! use geom_core::Real;
//! let _ = f64::integer(0.5_f64);
//! ```
//!
//! and beside each, what does enter:
//!
//! ```
//! use geom_core::{Real, lit};
//! const QUARTER: f64 = 0.25;
//! const fn twice(x: f64) -> f64 {
//!     2.0 * x
//! }
//! assert_eq!(f64::lit(lit!(twice(QUARTER))), 0.5);
//! assert_eq!(f64::integer(3_usize), 3.0);
//! assert_eq!(f64::count_ratio(1_u32, 4_u32), 0.25);
//! ```
//!
//! The seal on [`Integer`] and the outer generic `lit!` cannot name:
//!
//! ```compile_fail,E0277
//! struct Mine;
//! impl geom_core::Integer for Mine {}
//! ```
//!
//! ```compile_fail,E0401
//! fn of<const N: usize>() -> geom_core::Lit {
//!     geom_core::lit!(N as f64)
//! }
//! ```
//!
//! What a `Lit` admits beyond a literal: a `const fn` of any shape; an
//! immutable `static`; a marker generic over a `const` parameter, one
//! constant per instantiation; a hand-written [`Constant`] whose value
//! reads the build environment (`env!`), a number the build wrote
//! rather than the source. A run can index a table of `Lit`s or pick
//! an instantiation, which selects among those numbers.

use crate::Real;

/// A marker whose number is fixed when the crate is compiled: the one
/// thing a [`Lit`] is built from. [`lit!`](crate::lit) writes the marker.
pub trait Constant {
    /// The number.
    const VALUE: f64;
}

/// **A number fixed when the crate is compiled**: a literal, a `const`,
/// a `const fn` of them. It has no constructor that takes a value and
/// no arithmetic (a product of constants is `lit!(a * b)`), so a run
/// can select one and cannot compose one; it is `Copy` and can sit in
/// a `const` table, which a run may index.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Lit(f64);

impl Lit {
    /// The constant `K` names.
    #[must_use]
    pub const fn of<K: Constant>() -> Self {
        Self(K::VALUE)
    }

    /// The number, for the `f64` structure that reads the same table
    /// (a comparison, a schedule's index).
    #[must_use]
    pub const fn get(self) -> f64 {
        self.0
    }
}

/// A [`Lit`] of a constant expression: the expression is bound to an
/// associated `const`, so one that reads a runtime value does not
/// compile. It cannot name a generic parameter of the function it
/// stands in (an item sees none); a constant that depends on one is a
/// [`Constant`] written by hand.
#[macro_export]
macro_rules! lit {
    ($value:expr) => {{
        struct K;
        impl $crate::Constant for K {
            const VALUE: f64 = $value;
        }
        $crate::Lit::of::<K>()
    }};
}

mod sealed {
    pub trait Whole: Copy {
        /// The integer as an `f64`.
        fn to_f64(self) -> f64;
    }
}

/// **An integer**: a count, an index, a degree, a winding, a rational's
/// part. The door's evidence is integrality: implemented for the
/// integer types and nothing else, so what enters through
/// [`Real::integer`] was an integer when it entered.
///
/// Exact for every magnitude up to 2⁵³, which the narrow types cannot
/// pass and no count of things held in memory reaches; a wider integer
/// past it enters as the nearest `f64`.
pub trait Integer: sealed::Whole {}

macro_rules! integer_lossless {
    ($($int:ty),*) => {$(
        impl sealed::Whole for $int {
            fn to_f64(self) -> f64 {
                f64::from(self)
            }
        }
        impl Integer for $int {}
    )*};
}
macro_rules! integer_wide {
    ($($int:ty),*) => {$(
        impl sealed::Whole for $int {
            #[allow(clippy::cast_precision_loss)]
            fn to_f64(self) -> f64 {
                self as f64
            }
        }
        impl Integer for $int {}
    )*};
}
integer_lossless!(u8, u16, u32, i8, i16, i32);
integer_wide!(u64, i64, u128, i128, usize, isize);

/// [`Real::lit`]'s body, the one step from a [`Lit`] to a scalar.
pub(crate) fn lit<T: Real>(c: Lit) -> T {
    T::from_f64(c.0)
}

/// [`Real::integer`]'s body, the one step from an integer to a scalar.
pub(crate) fn integer<T: Real, N: Integer>(n: N) -> T {
    T::from_f64(n.to_f64())
}

/// [`Real::count_ratio`]'s body.
pub(crate) fn count_ratio<T: Real, N: Integer, D: Integer>(num: N, den: D) -> T {
    T::from_f64(num.to_f64() / den.to_f64())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Dual64, Interval, Sym};

    const SHARES: [Lit; 2] = [lit!(0.25), lit!(3.0 / 4.0)];

    /// Whether a `Sym` value is one literal node of this number, which
    /// is what each door claims there.
    fn is_literal(x: Sym<f64>, value: f64) -> bool {
        x.node() == <Sym<f64> as Real>::from_f64(value).node()
    }

    #[test]
    fn a_constant_is_the_number_at_f64_and_its_point_at_an_interval() {
        assert_eq!(f64::lit(lit!(0.1)).to_bits(), 0.1_f64.to_bits());
        let i = Interval::lit(lit!(0.1));
        assert_eq!((crate::Bounds::lo(i), crate::Bounds::hi(i)), (0.1, 0.1));
        assert_eq!(f64::lit(SHARES[1]), 0.75);
        assert_eq!(lit!(3.0 * f64::EPSILON).get(), 3.0 * f64::EPSILON);
    }

    #[test]
    fn a_constant_an_integer_and_a_count_ratio_are_literals_at_sym() {
        assert!(is_literal(Sym::<f64>::lit(lit!(0.5)), 0.5));
        assert!(is_literal(Sym::<f64>::integer(7_usize), 7.0));
        assert!(is_literal(Sym::<f64>::integer(-3_i32), -3.0));
        assert!(is_literal(Sym::<f64>::count_ratio(1_u32, 3_u32), 1.0 / 3.0));
        // An opaque unknown of the same value is a different node: what
        // the doors would be if they entered through `from_computed`.
        assert!(!is_literal(Sym::<f64>::from_computed(0.5), 0.5));
    }

    #[test]
    fn a_constant_and_an_integer_carry_no_tangent() {
        let parts = |d: Dual64| (d.value, d.deriv);
        assert_eq!(parts(<Dual64 as Real>::lit(lit!(0.5))), (0.5, 0.0));
        assert_eq!(parts(Dual64::integer(4_u32)), (4.0, 0.0));
        assert_eq!(parts(Dual64::count_ratio(1_u32, 4_u32)), (0.25, 0.0));
    }

    #[test]
    fn an_integer_is_exact_up_to_two_to_the_53() {
        assert_eq!(f64::integer(u32::MAX), 4_294_967_295.0);
        assert_eq!(f64::integer(i32::MIN), -2_147_483_648.0);
        assert_eq!(f64::integer(1_u64 << 53), 9_007_199_254_740_992.0);
        assert_eq!(f64::integer(0_usize).to_bits(), 0.0_f64.to_bits());
        let i = Interval::integer(3_u8);
        assert_eq!((crate::Bounds::lo(i), crate::Bounds::hi(i)), (3.0, 3.0));
    }

    #[test]
    fn a_count_ratio_is_the_f64_quotient_as_a_point() {
        let q = Interval::count_ratio(1_usize, 3_usize);
        let third = 1.0_f64 / 3.0;
        assert_eq!((crate::Bounds::lo(q), crate::Bounds::hi(q)), (third, third));
        assert_eq!(f64::count_ratio(2_u32, 4_u32), 0.5);
    }
}
