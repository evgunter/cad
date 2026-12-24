//! **A constant of the model enters by where it comes from** (the crate
//! README, DL5.2, the table's last row). Three of its doors live here:
//! the one a number written in the source enters by ([`Lit`],
//! [`lit!`](crate::lit)), the one an integer enters by ([`Integer`])
//! and the one a share enters by ([`Share`]). A band enters as
//! [`BandWidth`](crate::BandWidth), on the tolerance type, an authored
//! value through the document's parameter door, and a test's number
//! through the test's door (`geom_core::test_support::fixture`, which
//! only test builds compile).
//!
//! No door enters a quotient as a bare number. `i` of `n` along a span
//! is [`Real::station`], which takes the span's two ends at the scalar
//! and two unsigned integers ([`Natural`]), forms the share `i/n` at
//! the scalar and returns a point of the span: it refuses `n = 0` and
//! `i > n`. A number another formula must agree with exactly is
//! computed at the scalar from its integers and literals.
//!
//! What each holds by type, and what it does not:
//!
//! - a [`Lit`] is built only from a [`Constant`]'s associated `const`
//!   and has no arithmetic, so a run can pick one and cannot make one;
//! - an [`Integer`] is an integer type and nothing else. An integer cast
//!   from a computed float is still an integer: the type does not see
//!   that, and no gate does;
//! - a [`Share`] is built only from two unsigned integers under 2⁵³,
//!   the second not zero, and has no arithmetic: the `f64` structure
//!   that holds it (a knot, a break) and the scalar it enters read the
//!   one value, the correctly rounded quotient;
//! - a [`BandWidth`](crate::BandWidth) is built only from a
//!   [`Band`](crate::Band) or the run's tolerance, and a `Band` built
//!   or padded from a computed `f64` (`Band::new`, `Band::padded`)
//!   yields a width of that number: nothing holds that;
//! - the authored doors (`editor_core::expr::authored`,
//!   `pncad::authoring::real`) take an `f64` and check nothing. Their
//!   callers are a pinned list (`scripts/gates/from-f64-allowlist.sh`).
//!
//! What each is at every scalar ([`Real::lit`], [`Real::integer`],
//! [`Real::share`]):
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
//! A share is not made from an `f64`, and a station takes its span's
//! ends at the scalar and two integers, never a fraction:
//!
//! ```compile_fail,E0277
//! let _ = geom_core::Share::of(0.25_f64, 1_u32);
//! ```
//!
//! ```compile_fail,E0451
//! let _ = geom_core::Share { num: 1.0, den: 4.0 };
//! ```
//!
//! ```compile_fail,E0277
//! let _: geom_core::Share = 0.25_f64.into();
//! ```
//!
//! ```compile_fail,E0277
//! use geom_core::Real;
//! fn quarter_way<T: Real>(t0: T, t1: T) -> T {
//!     T::station(t0, t1, 0.25_f64, 1_u32)
//! }
//! ```
//!
//! ```compile_fail,E0308
//! use geom_core::Real;
//! fn quarter_way<T: Real>(t0: f64, t1: f64) -> T {
//!     T::station(t0, t1, 1_u32, 4_u32)
//! }
//! ```
//!
//! nor a signed index, which could name a point before the span:
//!
//! ```compile_fail,E0277
//! use geom_core::Real;
//! fn before<T: Real>(t0: T, t1: T) -> T {
//!     T::station(t0, t1, -1_i32, 4_u32)
//! }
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
//! let quarter = geom_core::Share::of(1_u32, 4_u32);
//! assert_eq!(quarter.get(), 0.25);
//! assert_eq!(f64::share(quarter), 0.25);
//! fn quarter_way<T: Real>(t0: T, t1: T) -> T {
//!     T::station(t0, t1, 1_u32, 4_u32)
//! }
//! assert_eq!(quarter_way(2.0, 6.0), 3.0);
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

/// **An unsigned integer**: an index or a count of a schedule, the two
/// integers a [`Share`] and a station ([`Real::station`]) are formed
/// from. Implemented for the unsigned integer types and nothing else.
pub trait Natural: Integer {}

macro_rules! natural {
    ($($int:ty),*) => {$(
        impl Natural for $int {}
    )*};
}
natural!(u8, u16, u32, u64, u128, usize);

/// The first integer an `f64` no longer holds beside its neighbours,
/// 2⁵³: under it an integer is its `f64` exactly, and the quotient of
/// two such `f64`s is the correctly rounded quotient of the integers.
const EXACT_BELOW: f64 = 9_007_199_254_740_992.0;

/// `num` and `den` as the `f64`s they are exactly.
///
/// # Panics
///
/// On a zero `den`, and on an integer of 2⁵³ or more: a broken
/// precondition of the caller's schedule, which no value of the model
/// reaches.
fn exact_pair<N: Natural, D: Natural>(num: N, den: D, what: &str) -> (f64, f64) {
    let (num, den) = (num.to_f64(), den.to_f64());
    assert!(den > 0.0, "{what}: {num} of {den}, a share of nothing");
    assert!(
        num < EXACT_BELOW && den < EXACT_BELOW,
        "{what}: {num} of {den}, an integer of 2^53 or more"
    );
    (num, den)
}

/// [`Real::lit`]'s body, the one step from a [`Lit`] to a scalar.
pub(crate) fn lit<T: Real>(c: Lit) -> T {
    // from_f64: door — the constant door's one step: a Lit, built only from a Constant's associated
    //   const
    T::from_f64(c.0)
}

/// [`Real::integer`]'s body, the one step from an integer to a scalar.
pub(crate) fn integer<T: Real, N: Integer>(n: N) -> T {
    // from_f64: door — the integer door's one step: an integer
    T::from_f64(n.to_f64())
}

/// **A share that `f64` structure holds bit for bit**: `num` of `den`,
/// the pair of unsigned integers a knot, a break or a schedule's
/// fraction is the quotient of. The structure reads [`Share::get`] and
/// the scalar enters the same value through [`Real::share`], so the two
/// cannot drift apart. Built only from integers, with no arithmetic: a
/// share names a choice any nearby number would serve as, and a number
/// another formula must agree with exactly is computed at the scalar
/// (`T::integer(num) / T::integer(den)`).
#[derive(Clone, Copy, Debug)]
pub struct Share {
    num: f64,
    den: f64,
}

impl Share {
    /// `num` of `den`.
    ///
    /// # Panics
    ///
    /// On `den = 0`, and on an integer of 2⁵³ or more (which no count
    /// of things held in memory reaches): past it an integer is not its
    /// `f64`, and the quotient would not be the integers' own.
    #[must_use]
    pub fn of<N: Natural, D: Natural>(num: N, den: D) -> Self {
        let (num, den) = exact_pair(num, den, "Share::of");
        Self { num, den }
    }

    /// The share as the `f64` structure holds it: the correctly rounded
    /// quotient of the two integers, one division of two `f64`s that
    /// are the integers exactly.
    #[must_use]
    pub fn get(self) -> f64 {
        self.num / self.den
    }
}

/// [`Real::share`]'s body, the one step from a share to a scalar.
pub(crate) fn share<T: Real>(s: Share) -> T {
    // from_f64: door — the share door's one step: a Share, built only from two integers
    T::from_f64(s.get())
}

/// [`Real::station`]'s body: `t0 + (t1 − t0)·(i/n)`, the share the
/// quotient of the two integers formed at the scalar. At [`crate::Sym`]
/// that quotient is the form of the rational `i/n` (`sym::form`'s
/// constant fold), whether or not an `f64` holds it.
///
/// # Panics
///
/// On `n = 0`, on `i > n` (a point off the span), and on an integer of
/// 2⁵³ or more.
pub(crate) fn station<T: Real, I: Natural, N: Natural>(t0: T, t1: T, i: I, n: N) -> T {
    let (at, of) = exact_pair(i, n, "Real::station");
    assert!(
        at <= of,
        "Real::station: {at} of {of}, a point off the span"
    );
    t0 + (t1 - t0) * (integer::<T, I>(i) / integer::<T, N>(n))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Dual64, Interval, Sym};

    crate::decisions! {
        /// What this file's rows decide.
        enum ConstantAsked {
            AStationsShareAtSym,
        }
    }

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
        assert_eq!(
            (
                crate::test_support::RawEnds::lo(i),
                crate::test_support::RawEnds::hi(i)
            ),
            (0.1, 0.1)
        );
        assert_eq!(f64::lit(SHARES[1]), 0.75);
        assert_eq!(lit!(3.0 * f64::EPSILON).get(), 3.0 * f64::EPSILON);
    }

    #[test]
    fn a_constant_an_integer_and_a_share_are_literals_at_sym() {
        assert!(is_literal(Sym::<f64>::lit(lit!(0.5)), 0.5));
        assert!(is_literal(Sym::<f64>::integer(7_usize), 7.0));
        assert!(is_literal(Sym::<f64>::integer(-3_i32), -3.0));
        assert!(is_literal(
            Sym::<f64>::share(Share::of(1_u32, 3_u32)),
            1.0 / 3.0
        ));
        // An opaque unknown of the same value is a different node: what
        // the doors would be if they entered through `from_computed`.
        assert!(!is_literal(Sym::<f64>::from_computed(0.5), 0.5));
    }

    #[test]
    fn a_constant_and_an_integer_carry_no_tangent() {
        let parts = |d: Dual64| (d.value, d.deriv);
        assert_eq!(parts(<Dual64 as Real>::lit(lit!(0.5))), (0.5, 0.0));
        assert_eq!(parts(Dual64::integer(4_u32)), (4.0, 0.0));
        assert_eq!(parts(Dual64::share(Share::of(1_u32, 4_u32))), (0.25, 0.0));
    }

    #[test]
    fn an_integer_is_exact_up_to_two_to_the_53() {
        assert_eq!(f64::integer(u32::MAX), 4_294_967_295.0);
        assert_eq!(f64::integer(i32::MIN), -2_147_483_648.0);
        assert_eq!(f64::integer(1_u64 << 53), 9_007_199_254_740_992.0);
        assert_eq!(f64::integer(0_usize).to_bits(), 0.0_f64.to_bits());
        let i = Interval::integer(3_u8);
        assert_eq!(
            (
                crate::test_support::RawEnds::lo(i),
                crate::test_support::RawEnds::hi(i)
            ),
            (3.0, 3.0)
        );
    }

    #[test]
    fn a_share_is_the_f64_quotient_as_a_point() {
        let third = Share::of(1_usize, 3_usize);
        assert_eq!(third.get().to_bits(), (1.0_f64 / 3.0).to_bits());
        let q = Interval::share(third);
        assert_eq!(
            (
                crate::test_support::RawEnds::lo(q),
                crate::test_support::RawEnds::hi(q)
            ),
            (third.get(), third.get())
        );
        assert_eq!(f64::share(Share::of(2_u32, 4_u32)), 0.5);
    }

    /// A station is `t0 + (t1 − t0)·(i/n)` in that order at every
    /// scalar, the share formed there: the `f64` bits of the rounded
    /// share, a point at an interval for a dyadic share and the
    /// quotient's enclosure otherwise, each end's tangent weighted by
    /// its side of the share at a dual.
    #[test]
    fn a_station_is_a_point_of_its_span_at_each_scalar() {
        let (t0, t1) = (0.1_f64, 0.7_f64);
        for (i, n) in [(0_u32, 3_u32), (1, 3), (2, 3), (3, 3), (5, 64), (3, 8)] {
            let f = Share::of(i, n).get();
            assert_eq!(
                f64::station(t0, t1, i, n).to_bits(),
                (t0 + (t1 - t0) * f).to_bits(),
                "f64 station {i} of {n}"
            );
            assert_eq!(f64::station(0.0, 1.0, i, n).to_bits(), f.to_bits());
            let (a, b) = (Interval::from_f64(t0), Interval::from_f64(t1));
            let at = Interval::station(a, b, i, n);
            let by_hand = a + (b - a) * (Interval::integer(i) / Interval::integer(n));
            assert_eq!(
                [
                    crate::test_support::RawEnds::lo(at),
                    crate::test_support::RawEnds::hi(at)
                ]
                .map(f64::to_bits),
                [
                    crate::test_support::RawEnds::lo(by_hand),
                    crate::test_support::RawEnds::hi(by_hand)
                ]
                .map(f64::to_bits),
                "Interval station {i} of {n}"
            );
            // Over a span with point ends the share is all the width
            // there is: none for a share an `f64` holds, and an
            // enclosure of the rational, about its rounding, otherwise.
            let unit = Interval::station(Interval::zero(), Interval::one(), i, n);
            let (lo, hi) = (
                crate::test_support::RawEnds::lo(unit),
                crate::test_support::RawEnds::hi(unit),
            );
            assert!(lo <= f && f <= hi, "unit-span station {i} of {n}");
            // The rounded quotient is the rational exactly where its
            // product with `n` leaves no residue.
            let held = f.mul_add(f64::from(n), -f64::from(i)) == 0.0;
            assert_eq!(lo.to_bits() == hi.to_bits(), held, "{i} of {n} a point");
        }
        let d = Dual64::station(
            Dual64 {
                value: 2.0,
                deriv: 1.0,
            },
            Dual64 {
                value: 6.0,
                deriv: 5.0,
            },
            1_u32,
            4_u32,
        );
        assert_eq!((d.value, d.deriv), (3.0, 2.0));
    }

    /// At `Sym` a station is affine in its two ends with the rational
    /// `i/n` its coefficient: it keeps their symbols, and it is not the
    /// form the rounded share makes.
    #[test]
    fn a_station_at_sym_keeps_its_ends_symbols() {
        let (t0, t1) = (Sym::<f64>::opaque(0.25), Sym::<f64>::opaque(2.0));
        let at = Sym::<f64>::station(t0, t1, 1_u32, 3_u32);
        let third = Sym::<f64>::integer(1_u32) / Sym::<f64>::integer(3_u32);
        assert_eq!(at.node(), (t0 + (t1 - t0) * third).node());
        let rounded = Sym::<f64>::share(Share::of(1_u32, 3_u32));
        assert!(at.node() != (t0 + (t1 - t0) * rounded).node());
        assert!(!is_literal(at, f64::station(0.25, 2.0, 1_u32, 3_u32)));
    }

    /// At `Sym` a station's share is the rational's form whether or not
    /// an `f64` holds it: the station at `3 of 8` keys the atom the same
    /// station written with the literal `0.375` keys, so `sqrt` of the
    /// two differ by the zero form, asked of the plain form alone.
    #[test]
    #[allow(clippy::expect_used)]
    fn a_stations_share_at_sym_is_the_form_of_its_literal() {
        let band = crate::predicate::Band::new(1.0e-9, 1.0e-8).expect("a band");
        let budget = crate::SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let (out, counts) = crate::sym::with_session_rules(budget, crate::SymRules::none(), || {
            let (t0, t1) = (Sym::<f64>::opaque(0.25), Sym::<f64>::opaque(2.0));
            let at = Sym::<f64>::station(t0, t1, 3_u32, 8_u32);
            let literal = t0 + (t1 - t0) * Sym::lit(lit!(0.375));
            assert!(at.node() != literal.node(), "two DAG nodes");
            crate::k_stats::decide(
                ConstantAsked::AStationsShareAtSym,
                crate::predicate::Margin::of(at.sqrt() - literal.sqrt()),
                band,
            )
        });
        assert!(matches!(out, Ok(crate::predicate::Sign::Zero)), "{out:?}");
        assert_eq!(counts.symbolic, 1, "the plain form proves it");
    }

    /// A station is a point of its span by what the method refuses: no
    /// station of an empty schedule, none past the far end.
    #[test]
    #[should_panic(expected = "a share of nothing")]
    fn a_station_of_no_pieces_is_refused() {
        let _ = f64::station(2.0, 6.0, 0_u32, 0_u32);
    }

    #[test]
    #[should_panic(expected = "a point off the span")]
    fn a_station_past_its_span_is_refused() {
        let _ = f64::station(2.0, 6.0, 5_u32, 1_u32);
    }

    #[test]
    #[should_panic(expected = "a share of nothing")]
    fn a_share_of_nothing_is_refused() {
        let _ = Share::of(1_u32, 0_u32);
    }

    /// Past 2⁵³ an integer is not its `f64`, and the quotient of the
    /// two `f64`s is not the integers' rounded quotient: refused, the
    /// last integer under it admitted.
    #[test]
    #[should_panic(expected = "2^53 or more")]
    fn a_share_of_an_integer_past_two_to_the_53_is_refused() {
        let _ = Share::of((1_u64 << 53) + 1, u64::MAX);
    }

    #[test]
    fn a_share_under_two_to_the_53_is_the_rounded_quotient() {
        let top = (1_u64 << 53) - 1;
        assert_eq!(Share::of(top, top).get().to_bits(), 1.0_f64.to_bits());
        assert_eq!(
            Share::of(1_u64, top).get().to_bits(),
            (1.0 / 9_007_199_254_740_991.0_f64).to_bits()
        );
    }
}
