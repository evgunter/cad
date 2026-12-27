//! The geometry families' record maps: **the same curve or surface,
//! read at another scalar, by one of two doors.**
//!
//! `DESIGN.md` makes "evaluate the same function with a different
//! scalar type" the reason the geometry layer is generic over `T`. A
//! record crosses between scalars by two doors only, each with its map
//! fixed by its type and none passed in
//! ([`geom_core::scalar_map`]):
//!
//! - **the projection** ([`MapScalar::projected`]): a record at `T`
//!   read at `T::Value`, a dual's value channel bit for bit;
//! - **the inclusion** ([`geom_core::scalar_map::Included::included`]):
//!   stored `f64` geometry read at `Interval`, each number its point
//!   enclosure.
//!
//! This module holds each family's walk, which both doors take: one
//! exhaustive match per enum ([`Curve3`], [`Surface`]), so a variant
//! added to either fails to compile here rather than falling to a
//! default arm, and each payload's walk beside its private fields, the
//! only place that can construct it (the NURBS nets' and a periodic
//! cubic's `walk_by`, a conic's, a frame's). No certificate crosses: none
//! is stored in a surface (an approximating face's sits on its slot), so
//! an approximating surface walks as the geometry it is, its spec
//! walked.
//!
//! A caller's closure reaches no record's walk:
//!
//! ```compile_fail,E0277
//! use geom_core::scalar_map::MapScalar;
//! let c = geom::Curve3::line(
//!     geom_core::Point3::new(0.0, 0.0, 0.0),
//!     geom_core::UnitVec3::exact_x(),
//! );
//! let _ = c.walked(&|x: f64| -x);
//! ```
//!
//! and the projection takes no map:
//!
//! ```compile_fail,E0061
//! use geom_core::scalar_map::MapScalar;
//! let c = geom::Curve3::line(
//!     geom_core::Point3::new(0.0, 0.0, 0.0),
//!     geom_core::UnitVec3::exact_x(),
//! );
//! let _ = c.projected(|x: f64| -x);
//! ```
//!
//! Stored `f64` geometry has no door into a dual:
//!
//! ```compile_fail,E0277
//! use geom_core::scalar_map::Included;
//! let c = geom::Curve3::line(
//!     geom_core::Point3::new(0.0, 0.0, 0.0),
//!     geom_core::UnitVec3::exact_x(),
//! );
//! let _ = c.included::<geom_core::Dual64>();
//! ```
//!
//! while the same line reads at `Interval`:
//!
//! ```
//! use geom_core::scalar_map::Included;
//! let c = geom::Curve3::line(
//!     geom_core::Point3::new(0.0, 0.0, 0.0),
//!     geom_core::UnitVec3::exact_x(),
//! );
//! let _: geom::Curve3<geom_core::Interval> = c.included::<geom_core::Interval>();
//! ```
//!
//! A certificate has neither door:
//!
//! ```compile_fail,E0599
//! use geom_core::scalar_map::MapScalar;
//! fn projected(c: &geom::OffsetCertificate) {
//!     let _ = c.projected();
//! }
//! ```
//!
//! ```compile_fail,E0599
//! use geom_core::scalar_map::Included;
//! fn included(c: &geom::OffsetCertificate) {
//!     let _ = c.included::<geom_core::Interval>();
//! }
//! ```
//!
//! Test builds have one more walk, a row's fixture built at a scalar
//! by a map the row states (each family's `fixture_at`); it is compiled
//! only under `test-support`.
//!
//! # What a walk is, and is not
//!
//! A walk is a **structural map** but for a frame and a size: every
//! scalar field goes through it (a NURBS payload's control points,
//! weights and held knots among them), every `f64` structure field
//! (degrees, knot structure, the weights' value channel, windows,
//! tolerances) is carried verbatim, and no arithmetic is performed. A
//! walk keeps every value's point, so the structure carried over is
//! still the image's value channel, and a payload with no frame walked
//! **evaluates to the source**, bit for bit in a `Dual`'s value channel.
//!
//! **A frame** ([`crate::Frame`]) is a claim, and has only the two reads
//! out of its lane that `geom_core`'s `RigidMotion` "Crossing scalars"
//! names: carried as it is between two scalars of one
//! [`Witness`](geom_core::Witness) kind, and from `f64` to `Interval`
//! the enclosure, about an ulp per entry, of the polar factor of its
//! stored entries. **A size** (a radius, a semi-axis, a ring) crosses
//! with its decision ([`geom_core::Size::lifted`]), which is why a walk
//! is a sealed [`geom_core::lift::Lift`] and not a closure.
//!
//! # Why a structural map's counts survive it (the one home of this argument)
//!
//! Every `from_validated_parts` door in this crate — the curves', the
//! surface's — skips `new`'s validation, and this is the argument it
//! skips it on. It is stated here, once, because it is the same
//! argument in every direction and at every arity; each door's doc
//! points at this section rather than carrying a copy.
//!
//! A door takes parts that are an ALREADY-VALIDATED curve's or
//! surface's own: the knot vectors carried verbatim or re-domained, and the net and
//! weight vector under **one structural map**. These shapes qualify,
//! and the argument covers each of them:
//!
//! - **Pointwise** — every control point through a function, the
//!   weights untouched. A map over a `Vec` cannot change its length.
//! - **A grid permutation** — the same points and the same weights,
//!   re-indexed (a transpose, a reversal in one direction). A
//!   permutation is a bijection of the index set onto itself, so it
//!   changes neither the length nor the multiset of values.
//! - **Knots re-expressed on another domain** — the same net and the
//!   same weights under a knot vector from [`KnotVector::on_domain`],
//!   which changes neither the degree nor the knot count, so
//!   [`KnotVector::control_count`] is unchanged.
//! - **Any composition of those** — a pointwise map after a
//!   permutation, a re-domained knot vector over a mapped net, and so
//!   on, since none of them changes either of the two things the checks
//!   read.
//!
//! So `control.len()` still equals the knots' `control_count()` (the
//! product of the two per-direction counts, for a surface),
//! `weights.len()` still equals `control.len()`, and no weight VALUE
//! moved — every weight is still the positive finite number `new`
//! admitted, and every knot vector is still the one `KnotVector`'s own
//! constructor accepted.
//!
//! **One door is not a structural map: a knot-algebra plan's output**
//! (the curves' `apply_plans`, the surface's `from_u_columns` after
//! `map_u_columns`). There the knot vector and the weights are NEW —
//! the plan's own. Its counts agree by the plan's construction (one
//! weight per control point of the knot vector it builds), and every
//! weight it writes passed `geom_core::spline::algebra`'s written-weight
//! admission, the same regime `new` checks
//! (`geom_core::spline::weight_in_regime`); a weight outside it refuses
//! the operation with `KnotAlgebraError::WeightCollapse` before any
//! curve is built. The `debug_assert` in each door re-derives
//! the count agreement (D2 addendum row 5: a bug detectable only by
//! re-derivation).
//!
//! **What the door cannot check, and therefore requires of its
//! caller.** The `debug_assert` reads two LENGTHS. It cannot see
//! whether the weights rode the SAME permutation as the points, and a
//! caller that permutes the net one way and the weights another hands
//! back a net whose every count is right and whose every control point
//! has the wrong weight. That pairing is the caller's obligation, owed
//! at the call site; the door states it and trusts it, and the doors'
//! own rows (the reversal's "the weight rides the same permutation")
//! are where it is pinned.
//!
//! # The NURBS variants walk their PAYLOAD
//!
//! A [`Curve3::Nurbs`] walks to a [`Curve3::Nurbs`] whose control net
//! went through the walk, and a [`Surface::Nurbs`] likewise: the same
//! geometry at another scalar. The walk is structural and every scalar
//! embedding keeps a value that is not a finite number non-finite
//! (`from_f64` sends NaN and `±∞` to the interval's poison), so a net
//! that is not finite walks to one that is not finite, in the same
//! points. A [`Surface::Approx`] walks to the approximating surface its
//! spec makes at the target (above), which holds no certificate.

use geom_core::Real;
#[cfg(any(test, feature = "test-support"))]
use geom_core::lift::Lift;
use geom_core::lift::Walk;
use geom_core::scalar_map::MapScalar;

use crate::curves::Curve3;
use crate::surfaces::{ApproxSurface, Surface};

#[cfg(doc)]
use crate::surfaces::SurfaceDescription;
#[cfg(doc)]
use geom_core::KnotVector;

impl<T: Real> Curve3<T> {
    /// **The same curve at another scalar**, by a record map's walk
    /// (module docs): a frame or a direction re-minted there (each by
    /// its own walk), every other analytic field through the walk, the
    /// NURBS payload through its own, or the image it holds
    /// ([`geom_core::lift::Walk::shared`]): two bracket reads of one
    /// stored spline are one curve, and share its certified meters.
    /// Poison travels.
    ///
    /// The walk is sealed ([`geom_core::lift::Walk`]): a conic's sizes
    /// cross as sizes ([`geom_core::Size::lifted`]) and a spiric's ring
    /// with its decision ([`crate::RingTorus::lifted`]), which an
    /// arbitrary map would not keep.
    pub(crate) fn walk<W: Walk<T>>(&self, w: &W) -> Curve3<W::To> {
        let f = |x| w.of(x);
        match self {
            Curve3::Line(crate::Line { origin, dir }) => {
                Curve3::line(origin.map(f), MapScalar::walked(dir, w))
            }
            Curve3::Circle(c) => Curve3::Circle(c.walk_by(|at| at.walk(w), w)),
            Curve3::Ellipse(e) => Curve3::Ellipse(e.walk_by(|at| at.walk(w), w)),
            Curve3::Spiric {
                frame,
                ring,
                offset,
            } => Curve3::Spiric {
                frame: frame.walk(w),
                ring: ring.lifted(w),
                offset: f(*offset),
            },
            Curve3::Nurbs(n) => Curve3::Nurbs(w.shared(&**n)),
            Curve3::Periodic(n) => Curve3::Periodic(w.shared(&**n)),
        }
    }

    /// **The projection a view reads** ([`Self::value_view`] at a dual):
    /// the curve's ([`MapScalar::projected`]), a spline's payload the one
    /// it holds ([`NurbsCurve3::held_projection`]).
    pub(crate) fn held_projection(&self) -> Curve3<T::Value> {
        match self {
            Curve3::Nurbs(n) => Curve3::Nurbs(n.held_projection()),
            Curve3::Periodic(n) => Curve3::Periodic(n.held_projection()),
            Curve3::Line(_) | Curve3::Circle(_) | Curve3::Ellipse(_) | Curve3::Spiric { .. } => {
                MapScalar::projected(self)
            }
        }
    }

    /// **A test's fixture curve built at `U`**, every number through
    /// `lift` ([`Self::walk`]): test builds only.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at<U: Real>(&self, lift: impl Lift<T, U>) -> Curve3<U> {
        self.walk(&geom_core::lift::Stated(|x| lift.of(x)))
    }
}

impl<T: Real> Surface<T> {
    /// **The same surface at another scalar**, by a record map's walk
    /// (module docs): a frame re-minted there (its own walk, or `frame_of`
    /// as a test states it), every other analytic field through the walk,
    /// the NURBS payload and an approximating surface's spec through
    /// theirs. Poison travels. The walk is sealed: a cylinder's and a
    /// sphere's radius and a torus's ring cross with their decision
    /// ([`crate::Radius::lifted`], [`crate::RingTorus::lifted`]).
    fn walk_with<W: Walk<T>>(
        &self,
        w: &W,
        frame_of: impl Fn(&crate::Frame<T>) -> crate::Frame<W::To>,
    ) -> Surface<W::To> {
        match self {
            Surface::Plane { frame } => Surface::Plane {
                frame: frame_of(frame),
            },
            Surface::Cylinder { frame, radius } => Surface::Cylinder {
                frame: frame_of(frame),
                radius: radius.lifted(w),
            },
            Surface::Cone { frame, slope } => Surface::Cone {
                frame: frame_of(frame),
                slope: slope.lifted(w),
            },
            Surface::Sphere { frame, radius } => Surface::Sphere {
                frame: frame_of(frame),
                radius: radius.lifted(w),
            },
            Surface::EllipticCylinder { frame, section } => Surface::EllipticCylinder {
                frame: frame_of(frame),
                section: section.lifted(w),
            },
            Surface::Spheroid { frame, radii } => Surface::Spheroid {
                frame: frame_of(frame),
                radii: radii.lifted(w),
            },
            Surface::Torus { frame, ring } => Surface::Torus {
                frame: frame_of(frame),
                ring: ring.lifted(w),
            },
            Surface::Spindle { frame, sheet } => Surface::Spindle {
                frame: frame_of(frame),
                sheet: sheet.lifted(w),
            },
            Surface::Nurbs(n) => Surface::Nurbs(std::sync::Arc::new(n.walk_by(w))),
            Surface::Approx(a) => {
                Surface::Approx(std::sync::Arc::new(ApproxSurface::new(a.spec_at(w))))
            }
        }
    }

    /// **A test's fixture surface built at `U`**, every number through
    /// `lift` ([`Self::walk_with`]): test builds only.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at<U: Real>(&self, lift: impl Lift<T, U>) -> Surface<U> {
        let w = geom_core::lift::Stated(|x| lift.of(x));
        self.walk_with(&w, |frame| frame.walk(&w))
    }

    /// **A test's reading of this surface at another scalar**, its frame
    /// read by `frame` as the caller states rather than by its walk: a
    /// row that samples an enclosure's surface at its midpoints, which is
    /// no frame read, states the frame it samples on (squared from the
    /// midpoints at `f64`). Test builds only.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at_on<U: Real>(
        &self,
        lift: impl Lift<T, U>,
        frame: impl Fn(&crate::Frame<T>) -> crate::Frame<U>,
    ) -> Surface<U> {
        let w = geom_core::lift::Stated(|x| lift.of(x));
        self.walk_with(&w, frame)
    }
}

/// **A carrier in a record map** ([`geom_core::scalar_map`]): its own
/// walk ([`Curve3::walk`]).
impl<T: Real> geom_core::scalar_map::MapScalar<T> for Curve3<T> {
    type At<U: Real> = Curve3<U>;
    fn walked<W: geom_core::lift::Walk<T>>(&self, lift: &W) -> Curve3<W::To> {
        self.walk(lift)
    }
}

/// The NURBS nets and a periodic cubic in a record map: each by its own
/// structural walk.
macro_rules! walked_by_walk_by {
    ($($family:ident),* $(,)?) => {$(
        impl<T: Real> geom_core::scalar_map::MapScalar<T> for $family<T> {
            type At<U: Real> = $family<U>;
            fn walked<W: geom_core::lift::Walk<T>>(&self, walk: &W) -> $family<W::To> {
                self.walk_by(walk)
            }
        }
    )*};
}

use crate::Frame;
use crate::curves::{NurbsCurve2, NurbsCurve3, PeriodicNurbs3};
use crate::surfaces::{NurbsSurface, Screw, SweptByScrew};

walked_by_walk_by!(
    NurbsCurve2,
    NurbsCurve3,
    PeriodicNurbs3,
    NurbsSurface,
    Screw,
    SweptByScrew,
);

/// A circle and an ellipse in a record map: each by its curve's walk, its
/// frame by the frame's and its sizes by the walk.
impl<T: Real> MapScalar<T> for crate::curves::Circle<T> {
    type At<U: Real> = crate::curves::Circle<U>;
    fn walked<W: Walk<T>>(&self, walk: &W) -> crate::curves::Circle<W::To> {
        self.walk_by(|at| at.walk(walk), walk)
    }
}

impl<T: Real> MapScalar<T> for crate::curves::Ellipse<T> {
    type At<U: Real> = crate::curves::Ellipse<U>;
    fn walked<W: Walk<T>>(&self, walk: &W) -> crate::curves::Ellipse<W::To> {
        self.walk_by(|at| at.walk(walk), walk)
    }
}

/// A surface's decided datum in a record map: each by its own sealed
/// lift, which keeps what its mint decided.
macro_rules! walked_by_lifted {
    ($($datum:ident),* $(,)?) => {$(
        impl<T: Real> MapScalar<T> for crate::$datum<T> {
            type At<U: Real> = crate::$datum<U>;
            fn walked<W: Walk<T>>(&self, walk: &W) -> crate::$datum<W::To> {
                self.lifted(walk)
            }
        }
    )*};
}

walked_by_lifted!(Radius, ConeSlope, RingTorus, SpindleSheet, SpheroidRadii);

/// A frame in a record map: its motion's walk ([`Frame::walk`]).
impl<T: Real> MapScalar<T> for Frame<T> {
    type At<U: Real> = Frame<U>;
    fn walked<W: Walk<T>>(&self, walk: &W) -> Frame<W::To> {
        self.walk(walk)
    }
}

// sole-bounds: payload — a carrier's lower ends as f64, compared bit for bit by `topo`'s stated
// rims, read only at a point scalar (`Witness::Inexact`, refused in the read itself), and `None`
// where a size straddles zero
impl<T: geom_core::Bounds> Curve3<T> {
    /// **A line or conic carrier with each number its bracket's lower
    /// end, at a point scalar**: the stored carrier itself. `None` at an
    /// enclosure, whose direction and frame have no `f64` shadow
    /// ([`geom_core::scalar_map::Reads::lower_ends_at_a_point`]), for any
    /// other kind, and where a size's bracket straddles zero
    /// ([`geom_core::lift::LowerEnd`]). A read for comparing two stated
    /// carriers, not a crossing: nothing takes it back to `T`.
    #[must_use]
    pub fn stated_lower_ends(&self) -> Option<Curve3<f64>> {
        use geom_core::scalar_map::Reads;
        let sizes = geom_core::lift::LowerEnd;
        match self {
            Curve3::Line(l) => Some(Curve3::Line(crate::Line {
                origin: l.origin.lower_ends_at_a_point()?,
                dir: l.dir.lower_ends_at_a_point()?,
            })),
            Curve3::Circle(c) => Some(Curve3::Circle(
                c.try_walk_by(Reads::lower_ends_at_a_point, &sizes)?,
            )),
            Curve3::Ellipse(e) => Some(Curve3::Ellipse(
                e.try_walk_by(Reads::lower_ends_at_a_point, &sizes)?,
            )),
            Curve3::Spiric { .. } | Curve3::Nurbs(_) | Curve3::Periodic(_) => None,
        }
    }
}

/// **The inclusion's geometry** ([`geom_core::scalar_map::Included`]):
/// every family of this crate at `f64`.
macro_rules! included {
    ($($ty:ty),* $(,)?) => {$(
        impl geom_core::scalar_map::Included for $ty {}
    )*};
}

included!(
    Curve3<f64>,
    Surface<f64>,
    NurbsCurve2<f64>,
    NurbsCurve3<f64>,
    PeriodicNurbs3<f64>,
    NurbsSurface<f64>,
    Frame<f64>,
    crate::curves::Line<f64>,
);

/// **The named reads' geometry** ([`geom_core::scalar_map::Reads`]):
/// every family of this crate. The nets hold only points and weights, so
/// their `f64` shadows are read too
/// ([`geom_core::scalar_map::HoldsNoDirection`]); a carrier or a surface
/// holds a direction or a frame, so its brackets are read and its
/// shadow only at a point scalar.
///
/// ```compile_fail,E0277
/// use geom_core::scalar_map::{Included, Reads};
/// let line = geom::Curve3::line(geom_core::Point3::new(0.0, 0.0, 0.0), geom_core::UnitVec3::exact_x())
///     .included::<geom_core::Interval>();
/// let _ = line.point_values();
/// ```
///
/// ```compile_fail,E0277
/// use geom_core::scalar_map::{Included, Reads};
/// let frame = geom::Frame::new(
///     geom_core::Point3::new(0.0, 0.0, 0.0),
///     geom_core::Vec3::new(0.0, 0.0, 1.0),
///     geom_core::Vec3::new(1.0, 0.0, 0.0),
/// )
/// .included::<geom_core::Interval>();
/// let _ = frame.lower_ends();
/// ```
///
/// ```
/// use geom_core::scalar_map::{Included, Reads};
/// let line = geom::Curve3::line(geom_core::Point3::new(0.0, 0.0, 0.0), geom_core::UnitVec3::exact_x())
///     .included::<geom_core::Interval>();
/// assert!(line.lower_ends_at_a_point().is_none());
/// assert!(line.read_brackets_whole().is_some());
/// ```
macro_rules! reads {
    ($($family:ident),* $(,)?) => {$(
        impl<T: Real> geom_core::scalar_map::Reads<T> for $family<T> {}
    )*};
}
reads!(
    Curve3,
    Surface,
    NurbsCurve2,
    NurbsCurve3,
    PeriodicNurbs3,
    NurbsSurface,
    Frame
);
impl<T: Real> geom_core::scalar_map::Reads<T> for crate::curves::Line<T> {}
impl<T: Real> geom_core::scalar_map::Reads<T> for SweptByScrew<T> {}
impl<T: Real> geom_core::scalar_map::Reads<T> for crate::curves::Circle<T> {}
impl<T: Real> geom_core::scalar_map::Reads<T> for crate::curves::Ellipse<T> {}
macro_rules! holds_no_direction {
    ($($family:ident),* $(,)?) => {$(
        impl<T: Real> geom_core::scalar_map::HoldsNoDirection for $family<T> {}
    )*};
}
holds_no_direction!(NurbsCurve2, NurbsCurve3, PeriodicNurbs3, NurbsSurface);

/// **A surface in a record map** ([`geom_core::scalar_map`]): its own
/// walk ([`Surface::walk_with`]). An approximating surface walks as the
/// geometry it is; no certificate crosses, since none is stored in a
/// surface.
impl<T: Real> geom_core::scalar_map::MapScalar<T> for Surface<T> {
    type At<U: Real> = Surface<U>;
    fn walked<W: geom_core::lift::Walk<T>>(&self, lift: &W) -> Surface<W::To> {
        self.walk_with(lift, |frame| frame.walk(lift))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use geom_core::scalar_map::{MapScalar, Reads as _};
    use geom_core::{Bounds as _, Interval, Point3, Real as _, Vec3};
    use std::sync::Arc;

    use crate::{Curve3, Frame};

    /// The frame's stored entries, as bits.
    fn bits(frame: &Frame<f64>) -> Vec<u64> {
        let m = frame.motion();
        let o = m.origin();
        [o.x, o.y, o.z]
            .into_iter()
            .chain(
                [m.linear().c0, m.linear().c1, m.linear().c2]
                    .into_iter()
                    .flat_map(|c| [c.x, c.y, c.z]),
            )
            .map(f64::to_bits)
            .collect()
    }

    /// A clamped spline and a loop at `Interval`, their `x`s through `x`.
    fn splines(x: impl Fn(f64) -> Interval) -> [Curve3<Interval>; 2] {
        let points: Vec<Point3<f64>> = (0..8)
            .map(|i| {
                let (s, c) = (f64::from(i) * core::f64::consts::FRAC_PI_4).sin_cos();
                Point3::new(2.0 * c, s, 0.0)
            })
            .collect();
        let mut knots = vec![0.0; 8];
        knots.extend([1.0; 8]);
        let knots = geom_core::KnotVector::clamped(knots, 7).unwrap();
        let clamped = crate::NurbsCurve3::new(knots, points.clone(), vec![1.0; 8]).unwrap();
        let on = (0..8).map(f64::from).collect();
        let lap = crate::PeriodicNurbs3::new(on, points, 8.0).unwrap();
        let at = |p: Point3<Interval>| Point3::new(x(p.x.ends().unwrap().lo()), p.y, p.z);
        [
            Curve3::Nurbs(Arc::new(
                clamped
                    .fixture_at(geom_core::Interval::from_f64)
                    .map_points(at),
            )),
            Curve3::Periodic(Arc::new(
                lap.fixture_at(geom_core::Interval::from_f64).map_points(at),
            )),
        ]
    }

    /// The address of a spline carrier's payload.
    fn payload<T: geom_core::Real>(c: &Curve3<T>) -> *const () {
        match c {
            Curve3::Nurbs(n) => Arc::as_ptr(n).cast(),
            Curve3::Periodic(n) => Arc::as_ptr(n).cast(),
            _ => panic!("a spline carrier"),
        }
    }

    /// **Every bracket read of a carrier is served the one image it
    /// holds**, whichever read asks and whatever record holds the
    /// carrier. Red where a read builds the image anew.
    #[test]
    fn every_bracket_read_of_a_carrier_is_the_one_it_holds() {
        for c in splines(Interval::from_f64) {
            let held = payload(&c.read_brackets());
            let noted = core::cell::Cell::new(false);
            let one = Interval::from_f64(1.0);
            for (read, by) in [
                ("again", c.read_brackets()),
                ("noting", c.read_brackets_noting(&noted)),
                ("whole", c.read_brackets_whole().unwrap()),
                ("of a clone", c.clone().read_brackets()),
                ("in a pair", (c.clone(), (one, one)).read_brackets().0),
                ("in an option", Some(c.clone()).read_brackets().unwrap()),
                ("in a list", vec![c.clone()].read_brackets().remove(0)),
            ] {
                assert_eq!(payload(&by), held, "{:?}, {read}", c.kind());
            }
            assert!(!noted.get());
        }
    }

    /// **A held read notes an uncertified bracket each time it is
    /// served**, as the walk that read it did. Red where the hold drops
    /// the note.
    #[test]
    fn a_held_read_notes_what_does_not_certify_every_time() {
        for c in splines(|x| Interval::from_bounds(x - 9.0, x + 9.0).sqrt()) {
            let _ = c.read_brackets();
            for ask in ["first", "again"] {
                let noted = core::cell::Cell::new(false);
                let _ = c.read_brackets_noting(&noted);
                assert!(noted.get(), "{:?}, {ask}", c.kind());
                assert!(c.read_brackets_whole().is_none(), "{:?}, {ask}", c.kind());
            }
        }
    }

    /// **The signed-zero fold is a carry at `f64`**: every `−0` entry
    /// reads `+0` and every other entry keeps its bits, the rotation not
    /// squared again; where the projection of the same frame keeps the
    /// `−0`. Red with the fold squaring the frame, or skipping an axis.
    #[test]
    fn a_folded_frame_keeps_every_bit_but_a_zeros_sign() {
        let frame = Frame::new(
            Point3::new(-0.0, 1.0, -0.0),
            Vec3::new(-0.0, 0.6, 0.8),
            Vec3::new(1.0, -0.0, 0.0),
        );
        let before = bits(&frame);
        assert!(
            before.contains(&(-0.0f64).to_bits()),
            "the fixture stores a -0"
        );
        let folded: Frame<f64> = frame.signed_zeros_folded();
        let after = bits(&folded);
        for (b, a) in before.iter().zip(&after) {
            let expected = if *b == (-0.0f64).to_bits() {
                0.0f64.to_bits()
            } else {
                *b
            };
            assert_eq!(*a, expected, "each entry: -0 read +0, the rest kept");
        }
        assert_eq!(
            bits(&frame.projected()),
            before,
            "the projection at f64 is a copy, its -0 kept"
        );
    }
}
