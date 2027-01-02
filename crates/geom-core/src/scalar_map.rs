//! **A record's projection: every scalar it holds read on its value
//! channel by one total map** (DUAL-DESIGN DL3's copy-out: a body at a
//! dual is copied out as a body at its base scalar by the one map every
//! stored record derives).
//!
//! [`MapScalar<T>`] is a record at scalar `T` rebuilt at `T::Value`
//! ([`MapScalar::projected`]): every scalar it holds read on its value
//! channel, every structure kept. The target is fixed by the record's
//! scalar and the map takes no argument, so no caller's closure crosses
//! a record. It is total by the compiler, two ways:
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
//! use geom_core::scalar_map::MapScalar;
//! let image = Speed { bound: geom_core::Dual64::new(2.0, 1.0) }.projected();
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
//! // A lifetime: a stored record borrows nothing. The borrowed field is
//! // one that holds no scalar by its own impl here, so the refusal is
//! // all that is wrong.
//! #[derive(Clone)]
//! struct Flag<'a>(&'a bool);
//! impl geom_core::scalar_map::HoldsNoScalar for Flag<'_> {}
//! #[derive(geom_core::MapScalar)]
//! struct Held<'a, T: geom_core::Real> {
//!     at: T,
//!     flag: Flag<'a>,
//! }
//! ```
//!
//! and with the field at `'static` and no lifetime parameter, the same
//! record derives:
//!
//! ```
//! #[derive(Clone)]
//! struct Flag<'a>(&'a bool);
//! impl geom_core::scalar_map::HoldsNoScalar for Flag<'_> {}
//! #[derive(geom_core::MapScalar)]
//! struct Held<T: geom_core::Real> {
//!     at: T,
//!     flag: Flag<'static>,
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
//! two images, but where the payload holds its own brackets and the walk
//! reads them ([`crate::lift::HoldsBrackets`]: a carrier's spline), which
//! is one image for every holder. A holder whose readers name a payload by its address
//! (one spline surface under two surface slots,
//! `geom::Surface::shares_content_by`) keeps that sharing in its own map
//! (`topo::copy_out`'s surface slots).
//!
//! The geometry families (`geom::Curve3`, `geom::Surface`, the NURBS
//! nets, a chart row's image) write their impls by hand over the same
//! walk; an approximating surface projects to the approximating surface
//! its spec makes at the target (`geom::ApproxSurface`), which holds no
//! certificate: a face's sits on its slot, earned at the target.
//!
//! **What the projection is at each scalar**: at `f64`, `Interval` and
//! `Probe` the identity on every scalar, a copy only of the structure.
//! At a dual it is the value channel, bit for bit (a dual of one slot or
//! many alike: each slot is tangent, none crosses). At `Sym` the image
//! is `Sym<T::Value>`, node for node.

use std::sync::Arc;

use crate::Real;
use crate::lift::{ValueChannel, Walk};

/// **A record at scalar `T`, and its projection to `T::Value`** (the
/// module docs). Derive it (`#[derive(MapScalar)]`) or write it with
/// every field destructured by name.
///
/// The one door is [`MapScalar::projected`]: its target is `T::Value`,
/// fixed by the record's scalar, and it takes no map.
pub trait MapScalar<T: Real> {
    /// The record at scalar `U`.
    type At<U: Real>;

    /// The record walked by `walk`, every structure kept: the derive's
    /// half, which [`MapScalar::projected`] and the named reads call. Its walk is sealed ([`Walk`]), so the
    /// target is the walk's and no caller's closure reaches a record.
    #[doc(hidden)]
    fn walked<W: Walk<T>>(&self, walk: &W) -> Self::At<W::To>;

    /// **This record at its scalar's value scalar**: a dual's value
    /// channel bit for bit, every other scalar's record a copy (a `Sym`
    /// node for node over its numeric channel's read).
    fn projected(&self) -> Self::At<T::Value> {
        self.walked(&ValueChannel)
    }
}

/// **Stored `f64` geometry read at an enclosing scalar**: the
/// inclusion, every number its point enclosure there
/// ([`crate::lift::InclusionTarget`], whose one member is [`crate::Interval`]).
/// Geometry only: a type opts in by naming itself (`impl Included for
/// …`), and no record a body stores beside its geometry (an edge, a row,
/// a certificate) does. Its target is the door's type parameter, sealed,
/// and it takes no map.
///
/// **What keeps a certificate out is its map, not this trait.** The trait
/// is open, so a crate can opt its own record in, but only a record with
/// a map ([`MapScalar`]) can be included. No certificate type has one:
/// each certifying crate pins its own (`geom_brep::PcurveCache`'s docs,
/// `geom`'s `scalar_lift`). A derived record cannot hold one either
/// ([`HoldsNoScalar`]: an `f64` field is a number and so not one). A
/// record that states a certificate's bound as a field at its scalar
/// `T`, and opts in, is that crate's own claim that the bound is
/// geometry. It is not sealed because the inclusion's geometry spans
/// `geom_core` and `geom`, and a seal one crate owns would need a second
/// door for the other.
///
/// ```compile_fail,E0599
/// use geom_core::scalar_map::Included;
/// let enclosed = geom_core::Point3::new(
///     geom_core::Interval::from_bounds(0.0, 1.0),
///     geom_core::Interval::from_bounds(0.0, 1.0),
///     geom_core::Interval::from_bounds(0.0, 1.0),
/// );
/// let _ = enclosed.included::<geom_core::Interval>();
/// ```
pub trait Included: MapScalar<f64> {
    /// This geometry at `U`, every number its point enclosure.
    fn included<U: crate::lift::InclusionTarget>(&self) -> Self::At<U> {
        self.walked(&crate::lift::Inclusion::new())
    }
}

impl Included for crate::Point3<f64> {}
impl Included for crate::Vec3<f64> {}
impl Included for crate::UnitVec3<f64> {}
impl Included for crate::UnitVec2<f64> {}
impl Included for crate::RigidMotion<f64> {}

/// **A record read at a build scalar by a rule its name states**: its
/// image is the same record at `f64` (a shadow a reader places on or
/// compares) or at `Interval` (its brackets, which a lane reads and
/// decides on at its own scalar). Not a crossing: no certificate rides
/// it, and the image is not this record at another scalar of its own
/// computation but a read of it, which no lane hands back as one.
///
/// **Opt-in, per record**, as [`Included`] is: geometry and the records
/// a reader states over it name themselves (`impl Reads<T> for …`). No
/// proof type (a searched root's proposal, a bisected or located root,
/// a walk's bracket) and no record that carries a certificate does, so
/// none is carried to another scalar by a read: only its own walk makes
/// one. The read asks nothing of a record's fields, though, and a proof
/// type keeps the map its projection needs. So what keeps a *wrapper* of
/// one out (a record that derives the map over a proof type and names
/// itself here) is only that none exists today. The bound that would
/// close it is filed
/// (`work/readreach/a-wrapper-record-carries-a-proof-type-through-the-named-reads.md`).
/// The `f64` shadows ([`Reads::point_values`],
/// [`Reads::bracket_middles`], [`Reads::lower_ends`],
/// [`Reads::certified_points`]) ask the record to be
/// [`HoldsNoDirection`] too: a direction or a frame at an enclosure has
/// no `f64` shadow (a unit vector's lower corner is not a unit vector).
///
/// ```compile_fail,E0277
/// use geom_core::scalar_map::{Included, Reads};
/// let d = geom_core::UnitVec3::<f64>::exact_x().included::<geom_core::Interval>();
/// let _ = d.bracket_middles();
/// ```
///
/// while the same direction's brackets are read:
///
/// ```
/// use geom_core::Bounds;
/// use geom_core::scalar_map::{Included, Reads};
/// let d = geom_core::UnitVec3::<f64>::exact_x().included::<geom_core::Interval>();
/// assert_eq!(d.read_brackets().get().x.ends().unwrap().lo(), 1.0);
/// ```
pub trait Reads<T: Real>: MapScalar<T> {
    /// **Each number's point value, NaN where it has none**
    /// ([`crate::SpanLocate::value_channel`]): a wide or poisoned value
    /// takes every NaN-catching arm of the reader.
    fn point_values(&self) -> Self::At<f64>
    where
        T: crate::SpanLocate,
        Self: HoldsNoDirection,
    {
        self.walked(&crate::lift::PointValues::new())
    }

    /// **Each number's bracket's middle**, NaN at poison
    /// ([`crate::param::bracket_mid`]): the `f64` shadow a walk orders by
    /// and a rounding bound is read at.
    fn bracket_middles(&self) -> Self::At<f64>
    where
        T: crate::SpanLocate,
        Self: HoldsNoDirection,
    {
        self.walked(&crate::lift::Middles::new())
    }

    /// **Each number's bracket's lower end** ([`crate::Bounds::ends`]):
    /// at a point scalar the record itself, at an enclosure its lower
    /// corner, NaN at poison.
    fn lower_ends(&self) -> Self::At<f64>
    where
        T: crate::Bounds,
        Self: HoldsNoDirection,
    {
        self.walked(&crate::lift::LowerEnds::new())
    }

    /// **[`Reads::lower_ends`] at a point scalar, of any record**, a
    /// direction's or a frame's included: between two scalars of one
    /// witness kind a direction is carried as it is. `None` at an
    /// enclosure ([`crate::Witness::Exact`]), where a direction or a frame
    /// has no `f64` shadow: the refusal a caller would otherwise have to
    /// guard by hand.
    fn lower_ends_at_a_point(&self) -> Option<Self::At<f64>>
    where
        T: crate::Bounds,
    {
        (T::WITNESS == crate::Witness::Inexact).then(|| self.walked(&crate::lift::LowerEnds::new()))
    }

    /// **Each number's certified point, NaN where it has none** (a
    /// widened, uncertified or poisoned value): a reader that refuses on
    /// NaN refuses there.
    fn certified_points(&self) -> Self::At<f64>
    where
        T: crate::CertifiedEnclosure,
        Self: HoldsNoDirection,
    {
        let missing = core::cell::Cell::new(false);
        self.walked(&crate::lift::CertifiedPoints::new(&missing))
    }

    /// **[`Reads::certified_points`] at a point scalar, of any record**,
    /// as [`Reads::lower_ends_at_a_point`] is: `None` at an enclosure. It
    /// does not ask whether every number has a point
    /// ([`Reads::certified_points_whole`] does): a NaN stored at a point
    /// scalar answers `Some`, with that number NaN, and a reader that
    /// refuses on NaN refuses there.
    fn certified_points_at_a_point(&self) -> Option<Self::At<f64>>
    where
        T: crate::CertifiedEnclosure,
    {
        let missing = core::cell::Cell::new(false);
        (T::WITNESS == crate::Witness::Inexact)
            .then(|| self.walked(&crate::lift::CertifiedPoints::new(&missing)))
    }

    /// **[`Reads::certified_points`] where every number has one**, and
    /// `None` otherwise.
    fn certified_points_whole(&self) -> Option<Self::At<f64>>
    where
        T: crate::CertifiedEnclosure,
        Self: HoldsNoDirection,
    {
        let missing = core::cell::Cell::new(false);
        let read = self.walked(&crate::lift::CertifiedPoints::new(&missing));
        (!missing.get()).then_some(read)
    }

    /// **Each number's bracket, read as an `Interval`**
    /// ([`crate::CertifiedEnclosure::bracket_read`]): at `f64` this is
    /// the inclusion ([`Included::included`]), at `Interval` the record
    /// itself; at `Sym` and the probe the lanes' bracket read. Not a
    /// crossing: a lane reads the image and decides at its own scalar.
    fn read_brackets(&self) -> Self::At<crate::Interval>
    where
        T: crate::CertifiedEnclosure,
    {
        let uncertified = core::cell::Cell::new(false);
        self.walked(&crate::lift::Brackets::new(&uncertified))
    }

    /// **[`Reads::read_brackets`] where every bracket certifies**, and
    /// `None` otherwise.
    fn read_brackets_whole(&self) -> Option<Self::At<crate::Interval>>
    where
        T: crate::CertifiedEnclosure,
    {
        let uncertified = core::cell::Cell::new(false);
        let read = self.read_brackets_noting(&uncertified);
        (!uncertified.get()).then_some(read)
    }

    /// **Each number's certified ends, read as an `Interval`**
    /// ([`crate::SpanLocate::structure_ends`]), and `None` where one has
    /// none: [`Reads::read_brackets_whole`] for a body that decides. At a
    /// dual it is the value part's, so what is read of it is a bound on the
    /// value and never a quantity that a caller differentiates.
    fn structure_brackets(&self) -> Option<Self::At<crate::Interval>>
    where
        T: crate::SpanLocate,
    {
        let missing = core::cell::Cell::new(false);
        let read = self.walked(&crate::lift::StructureBrackets::new(&missing));
        (!missing.get()).then_some(read)
    }

    /// **[`Reads::read_brackets`], noting in `uncertified` any bracket
    /// that does not certify** (it is set, never cleared): one walk, for
    /// a reader that takes the read either way and records the refusal.
    fn read_brackets_noting(
        &self,
        uncertified: &core::cell::Cell<bool>,
    ) -> Self::At<crate::Interval>
    where
        T: crate::CertifiedEnclosure,
    {
        self.walked(&crate::lift::Brackets::new(uncertified))
    }
}

/// **A record with no direction and no frame in it**, so its `f64`
/// shadow is the same record ([`Reads`]): a point, a vector, a number,
/// and what holds only those. Opt-in beside [`Reads`].
pub trait HoldsNoDirection {}

/// A scalar is read as itself.
impl<T: Real> Reads<T> for T {}
impl<T: Real> HoldsNoDirection for T {}
impl<T: Real, X: Reads<T>> Reads<T> for Option<X> {}
impl<X: HoldsNoDirection> HoldsNoDirection for Option<X> {}
impl<T: Real, X: Reads<T>> Reads<T> for Vec<X> {}
impl<X: HoldsNoDirection> HoldsNoDirection for Vec<X> {}
impl<T: Real, X: Reads<T>> Reads<T> for Arc<X> {}
impl<X: HoldsNoDirection> HoldsNoDirection for Arc<X> {}
impl<T: Real, X: Reads<T>, const N: usize> Reads<T> for [X; N] {}
impl<X: HoldsNoDirection, const N: usize> HoldsNoDirection for [X; N] {}
impl<T: Real, A: Reads<T>, B: Reads<T>> Reads<T> for (A, B) {}
impl<A: HoldsNoDirection, B: HoldsNoDirection> HoldsNoDirection for (A, B) {}
impl<T: Real, A: Reads<T>, B: Reads<T>, C: Reads<T>> Reads<T> for (A, B, C) {}
impl<A: HoldsNoDirection, B: HoldsNoDirection, C: HoldsNoDirection> HoldsNoDirection for (A, B, C) {}
/// Geometry: brackets for every one, shadows where it holds no direction.
impl<T: Real> Reads<T> for crate::Point3<T> {}
impl<T: Real> HoldsNoDirection for crate::Point3<T> {}
impl<T: Real> Reads<T> for crate::Vec3<T> {}
impl<T: Real> HoldsNoDirection for crate::Vec3<T> {}
impl<T: Real> Reads<T> for crate::Point2<T> {}
impl<T: Real> HoldsNoDirection for crate::Point2<T> {}
impl<T: Real> Reads<T> for crate::Vec2<T> {}
impl<T: Real> HoldsNoDirection for crate::Vec2<T> {}
impl<T: Real> Reads<T> for crate::Arc2<T> {}
impl<T: Real> HoldsNoDirection for crate::Arc2<T> {}
impl<T: Real> Reads<T> for crate::UnitVec3<T> {}
impl<T: Real> Reads<T> for crate::UnitVec2<T> {}
impl<T: Real> Reads<T> for crate::RigidMotion<T> {}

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
/// generic over its scalar is a decision for that record's own map. The
/// one exception is a [`crate::Band`]: its two `f64` thresholds are the
/// run's tolerance, the same at every scalar, and no proof.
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
impl<X: HoldsNoScalar> HoldsNoScalar for Arc<X> {}
impl<X: HoldsNoScalar, const N: usize> HoldsNoScalar for [X; N] {}
impl<A: HoldsNoScalar, B: HoldsNoScalar> HoldsNoScalar for (A, B) {}

/// A scalar is its own record: the lift's image.
impl<T: Real> MapScalar<T> for T {
    type At<U: Real> = U;
    fn walked<W: Walk<T>>(&self, walk: &W) -> W::To {
        walk.of(*self)
    }
}

impl<T: Real, X: MapScalar<T>> MapScalar<T> for Option<X> {
    type At<U: Real> = Option<X::At<U>>;
    fn walked<W: Walk<T>>(&self, walk: &W) -> Self::At<W::To> {
        self.as_ref().map(|x| x.walked(walk))
    }
}

impl<T: Real, X: MapScalar<T>> MapScalar<T> for Vec<X> {
    type At<U: Real> = Vec<X::At<U>>;
    fn walked<W: Walk<T>>(&self, walk: &W) -> Self::At<W::To> {
        self.iter().map(|x| x.walked(walk)).collect()
    }
}

// No impl for `Box`: it is `#[fundamental]`, so a scalar could be a
// `Box` downstream and the scalar's own impl above would overlap. A
// boxed field is mapped by its record's hand-written impl.

/// An `Arc`'s payload mapped into a new `Arc` (the module docs).
impl<T: Real, X: MapScalar<T>> MapScalar<T> for Arc<X> {
    type At<U: Real> = Arc<X::At<U>>;
    fn walked<W: Walk<T>>(&self, walk: &W) -> Self::At<W::To> {
        Arc::new((**self).walked(walk))
    }
}

impl<T: Real, X: MapScalar<T>, const N: usize> MapScalar<T> for [X; N] {
    type At<U: Real> = [X::At<U>; N];
    fn walked<W: Walk<T>>(&self, walk: &W) -> Self::At<W::To> {
        core::array::from_fn(|i| self[i].walked(walk))
    }
}

impl<T: Real, A: MapScalar<T>, B: MapScalar<T>> MapScalar<T> for (A, B) {
    type At<U: Real> = (A::At<U>, B::At<U>);
    fn walked<W: Walk<T>>(&self, walk: &W) -> Self::At<W::To> {
        let (a, b) = self;
        (a.walked(walk), b.walked(walk))
    }
}

impl<T: Real, A: MapScalar<T>, B: MapScalar<T>, C: MapScalar<T>> MapScalar<T> for (A, B, C) {
    type At<U: Real> = (A::At<U>, B::At<U>, C::At<U>);
    fn walked<W: Walk<T>>(&self, walk: &W) -> Self::At<W::To> {
        let (a, b, c) = self;
        (a.walked(walk), b.walked(walk), c.walked(walk))
    }
}

/// A direction crosses by its own door (`UnitVec3`'s walk),
/// which says what it is between witness kinds.
impl<T: Real> MapScalar<T> for crate::UnitVec3<T> {
    type At<U: Real> = crate::UnitVec3<U>;
    fn walked<W: Walk<T>>(&self, walk: &W) -> Self::At<W::To> {
        (*self).walk_by(|x| walk.of(x))
    }
}

/// A placement crosses by its own door (`RigidMotion`'s walk).
impl<T: Real> MapScalar<T> for crate::RigidMotion<T> {
    type At<U: Real> = crate::RigidMotion<U>;
    fn walked<W: Walk<T>>(&self, walk: &W) -> Self::At<W::To> {
        (*self).walk_by(|x| walk.of(x))
    }
}

/// **Every number `x` holds, in its map's order**: a list, not a
/// record, for a reader that keys or compares a record by its numbers.
pub fn numbers<T: Real, X: MapScalar<T>>(x: &X) -> Vec<T> {
    let seen = core::cell::RefCell::new(Vec::new());
    let _ = x.walked(&crate::lift::Listing(&seen));
    seen.into_inner()
}

/// **`x` as the data of a form chosen on `zero`**: every number it holds
/// marked with that Zero ([`crate::Decide::resting_on`]), and none moved.
#[must_use]
pub fn resting_on<T: crate::Decide, X: MapScalar<T, At<T> = X>>(
    x: &X,
    zero: crate::MarginDiag,
) -> X {
    x.walked(&crate::lift::Resting(zero))
}

/// **`x` as the data of a form that holds while `gap` stays zero**: every
/// number it holds with its slope unknown where `gap` leaves zero
/// ([`crate::Decide::slope_resting_on`]), and no value moved.
#[must_use]
pub fn slope_resting_on<T: crate::Decide, X: MapScalar<T, At<T> = X>>(x: &X, gap: T) -> X {
    x.walked(&crate::lift::SlopeResting(gap))
}

/// **Every scalar `x` holds, in its map's order, each as its `Debug`**
/// (an `f64`'s round-trips its bits but for a NaN's payload): a typed
/// reading of a record's stored numbers, total as the map is, for a row
/// that compares two records field by field.
#[cfg(any(test, feature = "test-support"))]
pub fn stored_numbers<T: Real, X: MapScalar<T>>(x: &X) -> Vec<String> {
    numbers(x).iter().map(|t| format!("{t:?}")).collect()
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
        let d = |v: f64| Dual64::new(v, 9.0);
        let Pair(a, b) = MapScalar::projected(&Pair(d(1.0), d(2.0)));
        assert_eq!((a, b), (1.0, 2.0), "a tuple struct");
        assert!(
            matches!(MapScalar::projected(&Shaped::<Dual64>::Unit), Shaped::Unit),
            "a unit variant"
        );
        assert!(
            matches!(MapScalar::projected(&Shaped::Tuple(d(3.0), 7)), Shaped::Tuple(x, 7) if x == 3.0),
            "a tuple variant, its count cloned"
        );
        let Shaped::Named { at, flag } = MapScalar::projected(&Shaped::Named {
            at: Point3::new(d(4.0), d(5.0), d(6.0)),
            flag: true,
        }) else {
            panic!("a named variant maps to itself")
        };
        assert_eq!((at.x, at.z, flag), (4.0, 6.0, true), "a named variant");
        assert_eq!(
            MapScalar::projected(&Rows {
                rows: [d(1.5), d(2.5)]
            })
            .rows,
            [1.5, 2.5],
            "a const generic"
        );
        assert_eq!(
            MapScalar::projected(&Bounded { at: d(8.0) }).at,
            8.0,
            "a where-clause"
        );
        assert_eq!(
            MapScalar::projected(&Named { at: d(0.5) }).at,
            0.5,
            "a named scalar"
        );
        assert_eq!(
            MapScalar::projected(&Defaulted { at: d(0.25) }).at,
            0.25,
            "a defaulted scalar"
        );
        let s = MapScalar::projected(&Shadowing {
            by: d(1.0),
            lift: d(2.0),
        });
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
        let image: Held<f64> = held.projected();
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
