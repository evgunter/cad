//! **A carrier's placement**, [`Frame`]: a point and a right-handed
//! orthonormal basis `(u_ref, v_ref, axis)`, held as the
//! [`RigidMotion`] it is, so its axes are unit and square as a property
//! of the type. `v_ref` is read as `axis × u_ref`.
//!
//! What each axis means on a carrier (a conic's plane normal and seam,
//! a surface's axis of revolution) is that kind's own docs'. The
//! readings of a placement alone below are its one home: a reader
//! holding a `Frame` asks it for them rather than spelling them again
//! from the axes.
//!
//! A frame is placed by a motion its construction mints
//! ([`Frame::of_motion`]), or stated as an origin and two directions and
//! squared with no decision ([`Frame::new`], [`RigidMotion::squared`]).
//! [`Frame::moved`] is its image under a motion. At another scalar it
//! is carried within one witness kind and re-minted across kinds
//! (`Frame`'s walk). Under an improper map its image is
//! [`Frame::reflected`], one axis reversed to keep it right-handed; which
//! one is a per-kind rule (a conic's axis, a plane's outward normal),
//! stated where the map is applied.

use geom_core::{Point3, Real, RigidMotion, SwingPlane, UnitVec2, UnitVec3, Vec3};

use crate::Line;

/// **A placement**: a point and a right-handed orthonormal basis
/// `(u_ref, v_ref, axis)` ([module docs](self)), held as the
/// [`RigidMotion`] it is.
///
/// Its `Debug` renders the frame's data, `origin`, `axis` and `u_ref`,
/// the three a frame is stated by and every reader reads; `v_ref` is
/// `axis × u_ref` by the motion's rigidity and is not rendered.
#[derive(Clone, Copy)]
pub struct Frame<T: Real> {
    motion: RigidMotion<T>,
}

impl<T: Real> core::fmt::Debug for Frame<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Frame")
            .field("origin", &self.origin())
            .field("axis", &self.axis())
            .field("u_ref", &self.u_ref())
            .finish()
    }
}

impl<T: Real> Frame<T> {
    /// The frame at `origin` with third axis `axis` and first axis
    /// `u_ref`, squared with no decision ([`RigidMotion::squared`]): the
    /// axis over its length, `u_ref`'s part square to it over its own.
    /// A construction that can decide its frame mints it and places it
    /// with [`Frame::of_motion`].
    #[must_use]
    #[expect(
        clippy::disallowed_methods,
        reason = "the raw frame door is the raw motion door placed; both are banned in production alike"
    )]
    pub fn new(origin: Point3<T>, axis: Vec3<T>, u_ref: Vec3<T>) -> Self {
        Self::of_motion(&RigidMotion::squared(origin, axis, u_ref))
    }

    /// **The frame a motion places**: its origin, `w` as the axis and
    /// `u` as the first axis, so the derived `v_ref` is the motion's `v`
    /// to rounding.
    #[must_use]
    pub fn of_motion(motion: &RigidMotion<T>) -> Self {
        Self { motion: *motion }
    }

    /// **Whether `other` stores this frame's numbers, each read by
    /// `same`**: the origin and all three axes. The content comparisons
    /// ([`crate::Surface::shares_content_by`],
    /// [`crate::Curve3::same_content_by`]) leave the second axis to the other
    /// two, which state it to the frame's rounding; a reading of the stored
    /// one can differ by that.
    ///
    /// The second axis is read without the sign of a zero in it, which says
    /// which way a placement was written and not where it stands: a plane run
    /// back stores `−0` where the same plane built there stores `0`.
    #[must_use]
    pub fn same_numbers_by(&self, other: &Self, same: impl Fn(T, T) -> bool) -> bool {
        let vec = |v: Vec3<T>, w: Vec3<T>| same(v.x, w.x) && same(v.y, w.y) && same(v.z, w.z);
        // `−0 + 0` is `0`, and any other value is itself.
        let unsigned = |v: Vec3<T>| Vec3::new(v.x + T::zero(), v.y + T::zero(), v.z + T::zero());
        let (o, p) = (self.origin(), other.origin());
        let [v, w] = [self, other].map(|frame| frame.motion.v().get());
        same(o.x, p.x)
            && same(o.y, p.y)
            && same(o.z, p.z)
            && vec(self.axis(), other.axis())
            && vec(self.u_ref(), other.u_ref())
            && vec(unsigned(v), unsigned(w))
    }

    /// The motion this frame is.
    #[must_use]
    pub fn motion(&self) -> RigidMotion<T> {
        self.motion
    }

    /// The point the basis is placed at.
    #[must_use]
    pub fn origin(&self) -> Point3<T> {
        self.motion.origin()
    }

    /// The third axis.
    #[must_use]
    pub fn axis(&self) -> Vec3<T> {
        self.motion.linear().c2
    }

    /// The third axis, as the witness it is.
    #[must_use]
    pub fn axis_unit(&self) -> UnitVec3<T> {
        self.motion.w()
    }

    /// The first axis, square to [`Self::axis`].
    #[must_use]
    pub fn u_ref(&self) -> Vec3<T> {
        self.motion.linear().c0
    }

    /// The first axis, as the witness it is.
    #[must_use]
    pub fn u_ref_unit(&self) -> UnitVec3<T> {
        self.motion.u()
    }

    /// The same axes placed at `origin`.
    #[must_use]
    pub fn with_origin(&self, origin: Point3<T>) -> Self {
        Self::of_motion(&self.motion.with_origin(origin))
    }

    /// **The radial direction at azimuth `u`**, `u_ref·cos u +
    /// v_ref·sin u` ([`RigidMotion::swing`]).
    #[must_use]
    pub fn radial(&self, u: T) -> UnitVec3<T> {
        self.motion
            .swing(SwingPlane::Azimuth, UnitVec2::of_angle(u))
    }

    /// **The radial direction's derivative in the azimuth**, `u_ref·(−sin
    /// u) + v_ref·cos u`: [`Self::radial`] a quarter turn on.
    #[must_use]
    pub fn tangential(&self, u: T) -> UnitVec3<T> {
        let quarter_on = UnitVec2::of_angle(u).quarter_turn();
        self.motion.swing(SwingPlane::Azimuth, quarter_on)
    }

    /// `axis × u_ref`, the second axis.
    #[must_use]
    pub fn v_ref(&self) -> Vec3<T> {
        self.axis().cross(self.u_ref())
    }

    /// The components of `p − origin` along `u_ref` and `v_ref`.
    #[must_use]
    pub fn in_plane(&self, p: Point3<T>) -> (T, T) {
        let w = p - self.origin();
        (w.dot(self.u_ref()), w.dot(self.v_ref()))
    }

    /// **`p`'s direction about the axis**: [`Self::in_plane`] read as an
    /// angle from `u_ref` toward `v_ref` ([`crate::Azimuth`]), the one
    /// in-frame angle read of a point. A point on the axis has no
    /// direction ([`crate::Azimuth::near`] says what it reads).
    #[must_use]
    pub fn azimuth(&self, p: Point3<T>) -> crate::Azimuth<T> {
        let (x, y) = self.in_plane(p);
        crate::Azimuth::of(y, x)
    }

    /// `p`'s height above the frame's plane: `(p − origin)·axis`, the
    /// [`plane_offset`] of the plane through `origin` normal to `axis`.
    #[must_use]
    pub fn height(&self, p: Point3<T>) -> T {
        plane_offset(self.origin(), self.axis(), p)
    }

    /// **`p`'s local coordinates** `(x, y, h)`: [`Self::in_plane`] and
    /// [`Self::height`].
    #[must_use]
    pub fn local(&self, p: Point3<T>) -> (T, T, T) {
        let (x, y) = self.in_plane(p);
        (x, y, self.height(p))
    }

    /// The point at local coordinates `(x, y, h)`:
    /// `origin + u_ref·x + v_ref·y + axis·h`, [`Self::local`]'s inverse.
    #[must_use]
    pub fn at_local(&self, (x, y, h): (T, T, T)) -> Point3<T> {
        self.origin() + self.u_ref() * x + self.v_ref() * y + self.axis() * h
    }

    /// **`p`'s foot on the frame's plane**, the plane through `origin`
    /// square to `axis` ([`Line::square_foot`] on [`Self::axis_line`]).
    #[must_use]
    pub fn foot(&self, p: Point3<T>) -> Point3<T> {
        self.axis_line().square_foot(p)
    }

    /// The line through `origin` along `axis`.
    #[must_use]
    pub fn axis_line(&self) -> Line<T> {
        Line {
            origin: self.origin(),
            dir: self.axis_unit(),
        }
    }

    /// The same placement run back: the axis flipped, `u_ref` kept, so
    /// the derived `v_ref` flips with it.
    #[must_use]
    pub fn reversed(&self) -> Self {
        Self::of_motion(&self.motion.reversed())
    }

    /// The same placement turned a quarter turn about its axis: `u_ref`
    /// becomes the old `v_ref`, and `v_ref` the old `−u_ref`.
    #[must_use]
    pub fn quarter_turned(&self) -> Self {
        Self::of_motion(&self.motion.quarter_turned())
    }

    /// The same placement turned a half turn about its axis: `u_ref` and
    /// `v_ref` both reversed.
    #[must_use]
    pub fn half_turned(&self) -> Self {
        Self::of_motion(&self.motion.half_turned())
    }

    /// **One of two placements, by the sign of `d`**
    /// ([`RigidMotion::select_le_zero`]): `when_le` where `d ≤ 0`,
    /// `when_gt` where it is positive.
    #[must_use]
    pub fn select_le_zero(d: T, when_le: Self, when_gt: Self) -> Self {
        Self::of_motion(&RigidMotion::select_le_zero(
            d,
            when_le.motion,
            when_gt.motion,
        ))
    }

    /// The same placement moved by `by`.
    #[must_use]
    pub fn translated(&self, by: Vec3<T>) -> Self {
        self.with_origin(self.origin() + by)
    }

    /// **The same origin and axis, turned about the axis onto the seam
    /// `u_ref`**: `u_ref` a direction square to the axis, read as the
    /// frame door reads stated inputs
    /// ([`RigidMotion::squared_about_stated`]). The one spelling of a turn
    /// of a frame about its own axis.
    #[must_use]
    pub fn turned_onto(&self, u_ref: Vec3<T>) -> Self {
        Self::of_motion(&RigidMotion::squared_about_stated(
            self.origin(),
            self.axis_unit(),
            u_ref,
        ))
    }

    /// **The image under the reflection `map`**, kept right-handed
    /// by reversing its `negated` axis ([`RigidMotion::reflected_by`]):
    /// which one is the carrier kind's rule for its image (module docs),
    /// stated where the map is applied.
    #[must_use]
    pub fn reflected(&self, map: &geom_core::Reflection<T>, negated: geom_core::Negated) -> Self {
        Self::of_motion(&self.motion.reflected_by(map, negated))
    }

    /// **The image under a rigid motion**: the origin moved, every axis
    /// turned by the motion's linear part ([`RigidMotion::carried_by`]).
    #[must_use]
    pub fn moved(&self, motion: &RigidMotion<T>) -> Self {
        Self::of_motion(&self.motion.carried_by(*motion))
    }

    /// **The same placement at another scalar**, by a record map's walk
    /// (its motion's, [`geom_core::scalar_map::MapScalar`]): within one
    /// witness kind its entries carried as they are; from `f64` to
    /// `Interval` read as the enclosure of its polar factor. No walk
    /// carries a frame into `Dual` or `Sym` from another scalar.
    #[must_use]
    pub(crate) fn walk<W: geom_core::lift::Walk<T>>(&self, w: &W) -> Frame<W::To> {
        Frame::of_motion(&geom_core::scalar_map::MapScalar::walked(&self.motion, w))
    }

    /// **A test's fixture placement built at `U`**, every entry through
    /// `f` ([`Self::walk`]): test builds only.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at<U: Real>(&self, f: impl Fn(T) -> U) -> Frame<U> {
        self.walk(&geom_core::lift::Stated(f))
    }

    /// **The `f64` placement this one's value channel holds**
    /// ([`RigidMotion::point_value`]), or `None` where an entry has no
    /// single finite `f64`.
    #[must_use]
    pub fn point_value(&self) -> Option<Frame<f64>>
    where
        T: geom_core::spline::SpanLocate,
    {
        Some(Frame::of_motion(&self.motion.point_value()?))
    }
}

impl Frame<f64> {
    /// **The placement whose every `−0` entry reads `+0`**
    /// ([`RigidMotion::signed_zeros_folded`]): the same frame, carried at
    /// `f64` and never squared again, for a reader that compares bits.
    #[must_use]
    pub fn signed_zeros_folded(&self) -> Self {
        Self::of_motion(&self.motion.signed_zeros_folded())
    }
}

#[cfg(any(test, feature = "test-support"))]
impl Frame<f64> {
    /// **A stored frame of these very bits, at `f64`**: `axis` and `u_ref`
    /// kept bit for bit where the basis `(u_ref, axis × u_ref, axis)`
    /// stands within the mint invariant
    /// ([`geom_core::test_support::stated`]), and `None` where it does
    /// not. The door for a row whose readings are pinned to those bits (an
    /// oracle computed off them); [`Frame::new`] squares instead. Test
    /// builds only: a production frame is minted by its construction.
    #[must_use]
    pub fn admitted(origin: Point3<f64>, axis: Vec3<f64>, u_ref: Vec3<f64>) -> Option<Self> {
        let map = geom_core::Affine3 {
            linear: geom_core::Mat3::from_cols(u_ref, axis.cross(u_ref), axis),
            translation: origin - Point3::origin(),
        };
        geom_core::test_support::stated(&map).map(|motion| Self::of_motion(&motion))
    }
}

/// **A point's signed offset from a plane, in metres**: `q` against the
/// plane through `origin` with unit normal `normal`, `(q − origin)·normal`,
/// positive on the normal's side. A point needs no lever: its distance is
/// what a margin measures. The one spelling of the formula;
/// [`Frame::height`] reads it on a frame's plane. A plane with no seam has
/// no type of its own here (a [`Frame`] carries a seam): whether it gets
/// one is the placement decision's kind-struct stage, so a holder of a
/// bare `(origin, normal)` reads this.
#[must_use]
pub fn plane_offset<T: Real>(origin: Point3<T>, normal: Vec3<T>, q: Point3<T>) -> T {
    T::difference_dot(
        [q.x, q.y, q.z],
        [origin.x, origin.y, origin.z],
        [normal.x, normal.y, normal.z],
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::float_cmp)]
mod tests {
    use geom_core::scalar_map::Included as _;
    use geom_core::{Band, Point3, RigidMotion, Tol, UnitVec3, Vec3};

    use super::Frame;

    fn tilted() -> Frame<f64> {
        Frame::new(
            Point3::new(0.5, -1.0, 2.0),
            Vec3::new(2.0, 2.0, 1.0) / 3.0,
            Vec3::new(1.0, -2.0, 2.0) / 3.0,
        )
    }

    #[test]
    fn local_coordinates_round_trip_and_split_into_foot_and_height() {
        let f = tilted();
        let p = Point3::new(1.25, 0.5, -0.75);
        let (x, y, h) = f.local(p);
        let back = f.at_local((x, y, h));
        assert!(
            (back - p).norm() < 1e-14,
            "at_local inverts local: {back:?}"
        );
        let foot = f.foot(p);
        assert!(f.height(foot).abs() < 1e-14, "the foot lies on the plane");
        assert!(
            (foot + f.axis() * h - p).norm() < 1e-14,
            "the foot is p less its height along the axis"
        );
        assert!(
            (f.axis_line().foot(p) - f.at_local((0.0, 0.0, h))).norm() < 1e-14,
            "the axis line's foot sits at the point's height"
        );
    }

    #[test]
    fn a_motion_moves_a_frame_as_it_moves_the_points_the_frame_places() {
        let band = Band::linear(Tol::witness()).unwrap();
        let axis = UnitVec3::new(
            Vec3::new(1.0, 2.0, -0.5),
            geom_core::test_support::StandIn::Reading,
            band,
        )
        .unwrap();
        let m =
            RigidMotion::rotation_then_translation(axis, 0.7, Vec3::new(0.3, -0.2, 1.1)).unwrap();
        let f = tilted();
        let moved = f.moved(&m);
        let at = (0.4, -1.3, 0.9);
        let image = m.transform_point(f.at_local(at));
        assert!(
            (moved.at_local(at) - image).norm() < 1e-14,
            "the moved frame places the image of each point the frame placed"
        );
        let placed = Frame::of_motion(&m);
        assert!(
            (placed.v_ref() - m.linear().c1).norm() < 1e-15,
            "the frame a motion places derives the motion's own v"
        );
    }
    /// **Whether an enclosure frame can hold a rotation**: each axis's
    /// squared length can be `1` and each pair's dot product `0` over the
    /// box, every range read exactly off the brackets' ends (each product
    /// an exact [`geom_core::exact::Expansion`], the least and greatest of
    /// a bracket product chosen among its four end products by their
    /// values, which a tie within `10⁻³⁰` cannot turn). A necessary
    /// condition: a box holding a rotation passes it, and a box of points
    /// that are a rotation's `f64` rounding fails it. It does not catch a
    /// widened box: a wider box still holds the rotation, so widening is
    /// a question of width, not of soundness, and not this check's.
    fn can_hold_a_rotation(f: &Frame<geom_core::Interval>) -> bool {
        use geom_core::exact::Expansion;
        use geom_core::test_support::RawEnds as _;
        let ends = |x: geom_core::Interval| (x.lo(), x.hi());
        let value = |e: &Expansion| e.components().iter().sum::<f64>();
        // The exact least and greatest of `x·y` over the two brackets.
        let range = |x: (f64, f64), y: (f64, f64)| {
            let mut cands = [
                Expansion::product(x.0, y.0),
                Expansion::product(x.0, y.1),
                Expansion::product(x.1, y.0),
                Expansion::product(x.1, y.1),
            ];
            cands.sort_by(|a, b| value(a).total_cmp(&value(b)));
            let [lo, _, _, hi] = cands;
            (lo, hi)
        };
        let square = |x: (f64, f64)| {
            let (lo, hi) = range(x, x);
            if x.0 <= 0.0 && x.1 >= 0.0 {
                (Expansion::product(0.0, 0.0), hi)
            } else {
                (lo, hi)
            }
        };
        let spans = |terms: [(Expansion, Expansion); 3], target: f64| {
            let (mut lo, mut hi) = (
                Expansion::product(-target, 1.0),
                Expansion::product(-target, 1.0),
            );
            for (l, h) in terms {
                lo.add_expansion(&l);
                hi.add_expansion(&h);
            }
            value(&lo) <= 0.0 && value(&hi) >= 0.0
        };
        let axes = [f.axis(), f.u_ref(), f.v_ref()];
        let col = |v: Vec3<geom_core::Interval>| [ends(v.x), ends(v.y), ends(v.z)];
        let unit = axes.iter().all(|&v| {
            let c = col(v);
            spans([square(c[0]), square(c[1]), square(c[2])], 1.0)
        });
        let square_pairs = [(0, 1), (0, 2), (1, 2)].iter().all(|&(i, j)| {
            let (a, b) = (col(axes[i]), col(axes[j]));
            spans(
                [range(a[0], b[0]), range(a[1], b[1]), range(a[2], b[2])],
                0.0,
            )
        });
        unit && square_pairs
    }

    /// **The second axis is `axis × u_ref`, never the stored `v`.** A
    /// composed frame's stored `v` is its own rounded column; the frame
    /// means the rotation, whose second column is the cross of the other
    /// two, and every reader reads it so. Over a chain of compositions
    /// each step's `v_ref` is that cross bit for bit, and at least one
    /// step's stored `v` differs from it, so a `v_ref` read off the stored
    /// `v` goes red here.
    #[test]
    fn the_second_axis_is_the_cross_of_the_axis_and_the_seam() {
        let mut m = RigidMotion::<f64>::world();
        let mut differs = 0;
        for k in 0..64 {
            let k = f64::from(k);
            let axis = UnitVec3::new(
                Vec3::new(1.0 + k.sin(), 0.3 * k - 2.0, (0.7 * k).cos()),
                geom_core::test_support::StandIn::Reading,
                Band::linear(Tol::witness()).unwrap(),
            )
            .unwrap();
            m = RigidMotion::rotation(axis, 0.37 * k + 0.11)
                .unwrap()
                .compose(m)
                .unwrap();
            let frame = Frame::of_motion(&m);
            let cross = frame.axis().cross(frame.u_ref());
            let v_ref = frame.v_ref();
            assert!(
                [v_ref.x, v_ref.y, v_ref.z]
                    .iter()
                    .zip([cross.x, cross.y, cross.z])
                    .all(|(a, b)| a.to_bits() == b.to_bits()),
                "step {k}: v_ref {v_ref:?} is axis × u_ref {cross:?}"
            );
            let stored = m.linear().c1;
            if [stored.x, stored.y, stored.z]
                .iter()
                .zip([cross.x, cross.y, cross.z])
                .any(|(a, b)| a.to_bits() != b.to_bits())
            {
                differs += 1;
            }
        }
        assert!(
            differs > 0,
            "some composed frame's stored v differs from axis × u_ref, so the row can tell them apart"
        );
    }

    /// **At an enclosure scalar every mint can hold the rotation it
    /// stands for**: for each mint path the enclosure passes [`can_hold_a_rotation`],
    /// read exactly with no pad. The paths: the polar read of an `f64`
    /// frame (a walk), a stated frame squared (`Frame::new`), a turn
    /// by a boxed angle, a composition, an inverse, the turn helpers, a
    /// reversal, the spins, and a mirror's image, negated on each axis,
    /// alone and with a placement before or after it. Red where the polar read is replaced by the stated
    /// entries as points, which a frame rounded at `f64` is not.
    #[test]
    fn every_enclosure_mint_encloses_the_rotation_it_stands_for() {
        use geom_core::{Interval, Real};
        let box_ = |lo: f64, hi: f64| Interval::from_bounds(lo, hi);
        let holds = |name: &str, i: &Frame<Interval>| {
            assert!(
                can_hold_a_rotation(i),
                "{name}: the enclosure holds no rotation: {i:?}"
            );
        };
        let f = tilted();
        holds("polar read", &f.included::<geom_core::Interval>());
        let o = Point3::origin().map(Interval::from_f64);
        let lift = |v: Vec3<f64>| v.map(Interval::from_f64);
        let boxed = Frame::new(
            o,
            Vec3::new(box_(2.0, 2.0), box_(2.0, 2.0), box_(0.52, 0.54)),
            lift(Vec3::new(1.0, -2.0, 2.0)),
        );
        holds("stated and squared", &boxed);
        let turn = RigidMotion::rotation(UnitVec3::<Interval>::exact_y(), box_(0.5, 0.52)).unwrap();
        let base = Frame::new(
            o,
            lift(Vec3::new(2.0, 2.0, 0.52)),
            lift(Vec3::new(1.0, -2.0, 2.0)),
        );
        holds("a boxed turn", &Frame::of_motion(&turn));
        holds("composed", &base.moved(&turn));
        holds("inverted", &Frame::of_motion(&turn.inverse().unwrap()));
        holds("quarter turned", &base.quarter_turned());
        holds("half turned", &base.half_turned());
        holds("reversed", &base.reversed());
        let spun = base
            .motion()
            .spun_about(
                UnitVec3::<Interval>::exact_y(),
                geom_core::Angle::radians(box_(0.5, 0.52)),
            )
            .unwrap();
        holds("spun about an axis", &Frame::of_motion(&spun));
        let toward = base
            .motion()
            .spun_toward(geom_core::Vec2::new(box_(0.3, 0.31), box_(-0.7, -0.7)));
        holds("spun toward a direction", &Frame::of_motion(&toward));
        let read = f.included::<Interval>();
        let mirror = geom_core::Reflection::across(
            Point3::new(0.2, 0.1, -0.3).map(Interval::from_f64),
            lift(Vec3::new(3.0, -6.0, 2.0) / 7.0),
            Tol::witness(),
        )
        .unwrap();
        for negated in [
            geom_core::Negated::U,
            geom_core::Negated::V,
            geom_core::Negated::W,
        ] {
            let image = read.reflected(&mirror, negated);
            holds("mirrored", &image);
            holds("mirrored then placed", &image.moved(&turn));
            holds("mirrored twice", &image.reflected(&mirror, negated));
            let placed = read.moved(&turn);
            holds("placed then mirrored", &placed.reflected(&mirror, negated));
        }
    }
}
