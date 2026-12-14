//! **A record's every scalar, carried to another scalar by one total
//! map** (DUAL-DESIGN DL3's copy-out: a body at a dual is copied out as
//! a body at its base scalar by the one map every stored record
//! derives).
//!
//! [`MapScalar<T>`] is a record at scalar `T` rebuilt at scalar `U`:
//! every scalar it holds crossed by a sealed [`Lift`], every structure
//! kept. It is total by the compiler, two ways:
//!
//! - **derived** (`#[derive(MapScalar)]`): every field is bound by
//!   pattern and rebuilt; a field whose type names `T` goes through its
//!   own map, so a field added to the type is mapped the day it is
//!   added, and one whose type has no map does not compile; a field
//!   whose type names no `T` must be [`HoldsNoScalar`], which no
//!   certificate is; and a type with a second type parameter, through
//!   which a field could reach `T` unseen, is refused;
//! - **written by hand** where a record does not cross as itself (an
//!   edge, a chart row: their certificates are earned at the target,
//!   never carried): the record's fields are destructured by name with
//!   no `..` in one place (`geom_brep::EdgeCurve::restated_spec`,
//!   `geom::ApproxSurface`'s spec), so a field added there does not
//!   compile until it is mapped or dropped by name.
//!
//! A derived record whose field names the scalar through a type with no
//! map does not compile:
//!
//! ```compile_fail,E0277
//! use geom_core::Real;
//! struct Unmapped<T>(T);
//! #[derive(geom_core::MapScalar)]
//! struct Held<T: Real> {
//!     kept: Unmapped<T>,
//! }
//! ```
//!
//! and the same record with a mapped field does:
//!
//! ```
//! use geom_core::Real;
//! #[derive(geom_core::MapScalar)]
//! struct Held<T: Real> {
//!     kept: geom_core::Point3<T>,
//! }
//! ```
//!
//! The derive bounds its impl on the scalar's `Real`, not the type, so a
//! type bounded only on what its own methods read derives as it is:
//!
//! ```
//! #[derive(Clone, Copy, geom_core::MapScalar)]
//! struct Speed<T: Copy> {
//!     bound: T,
//! }
//! let image = geom_core::scalar_map::mapped(
//!     &Speed { bound: geom_core::Dual64::new(2.0, 1.0) },
//!     &geom_core::lift::ValueChannel,
//! );
//! assert_eq!(image.bound, 2.0);
//! ```
//!
//! The derive refuses, loudly, every shape it cannot map whole:
//!
//! ```compile_fail
//! // A second type parameter, through which a field could reach the
//! // scalar unseen; bounded so that the refusal is all that is wrong.
//! use geom_core::scalar_map::HoldsNoScalar;
//! #[derive(geom_core::MapScalar)]
//! struct Held<T: geom_core::Real, P: HoldsNoScalar> {
//!     at: T,
//!     other: P,
//! }
//! ```
//!
//! ```compile_fail
//! // A lifetime: a stored record borrows nothing. The borrowed field
//! // would otherwise cross, so the refusal is all that is wrong.
//! #[derive(geom_core::MapScalar)]
//! struct Held<'a, T: geom_core::Real> {
//!     at: T,
//!     flag: &'a bool,
//! }
//! ```
//!
//! ```compile_fail
//! // `scalar = …` naming no parameter.
//! #[derive(geom_core::MapScalar)]
//! #[map_scalar(scalar = Q)]
//! struct Held<T: geom_core::Real> {
//!     at: T,
//! }
//! ```
//!
//! ```compile_fail,E0277
//! // A field naming the scalar through a type with no map.
//! #[derive(geom_core::MapScalar)]
//! struct Held<T: geom_core::Real> {
//!     marker: core::marker::PhantomData<T>,
//! }
//! ```
//!
//! ```compile_fail,E0277
//! // A field naming the scalar through its associated type.
//! #[derive(geom_core::MapScalar)]
//! struct Held<T: geom_core::Real> {
//!     expression: Option<T::Expression>,
//! }
//! ```
//!
//! A certificate-kind type has no map, so a field holding one does not
//! cross by type (each certifying crate pins its own).
//!
//! **An `Arc` maps to a new `Arc`**: two holders of one payload hold
//! two images. A holder whose readers name a payload by its address
//! (one spline surface under two surface slots,
//! `geom::Surface::shares_content_by`) keeps that sharing in its own map
//! (`topo::copy_out`'s surface slots).
//!
//! The families that already crossed scalars by their own doors
//! (`geom::Curve3::map_scalar`, `geom::Surface::map_scalar`, the NURBS
//! nets', a chart row's image) are this map's leaves: their impls of
//! [`MapScalar`] call those doors.
//!
//! **What it is at each lift**: the image means what the lift says.
//!
//! - **[`crate::lift::ValueChannel`]**: at `f64`, `Interval` and `Probe`
//!   the identity on every scalar, a copy only of the structure. At a
//!   dual it is the value channel, bit for bit (a dual of one slot or
//!   many alike: each slot is tangent, none crosses). At `Sym` the image
//!   is `Sym<T::Value>`, node for node.
//! - **[`crate::lift::Embed`]**: an `f64` record embedded at another
//!   scalar, each number its exact image there (a point enclosure, a
//!   constant jet).
//! - **[`crate::lift::Certified`]**: a record read as the enclosure of
//!   its brackets, a sign decided on a bracket decided on the image.
//! - **`Stated`** (test-support): the row's own map, answered for by
//!   the row (`stored_numbers` records each number through it).

use std::sync::Arc;

use crate::Real;
use crate::lift::Lift;

/// **A record at scalar `T`, rebuilt at any scalar `U`** (the module
/// docs). Derive it (`#[derive(MapScalar)]`) or write it with every
/// field destructured by name.
///
/// The method's name is no inherent door's: a geometry type's own
/// `map_scalar` may carry what this map drops (an approximating
/// surface's certificate), and method syntax would pick it silently.
pub trait MapScalar<T: Real> {
    /// The record at scalar `U`.
    type At<U: Real>;

    /// This record with every scalar crossed by `lift`, every structure
    /// kept.
    fn crossed_to<U: Real>(&self, lift: &dyn Lift<T, U>) -> Self::At<U>;
}

/// **A type that holds no scalar and no proof**: a key, a flag, a count,
/// a name. A field of a derived record whose type names no scalar must
/// be one, and crosses unchanged ([`no_scalar`]); no certificate type is
/// one, so a certificate that names no scalar does not cross a derived
/// record either:
///
/// ```compile_fail,E0277
/// #[derive(Clone, Copy)]
/// struct Proof {
///     residual: f64,
/// }
/// #[derive(geom_core::MapScalar)]
/// struct Held<T: geom_core::Real> {
///     at: T,
///     proof: Proof,
/// }
/// ```
///
/// An `f64` is a number and so not one: a stored `f64` in a record
/// generic over its scalar is a decision for that record's own map.
pub trait HoldsNoScalar: Clone {}

/// `x` unchanged: a [`HoldsNoScalar`] field of a derived record.
#[must_use]
pub fn no_scalar<X: HoldsNoScalar>(x: &X) -> X {
    x.clone()
}

macro_rules! holds_no_scalar {
    ($($t:ty),* $(,)?) => { $(impl HoldsNoScalar for $t {})* };
}
holds_no_scalar!(
    bool,
    char,
    u8,
    u16,
    u32,
    u64,
    usize,
    i8,
    i16,
    i32,
    i64,
    isize,
    &'static str,
    String,
);
impl<X: HoldsNoScalar> HoldsNoScalar for Option<X> {}
impl<X: HoldsNoScalar> HoldsNoScalar for Vec<X> {}
impl<X: HoldsNoScalar> HoldsNoScalar for Box<X> {}
impl<X: HoldsNoScalar> HoldsNoScalar for &X {}
impl<X: HoldsNoScalar> HoldsNoScalar for Arc<X> {}
impl<X: HoldsNoScalar, const N: usize> HoldsNoScalar for [X; N] {}
impl<A: HoldsNoScalar, B: HoldsNoScalar> HoldsNoScalar for (A, B) {}

/// A scalar is its own record: the lift's image.
impl<T: Real> MapScalar<T> for T {
    type At<U: Real> = U;
    fn crossed_to<U: Real>(&self, lift: &dyn Lift<T, U>) -> U {
        lift.of(*self)
    }
}

impl<T: Real, X: MapScalar<T>> MapScalar<T> for Option<X> {
    type At<U: Real> = Option<X::At<U>>;
    fn crossed_to<U: Real>(&self, lift: &dyn Lift<T, U>) -> Self::At<U> {
        self.as_ref().map(|x| x.crossed_to(lift))
    }
}

impl<T: Real, X: MapScalar<T>> MapScalar<T> for Vec<X> {
    type At<U: Real> = Vec<X::At<U>>;
    fn crossed_to<U: Real>(&self, lift: &dyn Lift<T, U>) -> Self::At<U> {
        self.iter().map(|x| x.crossed_to(lift)).collect()
    }
}

// No impl for `Box`: it is `#[fundamental]`, so a scalar could be a
// `Box` downstream and the scalar's own impl above would overlap. A
// boxed field is mapped by its record's hand-written impl.

/// An `Arc`'s payload mapped into a new `Arc` (the module docs).
impl<T: Real, X: MapScalar<T>> MapScalar<T> for Arc<X> {
    type At<U: Real> = Arc<X::At<U>>;
    fn crossed_to<U: Real>(&self, lift: &dyn Lift<T, U>) -> Self::At<U> {
        Arc::new((**self).crossed_to(lift))
    }
}

impl<T: Real, X: MapScalar<T>, const N: usize> MapScalar<T> for [X; N] {
    type At<U: Real> = [X::At<U>; N];
    fn crossed_to<U: Real>(&self, lift: &dyn Lift<T, U>) -> Self::At<U> {
        core::array::from_fn(|i| self[i].crossed_to(lift))
    }
}

impl<T: Real, A: MapScalar<T>, B: MapScalar<T>> MapScalar<T> for (A, B) {
    type At<U: Real> = (A::At<U>, B::At<U>);
    fn crossed_to<U: Real>(&self, lift: &dyn Lift<T, U>) -> Self::At<U> {
        let (a, b) = self;
        (a.crossed_to(lift), b.crossed_to(lift))
    }
}

impl<T: Real, A: MapScalar<T>, B: MapScalar<T>, C: MapScalar<T>> MapScalar<T> for (A, B, C) {
    type At<U: Real> = (A::At<U>, B::At<U>, C::At<U>);
    fn crossed_to<U: Real>(&self, lift: &dyn Lift<T, U>) -> Self::At<U> {
        let (a, b, c) = self;
        (a.crossed_to(lift), b.crossed_to(lift), c.crossed_to(lift))
    }
}

/// A direction crosses by its own door ([`crate::UnitVec3::map_scalar`]),
/// which says what it is between witness kinds.
impl<T: Real> MapScalar<T> for crate::UnitVec3<T> {
    type At<U: Real> = crate::UnitVec3<U>;
    fn crossed_to<U: Real>(&self, lift: &dyn Lift<T, U>) -> Self::At<U> {
        (*self).map_scalar(|x| lift.of(x))
    }
}

/// A placement crosses by its own door ([`crate::RigidMotion::map_scalar`]).
impl<T: Real> MapScalar<T> for crate::RigidMotion<T> {
    type At<U: Real> = crate::RigidMotion<U>;
    fn crossed_to<U: Real>(&self, lift: &dyn Lift<T, U>) -> Self::At<U> {
        (*self).map_scalar(|x| lift.of(x))
    }
}

/// `x` at `U` through `lift` ([`MapScalar::crossed_to`]).
pub fn mapped<T: Real, U: Real, X: MapScalar<T>>(x: &X, lift: &dyn Lift<T, U>) -> X::At<U> {
    x.crossed_to(lift)
}

/// **Every scalar `x` holds, in its map's order, each as its `Debug`**
/// (an `f64`'s round-trips its bits but for a NaN's payload): a typed
/// reading of a record's stored numbers, total as the map is, for a row
/// that compares two records field by field.
#[cfg(any(test, feature = "test-support"))]
pub fn stored_numbers<T: Real, X: MapScalar<T>>(x: &X) -> Vec<String> {
    let seen = core::cell::RefCell::new(Vec::new());
    let record = crate::lift::Stated(|t: T| {
        seen.borrow_mut().push(format!("{t:?}"));
        t
    });
    let _ = x.crossed_to(&record);
    seen.into_inner()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::float_cmp, clippy::panic, dead_code)]
mod tests {
    use super::MapScalar;
    use crate::{Dual64, Point3, Real};
    use std::sync::Arc;

    #[derive(crate::MapScalar, Clone, Debug)]
    struct Held<T: Real> {
        at: Point3<T>,
        weight: T,
        span: (T, T),
        name: &'static str,
        net: [Arc<Vec<T>>; 2],
    }

    #[derive(crate::MapScalar, Clone, Debug)]
    struct Pair<T: Real>(T, T);

    #[derive(crate::MapScalar, Clone, Debug)]
    enum Shaped<T: Real> {
        Unit,
        Tuple(T, u32),
        Named { at: Point3<T>, flag: bool },
    }

    #[derive(crate::MapScalar, Clone, Debug)]
    struct Rows<T: Real, const N: usize> {
        rows: [T; N],
    }

    #[derive(crate::MapScalar, Clone, Debug)]
    struct Bounded<T>
    where
        T: Real,
    {
        at: T,
    }

    #[derive(crate::MapScalar, Clone, Debug)]
    #[map_scalar(scalar = S)]
    struct Named<S: Real> {
        at: S,
    }

    #[derive(crate::MapScalar, Clone, Debug)]
    struct Defaulted<T: Real = f64> {
        at: T,
    }

    /// A field named as the derive's own bindings were once named.
    #[derive(crate::MapScalar, Clone, Debug)]
    struct Shadowing<T: Real> {
        by: T,
        lift: T,
    }

    /// **The derive's shapes each map**: a tuple struct, a unit variant
    /// beside a tuple and a named one, a const generic, a where-clause,
    /// a named scalar, a defaulted scalar, fields named as a map's
    /// parameter is. Red with a scalar crossed doubled.
    #[test]
    fn every_shape_the_derive_takes_maps() {
        let lift = crate::lift::ValueChannel;
        let d = |v: f64| Dual64::new(v, 9.0);
        let Pair(a, b) = super::mapped(&Pair(d(1.0), d(2.0)), &lift);
        assert_eq!((a, b), (1.0, 2.0), "a tuple struct");
        assert!(
            matches!(super::mapped(&Shaped::<Dual64>::Unit, &lift), Shaped::Unit),
            "a unit variant"
        );
        assert!(
            matches!(super::mapped(&Shaped::Tuple(d(3.0), 7), &lift), Shaped::Tuple(x, 7) if x == 3.0),
            "a tuple variant, its count cloned"
        );
        let Shaped::Named { at, flag } = super::mapped(
            &Shaped::Named {
                at: Point3::new(d(4.0), d(5.0), d(6.0)),
                flag: true,
            },
            &lift,
        ) else {
            panic!("a named variant maps to itself")
        };
        assert_eq!((at.x, at.z, flag), (4.0, 6.0, true), "a named variant");
        assert_eq!(
            super::mapped(
                &Rows {
                    rows: [d(1.5), d(2.5)]
                },
                &lift
            )
            .rows,
            [1.5, 2.5],
            "a const generic"
        );
        assert_eq!(
            super::mapped(&Bounded { at: d(8.0) }, &lift).at,
            8.0,
            "a where-clause"
        );
        assert_eq!(
            super::mapped(&Named { at: d(0.5) }, &lift).at,
            0.5,
            "a named scalar"
        );
        assert_eq!(
            super::mapped(&Defaulted { at: d(0.25) }, &lift).at,
            0.25,
            "a defaulted scalar"
        );
        let s = super::mapped(
            &Shadowing {
                by: d(1.0),
                lift: d(2.0),
            },
            &lift,
        );
        assert_eq!(
            (s.by, s.lift),
            (1.0, 2.0),
            "fields named as the map's parameter"
        );
    }

    /// **A dual record's image is its value channel, bit for bit**: a
    /// point, a bare scalar, a pair, a field with no scalar and an
    /// `Arc`'s payload. Red with a scalar crossed doubled.
    #[test]
    fn a_dual_record_maps_to_its_value_channel() {
        let net = Arc::new(vec![Dual64::new(0.1, 7.0), Dual64::new(-2.5, 1.0)]);
        let held = Held {
            at: Point3::new(
                Dual64::new(1.0, 2.0),
                Dual64::new(f64::MIN_POSITIVE, -1.0),
                Dual64::new(-0.0, 3.0),
            ),
            weight: Dual64::new(3.25, 9.0),
            span: (Dual64::new(0.5, 1.0), Dual64::new(f64::INFINITY, 0.0)),
            name: "kept",
            net: [Arc::clone(&net), net],
        };
        let lift = crate::lift::Tangentless(|d: Dual64| d.without_tangent());
        let image: Held<f64> = held.crossed_to(&lift);
        assert_eq!(image.at.x.to_bits(), 1.0f64.to_bits(), "a point's x");
        assert_eq!(
            image.at.y.to_bits(),
            f64::MIN_POSITIVE.to_bits(),
            "a subnormal-adjacent y"
        );
        assert_eq!(image.at.z.to_bits(), (-0.0f64).to_bits(), "a signed zero");
        assert_eq!(image.weight, 3.25, "a bare scalar");
        assert_eq!(image.span.1, f64::INFINITY, "a pair's second");
        assert_eq!(image.name, "kept", "a field with no scalar is cloned");
        assert_eq!(*image.net[1], vec![0.1, -2.5], "the payload's values");
    }
}
