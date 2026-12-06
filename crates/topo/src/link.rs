//! **The cone of material at a point** — a solid's LINK there: every
//! face of the solid through the point, as its sector ([`Link`]).
//!
//! A cone of directions at a point is a [`Cone`]: its sectors, each a
//! plane and a fan of rays. It is read by crossing parity: where a
//! direction lies against the material — inside, outside, or on a
//! sector — no convexity assumed, so a saddle reads like any other
//! corner ([`Link::reads`]). A cone holds its rays in one of two
//! pictures ([`picture`]), and its readers are written once over either:
//! real points, each ray fixed by its point at its reach (a link of planar
//! faces, the boolean's gathered cone), or directions read over extents
//! ([`Dir`]: a link of tangent sectors, [`FaceSector::tangent`]). A link of
//! points is a cone whose wedges are its faces' real points, and it is
//! read at their scale too:
//! - [`Link::offset`]: a point's signed distance from the cone's
//!   boundary, negative inside, as a closed form over the sectors, and
//!   [`Link::lowest_on`] the lowest of it along a segment;
//! - `rest::judge`: the one test of two links at one point, which the
//!   census's touch analysis reads.
//!
//! A sphere or cylinder face is read by its carrier ([`Round`]): its
//! offset and [`Round::lowest_on`], the least along a segment, in closed
//! form. `rest::by_round` is the test of a link against such a face
//! holding the point inside it, and `rest::meet` the one entry the
//! census reads either through.
//!
//! A link is built off a live body at a vertex ([`Link::at_point`]),
//! inside a line edge ([`Link::on_edge`]) or inside a planar face
//! ([`Link::in_face`]); the census builds its own off its snapshot,
//! gathered across the keys a touch ties to its point. The boolean
//! gathers a cone of the other operand at a vertex the same way, off
//! its partners' orbits and a face the vertex touches
//! ([`Cone::gathered`]): a cone of tangent sectors, never a link.
//!
//! **Every sign decided here is a signed distance in metres**: a point's
//! from a plane or from a sphere's or cylinder's carrier, or a direction's
//! from a plane or a ray at the extent it is read over, and it comes
//! through one door: [`metric`], whose [`metric::Distance`] is built only
//! from a point and a plane (a point on it and its unit normal), from a
//! segment and a round carrier, as its lowest point's ([`Round`]), from a
//! direction and a plane or another direction at their extents
//! ([`metric::Distance::of_dir`], [`metric::Distance::of_dirs`],
//! [`metric::Distance::of_chord`]), or from a bound's departure off a
//! plane to the order read.
//! The one bound-side reading decides its signs at the same door, on the
//! [`metric::Reading`] its caller passes ([`crate::bound_side`]): the
//! boolean hands its cones each face's side of the bound a probe stands
//! for from that reading, on the cone's own reading
//! ([`Cone::reading`]) — on the band alone for the face a vertex
//! touches, which stands at the vertex's own point — and the cone reads
//! crossing parity over it ([`Cone::reads_given`]). Its own reading of a
//! plane is a point probe's. Directions — face normals, ray
//! directions, their bisectors — only PROPOSE planes. One other sign
//! stays, named where it is made: [`pairing`], of unit normals of
//! magnitude about 1. Beside the signs, [`Link::lowest_on`] and
//! [`Round::lowest_on`] branch on structure alone: a candidate that is
//! not a bounded number is skipped (or, for a round carrier's enclosure,
//! the whole segment stands in for it). `Round::reach_from_axis` reads a
//! point exactly on the axis as structure, by whether the scalar moves it.
//! `link::tests::the_link_decides_only_through_its_doors` holds the signs
//! to the doors by reading this file's source, the census's touch
//! analysis beside it, the boolean's gathering of its cone, and the
//! bound-side reading's two orders, and says what such a reading cannot
//! see.
//!
//! Each face is read through its PIECE at the point `p`: the part of the
//! face visible from `p` ([`face_piece`]). The piece is star-shaped from
//! `p`, so every point of it lies on a segment from `p` to its boundary,
//! and it spans the face's whole sector at `p`. Nothing is extrapolated,
//! and a face that is not convex is read where it is near `p`, not where
//! it reaches back far from it.
//!
//! A link holds planar faces only. One with an edge that is not a line
//! is not read through a piece: held inside it or inside a line edge, it
//! is read as the disc about `p` its other edges clear, the face's own
//! out to that radius, which bounds the link's ball, and carried past
//! the face's reach so that its readings are taken where the face's
//! would be ([`FaceSector::cleared`]). A curved face, or such a face held at
//! its corner, refuses ([`crate::CurvedUnread::Unreadable`]); a sphere or
//! cylinder face is read by its carrier instead, as above, and a cylinder
//! or cone face along a line edge of it that lies in a planar face of its
//! own solid, as the half-plane through its chord across the edge, which
//! stands in for it against that face ([`FaceSector::chord`]). Where a solid
//! touches itself, a link with a curved face or edge in it is read once
//! more as its faces' tangent cones ([`FaceSector::tangent`]), which
//! [`rest::one_material`] reads only where its first order decides; no
//! other reading takes such a link ([`rest::judge`] and
//! [`rest::by_round`] refuse it).

use geom_core::UnitVec3;
use geom_core::ladder::{
    Aborts, Answering, Climb, FreeOf, Refusal, Rung, Undecided, argmin_decided, climb,
};

use crate::validate::EdgeTangentUnread;
use geom_core::{Band, Decide, Indeterminate, Margin, Point3, Real, Sign, Vec3};

use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey, VertexKey};
use crate::live::UncheckedLoop;

/// K name: a point's signed distance from the plane of a link's face
/// through the touch point `p`, in metres — which side of the face's
/// plane a piece's end, a probe or a parity arc's end lies on.
pub(crate) const LINK_PLANE: &str = "link_plane";
/// K names: a cone of directions' reading at the two bounds of its arm
/// disagreeing ([`metric::settle_at_arm`]), each the straddle of the
/// reading it is named after.
pub(crate) const LINK_PLANE_STRADDLE: &str = "link_plane_straddle";
pub(crate) const LINK_WEDGE_STRADDLE: &str = "link_wedge_straddle";
pub(crate) const LINK_AHEAD_STRADDLE: &str = "link_ahead_straddle";
pub(crate) const LINK_ARC_STRADDLE: &str = "link_arc_straddle";
pub(crate) const LINK_SECOND_ORDER_STRADDLE: &str = "link_second_order_straddle";
/// K name: a reading of a cone's apex (its nappes' rulings, their
/// circle, two rulings apart) at the two bounds of its arm disagreeing.
pub(crate) const LINK_NAPPE_STRADDLE: &str = "link_nappe_straddle";
/// K name: a point's signed distance from the plane through a ray from
/// `p` (a sector's ray, or a face vertex's while its piece is built),
/// normal to its face, in metres — which side of the ray the point lies
/// on, in the face's plane, read no further out than the ray's point.
const LINK_WEDGE: &str = "link_wedge";
/// K name: a point on a ray's line through `p` read along the ray, in
/// metres — ahead of `p` or behind it, read no further out than the
/// ray's point.
const LINK_AHEAD: &str = "link_ahead";
/// K name: a parity arc's two ends at one distance, the segment's
/// clearance of `p` ([`metric::Distance::clearance`]), in metres — the
/// arc clear of `p`, so under half a turn.
const LINK_ARC: &str = "link_arc";
/// K name: a parity arc's ends at two distances, the segment's clearance
/// of `p` ([`metric::Distance::clearance`]), in metres — the arc clear of
/// `p`.
const LINK_ARC_REACH: &str = "link_arc_reach";
/// K name, building a face's piece: one edge's crossing of a probe ray
/// read against another's along the ray, in metres — which edge the ray
/// meets first.
const LINK_PIECE_REACH: &str = "link_piece_reach";
/// K name, building a face's piece: where a ray through a gap's bound
/// meets the gap's edge, read against that edge's ends along it, in
/// metres — on the edge, or past an end.
const LINK_PIECE_MEET: &str = "link_piece_meet";
/// K name: a read point of a segment against the ball a refused
/// point's distance from the boundary clears, in metres — its signed
/// distance from the ball's sphere, the ball read as a round carrier
/// ([`Round::sphere`], [`Round::offset`]; [`Link::lowest_on`]).
const LINK_BALL: &str = "link_offset_ball";
/// K name: a point's distance from the piece of a link's boundary it is
/// nearest, and two points of a segment's distance apart, in metres
/// ([`Link::lowest_on`]'s ties, [`Link::touches`]' rays), each a norm
/// ([`metric::Distance::apart`]).
const LINK_TIE: &str = "link_offset_tie";
/// K name: a point of a link's boundary, or the lowest of a segment of
/// it, against a sphere's or a cylinder's carrier, in metres — on the
/// side of it the face's material is on ([`rest::by_round`]).
const LINK_ROUND: &str = "link_round_offset";
/// K name: a carrier's frame direction against the plane of a tangent
/// sector through its apex, moved `0.6` either way along the normal, in
/// metres — whether the direction is within `0.6` of square to the
/// normal, so its part in the plane turns the sector's fan
/// ([`in_plane`]).
const LINK_TANGENT_FRAME: &str = "link_tangent_frame";
/// K name: one order down at a ray of a tangent link where first order
/// ties ([`second_order`]): a curve's point, or a sheet's, against
/// another sheet's plane or line along the ray, in metres at the arm —
/// its bend's Taylor term (`κ·l²/2`), the first-order residue charged.
const LINK_SECOND_ORDER: &str = "link_second_order";
/// K name: one sector's outward normal carried the links' reach off the
/// point, against a coplanar sector's plane of the other link, in metres:
/// the two sectors aligned or opposed ([`pairing`]).
const LINK_NORMAL: &str = "link_normal";

/// **The one door every verdict sign of the touch analysis comes
/// through**, and the bound-side reading's ([`crate::bound_side`]). A
/// [`Distance`] has a private field and seven constructors, from a point
/// and a plane, from a point and a segment (its clearance), from two
/// points (their distance apart), from a bound's departure off a plane at
/// its reach, from two coplanar sectors' facing (a point at the reach
/// along one's normal against the other's plane), and from a point or a
/// segment and a sphere's or a cylinder's carrier, so
/// a quantity none of them builds cannot be decided here as a verdict.
/// Two of them are not a point's exact distance: a round carrier's is its
/// lowest point's along the segment, and a bound's departure one order
/// down is the leading Taylor term of its point's distance from the
/// face (`κ·l²/2`, [`Departure::Parted`](metric::Departure::Parted)),
/// in metres and read as that distance to the order read. A departure's
/// first order and a facing are a point at a reach against a plane: a
/// reach times the cosine of two unit vectors, each named for what it
/// reads. The door admits those, and no other lever or product of other
/// quantities.
///
/// What the type cannot hold: that `n` is a unit normal. Every caller
/// passes a normalized direction or a face's outward normal, and a
/// normal scaled by a length would be a lever spelled as a plane; the
/// source row states that blind spot.
pub(crate) mod metric {
    use super::{Band, Decide, Indeterminate, Margin, Point3, Real, Sign, UnitVec3, Vec3};
    use geom_core::Decided;

    /// A point's signed distance from a plane, in metres.
    #[derive(Clone, Copy, Debug)]
    pub(crate) struct Distance<T>(T);

    impl<T: Real> Distance<T> {
        /// `n·(q − o)`: `q`'s signed distance from the plane through
        /// `o` with unit normal `n`.
        pub(crate) fn of(q: Point3<T>, o: Point3<T>, n: Vec3<T>) -> Self {
            Self(n.dot(q - o))
        }

        /// **Two points' distance apart**, `|p − q|`, never negative: a
        /// norm of their difference, with no direction read off it, so
        /// two coincident points read `0`, not the NaN of a normalized
        /// zero.
        pub(crate) fn apart(p: Point3<T>, q: Point3<T>) -> Self {
            Self((p - q).norm())
        }

        /// The distance itself, for rows that pin a constructor's value.
        #[cfg(test)]
        pub(crate) fn metres(self) -> T {
            self.0
        }

        /// The distance itself, where a picture places a probe by it (a
        /// direction's far point's offset, [`super::Picture::offset`]): a
        /// construction, not a decision.
        pub(crate) fn metres_of(self) -> T {
            self.0
        }
    }

    impl<T: Decide> Distance<T> {
        /// **The segment's clearance of `p`**: the distance from `p` to
        /// the segment's nearest point ([`super::to_segment`]), never
        /// negative. A norm of a difference, its error is the rounding
        /// of the points' coordinates whatever the segment's pose: no
        /// direction is read off a quantity that can vanish, so a
        /// segment through `p` reads `0`, not the NaN of a normalized
        /// zero.
        ///
        /// The foot's parameter divides by the segment's squared length,
        /// so a segment whose squared length may be zero is not read
        /// that way. That is a structure decision
        /// ([`geom_core::structure_nonzero`]), not one against the band:
        /// at a point scalar an exact zero (one point, or ends so near
        /// that the square underflows), and at `Interval` an enclosure
        /// that holds zero (two straddling enclosures of one point).
        /// Such a segment reads `p`'s distance from the hull of its ends
        /// ([`super::either`] per coordinate; the first end at a point
        /// scalar). That is sound for any segment, since the hull box
        /// holds it, and exact where the ends are one point.
        pub(crate) fn clearance(p: Point3<T>, (q, w): (Point3<T>, Point3<T>)) -> Self {
            if geom_core::structure_nonzero((w - q).norm_squared()) {
                Self(super::to_segment(p, (q, w)))
            } else {
                let hull = Point3::new(
                    super::either(q.x, w.x),
                    super::either(q.y, w.y),
                    super::either(q.z, w.z),
                );
                Self::apart(p, hull)
            }
        }

        /// **A bound's departure off a face's tangent plane at its reach,
        /// to the order read** ([`crate::bound_side`]), from the bound's
        /// vertex on the plane, `n` the plane's unit normal. First order
        /// (`Rise`): the point `arm` along `dir` from the vertex, its
        /// signed distance from the plane ([`geom_brep::rise`]). One order
        /// down (`Parted`), for a bound tied with the face at first order:
        /// the leading Taylor term of its point's distance from the face
        /// at arc length `arm`, not that distance itself, `bend` its bend
        /// past the face's normal section along it
        /// ([`geom_brep::parting`]). Both together (`Jet`), for a bound
        /// tied with a first order the band decided, a slack hiding it or
        /// the curvature charge refusing it
        /// ([`crate::bound_side::TiedBy`]): the point's distance to second
        /// order.
        pub(crate) fn departure(d: Departure<T>, n: Vec3<T>, arm: geom_core::Lever<T>) -> Self {
            Self(match d {
                Departure::Rise(dir) => geom_brep::rise(dir, n, arm).value(),
                Departure::Parted(bend) => geom_brep::parting(bend, n, arm).value(),
                Departure::Jet(dir, bend) => {
                    geom_brep::rise(dir, n, arm).value() + geom_brep::parting(bend, n, arm).value()
                }
                Departure::Charge { slope, lever } => {
                    crate::bound_side::sagitta_charge(slope, lever, arm.length())
                }
            })
        }

        /// **Two unit directions' distance apart at an arm**
        /// (`|u − w|·arm`): two rays of a cone of directions, the
        /// direction picture's [`Distance::apart`].
        pub(crate) fn apart_at(u: UnitVec3<T>, w: UnitVec3<T>, arm: geom_core::Lever<T>) -> Self {
            Self((u.get() - w.get()).norm() * arm.length())
        }

        /// **A direction's offset from the plane through the cone's point
        /// of unit normal `n`, at its own extent** ([`super::Dir`]), its
        /// reaches at `side`: `Σ wᵢ(ûᵢ·n) / Σ(wᵢ / lᵢ)`, the base's point on
        /// its wedge's far side against the plane, with no division by
        /// the sum's norm.
        pub(crate) fn of_dir(d: super::Dir<T>, n: Vec3<T>, side: geom_brep::LeverSide) -> Self {
            Self(d.sum().dot(n) / d.spread(side))
        }

        /// **`x`'s offset along the unit `across` of the line of `r`, at
        /// the lesser of their two extents** ([`super::Dir`]), the reaches
        /// at `side`: `(across·v_x)·min(|v_r| / (S_r·|v_x|), 1 / S_x)`, `v`
        /// each one's weighted sum and `S` its `Σ(wᵢ / lᵢ)`. The second
        /// term, `x`'s own extent, divides by no norm; the first divides by
        /// `|v_x|` only where it is the lesser. `|v_x|·S_r` vanishes only
        /// where `x`'s parts cancel, which is a structure decision
        /// ([`geom_core::structure_nonzero`]) as in [`Distance::clearance`]:
        /// such an `x` reads at its own extent, `across·v_x` then zero.
        pub(crate) fn of_dirs(
            r: super::Dir<T>,
            across: Vec3<T>,
            x: super::Dir<T>,
            side: geom_brep::LeverSide,
        ) -> Self {
            let (vr, vx) = (r.sum(), x.sum());
            let (sr, sx) = (r.spread(side), x.spread(side));
            let own = T::one() / sx;
            let lesser = vx.norm() * sr;
            let at = if !geom_core::structure_nonzero(lesser) {
                own
            } else {
                (vr.norm() / lesser).min(own)
            };
            Self(across.dot(vx) * at)
        }

        /// **A parity arc's clearance of the cone's point** ([`super::Dir`]):
        /// the segment joining the two directions' far points (the base's
        /// arc's chord), the reaches at `side`, its distance from the
        /// point. Zero only where the two are opposite.
        pub(crate) fn of_chord(
            q: super::Dir<T>,
            w: super::Dir<T>,
            side: geom_brep::LeverSide,
        ) -> Self {
            let o = Point3::origin();
            let far = |d: super::Dir<T>| o + d.sum() / d.spread(side);
            Self(super::to_segment(o, (far(q), far(w))))
        }

        /// **Two unit directions' parting off a plane at an arm**: the
        /// point `arm` along `w` against the plane through the point
        /// `arm` along `u` of unit normal `n` (`n·(w − u)·arm`): the
        /// first-order residue of two departures read on one ray, which a
        /// reading one order down charges ([`Reading::charged`]).
        pub(crate) fn parting_at(
            u: UnitVec3<T>,
            w: UnitVec3<T>,
            n: UnitVec3<T>,
            arm: geom_core::Lever<T>,
        ) -> Self {
            Self(n.get().dot(w.get() - u.get()) * arm.length())
        }

        /// **A nappe's circle of rulings against a plane at an arm**: the
        /// circle the rulings of a cone of unit axis `axis` and
        /// half-angle `half` draw at the arm, its centre's offset from
        /// the plane through the apex of unit normal `n`
        /// (`cos α·(axis·n)·arm`), and its spread off that plane
        /// (`sin α·|n × axis|·arm`), the rulings' offsets lying within
        /// the spread of the centre's.
        pub(crate) fn circle_off(
            axis: UnitVec3<T>,
            half: geom::HalfAngle<T>,
            n: UnitVec3<T>,
            arm: geom_core::Lever<T>,
        ) -> [Self; 2] {
            let l = arm.length();
            [
                Self(half.cos() * axis.get().dot(n.get()) * l),
                Self(half.sin() * n.get().cross(axis.get()).norm() * l),
            ]
        }

        /// **Two coplanar sectors' facing**, one link's against the
        /// other's at the touch point: the point `reach` along one
        /// sector's outward unit normal `along` off the point, its signed
        /// distance from the other sector's plane through the point, of
        /// outward unit normal `n` (`(along·n)·reach`,
        /// [`geom_brep::rise`]). Positive where the two face one way,
        /// negative where they face each other. It is a departure's first
        /// order ([`Distance::departure`]) read of a sector's normal rather
        /// than a bound's direction: a point at the reach and a plane, in
        /// metres, so its zero is the band's like every other reading
        /// here, and it is the one alignment of two normals the door
        /// admits.
        pub(crate) fn facing(along: Vec3<T>, n: Vec3<T>, reach: geom_core::Lever<T>) -> Self {
            Self(geom_brep::rise(along, n, reach).value())
        }
    }

    /// What a bound departs a face's tangent plane by
    /// ([`Distance::departure`]).
    #[derive(Clone, Copy, Debug)]
    pub(crate) enum Departure<T: Real> {
        /// Its direction, at first order.
        Rise(Vec3<T>),
        /// Its bend past the face's normal section along it, one order down.
        Parted(Vec3<T>),
        /// Its direction and its bend: the rise and the parting together,
        /// for a bound whose first order the band decided and a slack hid
        /// or the curvature charge refused.
        Jet(Vec3<T>, Vec3<T>),
        /// Its tangent ray's least separation from a curved face within
        /// the reach `arm`, the ray leaving at `slope` (a sine) past a
        /// bend of radius `lever`: the curvature charge
        /// ([`crate::bound_side::sagitta_charge`]), which the plane's
        /// normal does not enter.
        Charge { slope: T, lever: T },
    }

    impl<T: Decide> Distance<T> {
        /// The segment `x0`–`x1`'s lowest signed distance from a sphere's
        /// or a cylinder's carrier, positive away from its material
        /// ([`Round::lowest_on`](super::Round::lowest_on)); a point is
        /// the segment from it to itself. `None` where it has no value
        /// ([`AtTheAxis`](super::AtTheAxis)).
        pub(crate) fn off(round: &super::Round<T>, seg: (Point3<T>, Point3<T>)) -> Option<Self> {
            match round.lowest_on(seg) {
                Ok(d) => Some(Self(d)),
                Err(_) => None,
            }
        }

        /// The point `q`'s signed distance from a sphere's or a
        /// cylinder's carrier, positive away from its material
        /// ([`Round::offset`](super::Round::offset)). `None` where it has
        /// no value ([`AtTheAxis`](super::AtTheAxis)).
        pub(crate) fn at(round: &super::Round<T>, q: Point3<T>) -> Option<Self> {
            match round.offset(q) {
                Ok(d) => Some(Self(d)),
                Err(_) => None,
            }
        }
    }

    /// How a link reading decides: the run band, and a slack — the
    /// farthest a link's sector stands from the point it is read about
    /// (a corner on another key of the point, decided one point with
    /// it). A definite sign is taken only where it holds over every
    /// point within the slack of the one read, so no sector's offset
    /// can flip it; a Zero stays the band's coincidence, the slack being
    /// within it. `None` where the reading is about the sector's own
    /// apex ([`face_piece`](super::face_piece)), so nothing is moved and the one read is
    /// the reading. `own`: a point is read against a ray at its own
    /// distance, not drawn in to the ray's real point first — the cone's
    /// own reading, for a point the cone is carried out to
    /// ([`Link::offset`](super::Link::offset)); the census reads drawn in.
    #[derive(Clone, Copy, Debug)]
    pub(crate) struct Reading<T> {
        pub(crate) band: Band,
        pub(crate) slack: Option<T>,
        pub(crate) own: bool,
    }

    impl<T: Real> Reading<T> {
        /// **The reading about a point some sectors stand off by up to
        /// `tie`**: the one spelling of the slack a tie needs, twice the
        /// tie. A plane through a sector's apex lies within the tie of
        /// the same plane through the point read about. A ray's line
        /// through the apex and the same ray's line through the point
        /// meet at the ray's real point `r`, and a point read against them
        /// is drawn in within `|r − p|` of the point ([`super::within`]),
        /// so it lies at most twice that from `r`: the two lines part
        /// there by at most twice the tie, and an ahead reading, whose
        /// line turns with the ray, by as much. Readings across two sets
        /// of sectors, each off by its own tie, are taken over the sum of
        /// the ties ([`super::rest::judge`]).
        ///
        /// The slack decides only where a tie is not small against the
        /// band's gap: a sign is decided past the escalation threshold
        /// `K·zero`, so with `K ≥ 3` and a tie within the zero band, a
        /// decided sign stands more than `zero` off at the apex too. `K`
        /// is the run's own (any `K > 1`), so the slack is what holds a
        /// decided sign where the gap is narrower
        /// (`link::tests::a_corner_off_the_point_by_its_tie_reads_nothing_in_band`).
        pub(crate) fn tied(band: Band, tie: T) -> Reading<T> {
            Reading {
                band,
                slack: Some(tie * T::from_f64(2.0)),
                own: false,
            }
        }

        /// **The reading on the run band alone**: no slack, drawn in.
        pub(crate) fn plain(band: Band) -> Reading<T> {
            Reading {
                band,
                slack: None,
                own: false,
            }
        }

        /// The slack as a distance: zero where there is none.
        pub(crate) fn slack(&self) -> T {
            self.slack.unwrap_or(T::zero())
        }

        /// **This reading with `residue` charged to its slack**: a sign
        /// read one order down is taken only where it holds with the
        /// first order's residue at the same arm moved against it
        /// ([`super::second_order`]).
        pub(crate) fn charged(self, residue: Distance<T>) -> Reading<T> {
            Reading {
                slack: Some(self.slack() + residue.0.abs()),
                ..self
            }
        }
    }

    /// The distance's sign under the run band, as the K row `name`;
    /// `None` in band.
    pub(crate) fn sign_as<T: Decide>(
        name: &'static str,
        d: Distance<T>,
        band: Band,
    ) -> Option<Sign> {
        read_as(name, d.0, band)
    }

    /// **Whether `q` lies ahead of `from` along the unit `dir`**, as the
    /// K row `name`; `None` in band. This is [`geom::Ray::ahead`]'s
    /// decision of the parameter `dir·(q − from)`, which over a unit
    /// `dir` is `q`'s offset in metres, the same margin and the same
    /// record as [`sign_as`] over [`Distance::of`]. It is kept in the
    /// door so that every verdict sign of the touch analysis is read
    /// here.
    pub(crate) fn ray_ahead<T: Decide>(
        name: &'static str,
        q: Point3<T>,
        from: Point3<T>,
        dir: UnitVec3<T>,
        band: Band,
    ) -> Option<Sign> {
        geom::Ray::new(from, dir)
            .ahead(dir.get().dot(q - from), name, band)
            .ok()
    }

    /// The distance's sign under `r` ([`Reading`]): Zero as the band
    /// reads it, a definite sign only where the distance moved by the
    /// slack toward zero reads the same; `None` otherwise.
    pub(crate) fn sign_over<T: Decide>(
        name: &'static str,
        d: Distance<T>,
        r: Reading<T>,
    ) -> Option<Sign> {
        settle_as(name, d, r).ok()
    }

    /// **Why a distance read nothing** ([`settle_as`]): the two of a cone's
    /// reasons ([`Unsettled`](super::Unsettled)) a distance alone can give.
    #[derive(Clone, Copy, Debug)]
    pub(crate) enum Refusal {
        /// In band: the gate's escalation, on the log.
        InBand(Indeterminate),
        /// Decided by the band, as `decided`, and read another way over
        /// the slack: no escalation. `lower` and `upper` are the distance
        /// moved down and up by the slack, each read, which straddle the
        /// band.
        Slack {
            decided: Decided,
            lower: Decided,
            upper: Decided,
        },
        /// Decided by the band, as `decided`, and in band once the slack
        /// moved it: the moved reading's escalation.
        Moved {
            decided: Decided,
            why: Indeterminate,
        },
    }

    /// [`sign_over`], keeping why it read nothing ([`Refusal`]): the
    /// escalation of a reading in band, or, where the band decided it
    /// and the slack moved it to another reading, [`Refusal::Slack`] (a
    /// decided one) or [`Refusal::Moved`] (in band).
    pub(crate) fn settle_as<T: Decide>(
        name: &'static str,
        d: Distance<T>,
        r: Reading<T>,
    ) -> Result<Sign, Refusal> {
        settle_reported(name, d, r).map(|decided| decided.sign)
    }

    /// [`settle_as`], keeping the margin the band decided the sign on.
    pub(crate) fn settle_reported<T: Decide>(
        name: &'static str,
        d: Distance<T>,
        r: Reading<T>,
    ) -> Result<Decided, Refusal> {
        let got = decided_as(name, d.0, r.band).map_err(Refusal::InBand)?;
        let Some(slack) = r.slack else {
            return Ok(got);
        };
        let (moved, away) = match got.sign {
            Sign::Zero => return Ok(got),
            Sign::Positive => (d.0 - slack, d.0 + slack),
            Sign::Negative => (d.0 + slack, d.0 - slack),
        };
        match decided_as(name, moved, r.band) {
            Ok(m) if m.sign == got.sign => Ok(got),
            // `moved` decided, so the slack is readable; `away` is the
            // band's reading moved by it farther from zero, so it decides
            // the sign that reading decided.
            Ok(moved) => {
                let away = decided_as(name, away, r.band).unwrap_or_else(|why| {
                    unreachable!(
                        "`{name}`: a reading decided {:?} moved by its slack away from zero \
                         reads in band: {why:?}",
                        got.sign
                    )
                });
                let (lower, upper) = if got.sign == Sign::Positive {
                    (moved, away)
                } else {
                    (away, moved)
                };
                Err(Refusal::Slack {
                    decided: got,
                    lower,
                    upper,
                })
            }
            Err(why) => Err(Refusal::Moved { decided: got, why }),
        }
    }

    impl From<Indeterminate> for Refusal {
        fn from(why: Indeterminate) -> Refusal {
            Refusal::InBand(why)
        }
    }

    /// **A unit direction `u`'s side of the plane through the point of
    /// unit normal `n` at the arm `arm`, at both its bounds**, over `rd`:
    /// the one spelling of a rise off a plane that a nappe's rulings
    /// (`rest::rise_sign`) and a sheet's directions one order down
    /// (`second_order`) read.
    pub(crate) fn rise_sign<T: Decide>(
        names: (&'static str, &'static str),
        arm: geom_brep::LeverBounds<T>,
        (u, n): (Vec3<T>, Vec3<T>),
        rd: Reading<T>,
    ) -> Option<Sign> {
        settle_at_arm(
            names,
            arm,
            |l| Distance::departure(Departure::Rise(u), n, l),
            rd,
        )
        .ok()
        .map(|d| d.sign)
    }

    /// **A distance of a cone of directions, at both bounds of its arm**
    /// ([`super::Dir`]): `d` gives the distance the reading stands off by
    /// at an arm (an arm times a quantity of unit vectors), settled at
    /// each bound as [`settle_reported`] settles any distance, the
    /// reading's slack and charged residue at each, and the two agreed by
    /// the one both-bounds door ([`geom_brep::settle_at_bounds`]): a
    /// definite sign where both read it, a Zero where both read Zero, and
    /// two that differ refused as their straddle under `names.1`.
    pub(crate) fn settle_at_arm<T: Decide>(
        names: (&'static str, &'static str),
        arm: geom_brep::LeverBounds<T>,
        d: impl Fn(geom_core::Lever<T>) -> Distance<T>,
        r: Reading<T>,
    ) -> Result<Decided, Refusal> {
        settle_charged_at_arm(names, arm, r.band, |l| (d(l), r))
    }

    /// **A reading of a cone of directions set by several reaches at
    /// once** ([`super::Dir`]), each rising its magnitude: `read` gives the
    /// distance and the reading with every reach at one side, settled at
    /// both sides together as [`settle_reported`] settles any distance and
    /// agreed by the one agreement ([`geom_brep::settle_at_sides`]); once
    /// where every reach is `exact`.
    pub(crate) fn settle_at_sides<T: Decide>(
        names: (&'static str, &'static str),
        exact: bool,
        read: impl Fn(geom_brep::LeverSide) -> (Distance<T>, Reading<T>),
    ) -> Result<Decided, Refusal> {
        let band = read(geom_brep::LeverSide::Below).1.band;
        geom_brep::settle_at_sides(
            names.1,
            exact,
            |side| {
                let (d, r) = read(side);
                settle_reported(names.0, d, r)
            },
            band,
        )
    }

    /// [`settle_at_arm`] of a reading whose slack is charged at each
    /// bound of the arm by what it leaves there (one order down, the
    /// first order's residue at the same arm, [`Reading::charged`]):
    /// `read` gives the distance and the reading at an arm.
    pub(crate) fn settle_charged_at_arm<T: Decide>(
        names: (&'static str, &'static str),
        arm: geom_brep::LeverBounds<T>,
        band: Band,
        read: impl Fn(geom_core::Lever<T>) -> (Distance<T>, Reading<T>),
    ) -> Result<Decided, Refusal> {
        geom_brep::settle_at_bounds(
            names.1,
            arm,
            |l| {
                let (d, r) = read(l);
                settle_reported(names.0, d, r)
            },
            band,
        )
    }

    /// The nonzero gate's rejection of a distance the band decides zero
    /// where only a side would do, as the K row `name`, with its margin
    /// ([`crate::validate::decide_nonzero`]): minted, and logged, only
    /// where that zero refuses the whole reading ([`super::Unread::escalation_as`]).
    pub(crate) fn zero_refused<T: Decide>(
        name: &'static str,
        d: Distance<T>,
        band: Band,
    ) -> Option<Indeterminate> {
        crate::validate::decide_nonzero(name, margin(d.0), band).err()
    }

    /// The distance's escalation under the run band, as the K row
    /// `name`, where it reads in band: what a refusal carries.
    pub(crate) fn why_as<T: Decide>(
        name: &'static str,
        d: Distance<T>,
        band: Band,
    ) -> Option<Indeterminate> {
        decided_as(name, d.0, band).err()
    }

    fn read_as<T: Decide>(name: &'static str, v: T, band: Band) -> Option<Sign> {
        decided_as(name, v, band).ok().map(|d| d.sign)
    }

    fn decided_as<T: Decide>(
        name: &'static str,
        v: T,
        band: Band,
    ) -> Result<Decided, Indeterminate> {
        crate::validate::decide_reported(name, margin(v), band)
    }

    /// A distance as the margin the gates read: the door's one.
    fn margin<T: Decide>(v: T) -> Margin<T> {
        Margin::of(v)
    }
}

use metric::{Distance, Reading};
use picture::Picture;

impl<T> From<metric::Refusal> for Unsettled<T> {
    fn from(why: metric::Refusal) -> Unsettled<T> {
        match why {
            metric::Refusal::InBand(diag) | metric::Refusal::Moved { why: diag, .. } => {
                Unsettled::InBand(diag)
            }
            metric::Refusal::Slack { .. } => Unsettled::Slack,
        }
    }
}

/// What the local analysis of one touch between two solids decided.
#[derive(Debug, PartialEq)]
pub(crate) enum TouchVerdict {
    /// Every piece of both links read, on decided readings, as no
    /// crossing: the materials' interiors are disjoint near the touch.
    /// The certificate is minted only by [`rest::judge`], which runs
    /// the readings.
    Rest(rest::Rest),
    /// The two materials' interiors meet at the touch, on decided
    /// readings: the touch is the degenerate shape of a crossing.
    Crossing,
    /// No side read, for the reason named.
    Unread(TouchUnread),
}

/// **Why tier 3′ read no side** at a touch: the one home of its
/// refusal reasons, which a cross-solid touch renders as the census's
/// `Undecided`, an edge lying in a face of its own solid as
/// [`ValidationError::FaceThroughEdgeWedgeUndecided`](crate::validate::ValidationError::FaceThroughEdgeWedgeUndecided), two coincident
/// edges on one line as
/// [`ValidationError::CoincidentWedgesOverlapUndecided`](crate::validate::ValidationError::CoincidentWedgesOverlapUndecided), a solid
/// touching itself at a point as
/// [`ValidationError::BoundaryCrossesItselfUndecided`](crate::validate::ValidationError::BoundaryCrossesItselfUndecided), and `Gap`'s
/// cell arms as a typed refusal.
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names this
/// rung; the disposition table cites this paragraph as its home). A Rust
/// caller can already name and match this type — `pncad` re-exports
/// `topo` whole — and the Python door already says which check refused
/// (`face_through_edge_wedge_undecided`) and carries the reason's
/// sentence. Publishing the name owes the CUR3 property row
/// `carried_refusal_payloads_are_matchable_through_the_prelude` and a
/// Python word per arm, both the façade crate's to write.
///
/// **The falsifier is a Python caller who must tell a curved edge face
/// (no way through yet) from a reading in band (move the parts)**
/// without reading the sentence. When the façade carries the reason,
/// delete this paragraph and the disposition row with it.
///
/// Each variant states its standing to a ladder over the faces or
/// sectors that read it ([`Self::refusal`]), with its reason.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(
    any(test, feature = "test-support"),
    derive(strum::EnumIter, strum::EnumDiscriminants),
    strum_discriminants(name(TouchUnreadKind), derive(strum::IntoStaticStr))
)]
pub enum TouchUnread {
    /// A sign the analysis needed is in band. In band.
    #[default]
    InBand,
    /// A face's piece at the touch did not build: a choice in building
    /// it was in band, or its readings contradicted each other within
    /// ε. The smallest piece of all, which refuses. In band: within ε,
    /// a tighter tolerance may build it.
    PieceInBand,
    /// A curved face or edge takes part: a face off a plane, or a planar
    /// face with an edge that is not a line where [`FaceSector::cleared`]
    /// does not read it — held at a corner, or bounded by a curve no
    /// clearance reads; and where the faces' tangent cones are read
    /// ([`FaceSector::tangent`]), a face with no tangent plane at the
    /// point (a cone's apex; [`CurvedUnread::NoTangentPlane`] where the census
    /// reads it at a corner), or a cusp corner or a bound or plane lying
    /// on another sheet's to first order only (a tangency) that the
    /// reading one order down does not part ([`second_order`]). (A tied
    /// edge whose key does not
    /// resolve reads the same; tier 1, which the census runs behind,
    /// admits none. A face whose surface or loops do not resolve reads
    /// [`Self::Corrupt`].)
    ///
    /// An abort: no later face rescues a germ one face makes unreadable,
    /// so it decides the outcome now. One control whatever the cause
    /// ([`CurvedUnread`]): each aborts the planar reading and is what its
    /// callers read the tangent cones past ([`TouchUnread::curved_unread`]).
    /// The causes are named apart so a refusal says which it was, not to
    /// stand apart.
    Curved(CurvedUnread),
    /// A face's piece at the touch point does not close on decided
    /// readings (a gap between neighbouring turns of half a turn or
    /// more, or no edge met across one, [`face_piece`]); or a link's
    /// sectors do not pair up at their bounds ([`Cone::closes`]). A
    /// limit: a fact about this piece on decided readings, which no
    /// tolerance moves.
    Unanalysed,
    /// Two faces of one solid lie on each other at the touch (a slit,
    /// or a face doubled). A limit.
    Degenerate,
    /// A link's extent is too long or too short to be a number. A limit.
    ChordScale,
    /// A curved edge's tangent at the touch point did not read, for the
    /// reason it carries. It is no tangency a reading of second order
    /// would part ([`Self::Curved`]). Its standing is the reason's
    /// ([`EdgeTangentUnread::refusal`]).
    EdgeTangent(EdgeTangentUnread),
    /// A curved edge's span does not certify the touch point on its
    /// interior, where the touch was held inside the edge: two readings
    /// of one fact disagree. An abort.
    OffInterior,
    /// A face's outward normal at the touch point refuses the whole
    /// reading, carrying the abort's row
    /// ([`crate::face_normal::NormalAtError::standing`]): the point read
    /// off the face's surface, or the kernel's fault. An abort.
    ///
    /// Not iterated (it carries no default row): the samples list its
    /// one row, `NormalAbort::KernelFault`.
    #[cfg_attr(any(test, feature = "test-support"), strum(disabled))]
    NormalFault(crate::face_normal::NormalAbort),
    /// The topology around the touch did not read. The census runs only
    /// on bodies tier 1 admits (loops closed, every key resolving), so
    /// this is a kernel defect. An abort.
    Corrupt,
    /// A face holds a lone-vertex loop where this reading takes none: at
    /// the touch point, or in a planar face read as the polygon its
    /// rings bound. Tier 1 admits the loop; tier 2 refuses it at rest
    /// ([`ScaffoldingEmptyLoop`](crate::ValidationError::ScaffoldingEmptyLoop)).
    /// Its standing is the crate's one lone-loop standing
    /// (`live::LONE_LOOP_REFUSAL`).
    LoneLoop,
    /// A face around the touch has no surface yet
    /// ([`SurfaceMiss::Pending`](crate::SurfaceMiss::Pending)): a body
    /// mid-construction, which tier 3 refuses at rest. An abort.
    PendingFace,
}

/// **Which cause left a curved face or edge unread**
/// ([`TouchUnread::Curved`]): one control, named apart so a refusal says
/// which it was.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "test-support"), derive(strum::EnumIter))]
pub enum CurvedUnread {
    /// A curved face or edge the planar reading does not reach, as
    /// [`TouchUnread::Curved`] lists it, where no cause below is named.
    #[default]
    Unreadable,
    /// A corner face has no tangent plane at the vertex: a cone's apex, or
    /// a vertex in the band of a carrier's axis
    /// ([`crate::sector_face::VertexFace`]).
    NoTangentPlane,
    /// A corner face's surface has no sector arm wired
    /// ([`crate::sector_face::SectorFaceError::Unsupported`]).
    NoSectorArm,
    /// A spline half-edge at a corner has no chart image to read the
    /// vertex off ([`crate::sector_face::SectorFaceError::Unplaced`]).
    Unplaced,
}

impl TouchUnread {
    /// **The touch refusal a kept standing reads as**, for a reading whose
    /// standing has its home elsewhere ([`Refusal::of_apex`]): a reading
    /// in band, by margin or not, or unsettled, is [`Self::InBand`]; a
    /// limit is [`Self::Unanalysed`]. **Lossy**, not an inverse of
    /// [`Self::refusal`]: a margin's diagnostics are dropped (no arm here
    /// carries one), and an unsettled reading reads
    /// back as in band, ranked ahead of where it stood.
    #[must_use]
    pub const fn kept(standing: Refusal) -> Self {
        match standing {
            Refusal::Margin(_) | Refusal::InBand | Refusal::Unsettled => Self::InBand,
            Refusal::Limit => Self::Unanalysed,
        }
    }

    /// What this refusal is to a ladder over the faces or sectors that
    /// read it, as each variant's docs state it.
    ///
    /// # Errors
    ///
    /// [`Aborts`], for an unreadable germ, a corrupt body, or a curved
    /// edge whose two readings of the touch disagree.
    pub const fn refusal(self) -> Result<Refusal, Aborts> {
        match self {
            Self::InBand | Self::PieceInBand => Ok(Refusal::InBand),
            Self::Unanalysed | Self::Degenerate | Self::ChordScale => Ok(Refusal::Limit),
            Self::LoneLoop => Ok(crate::live::LONE_LOOP_REFUSAL),
            Self::EdgeTangent(why) => Ok(why.refusal()),
            Self::Curved(_)
            | Self::OffInterior
            | Self::NormalFault(_)
            | Self::Corrupt
            | Self::PendingFace => Err(Aborts),
        }
    }

    /// **Whether this is the curved reading's abort**
    /// ([`Self::Curved`]), whichever cause: the one control a caller reads
    /// the tangent cones, or a chord, past.
    #[must_use]
    pub const fn curved_unread(self) -> bool {
        matches!(self, Self::Curved(_))
    }
}

impl From<TouchUnread> for TouchVerdict {
    fn from(why: TouchUnread) -> Self {
        Self::Unread(why)
    }
}

/// Where a face holds the touch point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Hold {
    /// At its corner, this vertex.
    Corner(VertexKey),
    /// Inside its edge, the edge between these two vertices.
    Edge(VertexKey, VertexKey),
    /// Inside the face.
    Inside,
}

/// **One sector of a cone at its point `p`**: a plane through `apex` of
/// outward unit normal `outward`, and a fan of wedges in it about the
/// apex, each a wedge `(a, b)` under half a turn, in turn
/// counterclockwise about the outward normal, consecutive wedges on one
/// ray. Each ray is of the cone's picture `R` ([`picture::Picture`]):
/// a point fixing it at its reach, or a direction at its extent.
#[derive(Clone)]
pub(crate) struct Sector<T: Real, R = Point3<T>> {
    /// The outward unit normal.
    pub(crate) outward: Vec3<T>,
    /// The point the fan is built about: the cone's point, or the
    /// corner of this face on one of its keys.
    pub(crate) apex: Point3<T>,
    /// The fan's wedges. Empty in a closed sector, which is then its
    /// whole plane ([`Sector::whole`]): a face the cone's point lies
    /// inside, gathered with no ray of its own ([`Cone::gathered`]),
    /// every point of the plane but the apex on it. The readers that
    /// place a point in the sector read it through [`Sector::whole`]
    /// ([`Sector::place`], [`Sector::misses`]); to every other reader of
    /// the wedges it gives nothing: no bound, no ray, no reference.
    pub(crate) wedges: Vec<(R, R)>,
    /// The fan closes all the way round: `p` is inside the face.
    /// Otherwise its first ray and its last are the sector's bounds.
    pub(crate) closed: bool,
}

/// **One face's sector at the touch point `p`**, spanning the face's
/// whole sector at `p`: the face's piece there ([`face_piece`]), whose
/// wedges are real points of the face; the disc its edges clear
/// ([`FaceSector::cleared`]), the face's own inside `clear` and carried
/// past the face beyond it; or the face's tangent cone there
/// ([`FaceSector::tangent`]), the face only to first order, which only
/// [`rest::one_material`] reads ([`Tangent`]).
///
/// Its fields are this module's: a face sector is built only by its
/// builders off a face ([`FaceSector::of_face`], [`FaceSector::cleared`],
/// [`FaceSector::tangent`]), so a cone that is no body's faces can be a
/// [`Cone`] and never a [`Link`].
pub(crate) struct FaceSector<T: Real, R = Point3<T>> {
    sector: Sector<T, R>,
    face: LinkFace<T>,
}

/// **What a link holds of a sector's face** beyond the cone: its surface
/// and sense, which a coplanar pair of faces is read by ([`pairing`]),
/// and how far its wedges are the face's own.
#[derive(Clone)]
pub(crate) struct LinkFace<T: Real> {
    surface: geom::Surface<T>,
    /// `Face::sense`.
    sense: bool,
    /// Where the wedges run past the face (a cleared disc): the radius
    /// about `p` inside which they are the face's own. For a ruled face's
    /// chord ([`FaceSector::chord`]), whose wedges are no points of the
    /// face but stand in for its material, the radius inside which they
    /// do. `None` where every wedge is real points of the face.
    clear: Option<T>,
    /// Where the sector is the face's tangent cone at `p` rather than
    /// real points of it ([`FaceSector::tangent`]): what
    /// [`rest::one_material`] holds such a link to before it reads it.
    /// A chord is `None`: it is a planar sector whose cone reads as the
    /// face's at every scale out to `clear`, so every planar reader may
    /// take it as one.
    tangent: Option<Tangent<T>>,
}

/// **What a tangent sector keeps of its face** ([`FaceSector::tangent`]):
/// whether its plane is the face's own, and the edges its bounds run
/// along at the point.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tangent<T: Real> {
    /// The face is planar: the sector's plane is the face's own.
    plane_exact: bool,
    /// The edges along the sector's first ray and its last; `None` for
    /// a closed sector, which has no bound.
    bounds: Option<[Bound<T>; 2]>,
}

/// **The edge a tangent sector's bound runs along at the point**: its
/// key, whether the ray is the edge's own (a line, not a curve's
/// tangent), and its curvature vector there, zero on a line — what the
/// reading one order down places the edge by ([`second_order`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bound<T: Real> {
    pub(crate) edge: EdgeKey,
    pub(crate) line: bool,
    /// The edge is a circle's arc, which its point, its tangent and its
    /// curvature vector fix (`rest::kept_bound`).
    pub(crate) circle: bool,
    pub(crate) bend: Vec3<T>,
}

/// **A direction of a cone of directions**: a direction out of the
/// cone's point and the extent it is read over, known from below and
/// from above. A bound's is its departure's (its edge's direction and
/// reach from the vertex, [`crate::star::Departure`]). A direction drawn
/// in a wedge (a cut, a probe, a reference, a nappe's axis among its
/// rulings) is a weighted sum of rays `v = Σ wᵢ·ûᵢ`, read over the wedge's
/// far side along it, `|v| / Σ(wᵢ / lᵢ)` ([`geom_brep::LeverBounds::far_side`]):
/// the base's point on the segment joining the rays' far points, as an
/// extent, so no reader chooses an arm. A half or whole tangent plane's
/// directions are read at the face's reach ([`Dir::on_face`]); a corner
/// past half a turn reads its turned rays at the lesser of its bounds
/// ([`Dir::lesser_of`], an open point on the unit's row). It holds no
/// point but a line edge's far vertex, which one reader takes
/// (`rest::on_carrier`); every reading of it is decided at both bounds of
/// its parts' reaches together ([`metric::settle_at_sides`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Dir<T: Real> {
    parts: [Option<Part<T>>; 8],
    /// A line edge's far vertex, where the direction is one.
    far: Option<Point3<T>>,
}

/// One ray a [`Dir`] is drawn from: its unit, its reach, its weight.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Part<T: Real> {
    u: UnitVec3<T>,
    reach: geom_brep::LeverBounds<T>,
    w: T,
}

impl<T: Real> Dir<T> {
    fn one(u: UnitVec3<T>, reach: geom_brep::LeverBounds<T>) -> Self {
        Self {
            parts: [
                Some(Part {
                    u,
                    reach,
                    w: T::one(),
                }),
                None,
                None,
                None,
                None,
                None,
                None,
                None,
            ],
            far: None,
        }
    }

    /// A bound's direction: its departure's unit direction at its edge's
    /// reach from the vertex.
    pub(crate) fn of_departure(d: &crate::star::Departure<T>) -> Self {
        Self {
            far: match d.behind() {
                crate::star::Behind::LineEdge { far, .. } => Some(far),
                crate::star::Behind::CurvedEdge { .. } => None,
            },
            ..Self::one(d.dir(), d.reach().outside_the_arm())
        }
    }

    /// **A direction of a face's half or whole tangent plane**, read at
    /// the face's reach from the point, its far side in every direction.
    pub(crate) fn on_face(u: UnitVec3<T>, face_reach: geom_brep::LeverBounds<T>) -> Self {
        Self::one(u, face_reach)
    }

    /// **A nappe's ruling at the lobes' least reach** (`rest::at_apex`):
    /// what its circle of rulings is drawn among.
    pub(crate) fn ruling(u: UnitVec3<T>, reach: geom_brep::LeverBounds<T>) -> Self {
        Self::one(u, reach)
    }

    /// **The unit `u` read at the least extent of `of`**: a corner's turned
    /// rays past half a turn (the lesser of its two bounds), a horn cycle's
    /// ray (the least of its horns'), an axis carried to the ray it is read
    /// against. Its open point is on the unit's row.
    pub(crate) fn lesser_of(
        u: UnitVec3<T>,
        of: Self,
        more: impl IntoIterator<Item = Self>,
    ) -> Self {
        let extent = more
            .into_iter()
            .map(Self::arm)
            .fold(of.arm(), geom_brep::LeverBounds::min);
        Self::one(u, extent)
    }

    /// **The weighted sum `a·wa + b·wb` of two directions' rays**, read
    /// over the far side of the wedge they span ([`Dir`]).
    pub(crate) fn drawn(a: Self, wa: T, b: Self, wb: T) -> Self {
        let mut parts: [Option<Part<T>>; 8] = [None; 8];
        let mut n = 0;
        for (d, k) in [(a, wa), (b, wb)] {
            for p in d.parts.into_iter().flatten() {
                let w = p.w * k;
                if let Some(q) = parts[..n].iter_mut().flatten().find(|q| {
                    let (a, b) = (q.u.get(), p.u.get());
                    a.x.told_reading() == b.x.told_reading()
                        && a.y.told_reading() == b.y.told_reading()
                        && a.z.told_reading() == b.z.told_reading()
                }) {
                    q.w = q.w + w;
                } else {
                    assert!(n < 8, "a direction drawn from more than eight rays");
                    parts[n] = Some(Part { w, ..p });
                    n += 1;
                }
            }
        }
        Self { parts, far: None }
    }

    /// The parts' weighted sum `v = Σ wᵢ·ûᵢ`.
    fn sum(self) -> Vec3<T> {
        self.parts
            .into_iter()
            .flatten()
            .fold(Vec3::zero(), |v, p| v + p.u.get() * p.w)
    }

    /// The parts with their weights, for the far-side extent.
    fn weighted(self) -> impl Iterator<Item = (T, geom_brep::LeverBounds<T>)> {
        self.parts.into_iter().flatten().map(|p| (p.w, p.reach))
    }

    /// **`Σ(wᵢ / lᵢ)` at one side**: the far side's denominator.
    fn spread(self, side: geom_brep::LeverSide) -> T {
        self.weighted()
            .fold(T::zero(), |s, (w, l)| s + w / l.at(side).length())
    }

    /// `Σ(wᵢ / lᵢ)` at one side.
    pub(crate) fn spread_at(self, side: geom_brep::LeverSide) -> T {
        self.spread(side)
    }

    /// The norm of the parts' weighted sum: a drawn direction's weights
    /// over its unit are its parts' over this.
    pub(crate) fn sum_norm(self) -> T {
        self.sum().norm()
    }

    /// Whether every reach it is drawn over is exact.
    fn exact(self) -> bool {
        self.weighted().all(|(_, l)| l.is_exact())
    }

    /// The unit direction.
    pub(crate) fn unit(self) -> UnitVec3<T> {
        UnitVec3::squared(self.sum())
    }

    /// **The extent it is read over**, from below and from above: a
    /// bound's reach, or a drawn direction's far side ([`Dir`]).
    pub(crate) fn arm(self) -> geom_brep::LeverBounds<T> {
        let parts: Vec<_> = self.weighted().collect();
        geom_brep::LeverBounds::far_side(self.sum().norm(), &parts)
    }

    /// A line edge's far vertex, where this is a line edge's departure.
    pub(crate) fn far(self) -> Option<Point3<T>> {
        self.far
    }

    /// A direction stated with its extent, for a row.
    #[cfg(test)]
    pub(crate) fn at(u: UnitVec3<T>, arm: geom_brep::LeverBounds<T>) -> Self {
        Self::one(u, arm)
    }

    /// **A row's direction stated at its length**: the unit along `v`
    /// at the extent `|v|`, exact, as a row hand-states a departure.
    #[cfg(test)]
    pub(crate) fn row(v: Vec3<T>) -> Self
    where
        T: Decide,
    {
        Self::one(
            UnitVec3::squared(v),
            geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(v.norm())),
        )
    }

    /// **A row's line edge** from `apex` along `v`: [`Dir::row`] with the
    /// edge's far vertex `apex + v`, which a reader that needs a real
    /// point takes.
    #[cfg(test)]
    pub(crate) fn row_line(apex: Point3<T>, v: Vec3<T>) -> Self
    where
        T: Decide,
    {
        Self {
            far: Some(apex + v),
            ..Self::row(v)
        }
    }
}

impl<T: Decide> Dir<T> {
    /// **This direction's side of the plane through the cone's point of
    /// unit normal `n`**, at its own extent: `Σ wᵢ(ûᵢ·n) / Σ(wᵢ / lᵢ)`,
    /// with no division by the sum's norm.
    pub(crate) fn side(
        self,
        names: (&'static str, &'static str),
        n: Vec3<T>,
        rd: Reading<T>,
    ) -> Result<Sign, metric::Refusal> {
        metric::settle_at_sides(names, self.exact(), |side| {
            (Distance::of_dir(self, n, side), rd)
        })
        .map(|d| d.sign)
    }

    /// **`x` against the line of `self`, in the direction of the unit
    /// `across`** (`m × û` for a turn, `û` for a lead): `x`'s offset along
    /// `across` at the lesser of the two extents, the stretch both run.
    fn against(
        self,
        names: (&'static str, &'static str),
        across: Vec3<T>,
        x: Self,
        rd: Reading<T>,
    ) -> Result<Sign, metric::Refusal> {
        metric::settle_at_sides(names, self.exact() && x.exact(), |side| {
            (Distance::of_dirs(self, across, x, side), rd)
        })
        .map(|d| d.sign)
    }

    /// **`x`'s side of the ray along `self`**, in the plane of unit
    /// normal `m`: Positive to its left about `m`, at the lesser of the
    /// two extents.
    pub(crate) fn turn(
        self,
        names: (&'static str, &'static str),
        m: Vec3<T>,
        x: Self,
        rd: Reading<T>,
    ) -> Result<Sign, metric::Refusal> {
        self.against(names, m.cross(self.unit().get()), x, rd)
    }

    /// **Whether `x` leads ahead along `self` or behind**, at the lesser of
    /// the two extents.
    pub(crate) fn ahead(
        self,
        names: (&'static str, &'static str),
        x: Self,
        rd: Reading<T>,
    ) -> Result<Sign, metric::Refusal> {
        self.against(names, self.unit().get(), x, rd)
    }
}

impl<T: Real> Bound<T> {
    /// Whether two bounds along one ray lie there as their faces keep
    /// them by structure: one edge, or two lines on one line. Two arcs of
    /// one circle are kept too, but only by a reading of their bends
    /// (`rest::kept_bound`, `second_order::one_circle`); a lens's pinch
    /// takes this alone.
    pub(crate) fn kept_with(self, other: Self) -> bool {
        self.edge == other.edge || (self.line && other.line)
    }
}

/// **Where a face meets the point, to first order** — the shape
/// [`FaceSector::tangent`] builds its sector in: directions from the
/// apex in the face's tangent plane, each with the arm it is read at
/// ([`Dir`]).
pub(crate) enum TangentFan<T: Real> {
    /// A corner: from the departure `d0` of the face's loop out of its
    /// vertex, counterclockwise about the outward normal, to the
    /// departure `d1` back along the loop's edge into it.
    Corner {
        d0: Dir<T>,
        d1: Dir<T>,
        /// The edges along `d0` and `d1`.
        bounds: [Bound<T>; 2],
        /// The loop leaves the vertex back along the half-edge it came in
        /// by, reversed: a spur's tip, its sector the whole turn.
        spur: bool,
    },
    /// Inside an edge: the half-plane left of the loop's unit direction
    /// `along` the edge, about the outward normal, read at the face's
    /// reach from the point, from below and from above.
    Edge {
        along: UnitVec3<T>,
        reach: geom_brep::LeverBounds<T>,
        edge: Bound<T>,
    },
    /// Inside the face: its whole tangent plane, read at the face's reach
    /// from the point, its fan turned from the part in the plane of one
    /// of the carrier's own orthonormal `frame` ([`in_plane`]).
    Inside {
        reach: geom_brep::LeverBounds<T>,
        frame: [Vec3<T>; 3],
    },
}

/// Where a point on a sector's plane lies against the sector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    /// Strictly inside a wedge, or on a ray two wedges share.
    Inside,
    Outside,
    /// On one of the sector's bounds.
    Bound,
}

/// **A cone of directions at a point `p`**: its sectors, each a plane
/// and a fan of rays. Its material near `p` is the set of directions an
/// odd number of its sectors separate from outside ([`Cone::reads_over`]),
/// where its sectors pair up at their bounds ([`Cone::closes`]). Its one
/// claim of scale is each ray's: a ray of points is fixed by its point,
/// and a point read against it is drawn in no further out than that point
/// ([`wedge_side`]); a ray of directions is read over its extent, and two
/// read against each other at the lesser of theirs ([`Dir`]); planes are
/// read at any distance. It makes no claim
/// about how far its sectors are a body's faces — the ball they fill, a
/// point's offset, a coplanar pair of faces: those are a [`Link`]'s.
pub(crate) struct Cone<T: Real, R = Point3<T>> {
    pub(crate) p: Point3<T>,
    pub(crate) sectors: Vec<Sector<T, R>>,
    /// The farthest a sector's apex stands from `p`: zero but where a
    /// corner on another key of the point was decided one point with it.
    pub(crate) tie: T,
    /// The index of the first whole plane [`Cone::gathered`] took
    /// (`inside`); the cone's length where it took none.
    inside: usize,
}

/// **One face's corner at a point of a cone, as a fan of rays**: rays
/// from `apex` in the plane through it of outward unit normal `outward`,
/// in turn counterclockwise about the normal, each two consecutive under
/// half a turn apart, each fixed by a point at its reach — what a
/// [`Sector`] is built from by [`Cone::gathered`].
pub(crate) struct Fan<T: Real> {
    pub(crate) outward: Vec3<T>,
    pub(crate) apex: Point3<T>,
    pub(crate) rays: Vec<Point3<T>>,
}

/// **One solid's link at a touch point `p`**: every face of the solid
/// through `p`, as its sector there — a [`Cone`] whose wedges are the
/// faces' real points, or a cleared disc's ([`FaceSector::cleared`]),
/// read at their scale: the ball they fill, a point's offset from the
/// cone, and the touch analysis ([`rest`]).
///
/// Its fields are this module's, set once by [`Link::of`]: the cone's
/// sectors and their faces stay index-aligned, and `reach` and `ball`
/// stay the cone's.
pub struct Link<T: Decide, R: picture::Pictured<T> = Point3<T>> {
    cone: Cone<T, R>,
    /// Each sector's face, by the sector's index in the cone.
    faces: Vec<LinkFace<T>>,
    /// The tangent cones' horns, which no sector of the cone stands for
    /// ([`Horn`], [`Link::of_tangent`]).
    horns: Vec<Horn<T>>,
    /// The cone faces' corners at their apex, which no sector stands for
    /// either ([`ApexLobe`], [`Link::of_tangent`]).
    lobes: Vec<ApexLobe<T>>,
    /// The ball the link's wedges fill, where its picture has one
    /// ([`picture::Pictured::Ball`]).
    ball: R::Ball,
}

/// Where a direction from `p` lies against a link's material.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    /// Inside the material.
    In,
    /// Outside it.
    Out,
    /// On the link's sector with this index: on its plane, strictly
    /// inside it, and on no other sector.
    On(usize),
    /// On the material's boundary where no one sector holds the
    /// direction: along a bound of a sector (an edge the sectors meet
    /// at), or inside two sectors at once (a slit or a doubled face).
    Boundary,
}

/// **Why one reading of a cone read nothing.**
#[derive(Clone, Copy, Debug)]
pub(crate) enum Unsettled<T> {
    /// Its distance lies in band: the gate's escalation, on the log.
    /// Kept by its margin (`[failure.taxonomy]` row 1(b)).
    InBand(Indeterminate),
    /// The band decides its distance zero where only a side would do (a
    /// point drawn in onto a ray's line at the apex): the K row and the
    /// distance, its rejection minted only where it refuses the whole
    /// reading ([`Unread::escalation_as`]). In band (row 1(b)): a tighter
    /// band may part the distance from zero.
    Zero(&'static str, Distance<T>),
    /// The band decides it, and the tie's slack reads it another way
    /// ([`metric::settle_as`]): no escalation. In band (row 1(b)): a tighter
    /// band shrinks the slack.
    Slack,
    /// Decided readings that leave a parity arc's crossing of a sector
    /// unplaced: the arc runs along its plane, meets it on one of its
    /// bounds, or meets its plane, in band, on a stretch that does not
    /// miss the sector ([`Cone::crossing`]). In band (row 1(b)): each
    /// arm is a band decision ([`Unsettled::refusal`]).
    Unplaced,
    /// `q`'s side of the sector's plane was given, and the cone's own
    /// reading decided another ([`Cone::reads_given`]). An abort: two
    /// readings of one fact disagree (row 4).
    Contradicted,
}

impl<T> Unsettled<T> {
    /// What this refusal is to a ladder over the cone's readings
    /// ([`Sector::place`]'s wedges, [`Cone::reads_given`]'s references),
    /// as each variant's docs state it. Every reading a band decided
    /// nothing of, or decided zero where only a side would do, is in band:
    /// a tighter band may part it (`[failure.taxonomy]` row 1(b)). That
    /// holds for [`Unsettled::Unplaced`] too: each of its arms
    /// ([`Cone::crossing`]) is the band reading an end on the sector's
    /// plane or the crossing on its bound, and an arc running exactly
    /// along the plane is read the same way, not split out. Exhaustive
    /// with no catch-all arm, so an added variant states its standing
    /// here before it compiles.
    ///
    /// # Errors
    ///
    /// [`Aborts`] for [`Unsettled::Contradicted`]: two readings of `q`'s
    /// side disagree, which no later reading answers past.
    pub(crate) const fn refusal(&self) -> Result<Refusal, Aborts> {
        match self {
            Self::InBand(diag) => Ok(Refusal::Margin(*diag)),
            Self::Zero(..) | Self::Slack | Self::Unplaced => Ok(Refusal::InBand),
            Self::Contradicted => Err(Aborts),
        }
    }
}

/// **Why a cone read nothing of a direction to `q`**
/// ([`Cone::reads_given`]): which reading refused it.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Unread<T> {
    /// `q`'s side of this sector's plane.
    Side { sector: usize, why: Unsettled<T> },
    /// `q` on this sector's plane: where in the sector it lies.
    Place { sector: usize, why: Unsettled<T> },
    /// The parity arc from `q` to a reference: its clearance of the apex
    /// (`sector` `None`), or its crossing of this sector: a reference's
    /// at `q`'s distance, ranked among them ([`Unread::refusal`],
    /// `Evidence`), where no reference reads.
    Arc {
        sector: Option<usize>,
        why: Unsettled<T>,
    },
    /// No reference to read by, and no tighter band gives one: the cone
    /// has no wedge (a whole-plane sector). An arc does not reach this
    /// variant by meeting the apex: its clearance is a distance, never
    /// decided negative, and one the band reads zero is a refusal of its
    /// own ([`ArcReach::clears_as`]). A limit (`[failure.taxonomy]` row 2).
    NoReference,
    /// No reference read, where a tighter band may give one: a plane `q`
    /// reads in band of outside its sector (`Against::Off`), a side given
    /// where the cone's own reading did not decide it, or a reference
    /// refused out at its reach. In band (row 1(b)), carrying no margin.
    ReferenceInBand,
}

impl<T: Decide> Unread<T> {
    /// What this refusal is to a ladder: its reading's
    /// ([`Unsettled::refusal`]); where no reference read, a limit
    /// ([`Unread::NoReference`]) or in band ([`Unread::ReferenceInBand`]),
    /// as each variant's doc says.
    ///
    /// # Errors
    ///
    /// [`Aborts`], where its reading's standing does.
    pub(crate) fn refusal(&self) -> Result<Refusal, Aborts> {
        match self {
            Self::NoReference => Ok(Refusal::Limit),
            Self::ReferenceInBand => Ok(Refusal::InBand),
            Self::Side { why, .. } | Self::Place { why, .. } | Self::Arc { why, .. } => {
                why.refusal()
            }
        }
    }

    /// Whether the refusal is a given side the cone's own reading
    /// decided against ([`Unsettled::Contradicted`]).
    pub(crate) fn contradicted(&self) -> bool {
        matches!(self.why(), Some(Unsettled::Contradicted))
    }

    /// The sector the refusing reading was of, where it was one's.
    pub(crate) fn sector(&self) -> Option<usize> {
        match *self {
            Self::Side { sector, .. } | Self::Place { sector, .. } => Some(sector),
            Self::Arc { sector, .. } => sector,
            Self::NoReference | Self::ReferenceInBand => None,
        }
    }

    /// Why the refusing reading read nothing, where it was one reading.
    fn why(&self) -> Option<&Unsettled<T>> {
        match self {
            Self::Side { why, .. } | Self::Place { why, .. } | Self::Arc { why, .. } => Some(why),
            Self::NoReference | Self::ReferenceInBand => None,
        }
    }

    /// The K row of the reading that refused, where it was one gate's:
    /// in band, or a decided zero.
    pub(crate) fn predicate(&self) -> Option<&'static str> {
        match self.why()? {
            Unsettled::InBand(why) => why.predicate,
            Unsettled::Zero(name, _) => Some(name),
            Unsettled::Slack | Unsettled::Unplaced | Unsettled::Contradicted => None,
        }
    }

    /// **The escalation the refusal carries**: the in-band reading's, or
    /// the nonzero gate's rejection of a decided zero, minted here (and
    /// so logged only for a reading that refuses as a whole). `None` for
    /// a slack, an unplaced crossing, or no reference: no gate's margin
    /// refused those.
    pub(crate) fn escalation_as(&self, band: Band) -> Option<Indeterminate> {
        match *self.why()? {
            Unsettled::InBand(why) => Some(why),
            Unsettled::Zero(name, d) => metric::zero_refused(name, d, band),
            Unsettled::Slack | Unsettled::Unplaced | Unsettled::Contradicted => None,
        }
    }
}

/// **`q` against one sector, for an arc from `q`** ([`Cone::against`]).
#[derive(Clone, Copy)]
enum Against<T> {
    /// Decidedly on this side of the sector's plane.
    Side(Sign),
    /// On the plane, or in band of it, decidedly outside the sector: no
    /// arc from `q` crosses the plane inside the sector within `reach` of
    /// `q`'s own distance from the plane (`None` where it is on it, within
    /// the band's zero).
    Off(Option<T>),
    /// On the plane, strictly inside the sector.
    Inside,
    /// On the plane, on one of the sector's bounds.
    Bound,
}

/// **Which way two coplanar sectors face each other**: sector `s`'s
/// outward normal carried `reach` off the point, read against sector
/// `t`'s plane ([`metric::Distance::facing`]) through the link's door
/// under the K row [`LINK_NORMAL`],
/// on the reading `rd` that charges both links' ties. Aligned where it
/// lands on `t`'s outward side, opposed behind it. It is asked only where
/// a piece of `s` lies on `t`'s plane end to end and a point of it reads
/// on that face alone ([`rest::judge`]), so the two sectors lie on one
/// plane there and the reading is `±reach`: the sectors' own normals,
/// the objects that coplanarity was read of, and no carrier re-read at
/// the point.
/// `None` is every refusal — in band, decided zero, or poisoned — and
/// each reads as in band, ending as the touch's one in-band refusal
/// (`TouchInBand`), which carries no margin.
fn pairing<T: Decide>(
    s: &Sector<T>,
    t: &Sector<T>,
    reach: geom_core::Lever<T>,
    rd: Reading<T>,
) -> Option<geom_brep::MaterialPairing> {
    match metric::settle_as(
        LINK_NORMAL,
        Distance::facing(s.outward, t.outward, reach),
        rd,
    ) {
        Ok(Sign::Positive) => Some(geom_brep::MaterialPairing::Aligned),
        Ok(Sign::Negative) => Some(geom_brep::MaterialPairing::Opposed),
        Ok(Sign::Zero) | Err(_) => None,
    }
}

/// A chord from the touch point to `q`, as its length: a number, or a
/// [`TouchUnread::ChordScale`] refusal for an edge too long or too
/// short to measure. The analysis's other `ChordScale` refusals are of
/// scalar lengths (a clearance, a face's reach, a lever), not of a
/// chord.
fn chord<T: Real>(p: Point3<T>, q: Point3<T>) -> Result<T, TouchUnread> {
    (q - p)
        .checked_length()
        .map_err(|_| TouchUnread::ChordScale)
}

/// A boundary edge of a face, as its two end points.
type Segment<T> = (Point3<T>, Point3<T>);

/// Where `p` sits on the face whose piece is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PieceAt {
    /// At the face's corner: loop positions `(ring, k)` of `p`.
    Corner(usize, usize),
    /// Inside the face's edge from `ring[k]` to `ring[k + 1]`.
    Edge(usize, usize),
    /// Inside the face.
    Inside,
}

/// Where a direction from `p` lies, turning counterclockwise about the
/// face's outward normal from a reference ray: on it, strictly left of
/// it, straight back, or strictly right.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Turn {
    Ahead,
    Left,
    Back,
    Right,
}

/// **A face's piece at `p`: the part of the face visible from `p`**
/// (the design's S2′), as its vertices — face vertices and points where
/// a ray from `p` through a face vertex meets the face's boundary
/// beyond it, all real points of the face.
///
/// `rings` are the face's loops as the snapshot walks them: each with
/// the face's interior on its LEFT about the outward normal `m` (the
/// outer loop counterclockwise, each hole clockwise). The sector the
/// piece spans at a corner or an edge is read off that orientation.
///
/// `also` names the face's other passes through `p`, where the face
/// meets `p` again — corners, and edges with `p` inside them: their
/// edges bound other sectors of the face and are not read as blocking
/// here, and the sector ends at the first incoming ray, of any pass, it
/// reaches.
///
/// Holes' edges block and holes' vertices cast windows. At a corner the
/// piece is bounded by `p`'s two edges and holds the corner's whole
/// sector; inside an edge it is bounded by that edge; inside the face
/// it holds a disc about `p`. It is built as a fan about `p`:
/// 1. the face's vertices are sorted by their turn about `p`;
/// 2. each gap between two neighbouring turns is checked EMPTY — no
///    vertex strictly inside it, on decided readings — so no edge ends
///    inside a gap. That is what the sort's comparisons cannot promise
///    alone: two readings within ε are not transitive, and a sort over
///    them can misplace a vertex; the check refuses where it did;
/// 3. in each gap, the edge a ray from `p` meets first is read on the
///    bisecting ray — no edge ends inside the gap, so the order of the
///    edges along every ray through it is the same — and cut where the
///    rays through the gap's two bounds meet it, each meeting checked
///    to lie on that edge.
///
/// Every choice is decided in metres, through [`metric`]. A choice in
/// band, or readings that contradict each other within ε, build no
/// piece ([`TouchUnread::PieceInBand`]): the smallest piece of all,
/// which costs a refusal and never a rest. A turn read Zero is a
/// direction shared within ε, and an edge read as blocking within ε
/// blocks: both only make the piece smaller. An edge whose both ends lie
/// decidedly behind `p` along a probe ray never meets it, whatever else
/// is undecided about it.
pub(crate) fn face_piece<T: Decide>(
    p: Point3<T>,
    m: Vec3<T>,
    rings: &[Vec<Point3<T>>],
    at: PieceAt,
    also: &[PieceAt],
    band: Band,
) -> Result<Vec<Point3<T>>, TouchUnread> {
    use core::cmp::Ordering::{Equal, Greater, Less};
    use metric::sign_as;
    // The fan is built about its own apex: no slack.
    let rd = Reading {
        band,
        slack: None,
        own: false,
    };
    // Which side of the ray from `p` through the point `r` a point is
    // on ([`wedge_side`], read no further out than `r`).
    let side = |r: Point3<T>, q: Point3<T>| wedge_side(p, m, r, q, rd);
    let unit = |q: Point3<T>| (q - p).normalize();
    // Every face vertex but `p`, and every boundary edge that does not
    // hold `p`.
    let mut points = Vec::new();
    let mut edges: Vec<Segment<T>> = Vec::new();
    for (r, ring) in rings.iter().enumerate() {
        let n = ring.len();
        for k in 0..n {
            let holds = |pass: PieceAt| match pass {
                PieceAt::Corner(rr, kk) => rr == r && (k == kk || (k + 1) % n == kk),
                PieceAt::Edge(rr, kk) => rr == r && k == kk,
                PieceAt::Inside => false,
            };
            if !(holds(at) || also.iter().any(|&pass| holds(pass))) {
                edges.push((ring[k], ring[(k + 1) % n]));
            }
            let corner =
                |pass: PieceAt| matches!(pass, PieceAt::Corner(rr, kk) if rr == r && kk == k);
            let at_p = corner(at) || also.iter().any(|&pass| corner(pass));
            if !at_p {
                points.push(ring[k]);
            }
        }
    }
    // The reference ray the turns count from: the outgoing edge, or a
    // vertex of the face inside it.
    let start = match at {
        PieceAt::Corner(r, k) | PieceAt::Edge(r, k) => rings[r][(k + 1) % rings[r].len()],
        PieceAt::Inside => *points.first().ok_or(TouchUnread::Corrupt)?,
    };
    let turn = |q: Point3<T>| -> Result<Turn, TouchUnread> {
        Ok(match side(start, q) {
            Some(Sign::Positive) => Turn::Left,
            Some(Sign::Negative) => Turn::Right,
            Some(Sign::Zero) => match ahead(p, start, q, rd) {
                Some(Sign::Positive) => Turn::Ahead,
                Some(Sign::Negative) => Turn::Back,
                _ => return Err(TouchUnread::PieceInBand),
            },
            None => return Err(TouchUnread::PieceInBand),
        })
    };
    // The order of two points' turns about `p`, keeping why a turn's
    // side read nothing ([`turn_order`]).
    let order_kept = |a: (Turn, Point3<T>), b: (Turn, Point3<T>)| turn_order(p, m, rd, a, b);
    // The same order, as the sort and the sector's ends read it.
    let order = |a: (Turn, Point3<T>), b: (Turn, Point3<T>)| {
        order_kept(a, b).map_err(|why| match why {
            Undecided::InBand(why) | Undecided::Aborts(why) => why,
        })
    };
    let mut sorted: Vec<(Turn, Point3<T>)> = Vec::with_capacity(points.len());
    for &q in &points {
        let item = (turn(q)?, q);
        let mut slot = sorted.len();
        while slot > 0 && order(sorted[slot - 1], item)? == Greater {
            slot -= 1;
        }
        sorted.insert(slot, item);
    }
    // A pass's sector runs from its outgoing ray to the first incoming
    // ray of ANY pass counterclockwise from it, its own included: the
    // face's interior lies left of the outgoing edge until the loop next
    // reaches `p`. (A loop through two vertices on one point, a pinch,
    // returns to `p` on another lobe's edge, so its own pass's incoming
    // edge is not where it ends.) A corner's incoming ray runs to its
    // loop's previous vertex; an edge through `p` comes in from its
    // start. An incoming ray along the outgoing one (a slit's two edges,
    // a crack's tip) closes the turn: the interior lies left of the
    // outgoing edge just off it, so the sector ends there a full turn
    // round, never at its start; where every incoming ray does, the
    // sector is that full turn.
    let end = match at {
        PieceAt::Corner(..) | PieceAt::Edge(..) => {
            let mut passes: Vec<(Turn, Point3<T>)> = Vec::new();
            for &pass in core::iter::once(&at).chain(also) {
                let q = match pass {
                    PieceAt::Corner(rr, kk) => {
                        let n = rings[rr].len();
                        rings[rr][(kk + n - 1) % n]
                    }
                    PieceAt::Edge(rr, kk) => rings[rr][kk],
                    PieceAt::Inside => continue,
                };
                let item = (turn(q)?, q);
                if item.0 == Turn::Ahead {
                    continue;
                }
                passes.push(item);
            }
            // The nearest incoming ray by turn. Free of ties: two rays at
            // one turn end the sector at one place, so either stands for
            // the other.
            let cmp = |a: &(Turn, Point3<T>), b: &(Turn, Point3<T>)| {
                order_kept(*a, *b).map(|o| match o {
                    Less => Sign::Negative,
                    Equal => Sign::Zero,
                    Greater => Sign::Positive,
                })
            };
            argmin_decided(passes, cmp, FreeOf::Ties)
                .map_err(|unpicked| {
                    unpicked.refusal(
                        || unreachable!("free of ties, an argmin with no in-band pair picks"),
                        // The turn, then the side within one turn's
                        // half-plane: a total order, which ranks in no cycle.
                        || unreachable!("the turn order ranks in no cycle"),
                    )
                })?
                .map(|b| b.1)
        }
        PieceAt::Inside => None,
    };
    // Only the turns inside the piece's sector.
    if let Some(end) = end {
        let last = (turn(end)?, end);
        let mut kept = Vec::with_capacity(sorted.len());
        for item in sorted {
            if order(item, last)? != Greater {
                kept.push(item);
            }
        }
        sorted = kept;
    }
    // One direction per distinct turn.
    let mut rays: Vec<(Turn, Point3<T>)> = Vec::new();
    for item in sorted {
        match rays.last() {
            Some(&last) if order(last, item)? == Equal => {}
            _ => rays.push(item),
        }
    }
    let mut gaps: Vec<(Point3<T>, Point3<T>)> = rays.windows(2).map(|w| (w[0].1, w[1].1)).collect();
    if end.is_none() {
        match (rays.first(), rays.last()) {
            (Some(&first), Some(&last)) if rays.len() > 1 => gaps.push((last.1, first.1)),
            _ => return Err(TouchUnread::Unanalysed),
        }
    }
    if gaps.is_empty() {
        return Err(TouchUnread::Unanalysed);
    }
    let mut piece = Vec::with_capacity(2 * gaps.len());
    for (qa, qb) in gaps {
        // Under half a turn apart, so the bisector lies between them.
        match side(qa, qb) {
            Some(Sign::Positive) => {}
            Some(_) => return Err(TouchUnread::Unanalysed),
            None => return Err(TouchUnread::PieceInBand),
        }
        // Empty: no vertex strictly left of `ua` and right of `ub`.
        for &q in &points {
            match (side(qa, q), side(qb, q)) {
                (Some(Sign::Negative | Sign::Zero), _) | (_, Some(Sign::Positive | Sign::Zero)) => {
                }
                _ => return Err(TouchUnread::PieceInBand),
            }
        }
        // The bisecting ray, as a point at the nearer bound's reach along
        // it: the scale its two bounds fix it at. Premise, not asserted:
        // the sum does not vanish, since `side` decided the pair under half
        // a turn apart past the band, and two unit directions `θ < π` apart
        // sum to `2·cos(θ/2) ≥ sin θ`. Were it to fail, the probe would be
        // NaN, and its readings below refuse in band (`PieceInBand`), not
        // answer.
        let probe = (unit(qa) + unit(qb)).normalize();
        let pr = p + probe * ((qa - p).norm().min((qb - p).norm()) * unit(qa).dot(probe));
        let front = |q: Point3<T>| ahead(p, pr, q, rd);
        // The edge the probe meets first, with the point it meets it at.
        let mut first: Option<(Segment<T>, Point3<T>)> = None;
        for &(x, y) in &edges {
            let (sx, sy) = (side(pr, x), side(pr, y));
            if matches!(
                (sx, sy),
                (Some(Sign::Positive), Some(Sign::Positive))
                    | (Some(Sign::Negative), Some(Sign::Negative))
            ) {
                continue;
            }
            // Wholly behind `p` along the probe: it never meets the ray.
            if front(x) == Some(Sign::Negative) && front(y) == Some(Sign::Negative) {
                continue;
            }
            let cross = match (sx, sy) {
                (None, _) | (_, None) | (Some(Sign::Zero), Some(Sign::Zero)) => {
                    return Err(TouchUnread::PieceInBand);
                }
                (Some(Sign::Zero), _) => x,
                (_, Some(Sign::Zero)) => y,
                _ => ray_meets(p, m, pr, (x, y)),
            };
            match front(cross) {
                Some(Sign::Positive) => {}
                Some(Sign::Negative) => continue,
                _ => return Err(TouchUnread::PieceInBand),
            }
            first = match first {
                None => Some(((x, y), cross)),
                Some((e, c)) => {
                    match sign_as(LINK_PIECE_REACH, Distance::of(cross, c, probe), band) {
                        Some(Sign::Negative) => Some(((x, y), cross)),
                        Some(_) => Some((e, c)),
                        None => return Err(TouchUnread::PieceInBand),
                    }
                }
            };
        }
        let ((x, y), _) = first.ok_or(TouchUnread::Unanalysed)?;
        // Where the ray through `u` meets that edge: on it, each end
        // read along the edge, or the piece does not build.
        let along = (y - x).normalize();
        let meet = |r: Point3<T>| -> Result<Point3<T>, TouchUnread> {
            let q = ray_meets(p, m, r, (x, y));
            let past_x = sign_as(LINK_PIECE_MEET, Distance::of(q, x, along), band);
            let past_y = sign_as(LINK_PIECE_MEET, Distance::of(q, y, -along), band);
            match (past_x, past_y) {
                (Some(Sign::Positive | Sign::Zero), Some(Sign::Positive | Sign::Zero)) => Ok(q),
                _ => Err(TouchUnread::PieceInBand),
            }
        };
        piece.push(meet(qa)?);
        piece.push(meet(qb)?);
    }
    Ok(piece)
}

/// Which side of the ray from `p` through `r` the point `x` lies on, in
/// the plane of the face whose outward normal is `m`: Positive to the
/// ray's left about `m`. A ray is known by its real point `r`, so `x` is
/// read no further out than `r` ([`within`]): past it the ray would be
/// carried beyond what fixes it. An `own` reading reads `x` where it is:
/// the cone carried out ([`Link::offset`]).
fn wedge_side<T: Decide>(
    p: Point3<T>,
    m: Vec3<T>,
    r: Point3<T>,
    x: Point3<T>,
    rd: Reading<T>,
) -> Option<Sign> {
    wedge_settle(p, m, r, x, rd).ok()
}

/// **The order of two points' turns about `p`** in [`face_piece`] (the
/// turn first, then the side within one turn's half-plane), keeping why a
/// side read nothing: the piece-end fold's decided argmin classifies it
/// ([`turn_unread`]), so a poisoned reading stops it rather than being
/// superseded by a candidate that closes the question.
fn turn_order<T: Decide>(
    p: Point3<T>,
    m: Vec3<T>,
    rd: Reading<T>,
    a: (Turn, Point3<T>),
    b: (Turn, Point3<T>),
) -> Result<core::cmp::Ordering, Undecided<TouchUnread>> {
    use core::cmp::Ordering::{Equal, Greater, Less};
    if a.0 != b.0 {
        return Ok(a.0.cmp(&b.0));
    }
    if matches!(a.0, Turn::Ahead | Turn::Back) {
        return Ok(Equal);
    }
    Ok(match wedge_settle(p, m, a.1, b.1, rd) {
        Ok(Sign::Positive) => Less,
        Ok(Sign::Negative) => Greater,
        Ok(Sign::Zero) => Equal,
        Err(why) => return Err(turn_unread(why)),
    })
}

/// **A turn's side that read nothing, as the decided argmin keeps it**
/// ([`face_piece`]'s piece-end fold): a distance in band is classified
/// by its escalation ([`Undecided::of`]), so a poisoned margin or an
/// enclosure straddling the band's edge stops the argmin rather than
/// being superseded. Every other standing is the one
/// [`Unsettled::refusal`] states, read there rather than restated: kept
/// where it is a refusal, stopping where it aborts. Each refuses as the
/// piece's in-band refusal.
fn turn_unread<T>(why: Unsettled<T>) -> Undecided<TouchUnread> {
    let kept = match why.refusal() {
        Ok(Refusal::Margin(diag)) => Undecided::of(diag).map(|_| ()),
        // Band-dependent: a tighter band may part it.
        Ok(Refusal::InBand | Refusal::Unsettled) => Undecided::InBand(()),
        // A limit no tolerance moves, or an abort, stops the argmin.
        Ok(Refusal::Limit) | Err(Aborts) => Undecided::Aborts(()),
    };
    kept.map(|()| TouchUnread::PieceInBand)
}

/// [`wedge_side`], keeping why it read nothing ([`metric::settle_as`]).
fn wedge_settle<T: Decide>(
    p: Point3<T>,
    m: Vec3<T>,
    r: Point3<T>,
    x: Point3<T>,
    rd: Reading<T>,
) -> Result<Sign, Unsettled<T>> {
    metric::settle_as(LINK_WEDGE, wedge_distance(p, m, r, x, rd), rd).map_err(Into::into)
}

/// The distance [`wedge_side`] reads.
fn wedge_distance<T: Decide>(
    p: Point3<T>,
    m: Vec3<T>,
    r: Point3<T>,
    x: Point3<T>,
    rd: Reading<T>,
) -> Distance<T> {
    let x = if rd.own {
        x
    } else {
        within(p, x, (r - p).norm())
    };
    Distance::of(x, p, m.cross((r - p).normalize()))
}

/// Whether `x` lies ahead of `p` along the ray through `r` or behind it,
/// read no further out than `r` (as [`wedge_side`]).
///
/// **The touch analysis's ahead readings against [`geom::Ray::ahead`]**
/// (the one statement of how they differ; `Ray`'s docs point here).
/// `Ray::ahead` decides a parameter a reader computed on its own ray, in
/// units of `|dir|`, against the run band alone. This reading decides a
/// *point's* offset across the plane through `p` square to the direction
/// to `r`, in metres (the direction is normalized here), and it is a
/// different decision in two ways:
/// - it is decided through [`metric::settle_as`]'s [`Reading`], whose slack
///   must hold the sign over every sector within the tie. The ahead line
///   turns with the ray through the tie ([`Reading::tied`]), and a metre
///   slack moves only a margin in metres;
/// - the point is drawn in first to the ray's reach ([`within`]), unless
///   the reading is the cone's own.
///
/// [`FaceSector::chord`]'s `past` closure has neither: on the plain band,
/// over a unit direction, it is `Ray::ahead`'s decision, and it calls
/// it, through [`metric::ray_ahead`], so that every verdict sign of the
/// touch analysis still comes through the module's one door
/// ([`metric`], whose single `Margin::of` a row pins).
fn ahead<T: Decide>(p: Point3<T>, r: Point3<T>, x: Point3<T>, rd: Reading<T>) -> Option<Sign> {
    ahead_settle(p, r, x, rd).ok()
}

/// [`ahead`], keeping why it read nothing ([`metric::settle_as`]).
fn ahead_settle<T: Decide>(
    p: Point3<T>,
    r: Point3<T>,
    x: Point3<T>,
    rd: Reading<T>,
) -> Result<Sign, Unsettled<T>> {
    metric::settle_as(LINK_AHEAD, ahead_distance(p, r, x, rd), rd).map_err(Into::into)
}

/// The distance [`ahead`] reads.
fn ahead_distance<T: Decide>(
    p: Point3<T>,
    r: Point3<T>,
    x: Point3<T>,
    rd: Reading<T>,
) -> Distance<T> {
    let x = if rd.own {
        x
    } else {
        within(p, x, (r - p).norm())
    };
    Distance::of(x, p, (r - p).normalize())
}

/// `q` drawn in toward `p` along its ray to lie within `r` of it — on a
/// wedge's ray or inside it, a point of the same face.
fn within<T: Real>(p: Point3<T>, q: Point3<T>, r: T) -> Point3<T> {
    p + (q - p) * (r / (q - p).norm()).min(T::from_f64(1.0))
}

/// `p`'s distance from the segment `a`–`b` ([`geom::Line::distance_within`]).
pub(crate) fn to_segment<T: Real>(p: Point3<T>, seg: Segment<T>) -> T {
    let (line, length) = geom::Line::chord(seg.0, seg.1);
    line.distance_within(p, (T::zero(), length))
}

/// **Where a parity arc's reference is read** ([`Cone::reads_given`],
/// [`Cone::winds`]): carried along its ray to `q`'s distance, or out to
/// its own reach where that is farther. Each reading is sound alone; the
/// far one is taken only where the near one reads nothing, so it adds
/// readings and takes none away.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArcReach {
    /// At `q`'s distance, the segment's clearance of `p` read
    /// (`LINK_ARC`).
    Near,
    /// At the reference's own reach where it stands farther than `q`,
    /// the segment's clearance of `p` read (`LINK_ARC_REACH`).
    Out,
}

impl ArcReach {
    /// The K row the arc's clearance is read under.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Near => LINK_ARC,
            Self::Out => LINK_ARC_REACH,
        }
    }

    /// The reference along `c` from `p`, its own reach `ray`.
    fn reference<T: Real>(self, p: Point3<T>, q: Point3<T>, c: Vec3<T>, ray: T) -> Point3<T> {
        let at = match self {
            Self::Near => (q - p).norm(),
            Self::Out => (q - p).norm().max(ray),
        };
        p + c * (at / c.norm())
    }

    /// **That the arc from `q` to `w` reads**: the segment `q`–`w`
    /// clear of `p`, so seen from `p` it is the minor arc between its
    /// ends' directions, and parity along it is the arc's. Any segment
    /// not through `p` is; what the reading guards is a move of `p` by
    /// the band or the slack (a corner off the point by its tie), which
    /// a segment passing nearer `p` than that could cross, turning the
    /// arc the other way round. Both reaches read that clearance, the
    /// distance from `p` to the segment's nearest point
    /// ([`metric::Distance::clearance`]), under their own rows. A
    /// clearance is a distance, so the arc either reads (`Ok`) or does
    /// not decide: there is no decided "does not clear" to return.
    ///
    /// # Errors
    ///
    /// The escalation where the clearance is in band, and
    /// [`Unsettled::Zero`] where the band reads it zero (in band: a tighter
    /// band may part it from the apex). A clearance decided negative
    /// cannot be: a `debug_assert` pins it, and in release it refuses as a
    /// zero does rather than reading the arc.
    ///
    /// Re-posed from a bisector reading that vanished for nearly opposite
    /// ends (`[simple.conditioned]`;
    /// `work/onecopy/link-near-clearance-divides-by-a-vanishing-bisector.md`
    /// holds the measurement; `clearance_rows` pins it).
    fn clears_as<T: Decide>(
        self,
        p: Point3<T>,
        q: Point3<T>,
        w: Point3<T>,
        rd: Reading<T>,
    ) -> Result<(), Unsettled<T>> {
        let name = self.name();
        let d = Distance::clearance(p, (q, w));
        match metric::settle_as(name, d, rd)? {
            Sign::Positive => Ok(()),
            Sign::Negative => {
                debug_assert!(false, "a clearance is a distance, never negative: {d:?}");
                Err(Unsettled::Zero(name, d))
            }
            Sign::Zero => Err(Unsettled::Zero(name, d)),
        }
    }
}

/// The point of the segment `x`–`y` where a quantity affine along it,
/// `ox` at `x` and `oy` at `y`, vanishes — a construction, read only
/// where the quantity is decided to change sign between them, or to
/// bound where it could.
fn on_plane<T: Real>(x: Point3<T>, y: Point3<T>, ox: T, oy: T) -> Point3<T> {
    x + (y - x) * (ox / (ox - oy))
}

/// Where the line from `p` along the ray through `r`, in the face of
/// outward normal `m`, meets the segment `a`–`b` of that face.
fn ray_meets<T: Real>(p: Point3<T>, m: Vec3<T>, r: Point3<T>, (a, b): Segment<T>) -> Point3<T> {
    let n = m.cross((r - p).normalize());
    on_plane(a, b, n.dot(a - p), n.dot(b - p))
}

/// Whether `x` lies on the ray from `c` through `q`, in the face of
/// outward normal `m`, on decided readings: within zero of the face's
/// plane and of the ray's line in it, and ahead of `c`, each read no
/// further out than `q` ([`Cone::closes`]'s reading of a bound on a
/// bound).
fn on_ray<T: Decide, R: Picture<T>>(c: Point3<T>, m: Vec3<T>, q: R, x: R, rd: Reading<T>) -> bool {
    q.side_along(c, m, x, rd) == Some(Sign::Zero)
        && q.turn(c, m, x, rd).ok() == Some(Sign::Zero)
        && q.ahead(c, x, rd).ok() == Some(Sign::Positive)
}

impl<T: Real, R> FaceSector<T, R> {
    /// The sector's wedges, for a row.
    #[cfg(test)]
    pub(crate) fn wedges(&self) -> &[(R, R)] {
        &self.sector.wedges
    }

    /// The same face with its sector replaced by `f` of it.
    #[cfg(test)]
    pub(crate) fn map_sector(self, f: impl FnOnce(Sector<T, R>) -> Sector<T, R>) -> Self {
        Self {
            sector: f(self.sector),
            face: self.face,
        }
    }
}

impl<T: Real> FaceSector<T> {
    /// A face sector on the plane of `sector` through its apex, its
    /// sense `true`, every wedge real points of the face: for rows that
    /// state a cone by hand rather than build a body.
    #[cfg(test)]
    pub(crate) fn planar(sector: Sector<T>) -> Self {
        let surface = geom::Surface::Plane {
            frame: geom::Frame::new(
                sector.apex,
                sector.outward,
                (sector.wedges[0].0 - sector.apex).normalize(),
            ),
        };
        Self {
            sector,
            face: LinkFace {
                surface,
                sense: true,
                clear: None,
                tangent: None,
            },
        }
    }
}

impl<T: Decide> FaceSector<T> {
    /// One planar, line-bounded face as its sectors at `p`, held there
    /// as `holds` say: inside it (one sector about `p`), or at each pass
    /// of its loops through the point — every corner the holds name,
    /// about its vertex, whether the loops pass one vertex twice or two
    /// vertices on one point (a pinch, one vertex per cone), and every
    /// edge a hold holds the point inside, about `p` — each pass ending
    /// at the first incoming ray of any pass ([`face_piece`]). A corner
    /// hold beside an inside hold reads the corner, and an edge hold
    /// beside one reads the edge: the face's interior holds no point of
    /// its boundary.
    pub(crate) fn of_face(
        face: &Planar<'_, T>,
        p: Point3<T>,
        holds: &[Hold],
        band: Band,
    ) -> Result<Vec<Self>, TouchUnread> {
        let corner = |v: VertexKey| holds.contains(&Hold::Corner(v));
        // Every chord from `p` a number (the point's own corners aside).
        for (&v, &q) in face.loops.iter().flatten().zip(face.rings.iter().flatten()) {
            if !corner(v) {
                chord(p, q)?;
            }
        }
        // Where the loops hold the point: each a loop position, with the
        // point it is read about.
        let mut corners = Vec::new();
        let mut edges = Vec::new();
        for (r, ring) in face.loops.iter().enumerate() {
            let n = ring.len();
            for k in 0..n {
                if corner(ring[k]) {
                    corners.push(((r, k), face.rings[r][k]));
                }
                for &h in holds {
                    if let Hold::Edge(a, b) = h
                        && ((ring[k] == a && ring[(k + 1) % n] == b)
                            || (ring[k] == b && ring[(k + 1) % n] == a))
                    {
                        edges.push((r, k));
                    }
                }
            }
        }
        // An edge two holds name is one pass.
        edges.sort_unstable();
        edges.dedup();
        let inside = holds.contains(&Hold::Inside);
        let sector = |at: Point3<T>, place: PieceAt, also: &[PieceAt]| {
            let piece = face_piece(at, face.outward, &face.rings, place, also, band)?;
            Ok(Self {
                sector: Sector {
                    outward: face.outward,
                    apex: at,
                    wedges: piece.chunks_exact(2).map(|w| (w[0], w[1])).collect(),
                    closed: matches!(place, PieceAt::Inside),
                },
                face: LinkFace {
                    surface: face.surface.clone(),
                    sense: face.sense,
                    clear: None,
                    tangent: None,
                },
            })
        };
        let named_corners = holds
            .iter()
            .filter(|h| matches!(h, Hold::Corner(_)))
            .count();
        // Every pass of the loops through the point, a corner about its
        // vertex and an edge about `p`. A corner or edge hold beside an
        // inside hold names the touch there: the face's interior holds
        // no point of its boundary.
        let passes: Vec<(PieceAt, Point3<T>)> = corners
            .iter()
            .map(|&((r, k), q)| (PieceAt::Corner(r, k), q))
            .chain(edges.iter().map(|&(r, k)| (PieceAt::Edge(r, k), p)))
            .collect();
        match (&passes[..], inside) {
            ([], true) if named_corners == 0 => Ok(vec![sector(p, PieceAt::Inside, &[])?]),
            ([], _) => Err(TouchUnread::Corrupt),
            _ => passes
                .iter()
                .map(|&(at, q)| {
                    let also: Vec<PieceAt> = passes
                        .iter()
                        .map(|pass| pass.0)
                        .filter(|&pass| pass != at)
                        .collect();
                    sector(q, at, &also)
                })
                .collect(),
        }
    }
}

impl<T: Decide, R: Picture<T>> Sector<T, R> {
    /// Whether the sector is its whole plane about the apex: closed, with
    /// no wedge ([`Sector::wedges`]).
    fn whole(&self) -> bool {
        self.closed && self.wedges.is_empty()
    }

    /// The sector's bounds, where it has them: its first ray and its
    /// last, in the cone's picture.
    fn bounds(&self) -> Option<[R; 2]> {
        match (self.closed, self.wedges.first(), self.wedges.last()) {
            (false, Some(first), Some(last)) => Some([first.0, last.1]),
            _ => None,
        }
    }

    /// **Where `x`, on the sector's plane, lies against the sector**, in
    /// its plane: each wedge `(p, a, b)` read by `x`'s side of its two
    /// rays (a wedge is under half a turn, so strictly left of `a` and
    /// right of `b` is strictly inside). Unsettled where a reading the
    /// answer needs is in band: the kept reading the ladder ranks first.
    fn place(&self, p: Point3<T>, x: R, rd: Reading<T>) -> Result<Place, Unsettled<T>> {
        if self.whole() {
            return Ok(Place::Inside);
        }
        let m = self.outward;
        let last = self.wedges.len().saturating_sub(1);
        // A wedge holding `x` inside answers for the sector, whatever an
        // earlier wedge read ([`climb`], [`Answering::Any`]): the wedges
        // are the sector's parts. On a bound passes, remembered beside
        // the climb; a reading in band is kept by its standing
        // ([`Unsettled::refusal`]) and ranked ([`Evidence`]), refusing
        // only where no wedge holds `x`, ahead of the bound.
        let mut bound = false;
        let climbed = climb(
            Answering::Any,
            self.wedges.iter().enumerate(),
            |(k, &(a, b))| {
                // On a ray's line: ahead, a bound of the sector or a ray two
                // wedges share; behind, the other ray's side puts it outside
                // this wedge (under half a turn); at the apex, drawn in, no
                // side of the ray places it.
                let on = |outer: bool, r: R| match r.ahead(p, x, rd)? {
                    Sign::Positive if outer => Ok(Place::Bound),
                    Sign::Positive => Ok(Place::Inside),
                    Sign::Negative => Ok(Place::Outside),
                    Sign::Zero => Err(r.ahead_zero(p, x, rd)),
                };
                let got = match (a.turn(p, m, x, rd), b.turn(p, m, x, rd)) {
                    (Ok(Sign::Negative), _) | (_, Ok(Sign::Positive)) => return Rung::Passes,
                    (Ok(Sign::Positive), Ok(Sign::Negative)) => Ok(Place::Inside),
                    (Ok(Sign::Zero), Ok(Sign::Negative)) => on(k == 0 && !self.closed, a),
                    (Ok(Sign::Positive), Ok(Sign::Zero)) => on(k == last && !self.closed, b),
                    (Err(why), _) | (_, Err(why)) => Err(why),
                    // On both rays' lines: drawn in to them, `x` stands
                    // within zero of the apex, and no side of either ray
                    // places it.
                    _ => Err(a.turn_zero(p, m, x, rd)),
                };
                match got {
                    Ok(Place::Inside) => Rung::Answers(Ok(Place::Inside)),
                    Ok(Place::Bound) => {
                        bound = true;
                        Rung::Passes
                    }
                    Ok(Place::Outside) => Rung::Passes,
                    Err(why) => Rung::refused(why, Unsettled::refusal, Err),
                }
            },
        );
        match climbed {
            Climb::Answered { answer, .. } => answer,
            Climb::Undecided(why) => Err(why),
            Climb::Passed if bound => Ok(Place::Bound),
            Climb::Passed => Ok(Place::Outside),
        }
    }
}

impl<T: Decide, R: Picture<T>> Sector<T, R> {
    /// Whether the segment `x0`–`x1` (seen from `p`, an arc) decidedly
    /// misses the sector: for every wedge both ends lie strictly beyond
    /// one of its rays, a half-space through `p` that then holds the
    /// whole arc.
    fn misses(&self, p: Point3<T>, (x0, x1): (R, R), rd: Reading<T>) -> bool {
        if self.whole() {
            return false;
        }
        let m = self.outward;
        let beyond = |r: R, sign: Sign| {
            [x0, x1]
                .iter()
                .all(|&x| r.turn(p, m, x, rd).ok() == Some(sign))
        };
        self.wedges
            .iter()
            .all(|&(a, b)| beyond(a, Sign::Negative) || beyond(b, Sign::Positive))
    }
}

impl<T: Decide> Cone<T> {
    /// **The cone of a solid at `p`, gathered across the keys the point
    /// ties**: a sector for each face corner (`corners`), its first ray
    /// and its last the sector's bounds, and for each face `p` lies
    /// inside, by its outward unit normal (`inside`), its whole plane
    /// about `p`, which no ray of a construction's own choosing bounds
    /// or divides ([`Sector::wedges`]). Nothing is decided here: a corner on
    /// another key of the point keeps its own apex, which the cone's
    /// [`tie`](Cone::tie) measures. Such a cone closes by construction,
    /// so [`Cone::reads_tied`] does not hold it to close.
    pub(crate) fn gathered(
        p: Point3<T>,
        corners: impl IntoIterator<Item = Fan<T>>,
        inside: impl IntoIterator<Item = Vec3<T>>,
    ) -> Result<Self, TouchUnread> {
        let fans = corners.into_iter().map(|f| Sector {
            outward: f.outward,
            apex: f.apex,
            wedges: f.rays.windows(2).map(|w| (w[0], w[1])).collect(),
            closed: false,
        });
        let discs = inside.into_iter().map(|m| Sector {
            outward: m,
            apex: p,
            wedges: Vec::new(),
            closed: true,
        });
        let fans: Vec<_> = fans.collect();
        let first = fans.len();
        Self::of(p, fans.into_iter().chain(discs).collect()).map(|cone| Self {
            inside: first,
            ..cone
        })
    }
}

impl<T: Decide, R: Picture<T>> Cone<T, R> {
    /// A cone from its sectors.
    pub(crate) fn of(p: Point3<T>, sectors: Vec<Sector<T, R>>) -> Result<Self, TouchUnread> {
        if sectors.is_empty() {
            return Err(TouchUnread::Corrupt);
        }
        let tie = sectors
            .iter()
            .map(|s| (s.apex - p).norm())
            .fold(T::zero(), |r, l| r.max(l));
        let inside = sectors.len();
        Ok(Self {
            p,
            sectors,
            tie,
            inside,
        })
    }

    /// **The sector of the `k`th whole plane [`Cone::gathered`] took**
    /// (`inside`, in its order), the handle a side given for that plane's
    /// face is keyed by ([`Cone::reads_given`]); `None` past them.
    pub(crate) fn inside(&self, k: usize) -> Option<usize> {
        let at = self.inside + k;
        (at < self.sectors.len()).then_some(at)
    }

    /// **The reading every reading of a gathered cone is taken on**: the
    /// run band, over the cone's tie ([`metric::Reading::tied`]). A side
    /// given to [`Cone::reads_tied`] is read on it too.
    pub(crate) fn reading(&self, band: Band) -> Reading<T> {
        Reading::tied(band, self.tie)
    }

    /// The cone where it closes ([`Cone::closes`]): its sectors bound a
    /// region of directions, so the parity reading reads it.
    /// `Unanalysed` where they do not pair up at their bounds, `InBand`
    /// where a bound's reading is in band.
    pub(crate) fn held_closed(&self, rd: Reading<T>) -> Result<(), TouchUnread> {
        match self.closes(rd) {
            Some(true) => Ok(()),
            Some(false) => Err(TouchUnread::Unanalysed),
            None => Err(TouchUnread::InBand),
        }
    }

    /// `q`'s side of sector `s`'s plane through `p`.
    fn side(&self, s: &Sector<T, R>, q: R, rd: Reading<T>) -> Option<Sign> {
        self.settle_side(s, q, rd).ok()
    }

    /// [`Cone::side`], keeping why it read nothing ([`metric::settle_as`]).
    fn settle_side(&self, s: &Sector<T, R>, q: R, rd: Reading<T>) -> Result<Sign, Unsettled<T>> {
        q.side(self.p, s, rd)
    }

    /// **Whether the cone closes**: every sector bound is the bound of an
    /// even number of the cone's sectors, counted with its own, so the
    /// sectors bound a region of directions and crossing-parity reads
    /// it ([`Cone::reads_over`]). Gathering makes it so — every edge at a
    /// corner is two faces' at that corner, an edge tie brings both its
    /// faces, a face tie is a closed disc — and this holds that a body
    /// whose faces at the point do not pair up is refused, not read.
    /// `None` where a bound's reading is in band.
    fn closes(&self, rd: Reading<T>) -> Option<bool> {
        let p = self.p;
        let bounds: Vec<(Vec3<T>, R)> = self
            .sectors
            .iter()
            .filter_map(|s| Some(s.bounds()?.map(|q| (s.outward, q))))
            .flatten()
            .collect();
        for &(m, q) in &bounds {
            let mut count = 0usize;
            for &(_, x) in &bounds {
                // On the ray: within zero of its plane and of its line in
                // that plane, and ahead. Any one reading decided otherwise
                // puts `x` off it, whatever the others read. All three
                // ask one thing about the ray, which its real point `q`
                // fixes, so `x` is drawn in to `q`'s reach for each, the
                // plane's too ([`within`]). [`Cone::side`] reads a point
                // against a face's plane, a surface, at its own radius.
                let readings = [
                    q.side_along(p, m, x, rd).map(|s| s == Sign::Zero),
                    q.turn(p, m, x, rd).ok().map(|s| s == Sign::Zero),
                    q.ahead(p, x, rd).ok().map(|s| s == Sign::Positive),
                ];
                if readings.contains(&Some(false)) {
                    continue;
                }
                if readings.contains(&None) {
                    return None;
                }
                count += 1;
            }
            if count % 2 == 1 {
                return Some(false);
            }
        }
        Some(true)
    }

    /// The link's rays: every sector's bounds.
    fn rays(&self) -> Vec<R> {
        self.sectors
            .iter()
            .filter_map(Sector::bounds)
            .flatten()
            .collect()
    }

    /// **`q` against sector `s`, for an arc from `q`**: its strict side
    /// of the plane, or where on the plane it lies — and a plane `q` lies
    /// in band of but decidedly outside its sector is read as one no arc
    /// from `q` crosses inside the sector short of `q`'s own distance
    /// from the plane, the slack added (the wide parity). Refused where
    /// `q` is in band of the plane and not decidedly outside the sector
    /// ([`Unread::Side`]), or its place on the plane does not read
    /// ([`Unread::Place`]): the sector index `k` names it.
    fn against(&self, k: usize, q: R, rd: Reading<T>) -> Result<Against<T>, Unread<T>> {
        self.against_on(k, q, self.settle_side(&self.sectors[k], q, rd), rd)
    }

    /// [`Cone::against`], `q`'s side of the sector's plane read as
    /// `side`.
    fn against_on(
        &self,
        k: usize,
        q: R,
        side: Result<Sign, Unsettled<T>>,
        rd: Reading<T>,
    ) -> Result<Against<T>, Unread<T>> {
        let (p, s) = (self.p, &self.sectors[k]);
        match side {
            Ok(Sign::Zero) => Ok(
                match s
                    .place(p, q, rd)
                    .map_err(|why| Unread::Place { sector: k, why })?
                {
                    Place::Inside => Against::Inside,
                    Place::Bound => Against::Bound,
                    Place::Outside => Against::Off(None),
                },
            ),
            Ok(sign) => Ok(Against::Side(sign)),
            Err(why) => match s.place(p, q, rd) {
                Ok(Place::Outside) => Ok(Against::Off(Some(q.off_reach(p, s.outward, rd.slack())))),
                _ => Err(Unread::Side { sector: k, why }),
            },
        }
    }

    /// **Where the direction to `q` lies against the cone's material**,
    /// by arc crossing-parity, no convexity assumed. Every sector is read
    /// first ([`Cone::against`]), so the answer does not depend on their
    /// order: `q` on one sector's plane strictly inside it and on no other
    /// sector is [`Material::On`] that sector; `q` on a sector's bound, or
    /// inside two sectors, is [`Material::Boundary`] — in a cone that
    /// closes ([`Cone::closes`]) a bound is shared by an even number of
    /// sectors, so the direction runs along an edge of the material. A
    /// plane `q` lies in band of but decidedly outside its sector is one
    /// no arc from `q` crosses inside that sector, its crossing stretch
    /// widened from the band's zero to `q`'s own distance from the plane
    /// ([`Cone::crossing`]). Otherwise `q` is
    /// read along the minor arc to a reference `w`, a wedge's centroid on
    /// one sector `T` (or, where that reads nothing, its rays' bisector)
    /// carried to `q`'s distance, or, where no reference reads there, out
    /// to the wedge's shorter ray's reach ([`ArcReach`]), where the link's
    /// material is the side behind `T`:
    /// the material holds `q` iff `q` lies behind `T` and the arc crosses
    /// the other sectors an even number of times, or in front and odd.
    /// The arc is the segment `q`–`w` seen from `p`, clear of `p`
    /// ([`ArcReach::clears_as`]), so it meets `T`'s plane only at `w`, and
    /// each other sector is read as [`Cone::crossing`] reads it.
    /// Parity is the material only where the cone's winding takes two
    /// values ([`rest::one_material`]). A reference any reading of which
    /// is in band, on a sector's bound, or on a second sector at `w` is
    /// passed over for the next; `None` where none reads, or where `q`
    /// itself is in band of a plane it is not decidedly outside the
    /// sector of, or its place on a plane is in band.
    pub(crate) fn reads_over(&self, q: R, rd: Reading<T>) -> Option<Material> {
        self.reads_given(q, &[], rd).ok()
    }

    /// **The material round `q`** where a thorn, a needle, a lens or a
    /// nappe of the link's other sheets lies ([`Cone::reads_over`]): a cone
    /// of no sector has its material nowhere, so `q` is outside it.
    pub(crate) fn material_round(&self, q: R, rd: Reading<T>) -> Option<Material> {
        if self.sectors.is_empty() {
            Some(Material::Out)
        } else {
            self.reads_over(q, rd)
        }
    }

    /// **Where the direction to `q` lies against a gathered cone's
    /// material** ([`Cone::gathered`]): [`Cone::reads_given`], every
    /// reading taken over the cone's tie ([`metric::Reading::tied`]): a
    /// corner on another key of the point stands up to the tie off `p`.
    /// [`Unread`] where a reading the answer needs is in band.
    ///
    /// The cone is not held to close ([`Cone::held_closed`]): its
    /// corners are whole orbits of vertices, each edge the bound of the
    /// corners either side of it at one point, the same point each side,
    /// and a whole plane has no bound, so it closes by construction. A
    /// reading of it in band (two bounds of one orbit a hair apart) would
    /// refuse a cone the parity reads. A debug build checks it: a cone
    /// [`Cone::closes`] decides open panics there.
    pub(crate) fn reads_tied(
        &self,
        q: R,
        given: &[(usize, Sign)],
        band: Band,
    ) -> Result<Material, Unread<T>> {
        let rd = self.reading(band);
        debug_assert_ne!(
            self.closes(rd),
            Some(false),
            "a gathered cone closes by construction"
        );
        self.reads_given(q, given, rd)
    }

    /// **[`Cone::reads_over`], `q`'s side of some sectors' faces given**:
    /// for each `(k, side)` of `given`, `q`'s side of sector `k`'s face
    /// as that face's own reading decided it (positive in front of the
    /// face, zero on it), a reading of the whole bound `q` stands for,
    /// decided at its own door to the order the face's curvature needs
    /// ([`crate::bound_side`]), on this reading. One rule takes it: where
    /// the cone's own reading of `q`'s side of the sector's plane decided
    /// the given sign, that sign; where it read Zero, in band, or
    /// refused over the slack, the given sign, its crossing placed by
    /// [`Cone::crossing`] at `q`'s distance from the plane taken on that
    /// side; where it decided another sign, nothing
    /// ([`Unsettled::Contradicted`]). Where the cone's own reading puts
    /// `q` on a sector's plane strictly inside it, that sector's side was
    /// given and taken, and every other sector, given or not, is certified
    /// off `q` by the cone's own reading (its plane decided away from `q`,
    /// or `q`'s place on it decided outside it), `q` is read off that face:
    /// in the material behind it, outside in front, as a point just off a
    /// face's interior is. A sector that may hold `q` — its plane or `q`'s
    /// place on it in band, refused over the slack, or `q` on its bound —
    /// leaves the reading as it is without the face's. A sector whose sign the cone's own reading did
    /// not decide is no parity arc's reference sector. Every other
    /// reading is the cone's own.
    ///
    /// Where it reads nothing it says which reading refused ([`Unread`]):
    /// `q`'s side of a sector's plane, or its place on it; a reference's
    /// arc at `q`'s distance, ranked by its standing, where no reference
    /// reads; or no reference at all.
    pub(crate) fn reads_given(
        &self,
        q: R,
        given: &[(usize, Sign)],
        rd: Reading<T>,
    ) -> Result<Material, Unread<T>> {
        let p = self.p;
        // Every sector is read before any answer is taken, so the answer
        // does not depend on the sectors' order; each with whether the
        // cone's own reading decided its side, and whether that reading
        // certifies `q` off the sector (its plane decided away from `q`,
        // or `q`'s place on it decided outside it). A sector whose given
        // side was taken where the cone read `q` on its plane strictly
        // inside it is a face `q` may be read off.
        let mut face = Vec::new();
        let (read, certified): (Vec<(Against<T>, bool)>, Vec<bool>) = self
            .sectors
            .iter()
            .enumerate()
            .map(|(k, s)| {
                let read = self.settle_side(s, q, rd);
                let decided_off = matches!(read, Ok(Sign::Positive | Sign::Negative));
                let (side, own) = match (given.iter().find(|&&(j, _)| j == k), read) {
                    (None, read) => (read, true),
                    (Some(&(_, side)), Ok(sign)) if sign == side => (Ok(side), true),
                    (Some(&(_, side)), read @ (Ok(Sign::Zero) | Err(_))) => {
                        let place = s.place(p, q, rd).ok();
                        let behind = match side {
                            Sign::Negative => Some(true),
                            Sign::Positive => Some(false),
                            Sign::Zero => None,
                        };
                        if let Some(behind) = behind.filter(|_| read.is_ok())
                            && place == Some(Place::Inside)
                        {
                            face.push((k, behind));
                        }
                        let against = self.against_on(k, q, Ok(side), rd)?;
                        let off = decided_off || place == Some(Place::Outside);
                        return Ok(((against, false), off));
                    }
                    (Some(_), Ok(_)) => {
                        return Err(Unread::Side {
                            sector: k,
                            why: Unsettled::Contradicted,
                        });
                    }
                };
                let against = self.against_on(k, q, side, rd)?;
                let off = decided_off || matches!(against, Against::Off(_));
                Ok(((against, own), off))
            })
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .unzip();
        let (against, own): (Vec<Against<T>>, Vec<bool>) = read.into_iter().unzip();
        // On one face's interior, every other sector certified off it, and
        // given that face's side: the material is behind the face.
        if let &[(k, behind)] = face.as_slice()
            && (0..certified.len()).all(|j| j == k || certified[j])
        {
            return Ok(if behind { Material::In } else { Material::Out });
        }
        let mut on = against
            .iter()
            .enumerate()
            .filter(|(_, a)| matches!(a, Against::Inside | Against::Bound));
        match (on.next(), on.next()) {
            (Some((k, Against::Inside)), None) => return Ok(Material::On(k)),
            (Some(_), _) => return Ok(Material::Boundary),
            (None, _) => {}
        }
        // `q`'s strict side of each plane; `None` for a plane `q` lies
        // on, or in band of, outside its sector, and how far `q` may then
        // stand off it.
        let (sides, reach): (Vec<Option<Sign>>, Vec<Option<T>>) = against
            .iter()
            .map(|a| match *a {
                Against::Side(sign) => (Some(sign), None),
                Against::Off(reach) => (None, reach),
                Against::Inside | Against::Bound => (None, None),
            })
            .unzip();
        // Every reference reads one material where the cone closes, so any
        // reference that reads would answer alike. That is a premise about
        // the input, not a theorem of the rule
        // (`work/honeone/a-cones-parity-reference-is-off-its-sectors-plane-by-the-tie.md`
        // shows it failing), so the ladder climbs under
        // [`Answering::First`]: a reference refused ahead of the answer
        // stays live on the record, pending 6592's `Alike`
        // (`work/onecopy/side-at-infinity-aimed-rays-disagree.md`). Every reference is read at
        // `q`'s distance first; only where none answers there is each read
        // again out at its wedge's reach ([`ArcReach::Out`]). A reference
        // refused at `q`'s distance is kept by its standing
        // ([`Unread::refusal`]) and ranked ([`Evidence`]); one refused out
        // at its reach passes, so a refusal names a reading at `q`'s
        // distance.
        let (sides_at, own_at) = (&sides, &own);
        let references = R::REACHES
            .iter()
            .copied()
            .flat_map(|arc| {
                self.sectors.iter().enumerate().filter_map(move |(t, s0)| {
                    let base = sides_at[t].filter(|_| own_at[t])?;
                    Some((arc, t, base, s0))
                })
            })
            .flat_map(|(arc, t, base, s0)| {
                // Each wedge's centroid, then its rays' bisector: a needle
                // wedge's centroid lies along its long ray, within the band
                // of the sector across it. Premise, not asserted: neither sum
                // vanishes, since a wedge is under half a turn ([`Sector`]'s
                // constructors), and each ray's point stands at its reach off
                // `p`. Were it to fail, the reference would be NaN, and its
                // clearance refuses in band, not answers.
                s0.wedges
                    .iter()
                    .flat_map(move |&(a, b)| a.references(b, p, q, arc).map(|w| (arc, t, base, w)))
            });
        // Whether a tighter band may give a reference where none read: a
        // plane `q` reads in band of, a side the cone's own reading did not
        // decide, or a reference refused out at its reach.
        let mut in_band =
            (0..against.len()).any(|t| !own[t] || matches!(against[t], Against::Off(_)));
        let climbed = climb(Answering::First, references, |(arc, t, base, w)| {
            let mut refused = |why: Unread<T>| match arc {
                ArcReach::Near => Rung::refused(why, Unread::refusal, Err),
                ArcReach::Out => {
                    in_band = true;
                    Rung::Passes
                }
            };
            if let Err(why) = q.clears(p, w, arc, rd) {
                return refused(Unread::Arc { sector: None, why });
            }
            let mut held = base == Sign::Negative;
            for (k, s) in self.sectors.iter().enumerate() {
                if k == t {
                    continue;
                }
                match self.crossing(s, sides[k], q, w, reach[k], rd) {
                    Ok(crossed) => held ^= crossed != 0,
                    Err(why) => {
                        return refused(Unread::Arc {
                            sector: Some(k),
                            why,
                        });
                    }
                }
            }
            Rung::Answers(Ok(if held { Material::In } else { Material::Out }))
        });
        match climbed {
            Climb::Answered { answer, .. } => answer,
            Climb::Undecided(why) => Err(why),
            Climb::Passed if in_band => Err(Unread::ReferenceInBand),
            Climb::Passed => Err(Unread::NoReference),
        }
    }

    /// **The arc from `w` to `q` against sector `s`**, as the winding it
    /// adds: `1` where it crosses `s` into the material behind it, `-1`
    /// where it crosses out, `0` where it does not cross. `sq` is `q`'s
    /// strict side of `s`'s plane, `None` for `q` on the plane outside
    /// the sector; `q`'s distance from the plane is read on that side
    /// (a given side, [`Cone::reads_given`]). On one side, not crossed;
    /// on opposite sides, crossed
    /// iff the arc's point on the plane lies inside the sector. An end
    /// read Zero lies within `zero` of the plane on either side (the
    /// band's zero, the slack added, or `reach` where [`Cone::reads_over`]
    /// read `q` in band of the plane outside the sector), so a crossing, if any, lies on the
    /// stretch of the arc where the plane can then be met: not crossed
    /// only where that whole stretch misses the sector
    /// ([`Sector::misses`]). Unsettled where that does not decide.
    fn crossing(
        &self,
        s: &Sector<T, R>,
        sq: Option<Sign>,
        q: R,
        w: R,
        reach: Option<T>,
        rd: Reading<T>,
    ) -> Result<i32, Unsettled<T>> {
        let p = self.p;
        let at_w = self.settle_side(s, w, rd)?;
        let (oq, ow) = (q.offset(p, s.outward), w.offset(p, s.outward));
        let oq = match sq {
            Some(Sign::Positive) => oq.abs(),
            Some(Sign::Negative) => -oq.abs(),
            _ => oq,
        };
        let zero = reach.unwrap_or_else(|| rd.band.zero_width().at::<T>() + rd.slack());
        let at = |t: T| q.between(w, t);
        let missed = |hit: bool| if hit { Ok(0) } else { Err(Unsettled::Unplaced) };
        match (sq, at_w) {
            (None, Sign::Zero) => Err(Unsettled::Unplaced),
            (None, sw) => {
                let ow = if sw == Sign::Positive { ow } else { -ow };
                missed(s.misses(p, (q, at(zero / (zero + ow))), rd))
            }
            (Some(sq), Sign::Zero) => {
                let z = if sq == Sign::Positive { zero } else { -zero };
                missed(s.misses(p, (at(oq / (oq + z)), w), rd))
            }
            (Some(at_q), at_w) if at_q == at_w => Ok(0),
            (Some(at_q), _) => {
                let x = q
                    .meet(w, (oq, at_q), (ow, at_w))
                    .ok_or(Unsettled::Unplaced)?;
                match s.place(p, x, rd)? {
                    Place::Inside if at_q == Sign::Negative => Ok(1),
                    Place::Inside => Ok(-1),
                    Place::Outside => Ok(0),
                    Place::Bound => Err(Unsettled::Unplaced),
                }
            }
        }
    }

    /// **The winding just in front of sector `on` at `q`, less the
    /// winding just in front of sector `from` at `w`**, each point
    /// strictly inside its own sector: the signed sum of
    /// [`Cone::crossing`] along the minor arc from `w` to `q`, `w`
    /// carried along its ray to `q`'s distance, or, where that reads
    /// nothing, at its own distance where farther ([`ArcReach`]). The
    /// arc leaves `from` on `q`'s side and reaches `on` from `w`'s, and
    /// the material behind a sector winds one more than the side in
    /// front of it. `None` where a reading is in band, the arc does not
    /// clear the apex ([`ArcReach::clears_as`]), an end lies on the
    /// other's plane, or `q` lies on a third sector, or on its bound. A
    /// third plane `q` lies in band of, decidedly outside its sector, is
    /// read as [`Cone::reads_over`] reads it ([`Cone::against`]): the
    /// crossing it adds is [`Cone::crossing`]'s on the widened stretch.
    fn winds(&self, (on, q): (usize, R), (from, w): (usize, R), rd: Reading<T>) -> Option<i32> {
        if on == from {
            return None;
        }
        let p = self.p;
        R::REACHES.iter().copied().find_map(|arc| {
            let w = w.carried(p, q, arc);
            q.clears(p, w, arc, rd).ok()?;
            self.winds_from((on, q), (from, w), rd)
        })
    }

    /// [`Cone::winds`] along the arc to `w` where it is read.
    fn winds_from(
        &self,
        (on, q): (usize, R),
        (from, w): (usize, R),
        rd: Reading<T>,
    ) -> Option<i32> {
        let behind = |sign: Sign| match sign {
            Sign::Negative => Some(1),
            Sign::Positive => Some(0),
            Sign::Zero => None,
        };
        let mut n = behind(self.side(&self.sectors[from], q, rd)?)?
            - behind(self.side(&self.sectors[on], w, rd)?)?;
        for (k, s) in self.sectors.iter().enumerate() {
            if k == on || k == from {
                continue;
            }
            let (sq, reach) = match self.against(k, q, rd).ok()? {
                Against::Side(sign) => (Some(sign), None),
                Against::Off(reach) => (None, reach),
                Against::Inside | Against::Bound => return None,
            };
            n += self.crossing(s, sq, q, w, reach, rd).ok()?;
        }
        Some(n)
    }
}

#[expect(
    private_bounds,
    reason = "a link's readers are the crate's; its picture's primitives stay inside it"
)]
impl<T: Decide, R: Picture<T>> Link<T, R> {
    /// A link from its faces' sectors.
    pub(crate) fn of(p: Point3<T>, sectors: Vec<FaceSector<T, R>>) -> Result<Self, TouchUnread> {
        let ball = R::ball_of(
            p,
            sectors.iter().flat_map(|s| s.sector.wedges.iter().copied()),
            sectors.iter().filter_map(|s| s.face.clear),
        );
        let (sectors, faces) = sectors.into_iter().map(|s| (s.sector, s.face)).unzip();
        Ok(Self {
            cone: Cone::of(p, sectors)?,
            faces,
            horns: Vec::new(),
            lobes: Vec::new(),
            ball,
        })
    }

    /// **Sector `s`'s pieces**: each wedge cut at every ray in `rays`
    /// lying strictly inside it, each piece as its two bounding rays
    /// where they meet the wedge's far side ([`picture::Picture::cut`]):
    /// real points of the face for points, directions at the wedge's far
    /// side along them for directions. A ray on the
    /// plane is decided inside the wedge, on one of its rays, or outside;
    /// one in band of the plane, outside the wedge or the piece refuses.
    fn pieces(
        &self,
        s: &Sector<T, R>,
        rays: &[R],
        rd: Reading<T>,
    ) -> Result<Vec<(R, R)>, TouchUnread> {
        use Sign::{Negative, Positive, Zero};
        let (p, m) = (self.cone.p, s.outward);
        let mut out = Vec::new();
        for &(a, b) in &s.wedges {
            let mut cuts: Vec<R> = Vec::new();
            for &r in rays {
                let sides = (a.turn(p, m, r, rd).ok(), b.turn(p, m, r, rd).ok());
                let outside = matches!(sides, (Some(Negative), _) | (_, Some(Positive)));
                let inside = match self.cone.side(s, r, rd) {
                    Some(Zero) => match sides {
                        (Some(Positive), Some(Negative)) => true,
                        (Some(Zero), Some(Negative)) | (Some(Positive), Some(Zero)) => false,
                        _ if outside => false,
                        _ => return Err(TouchUnread::InBand),
                    },
                    Some(_) => false,
                    None if outside => false,
                    None => return Err(TouchUnread::InBand),
                };
                if !inside {
                    continue;
                }
                let c = r.cut(p, m, (a, b));
                // In turn from `a`: after every cut it is left of.
                let mut slot = cuts.len();
                while slot > 0 {
                    match cuts[slot - 1].turn(p, m, c, rd).ok() {
                        Some(Positive) => break,
                        Some(Negative) => slot -= 1,
                        Some(Zero) => {
                            slot = usize::MAX;
                            break;
                        }
                        None => return Err(TouchUnread::InBand),
                    }
                }
                if slot != usize::MAX {
                    cuts.insert(slot, c);
                }
            }
            let mut ends = vec![a];
            ends.extend(cuts);
            ends.push(b);
            out.extend(ends.windows(2).map(|w| (w[0], w[1])));
        }
        Ok(out)
    }

    /// The link's cone.
    #[cfg(test)]
    pub(crate) fn cone(&self) -> &Cone<T, R> {
        &self.cone
    }

    /// The link's faces' sectors, as [`Link::of`] takes them.
    #[cfg(test)]
    pub(crate) fn into_faces(self) -> Vec<FaceSector<T, R>> {
        self.cone
            .sectors
            .into_iter()
            .zip(self.faces)
            .map(|(sector, face)| FaceSector { sector, face })
            .collect()
    }
}

/// **One planar, line-bounded face as [`FaceSector::of_face`] reads it**:
/// its surface and sense, its outward unit normal, and its loops as
/// vertex keys and as points, each walked with the face's interior on
/// its LEFT about the outward normal (the outer loop counterclockwise,
/// each hole clockwise).
pub(crate) struct Planar<'a, T: Real> {
    pub(crate) surface: geom::Surface<T>,
    /// `Face::sense`.
    pub(crate) sense: bool,
    pub(crate) outward: Vec3<T>,
    pub(crate) loops: &'a [Vec<VertexKey>],
    pub(crate) rings: Vec<Vec<Point3<T>>>,
}

/// Vertex `v`'s position in `body`.
pub(crate) fn position<T: Real>(body: &Body<T>, v: VertexKey) -> Result<Point3<T>, TouchUnread> {
    let point = body.vertices.get(v).ok_or(TouchUnread::Corrupt)?.point;
    body.points.get(point).copied().ok_or(TouchUnread::Corrupt)
}

impl<T: Decide> FaceSector<T> {
    /// Face `f` of a live `body` as its sectors at `p`, held there as
    /// `holds` say ([`FaceSector::of_face`]), or as the disc its edges clear
    /// where one of them is not a line ([`FaceSector::cleared`]): a face off
    /// a plane is [`crate::CurvedUnread::Unreadable`].
    fn of_body_face(
        body: &Body<T>,
        f: FaceKey,
        p: Point3<T>,
        holds: &[Hold],
        band: Band,
    ) -> Result<Vec<Self>, TouchUnread>
    where
        T: geom_brep::ScalarLanes,
    {
        let face = body.face(f).ok_or(TouchUnread::Corrupt)?;
        let surface = face
            .surface()
            .map_err(|crate::Pending| TouchUnread::PendingFace)?
            .clone();
        if !matches!(surface, geom::Surface::Plane { .. }) {
            return Err(TouchUnread::Curved(CurvedUnread::Unreadable));
        }
        let outward = crate::face_normal::face_outward_normal(body, f)
            .ok_or(TouchUnread::Curved(CurvedUnread::Unreadable))?
            .vec();
        let mut loops = Vec::new();
        let mut rings = Vec::new();
        for read in body.unchecked_face_boundary(face.record()) {
            let cycle = match read.map_err(|_| TouchUnread::Corrupt)? {
                UncheckedLoop::Cycle(cycle) => cycle,
                UncheckedLoop::Lone(_) => return Err(TouchUnread::LoneLoop),
            };
            let mut keys = Vec::with_capacity(cycle.len());
            let mut ring = Vec::with_capacity(cycle.len());
            for he in cycle {
                let he = body.half_edges.get(he).ok_or(TouchUnread::Corrupt)?;
                if !crate::census::edge_is_line(body, he.edge) {
                    return Self::cleared(body, f, outward, p, holds, band);
                }
                keys.push(he.start);
                ring.push(position(body, he.start)?);
            }
            loops.push(keys);
            rings.push(ring);
        }
        let face = Planar {
            surface,
            sense: face.sense(),
            outward,
            loops: &loops,
            rings,
        };
        Self::of_face(&face, p, holds, band)
    }

    /// **A planar face with an edge that is not a line, as its sectors
    /// at `p`**, held inside the face or inside one of its line edges:
    /// the disc about `p` that every other edge of the face clears
    /// ([`clearance`]) — whole for a point inside the face, and inside an
    /// edge, the half of it left of each pass of the face's loops along
    /// the edge about the outward normal (the face's side, [`face_piece`]'s
    /// orientation) — carried out past the face's reach.
    ///
    /// Inside the disc the sector is the face's own: every edge but the
    /// held one stands at least the radius off `p`, and so do the held
    /// edge's ends, so inside the disc the face's boundary is the held
    /// edge alone, a diameter, or nothing. The open disc, or its open
    /// half on the face's side, is connected, meets no boundary, and
    /// holds points of the face as near `p` as any, so it lies inside the
    /// face, and the sector spans the face's whole sector at `p`. The
    /// radius is the sector's [`LinkFace::clear`], which bounds the link's
    /// ball.
    ///
    /// The fan itself runs further, past the face ([`fan`]): its every
    /// chord stands past the farthest the face stands from `p`
    /// ([`face_reach_from`](crate::cover::face_reach_from)),
    /// so every point of the rim lies past every point of the face, and a
    /// coincidence read there holds over the whole face.
    ///
    /// A corner hold, a curved edge held, two edges held at once, a face
    /// off a plane, or an edge no clearance reads is
    /// [`crate::CurvedUnread::Unreadable`]; a radius or a reach that is not a
    /// positive number, [`TouchUnread::ChordScale`].
    pub(crate) fn cleared(
        body: &Body<T>,
        f: FaceKey,
        outward: Vec3<T>,
        p: Point3<T>,
        holds: &[Hold],
        band: Band,
    ) -> Result<Vec<Self>, TouchUnread>
    where
        T: geom_brep::ScalarLanes,
    {
        let face = body.face(f).ok_or(TouchUnread::Corrupt)?;
        let surface = face
            .surface()
            .map_err(|crate::Pending| TouchUnread::PendingFace)?
            .clone();
        let geom::Surface::Plane { frame, .. } = surface else {
            return Err(TouchUnread::Curved(CurvedUnread::Unreadable));
        };
        let u_ref = frame.u_ref();
        if holds.iter().any(|h| matches!(h, Hold::Corner(_))) {
            return Err(TouchUnread::Curved(CurvedUnread::Unreadable));
        }
        let mut held = holds.iter().filter_map(|h| match *h {
            Hold::Edge(a, b) => Some((a, b)),
            Hold::Corner(_) | Hold::Inside => None,
        });
        let edge = held.next();
        if held.next().is_some() {
            return Err(TouchUnread::Curved(CurvedUnread::Unreadable));
        }
        // The held edge's ends bound the radius too: a spur's tip is the
        // end of no other edge.
        let mut radius: Option<T> = match edge {
            Some((a, b)) => {
                let (a, b) = (position(body, a)?, position(body, b)?);
                Some((a - p).norm().min((b - p).norm()))
            }
            None => None,
        };
        let mut passes = Vec::new();
        for read in body.unchecked_face_boundary(face.record()) {
            let cycle = match read.map_err(|_| TouchUnread::Corrupt)? {
                UncheckedLoop::Cycle(cycle) => cycle,
                // A lone vertex is a point of the boundary the disc meets
                // none of.
                UncheckedLoop::Lone(vertex) => {
                    let c = (position(body, vertex)? - p).norm();
                    radius = Some(radius.map_or(c, |r| r.min(c)));
                    continue;
                }
            };
            for he in cycle {
                let half = body.half_edges.get(he).ok_or(TouchUnread::Corrupt)?;
                let end = body.half_edge_end(he).ok_or(TouchUnread::Corrupt)?;
                if let Some((a, b)) = edge
                    && ((half.start, end) == (a, b) || (half.start, end) == (b, a))
                    && crate::census::edge_is_line(body, half.edge)
                {
                    passes.push((position(body, end)? - position(body, half.start)?).normalize());
                    continue;
                }
                let c = clearance(body, he, p)?;
                radius = Some(radius.map_or(c, |r| r.min(c)));
            }
        }
        let radius = radius.ok_or(TouchUnread::Corrupt)?;
        let far = crate::cover::face_ball_about(body, f, p, band)
            .map_err(|_| TouchUnread::Corrupt)?
            .radius();
        for length in [radius, far] {
            if !geom_core::is_finite_length(length) || geom_core::is_zero_length(length, length) {
                return Err(TouchUnread::ChordScale);
            }
        }
        let along: Vec<(Vec3<T>, bool)> = match edge {
            None => vec![((u_ref - outward * outward.dot(u_ref)).normalize(), false)],
            // No line edge between the held ends: a curved edge held.
            Some(_) if passes.is_empty() => {
                return Err(TouchUnread::Curved(CurvedUnread::Unreadable));
            }
            Some(_) => passes.into_iter().map(|d| (d, true)).collect(),
        };
        Ok(along
            .into_iter()
            .map(|(a, half)| Self {
                sector: Sector {
                    outward,
                    apex: p,
                    wedges: fan(p, outward, a, far, half),
                    closed: !half,
                },
                face: LinkFace {
                    surface: surface.clone(),
                    sense: face.sense(),
                    clear: Some(radius),
                    tangent: None,
                },
            })
            .collect())
    }
}

impl<T: Decide> Link<T, Dir<T>> {
    /// **A link of faces' tangent cones, horns and cone apices**
    /// ([`FaceSector::tangent`], [`ApexLobe`]): [`Link::of`] over the
    /// sectors, and where every face is a horn or an apex, a cone of no
    /// sector, its material nowhere but theirs.
    pub(crate) fn of_tangent(
        p: Point3<T>,
        pieces: Vec<TangentPiece<T>>,
    ) -> Result<Self, TouchUnread> {
        let (mut sectors, mut horns, mut lobes) = (Vec::new(), Vec::new(), Vec::new());
        for piece in pieces {
            match piece {
                TangentPiece::Sector(s) => sectors.push(s),
                TangentPiece::Horn(h) => horns.push(h),
                TangentPiece::Apex(a) => lobes.push(a),
            }
        }
        // Each horn's or lobe's vertex is a key tied into `p`, and a
        // lobe's rulings leave its cone's apex: the cone is read over the
        // farthest of them as over its sectors' own.
        let tied = horns
            .iter()
            .map(|h| h.apex)
            .chain(lobes.iter().flat_map(|a| [a.vertex, a.cone.apex()]))
            .map(|q| (q - p).norm())
            .fold(T::zero(), |r, l| r.max(l));
        if sectors.is_empty() && !(horns.is_empty() && lobes.is_empty()) {
            return Ok(Self {
                cone: Cone {
                    p,
                    sectors: Vec::new(),
                    tie: tied,
                    inside: 0,
                },
                faces: Vec::new(),
                horns,
                lobes,
                ball: (),
            });
        }
        let link = Self::of(p, sectors)?;
        Ok(Self {
            cone: Cone {
                tie: link.cone.tie.max(tied),
                ..link.cone
            },
            horns,
            lobes,
            ..link
        })
    }
}

impl<T: Decide> FaceSector<T, Dir<T>> {
    /// **A face as its tangent cone at the point**: the sector of its
    /// tangent plane through `apex` of outward unit normal `outward`
    /// that the face leaves the point in, as `fan` places it — a
    /// corner's from its loop's departure out of the vertex round to its
    /// departure back, under half a turn as one wedge, or past it cut at
    /// the quarter turns from the first ray; the half-plane left of an
    /// edge; the whole plane. Its wedges are directions, not real points
    /// of the face: the sector is the face only to first order, which
    /// [`rest::one_material`] reads as [`Tangent`] says.
    ///
    /// A corner whose two departures are one direction (a cusp) is read
    /// one order down, by which side of the shared tangent each edge
    /// bends to ([`second_order::cusp`]): the whole plane but a horn
    /// about the ray is the whole turn, its two bounds on the ray; a
    /// horn about it is no sector, and is kept as its [`Horn`]
    /// ([`TangentPiece::Horn`]); one the bends do not part is
    /// [`crate::CurvedUnread::Unreadable`]. A spur's tip, the loop back along the
    /// half-edge it came in by, is the whole turn. One whose turn, or
    /// whose bends' parting, reads in band is [`TouchUnread::InBand`].
    pub(crate) fn tangent(
        surface: geom::Surface<T>,
        sense: bool,
        outward: Vec3<T>,
        apex: Point3<T>,
        fan_of: TangentFan<T>,
        band: Band,
    ) -> Result<TangentPiece<T>, TouchUnread> {
        let plane_exact = matches!(surface, geom::Surface::Plane { .. });
        let (wedges, closed, bounds) = match fan_of {
            TangentFan::Corner {
                d0,
                d1,
                bounds,
                spur,
            } => (
                match corner_fan(apex, outward, (d0, d1), bounds.map(|b| b.bend), spur, band)? {
                    CornerTurn::Fan(wedges) => wedges,
                    CornerTurn::Horn => {
                        return Ok(TangentPiece::Horn(Horn {
                            outward,
                            apex,
                            ends: [(d0, bounds[0]), (d1, bounds[1])],
                        }));
                    }
                },
                false,
                Some(bounds),
            ),
            TangentFan::Edge { along, reach, edge } => (
                turned(outward, along, reach, true),
                false,
                Some([edge, edge]),
            ),
            TangentFan::Inside { reach, frame } => {
                let along = in_plane(apex, outward, frame, band)?;
                (
                    turned(outward, UnitVec3::squared(along), reach, false),
                    true,
                    None,
                )
            }
        };
        Ok(TangentPiece::Sector(Self {
            sector: Sector {
                outward,
                apex,
                wedges,
                closed,
            },
            face: LinkFace {
                surface,
                sense,
                clear: None,
                tangent: Some(Tangent {
                    plane_exact,
                    bounds,
                }),
            },
        }))
    }
}

/// **A face's tangent cone at the point, or its horn** ([`FaceSector::tangent`]),
/// or a cone face's corner at its apex, which has none ([`ApexLobe`]).
pub(crate) enum TangentPiece<T: Real> {
    Sector(FaceSector<T, Dir<T>>),
    Horn(Horn<T>),
    Apex(ApexLobe<T>),
}

/// **A cone face's corner at the cone's apex**: no tangent plane, but
/// the face is its rulings there at every scale its corner reaches,
/// which [`rest::one_material`] reads as the nappe they make.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ApexLobe<T: Real> {
    /// The face's cone at its apex.
    pub(crate) cone: crate::sector_face::ConeApex<T>,
    /// The face's carrier: two lobes of one nappe share it.
    pub(crate) carrier: crate::SurfaceKey,
    /// The corner's vertex.
    pub(crate) vertex: Point3<T>,
    /// The departure out of the vertex and the one back into it, each a
    /// ruling at its edge's reach, with its edge.
    pub(crate) ends: [(Dir<T>, EdgeKey); 2],
    /// The loop leaves back along the half-edge it came in by: the
    /// corner is the whole turn.
    pub(crate) spur: bool,
}

/// **A cusp corner that is a horn about its ray**: its two edges leave
/// the vertex along one tangent and the face lies between them, so to
/// first order it is the ray alone, no sector. One order down it is the
/// segment between its edges' bends across the ray, which
/// [`second_order::thorns`] reads.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Horn<T: Real> {
    /// The face's outward unit normal at the corner.
    pub(crate) outward: Vec3<T>,
    /// The corner's vertex.
    pub(crate) apex: Point3<T>,
    /// The departure out of the vertex and the one back into it, each at
    /// its edge's reach, with its edge.
    pub(crate) ends: [(Dir<T>, Bound<T>); 2],
}

/// How a corner's fan turns ([`corner_fan`]).
#[derive(Debug)]
enum CornerTurn<T: Real> {
    Fan(Vec<(Dir<T>, Dir<T>)>),
    Horn,
}

/// **A unit direction in the plane through `apex` of unit normal `m`**,
/// off an orthonormal `frame`: the part in the plane of the first of
/// its three directions decided within `0.6` of square to `m` (the
/// signed distance of its point from the plane, read against `±0.6`,
/// as the K row `link_tangent_frame`), normalized. The three are
/// orthonormal, so the least of them is within `1/√3` of square, and its
/// part in the plane is longer than `0.8`: the direction lies in the
/// plane by construction, not by rounding. [`TouchUnread::InBand`]
/// where none of the three reads so.
fn in_plane<T: Decide>(
    apex: Point3<T>,
    m: Vec3<T>,
    frame: [Vec3<T>; 3],
    band: Band,
) -> Result<Vec3<T>, TouchUnread> {
    let bound = T::from_f64(0.6);
    for e in frame {
        let below = Distance::of(apex + e - m * bound, apex, m);
        let above = Distance::of(apex + e + m * bound, apex, m);
        if metric::sign_as(LINK_TANGENT_FRAME, below, band) == Some(Sign::Negative)
            && metric::sign_as(LINK_TANGENT_FRAME, above, band) == Some(Sign::Positive)
        {
            return Ok((e - m * m.dot(e)).normalize());
        }
    }
    Err(TouchUnread::InBand)
}

/// **A corner's fan** about `apex` in the plane of unit normal `m`, from
/// `d0` counterclockwise to `d1`: one wedge where `d1` lies left of
/// `d0` (under half a turn), and past half a turn the directions at a
/// quarter, a half and, where `d1` lies past it, three quarters of a turn
/// from `d0`, each drawn between the two and so at the lesser of their
/// arms ([`Dir::drawn`]). `d1` on `d0`'s line is half a turn where it
/// points back along it, and a cusp where it points the same way, read
/// by its edges' `bends` ([`second_order::cusp`]): the whole turn from
/// `d0` round to `d1`, or a horn. A `spur`'s tip, whose two departures
/// are one half-edge's, is the whole turn from `d0`, read off nothing.
/// Every reading is at the lesser of the two arms, at both its bounds.
fn corner_fan<T: Decide>(
    apex: Point3<T>,
    m: Vec3<T>,
    (d0, d1): (Dir<T>, Dir<T>),
    bends: [Vec3<T>; 2],
    spur: bool,
    band: Band,
) -> Result<CornerTurn<T>, TouchUnread> {
    let rd = Reading {
        band,
        slack: None,
        own: false,
    };
    let u = d0.unit();
    let quarter = Dir::lesser_of(UnitVec3::squared(m.cross(u.get())), d0, [d1]);
    let back = Dir::lesser_of(u.reversed(), d0, [d1]);
    let three = Dir::lesser_of(quarter.unit().reversed(), d0, [d1]);
    let mut rays = vec![d0];
    let fan = |rays: Vec<Dir<T>>| CornerTurn::Fan(rays.windows(2).map(|w| (w[0], w[1])).collect());
    if spur {
        rays.extend([quarter, back, three, d0]);
        return Ok(fan(rays));
    }
    match Picture::turn(d0, apex, m, d1, rd).ok() {
        Some(Sign::Positive) => {}
        Some(Sign::Negative) => {
            rays.push(quarter);
            rays.push(back);
            if Picture::turn(three, apex, m, d1, rd).ok() == Some(Sign::Positive) {
                rays.push(three);
            }
        }
        Some(Sign::Zero) => match Picture::ahead(d0, apex, d1, rd).ok() {
            Some(Sign::Negative) => rays.push(quarter),
            Some(Sign::Positive) => {
                return match second_order::cusp(m, (d0, d1), bends, band)? {
                    second_order::Cusp::Whole => {
                        rays.extend([quarter, back, three, d1]);
                        Ok(fan(rays))
                    }
                    second_order::Cusp::Horn => Ok(CornerTurn::Horn),
                };
            }
            Some(Sign::Zero) => return Err(TouchUnread::Curved(CurvedUnread::Unreadable)),
            None => return Err(TouchUnread::InBand),
        },
        None => return Err(TouchUnread::InBand),
    }
    rays.push(d1);
    Ok(fan(rays))
}

/// **A tangent half or whole plane's fan** in the plane of unit normal
/// `outward`, from the unit `a` counterclockwise: the eight directions
/// an eighth of a turn apart (the first five for a half plane), each at
/// the face's reach from the point, from below and from above. A
/// direction holds no point, so no rim is drawn: the readings of each
/// are at that reach.
fn turned<T: Decide>(
    outward: Vec3<T>,
    a: UnitVec3<T>,
    reach: geom_brep::LeverBounds<T>,
    half: bool,
) -> Vec<(Dir<T>, Dir<T>)> {
    octagon(outward, a.get(), half, |t| {
        Dir::on_face(UnitVec3::squared(t), reach)
    })
}

/// **A face's half or whole plane as eight turns of an eighth**, from the
/// in-plane unit `a` counterclockwise about `outward` (the first five for
/// a `half`), each turn made a ray by `ray`: a rim point of the picture
/// of points ([`fan`]), a direction at the face's reach ([`turned`]).
/// Each wedge's half-angle is `π/8`.
fn octagon<T: Real, R: Copy>(
    outward: Vec3<T>,
    a: Vec3<T>,
    half: bool,
    ray: impl Fn(Vec3<T>) -> R,
) -> Vec<(R, R)> {
    let b = outward.cross(a);
    let s = T::from_f64(core::f64::consts::FRAC_1_SQRT_2);
    let back = T::from_f64(-1.0);
    let turns: [Vec3<T>; 8] = [
        a,
        (a + b) * s,
        b,
        (b - a) * s,
        a * back,
        (a + b) * (s * back),
        b * back,
        (a - b) * s,
    ];
    let rays: Vec<R> = turns
        .iter()
        .take(if half {
            turns.len() / 2 + 1
        } else {
            turns.len()
        })
        .map(|&t| ray(t))
        .collect();
    let mut wedges: Vec<(R, R)> = rays.windows(2).map(|w| (w[0], w[1])).collect();
    if !half {
        wedges.push((rays[rays.len() - 1], rays[0]));
    }
    wedges
}

/// **A cylinder or cone face along a line edge of it, at `p` inside
/// the edge**: what [`FaceSector::chord`] reads it by.
pub(crate) struct Ruled<T: Real> {
    /// The face's carrier.
    pub(crate) surface: geom::Surface<T>,
    /// `Face::sense`.
    pub(crate) sense: bool,
    /// The face's outward unit normal at `p`.
    pub(crate) outward: Vec3<T>,
    /// The unit direction of the face's half-edge along the edge.
    pub(crate) along: Vec3<T>,
    /// The edge's two ends.
    pub(crate) ends: [Point3<T>; 2],
    /// A radius about `p` that the face's other edges stand outside
    /// (so the edge's ends too, which those edges end on).
    pub(crate) clear: T,
}

/// **A ruled face's chord** ([`FaceSector::chord`]): the sector that
/// stands in for the face, and the lens between the face and the chord,
/// as the unit directions square to the edge that bound it (the face's
/// tangent and the chord) and the unit normals of its two planes toward
/// it, read at `lever` from `p`.
pub(crate) struct RuledChord<T: Real> {
    /// The stand-in, handed out only by [`chords_clear`].
    sector: FaceSector<T>,
    bounds: [Vec3<T>; 2],
    inward: [Vec3<T>; 2],
    lever: T,
}

impl<T: Decide> FaceSector<T> {
    /// **A cylinder or cone face whose ruling is a line edge, read across
    /// the edge by its chord**, at `p`, the middle of the cell read
    /// inside the edge, against the plane through `p` of unit normal
    /// `plane` (the face the edge lies in).
    ///
    /// The face's parallel circle through `p` leaves it along the face's
    /// tangent `h`, square to the edge, and reaches the face's real point
    /// `q` at the lever `ℓ`, half the lesser of the face's clearance and
    /// the circle's radius. `q` and the tangent point `p + h·ℓ` are read
    /// against the plane: both decided alike, or the tangent Zero and `q`
    /// decided, put the arc on `q`'s side (to within `z/(2K)` of the
    /// plane, `z` the band's zero), and the face is read as the
    /// half-plane from the edge through `q`, oriented as the face. Its
    /// ball is the distance from `p` to the carrier's ruling through `q`,
    /// inside which the face lies between its two rulings: the radius the
    /// stand-in answers for. The fan's own chords stand `1.01·ℓ` off, so
    /// the cap moves where a crossing is confirmed by a hundredth of the
    /// lever on a cylinder and by the cone's shortfall on a cone; it is
    /// kept as the honest radius, not for a verdict it changes.
    /// The argument is `crates/topo/README.md`'s (tier 3′, the chord
    /// reading); it needs every other sheet of the edge outside the lens
    /// between the arc and the chord, which [`chords_clear`] reads before
    /// it hands the stand-in out, and a cone's apex outside the edge.
    ///
    /// A face on another carrier, an edge off the carrier's ruling
    /// through `p`, or a cone's apex decidedly inside the edge, is
    /// [`crate::CurvedUnread::Unreadable`]; a reading in band, or an arc decided
    /// to cross the plane short of `q`, [`TouchUnread::InBand`]; the arc
    /// lying in the plane to `q`, [`TouchUnread::Degenerate`]; a lever
    /// that is not a positive number, [`TouchUnread::ChordScale`].
    pub(crate) fn chord(
        face: &Ruled<T>,
        p: Point3<T>,
        plane: Vec3<T>,
        band: Band,
    ) -> Result<RuledChord<T>, TouchUnread> {
        use Sign::{Negative, Positive, Zero};
        let apex = match face.surface {
            geom::Surface::Cylinder { .. } => None,
            geom::Surface::Cone { frame, .. } => {
                let apex = frame.origin();
                Some(apex)
            }
            _ => return Err(TouchUnread::Curved(CurvedUnread::Unreadable)),
        };
        let line = face
            .surface
            .axis_line()
            .ok_or(TouchUnread::Curved(CurvedUnread::Unreadable))?;
        let (centre, axis) = (line.foot(p), line.dir);
        let (along, m0) = (face.along, face.outward);
        let radial = p - centre;
        let rho = radial.norm();
        let lever = face.clear.min(rho) * T::from_f64(0.5);
        if !geom_core::is_finite_length(lever) || geom_core::is_zero_length(lever, lever) {
            return Err(TouchUnread::ChordScale);
        }
        let unit = |v: Vec3<T>| v.normalize();
        let off = |v: Vec3<T>, w: Vec3<T>| v - w * w.dot(v);
        // Into the face, square to the edge: the half-plane left of
        // `along` about the outward normal ([`fan`]).
        let h = unit(off(m0.cross(along), along));
        // The parallel circle's tangent at `p`, turned as `h`: square to
        // the axis and the radius, so to the carrier's ruling through `p`.
        let around = unit(off(off(h, axis.get()), unit(radial)));
        for end in face.ends {
            let on_plane = metric::sign_as(LINK_PLANE, Distance::of(end, p, m0), band);
            let on_ruling = metric::sign_as(LINK_WEDGE, Distance::of(end, p, around), band);
            match (on_plane, on_ruling) {
                (Some(Zero), Some(Zero)) => {}
                (None, _) | (_, None) => return Err(TouchUnread::InBand),
                _ => return Err(TouchUnread::Curved(CurvedUnread::Unreadable)),
            }
        }
        // A cone's sections along the edge are one another scaled about
        // its apex, which holds only while the apex lies off the edge: on
        // or past one of its ends.
        if let Some(apex) = apex {
            let [a, b] = face.ends;
            let d = UnitVec3::squared(b - a);
            // `Ray::ahead`'s decision, read through the touch door ([`ahead`]).
            let past = |from: Point3<T>, dir: UnitVec3<T>| {
                metric::ray_ahead(LINK_AHEAD, apex, from, dir, band)
            };
            match (past(b, d), past(a, -d)) {
                (Some(Positive | Zero), _) | (_, Some(Positive | Zero)) => {}
                (None, _) | (_, None) => return Err(TouchUnread::InBand),
                _ => return Err(TouchUnread::Curved(CurvedUnread::Unreadable)),
            }
        }
        // The parallel circle's point at chord `lever` from `p`: it rises
        // `lever²/2ρ` toward the axis, read off `p` rather than the axis.
        let half = lever / (rho * T::from_f64(2.0));
        let bend = centre - p;
        let q = p
            + bend * (half.powi(2) * T::from_f64(2.0))
            + around * (lever * (T::one() - half.powi(2)).sqrt());
        let side = |x: Point3<T>| metric::sign_as(LINK_PLANE, Distance::of(x, p, plane), band);
        match (side(p + h * lever), side(q)) {
            (Some(a @ (Positive | Negative)), Some(b)) if a == b => {}
            (Some(Zero), Some(Positive | Negative)) => {}
            (Some(Zero), Some(Zero)) => return Err(TouchUnread::Degenerate),
            _ => return Err(TouchUnread::InBand),
        }
        let u = unit(off(q - p, along));
        let outward = unit(off(off(m0, u), along));
        let inward = [unit(off(off(bend, along), h)), unit(off(h, u))];
        let next = match apex {
            Some(apex) => unit(q - apex),
            None => axis.get(),
        };
        let ball = off(q - p, next).norm();
        Ok(RuledChord {
            sector: Self {
                sector: Sector {
                    outward,
                    apex: p,
                    wedges: fan(p, outward, along, lever, true),
                    closed: false,
                },
                face: LinkFace {
                    surface: face.surface.clone(),
                    sense: face.sense,
                    clear: Some(ball),
                    tangent: None,
                },
            },
            bounds: [h, u],
            inward,
            lever,
        })
    }
}

impl<T: Decide> RuledChord<T> {
    /// Whether the unit direction `d`, square to the edge, lies
    /// decidedly outside the lens: behind one of its two planes.
    fn leaves(&self, p: Point3<T>, d: Vec3<T>, band: Band) -> Result<(), TouchUnread> {
        let x = p + d * self.lever;
        let mut in_band = false;
        for n in self.inward {
            match metric::sign_as(LINK_PLANE, Distance::of(x, p, n), band) {
                Some(Sign::Negative) => return Ok(()),
                Some(_) => {}
                None => in_band = true,
            }
        }
        Err(if in_band {
            TouchUnread::InBand
        } else {
            TouchUnread::Curved(CurvedUnread::Unreadable)
        })
    }
}

/// **The chords' stand-ins, once no other sheet of the edge enters a
/// chord's lens** ([`FaceSector::chord`]): every unit direction in
/// `others` (a planar face's, square to the edge, into it, one per pass)
/// and every other chord's two bounds read decidedly outside each
/// chord's lens, so the lenses meet no other face of the edge, nor one
/// another. The one way a chord's sector leaves this module. A direction
/// inside a lens or on its bound (a sheet that the chord would cross, or
/// one tangent to the face) is [`crate::CurvedUnread::Unreadable`]; a reading in
/// band, [`TouchUnread::InBand`].
pub(crate) fn chords_clear<T: Decide>(
    p: Point3<T>,
    chords: Vec<RuledChord<T>>,
    others: &[Vec3<T>],
    band: Band,
) -> Result<Vec<FaceSector<T>>, TouchUnread> {
    for (i, c) in chords.iter().enumerate() {
        let theirs = chords
            .iter()
            .enumerate()
            .filter(|&(j, _)| j != i)
            .flat_map(|(_, o)| o.bounds);
        for d in others.iter().copied().chain(theirs) {
            c.leaves(p, d, band)?;
        }
    }
    Ok(chords.into_iter().map(|c| c.sector).collect())
}

/// The fan about `p` normal to `outward` whose every chord stands past
/// `reach`: eight wedges of an eighth of a turn counterclockwise about it
/// from the in-plane unit `a`, or, for a `half`, the four left of `a`.
/// A chord of a wedge of half-angle `θ` stands `cos θ` of the rim's
/// radius off `p`, so the rim is `reach / cos θ`, with a hundredth to
/// spare for the rounding of `reach` and of the turns.
fn fan<T: Real>(
    p: Point3<T>,
    outward: Vec3<T>,
    a: Vec3<T>,
    reach: T,
    half: bool,
) -> Vec<Segment<T>> {
    // Each wedge's half-angle is π/8 ([`octagon`]): the rim's factor
    // changes with its turns.
    let radius = reach * T::from_f64(1.01) / T::from_f64(core::f64::consts::FRAC_PI_8).cos();
    octagon(outward, a, half, |t| p + t * radius)
}

/// **How far `p` stands from the edge of half-edge `he`, at least**, in
/// metres: a line's distance from its segment, another curve's from its
/// whole carrier ([`geom::Curve3::clearance`]). [`crate::CurvedUnread::Unreadable`]
/// for a spline, which has no closed-form bound, or an edge with no
/// certified curve; [`TouchUnread::Corrupt`] where it does not read.
pub(crate) fn clearance<T: Decide>(
    body: &Body<T>,
    he: crate::entity::HalfEdgeKey,
    p: Point3<T>,
) -> Result<T, TouchUnread> {
    let half = body.half_edges.get(he).ok_or(TouchUnread::Corrupt)?;
    let curve = body
        .linked_edge(half.edge, crate::entity::EntityId::HalfEdge(he), "edge")
        .certified()
        .ok_or(TouchUnread::Curved(CurvedUnread::Unreadable))?;
    if !curve.carrier().is_curved() {
        let end = body.half_edge_end(he).ok_or(TouchUnread::Corrupt)?;
        return Ok(to_segment(
            p,
            (position(body, half.start)?, position(body, end)?),
        ));
    }
    curve
        .carrier()
        .clearance(p)
        .ok_or(TouchUnread::Curved(CurvedUnread::Unreadable))
}

impl<T: Decide> Link<T> {
    /// **The link at vertex `v` of `body`**: every face around the
    /// vertex, a sector at each place its loops pass through `v`.
    ///
    /// # Errors
    ///
    /// The [`TouchUnread`] a sector's build refused with: a curved face
    /// or edge at the vertex is [`crate::CurvedUnread::Unreadable`].
    pub fn at_point(body: &Body<T>, v: VertexKey, band: Band) -> Result<Self, TouchUnread>
    where
        T: geom_brep::ScalarLanes,
    {
        let p = position(body, v)?;
        let mut sectors = Vec::new();
        for f in body.faces_of_vertex(v).ok_or(TouchUnread::Corrupt)? {
            sectors.extend(FaceSector::of_body_face(
                body,
                f,
                p,
                &[Hold::Corner(v)],
                band,
            )?);
        }
        Self::of(p, sectors)?.closed(band)
    }

    /// **The link at a point `p` inside the line edge `e` of `body`**:
    /// the edge's two faces, each a half-plane about the edge's line.
    /// `p` is the caller's to place strictly inside the edge.
    ///
    /// # Errors
    ///
    /// As [`Link::at_point`]; an edge that is not a line is
    /// [`crate::CurvedUnread::Unreadable`].
    pub fn on_edge(
        body: &Body<T>,
        e: EdgeKey,
        p: Point3<T>,
        band: Band,
    ) -> Result<Self, TouchUnread>
    where
        T: geom_brep::ScalarLanes,
    {
        if !crate::census::edge_is_line(body, e) {
            return Err(TouchUnread::Curved(CurvedUnread::Unreadable));
        }
        let he = body.edges.get(e).ok_or(TouchUnread::Corrupt)?.he_plus;
        let v0 = body.half_edges.get(he).ok_or(TouchUnread::Corrupt)?.start;
        let v1 = body.half_edge_end(he).ok_or(TouchUnread::Corrupt)?;
        let (f_plus, f_minus) = crate::readback::edge_sides(body, e)
            .map_err(|_| TouchUnread::Corrupt)?
            .faces();
        let mut keys = vec![f_plus];
        if f_minus != f_plus {
            keys.push(f_minus);
        }
        let mut sectors = Vec::new();
        for f in keys {
            sectors.extend(FaceSector::of_body_face(
                body,
                f,
                p,
                &[Hold::Edge(v0, v1)],
                band,
            )?);
        }
        Self::of(p, sectors)?.closed(band)
    }

    /// **The link at a point `p` inside the planar face `f` of `body`**:
    /// that face, a closed disc about `p`. `p` is the caller's to place
    /// strictly inside the face.
    ///
    /// # Errors
    ///
    /// As [`Link::at_point`].
    pub fn in_face(
        body: &Body<T>,
        f: FaceKey,
        p: Point3<T>,
        band: Band,
    ) -> Result<Self, TouchUnread>
    where
        T: geom_brep::ScalarLanes,
    {
        Self::of(
            p,
            FaceSector::of_body_face(body, f, p, &[Hold::Inside], band)?,
        )?
        .closed(band)
    }

    /// The link where its cone closes ([`Cone::held_closed`]).
    fn closed(self, band: Band) -> Result<Self, TouchUnread> {
        self.cone.held_closed(Reading {
            band,
            slack: None,
            own: false,
        })?;
        Ok(self)
    }

    /// The point the link is about.
    pub fn point(&self) -> Point3<T> {
        self.cone.p
    }

    /// **Where the direction to `q` lies against the link's material**
    /// ([`Cone::reads_over`] on `band` alone); `None` where a reading it
    /// needs is in band.
    pub fn reads(&self, q: Point3<T>, band: Band) -> Option<Material> {
        self.cone.reads_over(
            q,
            Reading {
                band,
                slack: None,
                own: false,
            },
        )
    }

    /// **`q`'s signed distance from the cone's boundary**, in metres:
    /// negative where the parity reading says In, the distance itself
    /// where it says Out or On. The cone is the link's sectors carried
    /// out from their apexes without end, so this is a statement about
    /// the material near the point carried out, not about the faces' far
    /// extent.
    ///
    /// The distance is a closed form over the sectors
    /// ([`Link::distance`]), and the sign is the parity reading's, with a
    /// plane read in band outside its sector read as off it
    /// ([`Cone::reads_over`]). Where the parity reading is in band but `q`
    /// lies on a sector within the band ([`Link::touches`]), membership
    /// does not matter at the band's resolution: a point scalar reads the
    /// distance, and an enclosure reads both signs of it.
    ///
    /// # Errors
    ///
    /// Where the parity reading is in band and `q` stands off every
    /// sector, so its magnitude is definite and its sign is not:
    /// [`LinkRefusal::Undecided`] with the reading that was in band, or
    /// [`LinkRefusal::Unread`] where none of `q`'s own readings was.
    pub fn offset(&self, q: Point3<T>, band: Band) -> Result<T, LinkRefusal> {
        let rd = Reading {
            band,
            slack: None,
            own: true,
        };
        match self.reading(q, rd)? {
            (d, Some(true)) => Ok(-d),
            (d, _) => Ok(d),
        }
    }

    /// `q`'s distance from the boundary and whether the material holds
    /// it: `Some(true)` In, `Some(false)` Out or On, `None` where `q`
    /// lies on a sector within the band (the distance then the reading
    /// at the band's resolution, [`Link::offset`]).
    fn reading(&self, q: Point3<T>, rd: Reading<T>) -> Result<(T, Option<bool>), LinkRefusal> {
        let d = self
            .distance(q, rd)
            .ok_or(LinkRefusal::Unread(TouchUnread::Corrupt))?;
        match self.cone.reads_over(q, rd) {
            Some(Material::In) => Ok((d, Some(true))),
            Some(Material::Out | Material::On(_)) => Ok((d, Some(false))),
            Some(Material::Boundary) | None if self.touches(q, rd) => Ok((either(d, -d), None)),
            Some(Material::Boundary) | None => Err(self.refusal(q, rd)),
        }
    }

    /// Why `q`'s parity reading refused: the first of its plane readings,
    /// then of its sector-bound readings, that is in band.
    fn refusal(&self, q: Point3<T>, rd: Reading<T>) -> LinkRefusal {
        let planes = self
            .cone
            .sectors
            .iter()
            .map(|s| Distance::of(q, self.cone.p, s.outward));
        let bounds = self.cone.sectors.iter().flat_map(|s| {
            s.bounds()
                .into_iter()
                .flatten()
                .map(move |r| Distance::of(q, s.apex, s.outward.cross((r - s.apex).normalize())))
        });
        planes
            .map(|d| metric::why_as(LINK_PLANE, d, rd.band))
            .chain(bounds.map(|d| metric::why_as(LINK_WEDGE, d, rd.band)))
            .find_map(|why| why)
            .map_or(
                LinkRefusal::Unread(TouchUnread::InBand),
                LinkRefusal::Undecided,
            )
    }

    /// **The lowest [`Link::offset`] along the segment `x0`–`x1`**, over
    /// a finite closed-form candidate set, with no sampling.
    ///
    /// Along the segment, `x(t) = x0 + t·(x1 − x0)`, the distance from
    /// the boundary is the least of the distances from the cone's
    /// wedges, each convex. Each wedge's distance is in turn the least
    /// of its pieces' (its plane where `x` stands over it, its two rays'
    /// lines ahead of the apex, the apex behind them), each squared a
    /// quadratic in `t`, and it is C1, so where two pieces of ONE wedge
    /// meet nothing turns. Off the material the offset is the distance,
    /// lowest at an end, at a piece's nearest point (a plane's nearest
    /// is its crossing) or where the boundary is met; in it the offset
    /// is minus the distance, lowest at an end or where two wedges stand
    /// equally far. So the candidates are:
    /// - the ends, and each piece's nearest point;
    /// - where two planes stand equally far, the two roots of their
    ///   offsets equal and opposed;
    /// - where a ray and a plane it does not lie in, or two rays, stand
    ///   equally far, every root in `[0, 1]` of their squared distances
    ///   equated, each in both of its forms so that one is stable.
    ///
    /// Two pieces of one wedge are never paired: the apex with anything
    /// (it is a point of every wedge, and nearer than none of them), and
    /// a plane with a ray lying in it. Their squared distances differ by
    /// a square, so the pair's root is double, and only rounding would
    /// read it ([`on_ray`] and the plane reading decide what lies in
    /// what; a ray two sectors share is one piece).
    ///
    /// Every candidate is a real point of the segment, read in full by
    /// [`Link::reading`], so the least value read is a value the segment
    /// takes, and no candidate the minimum is not at can pull it down.
    /// A candidate whose parity refuses takes the membership of a read
    /// candidate inside the ball its distance clears (nothing of the
    /// boundary is in it), read through the door as the read point's
    /// signed distance from the ball's sphere; it refuses the
    /// segment only where no read candidate is that near.
    ///
    /// Its cost is quadratic in the link's pieces, the ties being pairs:
    /// tens of microseconds over two sectors, about half a millisecond
    /// over seven (release, random segments). No row holds that, since a
    /// timing row flakes; a link is read at one cell, whose faces are few.
    ///
    /// # Errors
    ///
    /// A candidate's refusal of [`Link::offset`] that no nearer reading
    /// settles, or a link with no wedge.
    pub fn lowest_on(
        &self,
        (x0, x1): (Point3<T>, Point3<T>),
        band: Band,
    ) -> Result<T, LinkRefusal> {
        let e = x1 - x0;
        let two = T::from_f64(2.0);
        let rd = Reading {
            band,
            slack: None,
            own: true,
        };
        // A ray's real points read against one another drawn in.
        let drawn = Reading { own: false, ..rd };
        // Whether a reading joins two points: decided within the band's
        // zero, or, for a segment of points, in band (rounding cannot part
        // what the band does not). An enclosure read in band stands for
        // points the band does not join, so it joins nothing.
        let point = [x0.x, x0.y, x0.z, x1.x, x1.y, x1.z]
            .iter()
            .all(|v| v.point_value().is_some());
        let joined = |d: Distance<T>| joins(d, point, band);
        // Each piece's squared distance from x(t), as [t², t, 1]
        // coefficients.
        let w = x0 - self.cone.p;
        let apex = [e.norm_squared(), two * w.dot(e), w.norm_squared()];
        // Each plane's offset from x(t), as [t, 1], and where the
        // segment's line meets it within the band.
        let mut planes: Vec<([T; 2], Option<Point3<T>>)> = Vec::new();
        // Each ray's line, the planes it lies in, and where the segment's
        // line meets it within the band.
        let mut rays: Vec<RayPiece<T>> = Vec::new();
        // The point of the segment at `t`, where it meets the piece whose
        // nearest point to it `foot` gives within the band; `None` where
        // it stands decidedly off.
        let meets = |t: T, foot: &dyn Fn(Point3<T>) -> Point3<T>| {
            let x = x0 + e * t.max(T::zero()).min(T::one());
            on_foot(x, foot(x), point, band).then_some(x)
        };
        // Each ray once: an edge's ray is a bound of both its faces'
        // sectors.
        let mut kept: Vec<(Point3<T>, Vec3<T>, Point3<T>)> = Vec::new();
        for s in &self.cone.sectors {
            let w = x0 - s.apex;
            let (o1, o0) = (s.outward.dot(e), s.outward.dot(w));
            let foot = |x: Point3<T>| x - s.outward * s.outward.dot(x - s.apex);
            planes.push(([o1, o0], meets(-o0 / o1, &foot)));
            let last = s.wedges.len().saturating_sub(1);
            for (k, &(a, b)) in s.wedges.iter().enumerate() {
                let ends = if k == last { vec![a, b] } else { vec![a] };
                for r in ends {
                    if kept.iter().any(|&(c, m, q)| on_ray(c, m, q, r, drawn)) {
                        continue;
                    }
                    kept.push((s.apex, s.outward, r));
                    let lies_in = self
                        .cone
                        .sectors
                        .iter()
                        .enumerate()
                        .filter(|(_, t)| {
                            metric::sign_over(LINK_PLANE, Distance::of(r, t.apex, t.outward), rd)
                                == Some(Sign::Zero)
                        })
                        .map(|(j, _)| j)
                        .collect();
                    let u = UnitVec3::squared(r - s.apex);
                    let (wp, ep) = (w - u.get() * u.get().dot(w), e - u.get() * u.get().dot(e));
                    let f = [ep.norm_squared(), two * wp.dot(ep), wp.norm_squared()];
                    let ruling = geom::Line {
                        origin: s.apex,
                        dir: u,
                    };
                    let foot = |x: Point3<T>| ruling.foot(x);
                    rays.push((f, lies_in, meets(-f[1] / (two * f[0]), &foot)));
                }
            }
        }
        let squared = |[o1, o0]: [T; 2]| [o1.powi(2), two * o0 * o1, o0.powi(2)];
        // Two pieces the segment's line meets at one point, within the
        // band's zero, tie only there: a double root already a candidate
        // (where each meets it), which rounding would scatter about it.
        // Only what `joined` joins is pruned.
        let apart = |x: Option<Point3<T>>, y: Option<Point3<T>>| match (x, y) {
            (Some(x), Some(y)) => !joined(Distance::apart(x, y)),
            _ => true,
        };
        let mut ts = vec![T::zero(), T::one(), -apex[1] / (two * apex[0])];
        for &([o1, o0], _) in &planes {
            ts.push(-o0 / o1);
        }
        for (f, _, _) in &rays {
            ts.push(-f[1] / (two * f[0]));
        }
        for (i, &([a1, a0], _)) in planes.iter().enumerate() {
            for &([b1, b0], _) in &planes[i + 1..] {
                ts.extend([-(a0 - b0) / (a1 - b1), -(a0 + b0) / (a1 + b1)]);
            }
        }
        let mut quadratics: Vec<([T; 3], [T; 3])> = Vec::new();
        for (j, &(plane, at)) in planes.iter().enumerate() {
            for (f, lies_in, meets) in &rays {
                if !lies_in.contains(&j) && apart(at, *meets) {
                    quadratics.push((squared(plane), *f));
                }
            }
        }
        for (i, (f, _, x)) in rays.iter().enumerate() {
            for (g, _, y) in &rays[i + 1..] {
                if apart(*x, *y) {
                    quadratics.push((*f, *g));
                }
            }
        }
        for (f, g) in quadratics {
            let (a, b, c) = (f[0] - g[0], f[1] - g[1], f[2] - g[2]);
            let r = (b.powi(2) - T::from_f64(4.0) * a * c).max(T::zero()).sqrt();
            let roots = [(-b + r) / (two * a), (-b - r) / (two * a)];
            // Two roots within the band's zero of each other along the
            // segment, decided, are one double root, taken in closed form:
            // its square root is all rounding, and so is its derivative.
            let at = |t: T| x0 + e * t.max(T::zero()).min(T::one());
            let twin = roots.iter().all(|t| !t.is_poison() && t.is_bounded())
                && joined(Distance::apart(at(roots[0]), at(roots[1])));
            if twin {
                ts.push(-b / (two * a));
            } else {
                ts.extend(roots);
                ts.extend([two * c / (-b + r), two * c / (-b - r)]);
            }
        }
        let mut read: Vec<(Point3<T>, T, Option<bool>)> = Vec::new();
        let mut refused: Vec<(Point3<T>, T, LinkRefusal)> = Vec::new();
        for t in ts {
            if t.is_poison() || !t.is_bounded() {
                continue;
            }
            // Where the least is, is structure: a point scalar reads the
            // candidate as the point it is, so a derivative of the least
            // is the offset's at that point (the envelope's), not the
            // root formula's, which a near-double root or a
            // near-degenerate denominator blows up. An enclosure keeps
            // every point it stands for.
            let t = t.point_value().map_or(t, T::from_computed);
            let x = x0 + e * t.max(T::zero()).min(T::one());
            match self.reading(x, rd) {
                Ok((d, Some(true))) => read.push((x, -d, Some(true))),
                Ok((d, held)) => read.push((x, d, held)),
                Err(why) => refused.push((
                    x,
                    self.distance(x, rd)
                        .ok_or(LinkRefusal::Unread(TouchUnread::Corrupt))?,
                    why,
                )),
            }
        }
        for (x, d, why) in refused {
            let held = read.iter().find_map(|&(y, _, held)| {
                let ball = Round::sphere(x, d, true);
                let inside = Distance::at(&ball, y)
                    .and_then(|o| metric::sign_as(LINK_BALL, o, band))
                    == Some(Sign::Negative);
                if inside { held } else { None }
            });
            match held {
                Some(true) => read.push((x, -d, held)),
                Some(false) => read.push((x, d, held)),
                None => return Err(why),
            }
        }
        read.into_iter()
            .map(|(_, v, _)| v)
            .reduce(T::min)
            .ok_or(LinkRefusal::Unread(TouchUnread::Corrupt))
    }

    /// **`q`'s distance from the cone's boundary**: the least, over every
    /// wedge of every sector, of `q`'s distance from the wedge
    /// ([`Link::wedge`]). `None` for a link with no wedge.
    fn distance(&self, q: Point3<T>, rd: Reading<T>) -> Option<T> {
        self.cone
            .sectors
            .iter()
            .flat_map(|s| s.wedges.iter().map(move |&w| self.wedge(s, w, q, rd).0))
            .reduce(T::min)
    }

    /// **`q`'s distance from the wedge `(c, a, b)` of sector `s`**, and
    /// which of its pieces is nearest: the plane (`Some(true)`), its two
    /// closed rays (`Some(false)`), or either within the band (`None`).
    ///
    /// A wedge is convex: where `q` stands over it (left of its ray `a`,
    /// right of its ray `b`, about its outward normal) its nearest point is
    /// the foot on its plane, and elsewhere a point of its two closed rays.
    /// Which side of a ray `q` stands on is read at `q`'s own distance
    /// through the door (`LINK_WEDGE`). Read in band, `q` stands within
    /// the band of the ray's line; where it stands decidedly behind the
    /// apex along the ray (`LINK_AHEAD`) it is beyond the wedge, which lies
    /// under half a turn ahead, and otherwise it stands within the band of
    /// the ray itself, where the two branches differ by at most the band: a
    /// point scalar takes the plane, and an enclosure takes both
    /// ([`either`]). The plane is taken outright in every tie, so a
    /// derivative at contact is a face's one-sided one.
    fn wedge(
        &self,
        s: &Sector<T>,
        (a, b): Segment<T>,
        q: Point3<T>,
        rd: Reading<T>,
    ) -> (T, Option<bool>) {
        let (c, m) = (s.apex, s.outward);
        let ray = |r: Point3<T>| {
            let ray = geom::Line {
                origin: c,
                dir: UnitVec3::squared(r - c),
            };
            (q - ray.foot_from(q, T::zero())).norm()
        };
        let side = |r: Point3<T>, inner: Sign| match wedge_side(c, m, r, q, rd) {
            Some(Sign::Zero) | None => match ahead(c, r, q, rd) {
                Some(Sign::Negative) => Some(false),
                _ => None,
            },
            Some(sign) => Some(sign == inner),
        };
        let rays = ray(a).min(ray(b));
        let plane = m.dot(q - c).abs();
        match (side(a, Sign::Positive), side(b, Sign::Negative)) {
            (Some(false), _) | (_, Some(false)) => (rays, Some(false)),
            (Some(true), Some(true)) => (plane, Some(true)),
            _ => (either(plane, rays), None),
        }
    }

    /// **Whether `q` stands within the band of the cone's boundary**: of
    /// a wedge's plane where it stands over the wedge or within the band
    /// of its ray (`LINK_PLANE`), or of one of its closed rays, read as
    /// `q`'s distance from the ray's nearest point to it (`LINK_TIE`; `q`
    /// on the ray reads zero, near). A distance, not a place: a
    /// wedge thinner than the band leaves `q`'s place in its face
    /// undecided however far off it `q` stands.
    fn touches(&self, q: Point3<T>, rd: Reading<T>) -> bool {
        let near_as = |d: Distance<T>, name| {
            !matches!(
                metric::sign_as(name, d, rd.band),
                Some(Sign::Positive | Sign::Negative)
            )
        };
        self.cone.sectors.iter().any(|s| {
            s.wedges.iter().any(|&(a, b)| {
                let plane = self.wedge(s, (a, b), q, rd).1 != Some(false)
                    && near_as(Distance::of(q, s.apex, s.outward), LINK_PLANE);
                plane
                    || [a, b].into_iter().any(|r| {
                        !matches!(
                            off_ray(q, s.apex, r, rd.band),
                            Some(Sign::Positive | Sign::Negative)
                        )
                    })
            })
        })
    }
}

/// **Whether a reading joins two points** ([`Link::lowest_on`]'s ties,
/// `LINK_TIE`): decided within the band's zero, or, for a segment of
/// points (`point`), in band, since rounding cannot part what the band
/// does not. An enclosure read in band stands for points the band does
/// not join, so it joins nothing.
fn joins<T: Decide>(d: Distance<T>, point: bool, band: Band) -> bool {
    match metric::sign_as(LINK_TIE, d, band) {
        Some(Sign::Zero) => true,
        None => point,
        Some(_) => false,
    }
}

/// **Whether the point `x` of a segment stands on its foot `f` on a
/// piece** ([`Link::lowest_on`]'s `meets`): their distance apart,
/// [`joins`]. A norm, so `x` on `f` reads `0`, joined.
fn on_foot<T: Decide>(x: Point3<T>, f: Point3<T>, point: bool, band: Band) -> bool {
    joins(Distance::apart(x, f), point, band)
}

/// **`q`'s distance from the closed ray from `apex` through `r`**
/// ([`Link::touches`]' tie, `LINK_TIE`): its distance apart from its
/// foot on the ray. A norm, so `q` on the ray reads Zero.
fn off_ray<T: Decide>(q: Point3<T>, apex: Point3<T>, r: Point3<T>, band: Band) -> Option<Sign> {
    let ray = geom::Line {
        origin: apex,
        dir: UnitVec3::squared(r - apex),
    };
    metric::sign_as(
        LINK_TIE,
        Distance::apart(q, ray.foot_from(q, T::zero())),
        band,
    )
}

/// A ray's line as [`Link::lowest_on`] reads it along a segment: its
/// squared distance's `[t², t, 1]` coefficients, the sectors whose planes
/// hold it, and where the segment's line meets it within the band.
type RayPiece<T> = ([T; 3], Vec<usize>, Option<Point3<T>>);

/// **`lo` and `hi` taken together**: their hull where the scalar holds
/// an enclosure, and `lo` where it holds a point, the caller passing as
/// `lo` the branch a point reads (one within the band of the other).
fn either<T: Decide>(lo: T, hi: T) -> T {
    let both = lo.enclosure_hull(hi);
    if both.is_poison() && !hi.is_poison() {
        lo
    } else {
        both
    }
}

/// **Why a link's reading of a point refused**.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LinkRefusal {
    /// The link refused for a reason it names.
    Unread(TouchUnread),
    /// A reading of the point was in band: the escalation, unaltered.
    Undecided(Indeterminate),
}

impl From<TouchUnread> for LinkRefusal {
    fn from(why: TouchUnread) -> Self {
        Self::Unread(why)
    }
}

/// **A sphere or cylinder face's material, read by its carrier**: the
/// side of the carrier the material is on. A point's offset from it is
/// its signed distance from the carrier, positive away from the
/// material ([`Round::offset`]), which is a face's reading of a vertex
/// or an edge in `Gap` and of another solid's link at a touch inside the
/// face in the census ([`rest::by_round`]).
#[derive(Clone, Copy, Debug)]
pub struct Round<T: Real> {
    at: Axis<T>,
    radius: T,
    /// The material lies on the centre's side: a ball or a pin, not a
    /// socket or a bore.
    convex: bool,
}

/// **One solid's material at a touch point**, as the census reads it:
/// its link there, or, where the point lies strictly inside one sphere or
/// cylinder face of the solid and nothing else of it, that face's
/// material and the face's reach about the point ([`rest::meet`]).
pub(crate) enum Germ<T: Decide> {
    Link(Link<T>),
    Round {
        round: Round<T>,
        /// A lower bound on the face's reach about the point: how far its
        /// carrier is its material.
        reach: T,
    },
}

/// **A point exactly on a round carrier's axis, or at its centre, that
/// the scalar moves**: the distance from the axis has a corner there and
/// no derivative, so no value with one is minted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AtTheAxis;

impl<T: Decide> Germ<T> {
    /// The touch point a link is about; `None` for a round face, which
    /// holds no point of its own.
    pub(crate) fn point(&self) -> Option<Point3<T>> {
        match self {
            Self::Link(link) => Some(link.cone.p),
            Self::Round { .. } => None,
        }
    }
}

/// What a [`Round`]'s carrier is round about.
#[derive(Clone, Copy, Debug)]
enum Axis<T: Real> {
    Centre(Point3<T>),
    Line(geom::Line<T>),
}

impl<T: Decide> Round<T> {
    /// The material of a face on `surface` with `Face::sense` `sense`;
    /// `None` off a sphere or a cylinder.
    pub fn of(surface: &geom::Surface<T>, sense: bool) -> Option<Self> {
        match *surface {
            geom::Surface::Sphere { frame, radius, .. } => {
                let center = frame.origin();
                Some(Self::sphere(center, radius.get(), sense))
            }
            geom::Surface::Cylinder { frame, radius, .. } => {
                let (origin, axis) = (frame.origin(), frame.axis_unit());
                Some(Self::cylinder(
                    geom::Line { origin, dir: axis },
                    radius.get(),
                    sense,
                ))
            }
            _ => None,
        }
    }

    /// A sphere's material, `convex` a ball's.
    pub fn sphere(center: Point3<T>, radius: T, convex: bool) -> Self {
        Self {
            at: Axis::Centre(center),
            radius,
            convex,
        }
    }

    /// A cylinder's material about the line `axis`, its direction
    /// normalised here, `convex` a pin's.
    pub fn cylinder(axis: geom::Line<T>, radius: T, convex: bool) -> Self {
        Self {
            at: Axis::Line(axis),
            radius,
            convex,
        }
    }

    /// The carrier's radius.
    pub fn radius(&self) -> T {
        self.radius
    }

    /// Whether the material lies on the centre's side: a ball's or a
    /// pin's, not a socket's or a bore's.
    pub fn convex(&self) -> bool {
        self.convex
    }

    /// `v`'s part off the axis: all of it about a centre, its part
    /// normal to the axis about a line.
    fn across(&self, v: Vec3<T>) -> Vec3<T> {
        match self.at {
            Axis::Centre(_) => v,
            Axis::Line(geom::Line { dir: axis, .. }) => v - axis.get() * axis.get().dot(v),
        }
    }

    /// `q` less the centre, or less the axis's origin.
    fn off_centre(&self, q: Point3<T>) -> Vec3<T> {
        match self.at {
            Axis::Centre(c) | Axis::Line(geom::Line { origin: c, .. }) => q - c,
        }
    }

    /// **`q`'s signed distance from the carrier**, in metres, positive
    /// away from the material: out of a ball or a pin, into a socket's
    /// or a bore's hollow.
    ///
    /// # Errors
    ///
    /// [`AtTheAxis`] where `q` is exactly on the axis or at the centre
    /// and the scalar moves it ([`Round::reach_from_axis`]).
    pub fn offset(&self, q: Point3<T>) -> Result<T, AtTheAxis> {
        let d = self.reach_from_axis(self.across(self.off_centre(q)))? - self.radius;
        Ok(if self.convex { d } else { -d })
    }

    /// **`v`'s length, `v` a point's part off the axis.** Where `v` is
    /// exactly zero the length has a corner, so its derivative is read
    /// as structure: zero where every component is a plain constant
    /// (the point does not move, and the radius alone may), and
    /// [`AtTheAxis`] where a component carries a derivative or a symbol
    /// (the point moves across the axis, where the length has none).
    /// Elsewhere it is the norm.
    fn reach_from_axis(&self, v: Vec3<T>) -> Result<T, AtTheAxis> {
        let parts = [v.x, v.y, v.z];
        if !parts.iter().all(|c| c.point_value() == Some(0.0)) {
            return Ok(v.norm());
        }
        if parts.iter().all(|c| c.plain_constant() == Some(0.0)) {
            Ok(T::zero())
        } else {
            Err(AtTheAxis)
        }
    }

    /// The outward unit normal at `p`, a point of the carrier.
    fn outward(&self, p: Point3<T>) -> Vec3<T> {
        let n = self.across(self.off_centre(p)).normalize();
        if self.convex { n } else { -n }
    }

    /// **The lowest [`Round::offset`] along the segment `x0`–`x1`**, in
    /// closed form. Along the segment the distance from the axis is the
    /// square root of a convex quadratic, so the offset is convex for a
    /// ball or a pin and concave for a socket or a bore. The candidates
    /// are the two ends, which hold a concave least, and the quadratic's
    /// least held to the segment, which holds a convex one; every
    /// candidate is a real point of the segment, so the least read is a
    /// value the segment takes. A segment along a cylinder's axis has no
    /// least: its offset is constant, and an enclosure reads it over the
    /// whole segment.
    ///
    /// # Errors
    ///
    /// [`AtTheAxis`] where a candidate is ([`Round::offset`]).
    pub fn lowest_on(&self, (x0, x1): (Point3<T>, Point3<T>)) -> Result<T, AtTheAxis> {
        let e = x1 - x0;
        let (w, u) = (self.across(self.off_centre(x0)), self.across(e));
        let ends = self.offset(x0)?.min(self.offset(x1)?);
        let t = -w.dot(u) / u.dot(u);
        // Where the least is, is structure, as in [`Link::lowest_on`]: a
        // point scalar reads it as the point it is, and an enclosure
        // with no bounded least reads every point of the segment.
        let t = if t.is_poison() || !t.is_bounded() {
            T::zero().enclosure_hull(T::one())
        } else {
            t.point_value().map_or(t, T::from_computed)
        };
        if t.is_poison() {
            return Ok(ends);
        }
        Ok(ends.min(self.offset(x0 + e * t.max(T::zero()).min(T::one()))?))
    }
}

/// **The one door a rest comes through.** [`Rest`](rest::Rest) has a
/// private field and is neither `Copy` nor `Clone`, so nothing outside
/// this module can build one or replay one: a rest exists only where
/// [`judge`](rest::judge) ran the readings over two links, or
/// [`one_material`](rest::one_material) over one, and they held, once.
pub(crate) mod rest {
    use super::{
        Band, Cone, Decide, Link, Material, Place, Point3, Reading, Segment, Sign, TouchUnread,
        TouchVerdict,
    };
    use super::{CurvedUnread, Distance, Germ, LINK_PLANE, LINK_ROUND, Round, metric};
    use super::{Dir, Picture, UnitVec3, Vec3};
    use super::{pairing, within};
    use geom_brep::ladder::Evidence;

    /// The certificate of a rest: every piece of both links read, on
    /// decided readings, as no crossing.
    #[derive(Debug, PartialEq, Eq)]
    pub(crate) struct Rest {
        _sealed: (),
    }

    /// What the readings noted on the way: the reasons the test could
    /// not certify other than a decided crossing.
    #[derive(Default)]
    struct Notes {
        in_band: bool,
        degenerate: bool,
        /// Two sectors of a tangent link on each other where one is no
        /// plane: its face meets the other only to first order.
        coincident: bool,
    }

    /// **The one test of two polygonal cones** at a touch point `p`,
    /// each a solid's link ([`Link`]). Every face sector of each link is
    /// cut into PIECES at every ray of either link lying on it
    /// ([`Link::pieces`]). Then:
    ///
    /// 1. **Crossing** if a piece of one link crosses a face of the other
    ///    along a ray inside both — its two ends decidedly on opposite
    ///    sides of the face's plane, the point between them on that plane
    ///    inside the face's sector and on no ray of either link lying on
    ///    the face ([`crosses`]) — or if a piece lies on a face of the
    ///    other link's plane end to end, a point of it reads on that face
    ///    alone ([`Material::On`]), and the two outward normals are
    ///    aligned: coplanar sectors facing the same way, overlapping in
    ///    their plane. A point read on a bound or on two faces at once
    ///    ([`Material::Boundary`]), or on a face whose plane the piece
    ///    leaves, is no one face's coplanar pair, and reads in band.
    /// 2. Otherwise **Crossing** if any piece's probe reads inside the
    ///    other link's material ([`Cone::reads_over`]).
    /// 3. Otherwise **Rest**.
    ///
    /// Both links are first held to close ([`Cone::closes`]), and every
    /// reading is taken over the two links' tie ([`Reading`]).
    ///
    /// **Sound.** (1): along a ray inside a piece of `S` and inside `T`'s
    /// sector off every ray lying on `T`, each material is the half-space
    /// behind its face (no other face of either link reaches the ray: on
    /// `S`'s side the piece is cut at every ray, on `T`'s the point is off
    /// them), and two half-spaces through one line overlap in a wedge; aligned coplanar faces put both
    /// materials behind one plane, and opposed ones put them on its two
    /// sides, the piece's own side of it outside the other's (no other
    /// face of the other link holds the point). (2): the probe lies inside a piece,
    /// off every face of the other link, so the direction just off it
    /// on its own material side reads as the probe does, and lies in
    /// both materials.
    ///
    /// **Complete.** Let `U` be the directions inside both materials,
    /// open on the sphere about `p`. Were it not empty, its frontier
    /// holds an arc of one link's face, `S`, say, inside some piece `P`
    /// of `S` and off the other link's faces: a frontier point on both
    /// links' faces at once lies on two faces crossing (1) or two
    /// coplanar ones, aligned (1) or opposed (then the materials lie on
    /// opposite sides there, and the point is not on the frontier). `U`
    /// lies on `S`'s material side of that arc, inside the other
    /// material. Nothing of either link meets `P`'s interior — the
    /// pieces are cut at every ray lying on them, and (1) found no face
    /// crossing them — so the directions just off all of `P` on its
    /// material side lie on one side of one face, and in one cell of the
    /// two links' arrangement: `U`'s. `P`'s probe then reads inside the
    /// other material (2).
    ///
    /// **Each verdict at its own scale.** The readings run at the
    /// pieces' real points, each link's as far out as its faces reach,
    /// or, on a cleared sector, past every point of its face
    /// ([`super::FaceSector::cleared`]). A rest needs every one decided there: a
    /// Zero read at a far point is a Zero at every nearer one, so that is
    /// where the fewest coincidences are taken. A crossing is confirmed
    /// inside the BALL where both links are their solids — out to the
    /// nearest far side of any wedge of either, or a cleared sector's
    /// radius ([`Link::ball`]) — with the piece's points
    /// drawn in along their rays ([`within`]), still real points of its
    /// face: an overlap read there is one of the two bodies, not of one
    /// link's planes carried past the other's faces. A crossing read
    /// only further out refuses in band.
    ///
    /// A crossing is claimed on decided readings only; any other
    /// reading the test needed in band, or a sector whose pieces did not
    /// cut, leaves the touch [`TouchUnread::InBand`] (or the cut's own
    /// refusal). A piece is SKIPPED, read for no crossing and no
    /// overlap, where its probe reads on the plane of another sector of
    /// its own link (`side == Some(Zero)`) and that sector's `place` of
    /// it is `Inside` or `Bound` (a slit, or a face doubled: a fin, with
    /// no material behind it), which notes the touch
    /// [`TouchUnread::Degenerate`], or `None`, which notes it
    /// [`TouchUnread::InBand`]. A skipped piece costs completeness, not
    /// soundness: the argument for (1) and (2) holds of every piece read,
    /// and a touch with a skipped piece never reads as a rest, so a
    /// crossing that only a skipped piece would show refuses rather than
    /// clears.
    pub(crate) fn judge<T: Decide>(a: &Link<T>, b: &Link<T>, band: Band) -> TouchVerdict {
        // Every reading over the pair is taken about `p`, while each
        // sector stands on its own apex, off `p` by at most its link's
        // tie: one link's point read against the other's planes and rays
        // is moved by both, so twice their sum covers every reading
        // (`Reading::tied`).
        let rd = reading(a, b, band);
        if let Some(open) = held_closed(&[a, b], rd) {
            return open;
        }
        let mut notes = Notes::default();
        let mut kept = Evidence::default();
        let ball = a.ball.ball.min(b.ball.ball);
        let rays: Vec<_> = a.cone.rays().into_iter().chain(b.cone.rays()).collect();
        let mut all: [Vec<(usize, Vec<Segment<T>>)>; 2] = [Vec::new(), Vec::new()];
        for (side, link) in [a, b].into_iter().enumerate() {
            for (k, s) in link.cone.sectors.iter().enumerate() {
                match link.pieces(s, &rays, rd) {
                    Ok(pieces) => all[side].push((k, pieces)),
                    // A piece refuses only in band today, so the abort
                    // return is unreached; it stays the total reading of
                    // the standing.
                    Err(v) => {
                        if let Err(v) = kept.keep_or_abort(v.refusal(), v) {
                            return TouchVerdict::Unread(v);
                        }
                    }
                }
            }
        }
        for (side, (own, other)) in [(a, b), (b, a)].into_iter().enumerate() {
            let near = |q| within(own.cone.p, q, ball);
            let cut: Vec<usize> = all[1 - side].iter().map(|(k, _)| *k).collect();
            for (k, pieces) in &all[side] {
                for &(c0, c1) in pieces {
                    let probe = c0.mid(c1);
                    // On another face of its own link (a slit or a face
                    // doubled, no boundary the probe can stand on and no
                    // material behind it), or in band of one: the piece
                    // is skipped, and the touch never reads as a rest.
                    let mut on_own = false;
                    for (j, t) in own.cone.sectors.iter().enumerate() {
                        if j == *k || own.cone.side(t, probe, rd) != Some(Sign::Zero) {
                            continue;
                        }
                        match t.place(own.cone.p, probe, rd).ok() {
                            Some(Place::Outside) => {}
                            Some(Place::Inside | Place::Bound) => {
                                notes.degenerate = true;
                                on_own = true;
                            }
                            None => {
                                notes.in_band = true;
                                on_own = true;
                            }
                        }
                    }
                    if on_own {
                        continue;
                    }
                    if crosses(&other.cone, &cut, &rays, (c0, c1), rd, &mut notes) {
                        let mut scratch = Notes::default();
                        if crosses(
                            &other.cone,
                            &cut,
                            &rays,
                            (near(c0), near(c1)),
                            rd,
                            &mut scratch,
                        ) {
                            return TouchVerdict::Crossing;
                        }
                        notes.in_band = true;
                    }
                    // Every point strictly inside the piece reads its one
                    // cell, so any one that decides is the piece's
                    // reading, tried along the far side ([`ladder`]).
                    // A point on a face of the other link is that face's
                    // only where the whole piece lies on its plane, so the
                    // two faces are coplanar there and their pairing is the
                    // question; on a bound or two faces at once, no one
                    // face's. Either other reading is in band.
                    let on_plane = |j: usize| {
                        let t = &other.cone.sectors[j];
                        [c0, c1]
                            .iter()
                            .all(|&c| other.cone.side(t, c, rd) == Some(Sign::Zero))
                    };
                    let cell = |q: Point3<T>| match other.cone.reads_over(q, rd)? {
                        Material::Boundary => None,
                        Material::On(j) if !on_plane(j) => None,
                        m => Some(m),
                    };
                    let read = ladder::<T>().into_iter().find_map(|t| {
                        let q = c0 + (c1 - c0) * t;
                        cell(q).map(|m| (q, m))
                    });
                    let full = read.map(|(_, m)| m);
                    let overlaps = match full {
                        Some(Material::In) => true,
                        Some(Material::Out) => false,
                        Some(Material::Boundary) | None => {
                            notes.in_band = true;
                            false
                        }
                        Some(Material::On(j)) => {
                            match pairing(
                                &own.cone.sectors[*k],
                                &other.cone.sectors[j],
                                own.ball.reach.max(other.ball.reach),
                                rd,
                            ) {
                                Some(geom_brep::MaterialPairing::Aligned) => true,
                                Some(geom_brep::MaterialPairing::Opposed) => false,
                                None => {
                                    notes.in_band = true;
                                    false
                                }
                            }
                        }
                    };
                    // Confirmed inside the ball: the same reading there.
                    if let (true, Some((q, _))) = (overlaps, read) {
                        if cell(near(q)) == full {
                            return TouchVerdict::Crossing;
                        }
                        notes.in_band = true;
                    }
                }
            }
        }
        unread_or_rest(kept, notes)
    }

    /// **What a pair of links read where no piece crossed**: the pieces'
    /// kept refusals, then the notes the crossing pass took, ranked as one
    /// run ([`Evidence`]: a slit or a face doubled, a limit, ahead of any
    /// reading in band); a rest where nothing was kept.
    fn unread_or_rest(mut kept: Evidence<TouchUnread>, notes: Notes) -> TouchVerdict {
        let noted = [
            (notes.degenerate, TouchUnread::Degenerate),
            (notes.in_band, TouchUnread::InBand),
        ];
        for (_, why) in noted.into_iter().filter(|(noted, _)| *noted) {
            if kept.keep_or_abort(why.refusal(), why).is_err() {
                unreachable!(
                    "a note is a slit or a face doubled, or a reading in band: neither refuses \
                     the whole query (TouchUnread::refusal)"
                );
            }
        }
        kept.refusal().map_or(
            TouchVerdict::Rest(Rest { _sealed: () }),
            TouchVerdict::Unread,
        )
    }

    /// **A slit or a face doubled outranks a piece read in band**
    /// ([`unread_or_rest`]): the notes are kept with the pieces' refusals
    /// as one run, ranked by their standing.
    #[cfg(test)]
    #[test]
    fn a_degenerate_note_outranks_a_piece_in_band() {
        let mut pieces = Evidence::default();
        pieces.keep(geom_brep::ladder::Refusal::InBand, TouchUnread::InBand);
        let notes = Notes {
            in_band: false,
            degenerate: true,
            coincident: false,
        };
        assert!(
            matches!(
                unread_or_rest(pieces, notes),
                TouchVerdict::Unread(TouchUnread::Degenerate)
            ),
            "the limit a note found outranks the pieces' in-band refusal"
        );
        assert!(
            matches!(
                unread_or_rest(Evidence::default(), Notes::default()),
                TouchVerdict::Rest(_)
            ),
            "nothing kept is a rest"
        );
    }

    /// **A polygonal cone against a round face**, at a touch point `p`
    /// strictly inside a sphere or cylinder face of the other solid: the
    /// link `a` of one solid, and the face's material `round` of the
    /// other, which is its carrier's side within `reach` of `p` (the
    /// face's own reach about `p`, as [`Link::ball`] is a link's). `near`
    /// is the lesser of the two. With `n` the face's outward normal at
    /// `p`, each ray of `a` — every wedge's two ends, read as directions
    /// of the cone, its points beyond `near` real points of a face or
    /// not (a cleared sector's rim runs past its face) — reads:
    ///
    /// - against a ball or a pin: Zero or above against the tangent plane
    ///   through `p`, so its wedges keep out; below it, a crossing where
    ///   its segment from the apex, drawn in to `near`, reads below the
    ///   carrier ([`Round::lowest_on`]);
    /// - against a socket or a bore: its point drawn in to `near`, Zero or
    ///   above against the carrier, so its wedges keep out; below it, a
    ///   crossing.
    ///
    /// Then the probe `p − n·s`, `s` the lesser of `near` and the
    /// radius, inside the face's material: **Crossing** where `a` reads
    /// it In, **Rest** where every ray kept out and it reads Out, and
    /// [`TouchUnread::InBand`] otherwise.
    ///
    /// **Sound.** Against a ball or a pin, the carrier's signed distance
    /// is at least the tangent plane's (the material is convex and the
    /// plane supports it), and a wedge's plane offset is affine over its
    /// triangle, so a wedge whose rays read Zero or above stands no
    /// deeper than the band anywhere it reaches. Against a socket or a
    /// bore the hollow is convex, so a wedge whose rays' points drawn in
    /// to `near` lie in it (within the band) holds its triangle with
    /// them, and that triangle covers the wedge out to `near·cos(θ/2)`
    /// from the apex, `θ` the wedge's angle. A ray that enters the
    /// hollow at first order can still meet the wall again across it,
    /// within `near`; that point reads below the carrier, and is a
    /// crossing. So `a`'s boundary keeps out of the face's material
    /// within that radius of `p`, positive, where the face's material is
    /// its carrier's side. That material is connected there, so it lies
    /// wholly inside `a`'s or wholly outside, and the probe reads which.
    /// A crossing is a point of `a`'s boundary decidedly inside the
    /// face's material within `near`, or the probe decidedly inside both
    /// materials.
    ///
    /// A reading the carrier has no value for ([`AtTheAxis`](super::AtTheAxis))
    /// reads in band. Every reading is taken over twice `a`'s tie, as
    /// [`judge`] takes its own.
    pub(crate) fn by_round<T: Decide>(
        a: &Link<T>,
        round: &Round<T>,
        reach: T,
        band: Band,
    ) -> TouchVerdict {
        let rd = Reading::tied(band, a.cone.tie);
        if let Some(open) = held_closed(&[a], rd) {
            return open;
        }
        let p = a.cone.p;
        let n = round.outward(p);
        let near = a.ball.ball.min(reach);
        let below =
            |seg| Distance::off(round, seg).and_then(|d| metric::sign_over(LINK_ROUND, d, rd));
        let mut in_band = false;
        for s in &a.cone.sectors {
            for r in s.wedges.iter().flat_map(|&(x, y)| [x, y]) {
                let drawn = within(s.apex, r, near);
                let enters = if round.convex {
                    match metric::sign_over(LINK_PLANE, Distance::of(r, p, n), rd) {
                        Some(Sign::Positive | Sign::Zero) => continue,
                        Some(Sign::Negative) => below((s.apex, drawn)),
                        None => None,
                    }
                } else {
                    match below((drawn, drawn)) {
                        Some(Sign::Positive | Sign::Zero) => continue,
                        other => other,
                    }
                };
                if enters == Some(Sign::Negative) {
                    return TouchVerdict::Crossing;
                }
                in_band = true;
            }
        }
        let probe = p - n * near.min(round.radius());
        match a.cone.reads_over(probe, rd) {
            Some(Material::In) => TouchVerdict::Crossing,
            Some(Material::Out) if !in_band => TouchVerdict::Rest(Rest { _sealed: () }),
            _ => TouchVerdict::Unread(TouchUnread::InBand),
        }
    }

    /// **The one test of two solids' materials at a touch point**: two
    /// links by [`judge`], a link and a round face by [`by_round`]. Two
    /// round faces are a face pair, which the touch analysis does not
    /// read ([`crate::CurvedUnread::Unreadable`]).
    pub(crate) fn meet<T: Decide>(a: &Germ<T>, b: &Germ<T>, band: Band) -> TouchVerdict {
        match (a, b) {
            (Germ::Link(x), Germ::Link(y)) => judge(x, y, band),
            (Germ::Link(x), Germ::Round { round, reach })
            | (Germ::Round { round, reach }, Germ::Link(x)) => by_round(x, round, *reach, band),
            (Germ::Round { .. }, Germ::Round { .. }) => {
                TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable))
            }
        }
    }

    /// Whether the ray through `r`, along `edge` (a line where `line`),
    /// lying on a bound of sector `j`, lies there as the faces keep it:
    /// the bound is the same edge, both are lines, or both are circles'
    /// arcs on one circle ([`super::second_order::one_circle`]).
    fn kept_bound<T: Decide>(
        link: &Link<T, Dir<T>>,
        j: usize,
        bound: super::Bound<T>,
        r: Dir<T>,
        rd: Reading<T>,
    ) -> bool {
        let (p, t) = (link.cone.p, &link.cone.sectors[j]);
        let (Some(tags), Some(rays)) = (link.faces[j].tangent.and_then(|o| o.bounds), t.bounds())
        else {
            return false;
        };
        tags.into_iter().zip(rays).any(|(tag, b)| {
            Picture::turn(b, p, t.outward, r, rd).ok() == Some(Sign::Zero)
                && Picture::ahead(b, p, r, rd).ok() == Some(Sign::Positive)
                && (tag.kept_with(bound)
                    || super::second_order::one_circle((b, tag), (r, bound), t.outward, rd))
        })
    }

    /// Whether `r`, a point of a line edge's ray from `p` lying in a
    /// cylinder face's tangent sector there (outward unit `m`), lies on
    /// the face's ruling through `p`: on the plane through `p` square to
    /// the sector and holding the axis (the side of the axis's ray, in
    /// the sector's plane, [`Picture::turn`]), the line edge's far vertex
    /// on the carrier ([`Round`]), each within the band. Such a ray is the ruling itself,
    /// which the face holds as its tangent plane does. A sphere has no
    /// ruling, and no other carrier is read.
    pub(super) fn on_carrier<T: Decide>(
        face: &super::LinkFace<T>,
        (p, m): (Point3<T>, super::Vec3<T>),
        r: Dir<T>,
        rd: Reading<T>,
    ) -> bool {
        let geom::Surface::Cylinder { frame, .. } = face.surface else {
            return false;
        };
        // The line edge's far vertex: the real point the carrier is read at.
        let Some(far) = r.far() else {
            return false;
        };
        let along = Dir::lesser_of(frame.axis_unit(), r, []);
        Picture::turn(along, p, m, r, rd).ok() == Some(Sign::Zero)
            && Round::of(&face.surface, face.sense)
                .and_then(|round| Distance::off(&round, (far, far)))
                .is_some_and(|d| metric::sign_as(LINK_ROUND, d, rd.band) == Some(Sign::Zero))
    }

    /// **Whether a link of tangent sectors reads its faces' germ**
    /// ([`FaceSector::tangent`](super::FaceSector::tangent)): `None` where
    /// it does, the refusal otherwise. A face is its tangent sector only to
    /// first order, so a reading of the cone stands for the faces' only
    /// where it is stable: every coincidence it reads is one the faces
    /// keep. A line edge's ray read against a planar face's plane is the
    /// faces' own geometry, read as the planar link reads it. Every other
    /// bound of each sector is read against every other sector's plane:
    /// off it, or on it outside the sector, is stable (the faces part there
    /// at every small enough scale); on it, it is kept where it lies on
    /// the other's bound along the same edge, or along a line edge where
    /// it is one too ([`kept_bound`]), or inside a
    /// cylinder's sector as a line on its carrier, a ruling
    /// ([`on_carrier`]); else it is a tangency, kept where the sheets
    /// along that ray part one order down ([`super::second_order::parts`]),
    /// and refused as `parts` refuses where they do not.
    /// Two closed sectors have no bounds, so each pair of them with a plane
    /// not its face's own is read for one plane, each against the other:
    /// two rays of one's fan a quarter turn apart on the other's plane,
    /// either way round.
    ///
    /// **Sound**: where it passes, the cone's verdict is the faces' at
    /// every small enough scale (the argument: `crates/topo/README.md`,
    /// tier 3′'s self-touch reading).
    fn first_order<T: Decide>(link: &Link<T, Dir<T>>, rd: Reading<T>) -> Option<TouchUnread> {
        let (p, sectors) = (link.cone.p, &link.cone.sectors);
        let tangent = |k: usize| link.faces[k].tangent;
        for (k, s) in sectors.iter().enumerate() {
            let (Some(bounds), Some(rays)) = (tangent(k).and_then(|t| t.bounds), s.bounds()) else {
                continue;
            };
            for (bound, r) in bounds.into_iter().zip(rays) {
                let line = bound.line;
                for (j, t) in sectors.iter().enumerate() {
                    if j == k {
                        continue;
                    }
                    let other = tangent(j);
                    if line && other.is_none_or(|o| o.plane_exact) {
                        continue;
                    }
                    match link.cone.side(t, r, rd) {
                        Some(Sign::Positive | Sign::Negative) => continue,
                        Some(Sign::Zero) => {}
                        None => return Some(TouchUnread::InBand),
                    }
                    let kept = match t.place(p, r, rd) {
                        Ok(Place::Outside) => true,
                        Ok(Place::Bound) => kept_bound(link, j, bound, r, rd),
                        Ok(Place::Inside) => {
                            line && on_carrier(&link.faces[j], (p, t.outward), r, rd)
                        }
                        Err(_) => return Some(TouchUnread::InBand),
                    };
                    if !kept && let Err(why) = super::second_order::parts(link, r, rd) {
                        return Some(why);
                    }
                }
            }
        }
        let whole: Vec<usize> = (0..sectors.len())
            .filter(|&k| sectors[k].closed && tangent(k).is_some_and(|t| t.bounds.is_none()))
            .collect();
        for (i, &k) in whole.iter().enumerate() {
            for &j in &whole[i + 1..] {
                let exact = |x: usize| tangent(x).is_some_and(|t| t.plane_exact);
                if exact(k) && exact(j) {
                    continue;
                }
                // Two rays of each whole plane's fan a quarter turn apart,
                // read against the other's plane.
                let rays = |x: usize| {
                    let s = &sectors[x];
                    match (s.wedges.first(), s.wedges.get(2)) {
                        (Some(&(u, _)), Some(&(v, _))) => Some([u, v]),
                        _ => None,
                    }
                };
                let (Some(rk), Some(rj)) = (rays(k), rays(j)) else {
                    return Some(TouchUnread::Corrupt);
                };
                let read =
                    |d: [Dir<T>; 2], on: usize| d.map(|d| link.cone.side(&sectors[on], d, rd));
                let reads = [read(rk, j), read(rj, k)];
                let off = |r: &[Option<Sign>; 2]| {
                    r.iter()
                        .any(|r| matches!(r, Some(Sign::Positive | Sign::Negative)))
                };
                if reads.iter().all(off) {
                    continue;
                }
                return Some(if reads.iter().flatten().any(Option::is_none) {
                    TouchUnread::InBand
                } else {
                    TouchUnread::Curved(CurvedUnread::Unreadable)
                });
            }
        }
        None
    }

    /// **A link holding a cone's apex**, read as the nappes of its rulings
    /// ([`super::ApexLobe`]): the lobes make whole nappes ([`whole_nappes`]);
    /// the link holds no horn; every sector's plane holds each nappe
    /// strictly to one side, read at the axis point of the rulings' circle
    /// at the arm with the circle's spread off the plane charged; each two
    /// nappes read apart or nested ([`rulings_against`]); the rest of the
    /// link reads one material ([`one_material`] over it); a nappe inside
    /// no other reads its axis decidedly outside that material where the
    /// cone's is inside it (a thorn), inside it where the cone's is round
    /// it (a needle); and a nappe inside another is a needle where the
    /// least nappe round it is a thorn, a thorn where it is a needle. A
    /// whole plane about the point holding rulings decidedly on both
    /// sides, two nappes with rulings of one decidedly on both sides of
    /// the other, an axis read decidedly on the other side of the rest's
    /// material, or a nappe nested in one of its own kind is a
    /// [`TouchVerdict::Crossing`]; a side left in band is
    /// [`TouchUnread::InBand`]; anything else is
    /// [`crate::CurvedUnread::NoTangentPlane`], the apex refused. The
    /// argument: `crates/topo/README.md`, beside the first-order one.
    fn at_apex<T: Decide>(link: &Link<T, Dir<T>>, band: Band, rd: Reading<T>) -> TouchVerdict {
        let p = link.cone.p;
        let (nappes, l) = match whole_nappes(link, rd) {
            Ok(nappes) => nappes,
            Err(why) => return why,
        };
        if !link.horns.is_empty() {
            return apex_unread();
        }
        if let Some(cut) = off_planes(link, &nappes, l, rd) {
            return cut;
        }
        let round = match nesting(l, &nappes, rd) {
            Ok(round) => round,
            Err(why) => return why,
        };
        let thorn = |k: usize| nappes[k].cone.material_inside();
        // A nappe nested in one of its own kind winds a third value.
        if (0..nappes.len()).any(|j| round[j].is_some_and(|i| thorn(i) == thorn(j))) {
            return TouchVerdict::Crossing;
        }
        let outer = || (0..nappes.len()).filter(|&j| round[j].is_none());
        let pieces: Vec<_> = (0..link.cone.sectors.len())
            .map(|k| {
                super::TangentPiece::Sector(super::FaceSector {
                    sector: link.cone.sectors[k].clone(),
                    face: link.faces[k].clone(),
                })
            })
            .collect();
        // No other sheet: thorns alone rest; a needle's void no material
        // round it decides.
        if pieces.is_empty() {
            return if outer().all(thorn) {
                TouchVerdict::Rest(Rest { _sealed: () })
            } else {
                apex_unread()
            };
        }
        let rest = match Link::of_tangent(p, pieces) {
            Ok(rest) => rest,
            Err(why) => return TouchVerdict::Unread(why),
        };
        match one_material_tangent(&rest, band) {
            TouchVerdict::Rest(_) => {}
            other => return other,
        }
        let mut refused: Option<TouchUnread> = None;
        for j in outer() {
            let want = if thorn(j) {
                super::Material::Out
            } else {
                super::Material::In
            };
            match rest.cone.material_round(nappes[j].centre(l), rd) {
                Some(around) if around == want => {}
                // The nappe winds a third value beside the rest's two.
                Some(super::Material::In | super::Material::Out) => return TouchVerdict::Crossing,
                Some(super::Material::On(_) | super::Material::Boundary) => {
                    refused = Some(TouchUnread::Curved(CurvedUnread::NoTangentPlane));
                }
                None => refused = refused.or(Some(TouchUnread::InBand)),
            }
        }
        refused.map_or(
            TouchVerdict::Rest(Rest { _sealed: () }),
            TouchVerdict::Unread,
        )
    }

    /// A ruling's side of a plane at the nappe's arm
    /// ([`metric::rise_sign`]): every ruling a nappe reads is one
    /// ([`at_apex`]).
    fn rise_sign<T: Decide>(
        name: &'static str,
        arm: geom_brep::LeverBounds<T>,
        (u, n): (Vec3<T>, Vec3<T>),
        rd: Reading<T>,
    ) -> Option<Sign> {
        metric::rise_sign((name, super::LINK_NAPPE_STRADDLE), arm, (u, n), rd)
    }

    /// An apex its nappes do not decide ([`at_apex`]).
    fn apex_unread() -> TouchVerdict {
        TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::NoTangentPlane))
    }

    /// An apex a reading of its nappes leaves in band ([`at_apex`]).
    fn apex_in_band() -> TouchVerdict {
        TouchVerdict::Unread(TouchUnread::InBand)
    }

    /// **Every nappe held off every sector's plane** ([`at_apex`]): `None`
    /// where each plane holds each nappe strictly to one side, read at the
    /// axis point of the rulings' circle at the arm `l` with the circle's
    /// spread off the plane charged. Otherwise the verdict: a whole plane
    /// with rulings decidedly on both sides is a crossing, a half-plane so
    /// cut is not read, and a side left in band refuses in band.
    fn off_planes<T: Decide>(
        link: &Link<T, Dir<T>>,
        nappes: &[WholeNappe<T>],
        l: geom_brep::LeverBounds<T>,
        rd: Reading<T>,
    ) -> Option<TouchVerdict> {
        let plain = Reading::plain(rd.band);
        for n in nappes {
            let axis = n.axis;
            let (cos, sin) = (n.cone.half_angle.cos(), n.cone.half_angle.sin());
            for t in &link.cone.sectors {
                let m = t.outward;
                // The rulings' heights off the plane are the circle's
                // centre's, give or take its spread off the plane.
                let circle = |at| {
                    Distance::circle_off(
                        UnitVec3::squared(axis),
                        n.cone.half_angle,
                        UnitVec3::squared(m),
                        at,
                    )
                };
                if matches!(
                    metric::settle_charged_at_arm(
                        (LINK_PLANE, super::LINK_NAPPE_STRADDLE),
                        l,
                        rd.band,
                        |at| {
                            let [centre, spread] = circle(at);
                            (centre, rd.charged(spread))
                        },
                    )
                    .map(|d| d.sign),
                    Ok(Sign::Positive | Sign::Negative)
                ) {
                    continue;
                }
                // The two rulings farthest off the plane either way, read
                // only for a straddle (both on one side is the charged
                // reading above), and only where the spread is decided:
                // the direction toward them is the plane's normal off the
                // axis, normalized.
                let spread = metric::settle_at_arm(
                    (super::LINK_TIE, super::LINK_NAPPE_STRADDLE),
                    l,
                    |at| circle(at)[1],
                    plain,
                );
                if spread.map(|d| d.sign).ok() != Some(Sign::Positive) {
                    return Some(apex_in_band());
                }
                let w = (m - axis * m.dot(axis)).normalize();
                let far = [T::one(), -T::one()]
                    .map(|k| rise_sign(LINK_PLANE, l, (axis * cos + w * (sin * k), m), rd));
                return match far {
                    [Some(Sign::Positive), Some(Sign::Negative)]
                    | [Some(Sign::Negative), Some(Sign::Positive)] => {
                        if t.closed {
                            Some(TouchVerdict::Crossing)
                        } else {
                            Some(apex_unread())
                        }
                    }
                    _ => Some(apex_in_band()),
                };
            }
        }
        None
    }

    /// **How the nappes nest** ([`at_apex`]): for each, the least nappe
    /// round it, `None` for one inside no other. Each two must read apart
    /// or nested ([`rulings_against`], each against the other); two with
    /// rulings of one on both sides of the other are a
    /// [`TouchVerdict::Crossing`], and any other reading refuses in band.
    fn nesting<T: Decide>(
        l: geom_brep::LeverBounds<T>,
        nappes: &[WholeNappe<T>],
        rd: Reading<T>,
    ) -> Result<Vec<Option<usize>>, TouchVerdict> {
        // `inside[j]`: the nappes whose cones hold nappe `j`'s.
        let mut inside: Vec<Vec<usize>> = vec![Vec::new(); nappes.len()];
        for i in 0..nappes.len() {
            for j in i + 1..nappes.len() {
                let reads =
                    [(i, j), (j, i)].map(|(a, b)| rulings_against(l, &nappes[a], &nappes[b], rd));
                match reads {
                    [Some(Rulings::Across), _] | [_, Some(Rulings::Across)] => {
                        return Err(TouchVerdict::Crossing);
                    }
                    [Some(Rulings::Inside), Some(Rulings::Outside)] => inside[j].push(i),
                    [Some(Rulings::Outside), Some(Rulings::Inside)] => inside[i].push(j),
                    [Some(Rulings::Outside), Some(Rulings::Outside)] => {}
                    _ => return Err(apex_in_band()),
                }
            }
        }
        // The nappes round one are nested in each other, so the least of
        // them is the one all the others hold. Decided readings make that
        // chain (two nappes holding a third are nested or across), so one
        // that is missing is refused, not guessed.
        inside
            .iter()
            .map(|round| {
                let least = round
                    .iter()
                    .copied()
                    .find(|&i| inside[i].len() + 1 == round.len());
                if least.is_none() && !round.is_empty() {
                    return Err(apex_unread());
                }
                Ok(least)
            })
            .collect()
    }

    /// One whole nappe of a link ([`whole_nappes`]): its face's cone, its
    /// unit axis turned toward its rulings, and one of them.
    struct WholeNappe<T: Decide> {
        cone: crate::sector_face::ConeApex<T>,
        axis: super::Vec3<T>,
        ruling: super::Vec3<T>,
    }

    impl<T: Decide> WholeNappe<T> {
        /// **The centre of the circle the nappe's rulings meet at the arm
        /// `l`**, drawn among its rulings: a ruling and the one opposite it
        /// across the axis, each at `l`, their sum along the axis read over
        /// the far side between them, `l·cos α` deep.
        fn centre(&self, l: geom_brep::LeverBounds<T>) -> Dir<T> {
            let r = UnitVec3::squared(self.ruling);
            let opposite = UnitVec3::squared(
                self.axis * (T::from_f64(2.0) * self.axis.dot(r.get())) - r.get(),
            );
            Dir::drawn(
                Dir::ruling(r, l),
                T::one(),
                Dir::ruling(opposite, l),
                T::one(),
            )
        }
    }

    /// Where one nappe's rulings stand against another's cone
    /// ([`rulings_against`]).
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Rulings {
        /// Every one decidedly inside it.
        Inside,
        /// Every one decidedly outside it.
        Outside,
        /// Some decidedly inside it and some decidedly outside.
        Across,
    }

    /// **Where the rulings of the nappe `b` stand against the cone of the
    /// nappe `a`**, both about `p`, at the arm `l`; `None` where the band
    /// leaves it undecided. With `θ` the angle between the axes, `b`'s
    /// rulings stand between `|θ − α_b|` (the near one) and `θ + α_b` (the
    /// far one) off `a`'s axis, and a point at the arm an angle `ψ` off it
    /// stands `l·sin(α_a − ψ)` inside `a`'s cone. Each of the two is read
    /// turned about `a`'s axis into the meridian plane of `a`'s own
    /// ruling, against the cone's tangent plane along that ruling; the far
    /// one also against the plane through `p` square to the axis, ahead of
    /// which `θ + α_b` is under a quarter turn. The argument:
    /// `crates/topo/README.md`, beside [`at_apex`]'s.
    fn rulings_against<T: Decide>(
        l: geom_brep::LeverBounds<T>,
        a: &WholeNappe<T>,
        b: &WholeNappe<T>,
        rd: Reading<T>,
    ) -> Option<Rulings> {
        let (ca, sa) = (a.cone.half_angle.cos(), a.cone.half_angle.sin());
        let (cb, sb) = (b.cone.half_angle.cos(), b.cone.half_angle.sin());
        let (cos, sin) = (a.axis.dot(b.axis), a.axis.cross(b.axis).norm());
        // The unit toward `a`'s ruling square to its axis, and the inward
        // unit normal of the cone's tangent plane along that ruling.
        let d = a.ruling;
        let e = (d - a.axis * d.dot(a.axis)).normalize();
        let inward = a.axis * sa - e * ca;
        let at = |c: T, s: T| a.axis * c + e * s;
        let near = at(cos * cb + sin * sb, (sin * cb - cos * sb).abs());
        let far = at(cos * cb - sin * sb, sin * cb + cos * sb);
        // `near` and `far` are unit directions: `axis·c + e·s` with `(c, s)`
        // one angle's cosine and sine and `e` a unit square to the axis.
        let within = |q: Vec3<T>| rise_sign(LINK_PLANE, l, (q, inward), rd);
        let ahead = rise_sign(LINK_PLANE, l, (far, a.axis), rd);
        match (within(near), ahead) {
            (Some(Sign::Negative), _) => Some(Rulings::Outside),
            (Some(Sign::Positive), Some(Sign::Negative)) => Some(Rulings::Across),
            (near, Some(Sign::Positive)) => match (near, within(far)) {
                (_, Some(Sign::Positive)) => Some(Rulings::Inside),
                (Some(Sign::Positive), Some(Sign::Negative)) => Some(Rulings::Across),
                _ => None,
            },
            _ => None,
        }
    }

    /// **The link's lobes as whole nappes** ([`at_apex`]): each a spur
    /// corner, or two corners of one carrier and sense, each bounded by
    /// the other's two edges, their rulings decidedly apart; and every
    /// ruling of a nappe's lobes at the arm (all the lobes' least reach)
    /// decidedly ahead of the plane through `p` square to the nappe's
    /// axis, the cone's turned toward its first ruling. The nappes and the
    /// arm's length; a ruling in band of that plane, or rulings in band of
    /// each other, is [`TouchUnread::InBand`], anything else no nappe
    /// ([`crate::CurvedUnread::NoTangentPlane`]).
    fn whole_nappes<T: Decide>(
        link: &Link<T, Dir<T>>,
        rd: Reading<T>,
    ) -> Result<(Vec<WholeNappe<T>>, geom_brep::LeverBounds<T>), TouchVerdict> {
        let lobes = link.lobes.as_slice();
        let Some(first) = lobes.first() else {
            return Err(apex_unread());
        };
        let l = lobes
            .iter()
            .flat_map(|a| a.ends.map(|(d, _)| d.arm()))
            .fold(first.ends[0].0.arm(), geom_brep::LeverBounds::min);
        let mut taken = vec![false; lobes.len()];
        let mut nappes = Vec::new();
        for (k, a) in lobes.iter().enumerate() {
            if taken[k] {
                continue;
            }
            taken[k] = true;
            let mut halves = vec![a];
            if !a.spur {
                let other = (k + 1..lobes.len()).find(|&j| {
                    let b = &lobes[j];
                    !taken[j]
                        && !b.spur
                        && a.carrier == b.carrier
                        && a.cone.sense == b.cone.sense
                        && a.ends[0].1 == b.ends[1].1
                        && a.ends[1].1 == b.ends[0].1
                });
                let Some(j) = other else {
                    return Err(apex_unread());
                };
                taken[j] = true;
                halves.push(&lobes[j]);
                let [(d0, _), (d1, _)] = a.ends;
                let apart = metric::settle_at_arm(
                    (super::LINK_TIE, super::LINK_NAPPE_STRADDLE),
                    l,
                    |at| Distance::apart_at(d0.unit(), d1.unit(), at),
                    Reading::plain(rd.band),
                )
                .ok()
                .map(|d| d.sign);
                match apart {
                    Some(Sign::Positive) => {}
                    Some(Sign::Zero | Sign::Negative) => return Err(apex_unread()),
                    None => return Err(apex_in_band()),
                }
            }
            let ruling = a.ends[0].0.unit().get();
            let axis = a.cone.nappe_axis(ruling);
            let sides: Vec<Option<Sign>> = halves
                .iter()
                .flat_map(|h| h.ends)
                .map(|(d, _)| {
                    rise_sign(
                        LINK_PLANE,
                        l,
                        (d.unit().get(), axis.get()),
                        Reading::plain(rd.band),
                    )
                })
                .collect();
            if sides.contains(&Some(Sign::Negative)) {
                return Err(apex_unread());
            }
            if sides.iter().any(|s| *s != Some(Sign::Positive)) {
                return Err(apex_in_band());
            }
            nappes.push(WholeNappe {
                cone: a.cone,
                axis: axis.get(),
                ruling,
            });
        }
        Ok((nappes, l))
    }

    /// **Whether one solid's link at a point where it touches itself
    /// bounds one material** (D1 tier 3, `crates/topo/README.md`): no two
    /// of its sheets cross, and its winding over the sphere of directions
    /// takes two consecutive values. Each sector is cut into pieces at
    /// every ray of the link, as [`judge`] cuts them. Then:
    ///
    /// 1. **Crossing** if a piece crosses another sector of the link off
    ///    the link's rays ([`crosses`], the link read against itself less
    ///    the piece's own sector), confirmed inside the ball.
    /// 2. Otherwise **Crossing** if a ray of the link — any ray a wedge of
    ///    any sector ends on, cuts included — lies strictly inside two
    ///    sectors, confirmed inside the ball: two sheets run on across it.
    /// 3. Otherwise **Crossing** if two pieces read different windings
    ///    just in front of them ([`Cone::winds`], probed along the
    ///    [`ladder`]), the same difference read again with both probes
    ///    drawn into the ball.
    /// 4. Otherwise **Rest** where every probe is tied to the first by
    ///    readings of difference zero, or the link is one sector (one
    ///    region in front of it and one behind).
    ///
    /// **Sound.** No sheet crosses a piece off the rays it is cut at (1),
    /// nor along one (2), so each piece has one region in front of it and
    /// one behind, the one behind winding one more. Every region borders a
    /// piece, so a common winding `m` in front of every piece leaves every
    /// region `m` or `m + 1`. **Complete.** Two sheets crossing meet along
    /// a line inside both. Off the link's rays, a piece of one straddles
    /// the other there, which (1) reads. On one, that ray lies strictly
    /// inside both sectors, which (2) reads: the rays are every wedge's
    /// ends, so every cut and every ray a fan turns on is one of them. Two
    /// values in front of two pieces are three values between them, which
    /// (3) reads on any reading that decides. Sheets that end on one ray
    /// from either side (the faces of coincident edges) do not cross
    /// there by this reading; how their wedges pair is the line rule's.
    ///
    /// A probe on another sector of the link (a slit, or a sheet doubled)
    /// refuses [`TouchUnread::Degenerate`], or, in a tangent link where
    /// either sector is no plane, [`crate::CurvedUnread::Unreadable`]: such
    /// sectors meet only to first order. A reading in band, or a probe no
    /// decided reading ties to the others, refuses [`TouchUnread::InBand`].
    /// The link is first held to close ([`Cone::closes`]); a tangent link
    /// with two planar faces on each other refuses then ([`slit`]), and
    /// is otherwise held to its first order ([`first_order`]); one whose
    /// sheets pair into lenses or lunes is read over the rest of it, its
    /// horns but the lunes' caps among it ([`lensed`]), and any other
    /// holds its horns to the thorns they bound, a thorn its sectors'
    /// material holds (or a needle outside it) a [`TouchVerdict::Crossing`]
    /// where the sectors read one material ([`super::second_order::thorns`]).
    pub(crate) fn one_material<T: Decide>(link: &Link<T>, band: Band) -> TouchVerdict {
        // The link is read against its own planes and rays: the reading
        // over the pair it makes with itself. A link of real points holds
        // no tangent sector, horn or lobe: its sectors are all it has.
        let rd = reading(link, link, band);
        if let Some(open) = held_closed(&[link], rd) {
            return open;
        }
        sectors_material(link, rd)
    }

    /// **[`one_material`] of a link of tangent cones** ([`Link::tangent_of`]),
    /// its horns and lobes read, over the same readers.
    pub(crate) fn one_material_tangent<T: Decide>(
        link: &Link<T, Dir<T>>,
        band: Band,
    ) -> TouchVerdict {
        let rd = reading(link, link, band);
        // Read here, not where the link is built, so a nappe's verdict
        // comes through the one door that mints a rest.
        if !link.lobes.is_empty() {
            return at_apex(link, band, rd);
        }
        if let Some(open) = held_closed(&[link], rd) {
            return open;
        }
        if slit(link, rd) {
            return TouchVerdict::Unread(TouchUnread::Degenerate);
        }
        if let Some(why) = first_order(link, rd) {
            return TouchVerdict::Unread(why);
        }
        // A link with lenses or lunes reads its horns against its
        // remainder, which their doubled sheets do not cloud.
        match super::second_order::lenses(link, rd) {
            Ok(lenses) if lenses.is_empty() => {}
            Ok(lenses) => return lensed(link, &lenses, band, rd),
            Err(why) => return TouchVerdict::Unread(why),
        }
        // A thorn read inside the sectors' material, or a needle outside
        // it, winds a third value beside the two of a rest: a crossing
        // wherever the sectors read one material.
        let overlap = match super::second_order::thorns(link, rd) {
            Ok(overlap) => overlap,
            Err(why) => return TouchVerdict::Unread(why),
        };
        match sectors_material(link, rd) {
            TouchVerdict::Rest(_) if overlap => TouchVerdict::Crossing,
            verdict => verdict,
        }
    }

    /// **[`one_material`] over the link's sectors**, its horns read
    /// ([`super::second_order::thorns`]).
    fn sectors_material<T: Decide, R: Picture<T>>(
        link: &Link<T, R>,
        rd: Reading<T>,
    ) -> TouchVerdict {
        // Every face a horn: the material is the thorns', each read whole.
        if link.cone.sectors.is_empty() {
            return TouchVerdict::Rest(Rest { _sealed: () });
        }
        let mut notes = Notes::default();
        // Drawn into the ball where the picture has one. A cone of
        // directions has none: each reading is already at its arm, so a
        // reading there is not taken twice, and what stands behind a
        // crossing it reads is that reading.
        let near = |q| R::near(link.ball, link.cone.p, q);
        let rays = link.cone.rays();
        let mut probes: Vec<(usize, (R, R))> = Vec::new();
        for (k, s) in link.cone.sectors.iter().enumerate() {
            let pieces = match link.pieces(s, &rays, rd) {
                Ok(pieces) => pieces,
                Err(v) => return TouchVerdict::Unread(v),
            };
            let others: Vec<usize> = (0..link.cone.sectors.len()).filter(|&j| j != k).collect();
            for (c0, c1) in pieces {
                if crosses_in_ball(link, &others, &rays, (c0, c1), rd, &mut notes) {
                    return TouchVerdict::Crossing;
                }
                let probe = c0.mid(c1);
                for &j in &others {
                    let t = &link.cone.sectors[j];
                    if link.cone.side(t, probe, rd) != Some(Sign::Zero) {
                        continue;
                    }
                    match on_sector(&link.cone, t, probe, rd) {
                        Some(false) => {}
                        Some(true) if planar(link, k) && planar(link, j) => {
                            notes.degenerate = true;
                        }
                        Some(true) => notes.coincident = true,
                        None => notes.in_band = true,
                    }
                }
                probes.push((k, (c0, c1)));
            }
        }
        if notes.degenerate {
            return TouchVerdict::Unread(TouchUnread::Degenerate);
        }
        if notes.coincident {
            return TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable));
        }
        // Two sheets crossing along a ray of the link: every ray a wedge
        // of any sector ends on (a sector's bound, so a cut, or a ray two
        // of its wedges share) is read against every sector, and two
        // sectors running on across it, the ray strictly inside both,
        // cross there. No piece crosses a sheet along such a ray (each
        // piece ends on it, and a cut is exempt), so this is the one place
        // a crossing on a ray is read. A sheet that ends at the ray has it
        // for a bound and only meets the others there.
        for r in link
            .cone
            .sectors
            .iter()
            .flat_map(|s| s.wedges.iter().flat_map(|&(a, b)| [a, b]))
        {
            let mut through = 0usize;
            let mut confirmed = 0usize;
            for t in &link.cone.sectors {
                if link.cone.side(t, r, rd) != Some(Sign::Zero) {
                    continue;
                }
                match (
                    t.place(link.cone.p, r, rd).ok(),
                    near(r).map_or(t.place(link.cone.p, r, rd).ok(), |n| {
                        t.place(link.cone.p, n, rd).ok()
                    }),
                ) {
                    (Some(Place::Inside), near_place) => {
                        through += 1;
                        if near_place == Some(Place::Inside) {
                            confirmed += 1;
                        }
                    }
                    (None, _) => notes.in_band = true,
                    _ => {}
                }
            }
            if confirmed >= 2 {
                return TouchVerdict::Crossing;
            }
            if through >= 2 {
                notes.in_band = true;
            }
        }
        // One sheet alone (a crack's tip, its sector the full turn) has
        // one region in front of it and one behind: no arc between its
        // pieces leaves its plane, and none need be read.
        if link.cone.sectors.len() == 1 && !notes.in_band {
            return TouchVerdict::Rest(Rest { _sealed: () });
        }
        // Tie every probe to the first, each through any probe already
        // tied: the windings in front of them all equal, or two that
        // differ. A pair is read along both pieces ([`ladder`]): where it
        // reads, it reads the pieces' one cell each.
        let ladder = ladder::<T>();
        let at = |(k, (c0, c1)): (usize, (R, R)), t: T| (k, c0.between(c1, t));
        let mut tied = vec![false; probes.len()];
        if let Some(first) = tied.first_mut() {
            *first = true;
        }
        let mut grew = true;
        while grew {
            grew = false;
            for j in 0..probes.len() {
                if tied[j] {
                    continue;
                }
                for i in 0..probes.len() {
                    if !tied[i] {
                        continue;
                    }
                    let read = ladder.iter().find_map(|&tj| {
                        ladder.iter().find_map(|&ti| {
                            let (q, w) = (at(probes[j], tj), at(probes[i], ti));
                            link.cone.winds(q, w, rd).map(|d| (d, q, w))
                        })
                    });
                    match read {
                        Some((0, ..)) => {
                            tied[j] = true;
                            grew = true;
                            break;
                        }
                        Some((d, (on, q), (from, w))) => {
                            let confirmed = match (near(q), near(w)) {
                                (Some(nq), Some(nw)) => {
                                    link.cone.winds((on, nq), (from, nw), rd) == Some(d)
                                }
                                _ => true,
                            };
                            if confirmed {
                                return TouchVerdict::Crossing;
                            }
                            notes.in_band = true;
                        }
                        None => {}
                    }
                }
            }
        }
        if notes.in_band || tied.contains(&false) {
            TouchVerdict::Unread(TouchUnread::InBand)
        } else {
            TouchVerdict::Rest(Rest { _sealed: () })
        }
    }

    /// **Whether sector `k` is a plane its face lies in**: a planar face's
    /// tangent sector, or a sector that is no tangent cone at all (a planar
    /// face's piece, a cleared disc, or a ruled face's chord, which
    /// [`super::LinkFace::tangent`] says every planar reader takes as
    /// one). The one reading of "a plane" for two sectors on each other.
    pub(super) fn planar<T: Decide, R: Picture<T>>(link: &Link<T, R>, k: usize) -> bool {
        link.faces[k].tangent.is_none_or(|t| t.plane_exact)
    }

    /// **Whether sector `k` lies in sector `j`'s plane**: every ray of
    /// its fan reads on that plane. The first-order half of two planar
    /// sectors lying on each other ([`slit`]), and of a sheet on a planar
    /// face's whole plane (`second_order::along_a_line`).
    pub(super) fn in_plane_of<T: Decide, R: Picture<T>>(
        link: &Link<T, R>,
        k: usize,
        j: usize,
        rd: Reading<T>,
    ) -> bool {
        let t = &link.cone.sectors[j];
        link.cone.sectors[k].wedges.iter().all(|&(a, b)| {
            [a, b]
                .into_iter()
                .all(|q| link.cone.side(t, q, rd) == Some(Sign::Zero))
        })
    }

    /// **Whether `q` lies on sector `t`**: on its plane, inside it or on
    /// its bound (`Some(true)`); decidedly off the plane or outside the
    /// sector (`Some(false)`); `None` where either reading is in band.
    fn on_sector<T: Decide, R: Picture<T>>(
        cone: &Cone<T, R>,
        t: &super::Sector<T, R>,
        q: R,
        rd: Reading<T>,
    ) -> Option<bool> {
        match cone.side(t, q, rd)? {
            Sign::Positive | Sign::Negative => Some(false),
            Sign::Zero => Some(t.place(cone.p, q, rd).ok()? != Place::Outside),
        }
    }

    /// **Whether the segment `seg` crosses a sector of `others`, confirmed
    /// in the link's ball** ([`crosses`], read again with the segment's
    /// points drawn in): a crossing read only further out notes the
    /// reading in band.
    fn crosses_in_ball<T: Decide, R: Picture<T>>(
        link: &Link<T, R>,
        others: &[usize],
        rays: &[R],
        (c0, c1): (R, R),
        rd: Reading<T>,
        notes: &mut Notes,
    ) -> bool {
        if !crosses(&link.cone, others, rays, (c0, c1), rd, notes) {
            return false;
        }
        let near = |q| R::near(link.ball, link.cone.p, q);
        let (Some(n0), Some(n1)) = (near(c0), near(c1)) else {
            // No ball to confirm in: the crossing was read at its arm.
            return true;
        };
        let mut scratch = Notes::default();
        if crosses(&link.cone, others, rays, (n0, n1), rd, &mut scratch) {
            return true;
        }
        notes.in_band = true;
        false
    }

    /// **Whether two planar sectors of a tangent link lie on each other**
    /// over an area: one in the other's plane ([`in_plane_of`]) with a ray
    /// strictly inside the other or a wedge's middle inside it, read
    /// either way round. The faces then hold that area (`crates/topo/README.md`),
    /// which the planar link refuses as [`TouchUnread::Degenerate`], and so
    /// does this one, before its first order, horns or lenses are read.
    fn slit<T: Decide, R: Picture<T>>(link: &Link<T, R>, rd: Reading<T>) -> bool {
        let (p, sectors) = (link.cone.p, &link.cone.sectors);
        (0..sectors.len()).filter(|&k| planar(link, k)).any(|k| {
            (0..sectors.len())
                .filter(|&j| j != k && planar(link, j) && in_plane_of(link, k, j, rd))
                .any(|j| {
                    let inside = |q| sectors[j].place(p, q, rd).ok() == Some(Place::Inside);
                    sectors[k]
                        .wedges
                        .iter()
                        .any(|&(a, b)| inside(a) || inside(b) || inside(a.mid(b)))
                })
        })
    }

    /// **A tangent link whose lenses and lunes one order down are read**
    /// ([`super::second_order::lenses`]) over its remainder: its other
    /// sectors, each sector a lune's wedge ends inside cut short there (a
    /// whole plane less the wedge of a sheet tangent to it along a line),
    /// and its horns but the lunes' caps, each lens or lune cut out of the
    /// remainder's material (a void) or added to it (a sliver). The link
    /// rests where no other sector crosses a pair's wedge (a crossing,
    /// confirmed in the ball), no other horn's ray lies on its closed
    /// wedge, no other sector reaches a cap's ray, the remainder rests
    /// ([`one_material`]), and each pair's middle reads decidedly inside
    /// the remainder's material for a void and outside it for a sliver; a
    /// remainder of no sector and no horn has no material, and its pairs
    /// are then all one kind. The argument: `crates/topo/README.md`,
    /// beside the first-order one. A pair of the wrong kind for its region
    /// is [`crate::CurvedUnread::Unreadable`]; a horn or sector reaching
    /// it as above, or a reading in band, is [`TouchUnread::InBand`].
    fn lensed<T: Decide>(
        link: &Link<T, Dir<T>>,
        lenses: &[super::second_order::OneWedge<T>],
        band: Band,
        rd: Reading<T>,
    ) -> TouchVerdict {
        use super::second_order::Lens;
        let (p, sectors) = (link.cone.p, &link.cone.sectors);
        let unread = TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable));
        let paired = |k: usize| lenses.iter().any(|w| w.pair.contains(&k));
        let capped = |h: usize| lenses.iter().any(|w| w.caps.iter().any(|&(c, _)| c == h));
        let pieces: Vec<_> = (0..sectors.len())
            .filter(|&k| !paired(k))
            .map(|k| super::FaceSector {
                sector: sectors[k].clone(),
                face: link.faces[k].clone(),
            })
            .chain(lenses.iter().filter_map(|w| {
                w.rest.as_ref().map(|f| super::FaceSector {
                    sector: f.sector.clone(),
                    face: f.face.clone(),
                })
            }))
            .map(super::TangentPiece::Sector)
            .chain(
                (0..link.horns.len())
                    .filter(|&h| !capped(h))
                    .map(|h| super::TangentPiece::Horn(link.horns[h])),
            )
            .collect();
        let remainder = if pieces.is_empty() {
            None
        } else {
            match Link::of_tangent(p, pieces) {
                Ok(r) => Some(r),
                Err(why) => return TouchVerdict::Unread(why),
            }
        };
        if let Some(r) = &remainder {
            match one_material_tangent(r, band) {
                TouchVerdict::Rest(_) => {}
                other => return other,
            }
        }
        let rays = link.cone.rays();
        let mut notes = Notes::default();
        for w in lenses {
            let ([i, j], (a, b)) = (w.pair, w.wedge);
            let s = &sectors[w.own];
            let others: Vec<usize> = (0..sectors.len()).filter(|&k| k != i && k != j).collect();
            if crosses_in_ball(link, &others, &rays, (a, b), rd, &mut notes) {
                return TouchVerdict::Crossing;
            }
            // A horn whose ray reaches the closed wedge, or is read in band
            // of it, may enter the lens one order down, which nothing here
            // reads: refused in band. Another sector's ray needs no such
            // read. Strictly inside the wedge, some sector bounded along it
            // leaves the lens plane (the link closes there), and `crosses`
            // notes in band where the wedge meets it on that bound; sectors
            // bounded along it in the plane close into a sheet holding the
            // middle, which the remainder reads on, or a pair on each other,
            // refused as a slit, as coincident, or, a lens, where first order
            // reads its bound inside this one and its sheets fold. On the
            // wedge's bound it is a tie first order reads one order down,
            // where this lens's two sheets fold along their shared edge
            // (`parts`); so is a sheet in the lens plane holding the whole
            // wedge, the wedge's bounds lying inside it. A lune's own caps
            // close it; at a cap's ray `parts` reads the sheets but not the
            // cap between them, so no other sheet may reach that ray.
            let reaches = (0..link.horns.len())
                .filter(|&h| !w.caps.iter().any(|&(c, _)| c == h))
                .any(|h| {
                    let h = &link.horns[h];
                    on_sector(&link.cone, s, h.ends[0].0, rd) != Some(false)
                });
            // The sector that runs on past a mouth is no other sector, but
            // its fan past the wedge may come round to the cap's ray.
            let crowded = w.caps.iter().any(|&(_, r)| {
                others
                    .iter()
                    .map(|&k| &sectors[k])
                    .chain(w.rest.as_ref().map(|f| &f.sector))
                    .any(|t| on_sector(&link.cone, t, r, rd) != Some(false))
            });
            if reaches || crowded {
                notes.in_band = true;
            }
            let probe = Picture::mid(a, b);
            let around = match &remainder {
                // A remainder of horns alone is thorns of material.
                Some(r) => r.cone.material_round(probe, rd),
                None => Some(match lenses[0].kind {
                    Lens::Void => Material::In,
                    Lens::Sliver => Material::Out,
                }),
            };
            match (w.kind, around) {
                (Lens::Void, Some(Material::In)) | (Lens::Sliver, Some(Material::Out)) => {}
                // Belt and braces, reached by no row: an undecided reading
                // refuses rather than passes.
                (_, None) => notes.in_band = true,
                _ => return unread,
            }
        }
        if notes.in_band {
            TouchVerdict::Unread(TouchUnread::InBand)
        } else {
            TouchVerdict::Rest(Rest { _sealed: () })
        }
    }

    /// The reading over two links, `a` and `b`: one link's point read
    /// against the other's planes and rays is moved by both their ties
    /// ([`judge`]'s first paragraph), so twice their sum covers it.
    fn reading<T: Decide, R: Picture<T>>(a: &Link<T, R>, b: &Link<T, R>, band: Band) -> Reading<T> {
        Reading::tied(band, a.cone.tie + b.cone.tie)
    }

    /// The refusal of the first of `links` that does not close
    /// ([`Cone::closes`]), or `None` where every one does.
    fn held_closed<T: Decide, R: Picture<T>>(
        links: &[&Link<T, R>],
        rd: Reading<T>,
    ) -> Option<TouchVerdict> {
        links
            .iter()
            .find_map(|link| link.cone.held_closed(rd).err().map(TouchVerdict::Unread))
    }

    /// Where along a piece a reading is taken: its middle, then its
    /// quarter and sixteenth points from each end. A point stands in band
    /// of a plane only on a stretch of the piece (the distance is affine
    /// along it), and these sit at five distinct places, nearer each end
    /// in turn. Every point strictly inside a piece off the other link's
    /// faces reads the piece's one cell, and every point of a piece lying
    /// on one face of it reads that face, so the ladder chooses only how
    /// often a piece refuses, never what one that reads says: a point read
    /// on a face the piece does not lie on is passed over.
    fn ladder<T: Decide>() -> [T; 5] {
        [
            T::from_f64(0.5),
            T::from_f64(0.25),
            T::from_f64(0.75),
            T::from_f64(0.0625),
            T::from_f64(0.9375),
        ]
    }

    /// Whether the piece `c0`–`c1` crosses a face of `other` along a ray
    /// inside both: its ends decidedly on opposite sides of the face's
    /// plane, and the point between them on the plane inside the face's
    /// sector ([`Sector::place`](super::Sector::place): strictly inside a wedge, or on a ray two
    /// of its wedges share) and on none of the `rays` of either link that
    /// lie on the face — a cut, where another face of one link reaches
    /// the ray and neither material is a half-space there. Only the
    /// sectors in `cut` are read (their pieces built). A reading in band
    /// notes it, unless the point is decidedly outside the face.
    fn crosses<T: Decide, R: Picture<T>>(
        other: &Cone<T, R>,
        cut: &[usize],
        rays: &[R],
        (c0, c1): (R, R),
        rd: Reading<T>,
        notes: &mut Notes,
    ) -> bool {
        use Sign::{Negative, Positive, Zero};
        let p = other.p;
        for &k in cut {
            let t = &other.sectors[k];
            let sides = (other.side(t, c0, rd), other.side(t, c1, rd));
            let (s0, s1) = match sides {
                (Some(s0 @ (Positive | Negative)), Some(s1 @ (Positive | Negative)))
                    if s0 != s1 =>
                {
                    (s0, s1)
                }
                (Some(_), Some(_)) => continue,
                _ => (Zero, Zero),
            };
            let decided = s0 != Zero;
            let x = c0.meet(
                c1,
                (c0.offset(p, t.outward), s0),
                (c1.offset(p, t.outward), s1),
            );
            let place = x.and_then(|x| t.place(p, x, rd).ok());
            if decided && place == Some(Place::Inside) {
                // On a cut: a ray lying on the face, the point on it.
                let mut on_cut = Some(false);
                for &r in rays {
                    let on = match other.side(t, r, rd) {
                        Some(Zero) => match x.and_then(|x| r.turn(p, t.outward, x, rd).ok()) {
                            Some(Zero) => x
                                .and_then(|x| r.ahead(p, x, rd).ok())
                                .map(|a| a == Positive),
                            Some(_) => Some(false),
                            None => None,
                        },
                        Some(_) => Some(false),
                        None => None,
                    };
                    on_cut = match (on_cut, on) {
                        (Some(false), Some(false)) => Some(false),
                        (_, Some(true)) | (Some(true), _) => Some(true),
                        _ => None,
                    };
                }
                if on_cut == Some(false) {
                    return true;
                }
            }
            if place != Some(Place::Outside) {
                notes.in_band = true;
            }
        }
        false
    }
}

#[cfg(test)]
mod cone_fuzz;
#[cfg(test)]
mod cone_oracle;
#[cfg(test)]
mod dir_fuzz;
#[cfg(test)]
mod oracle_rows;
#[cfg(test)]
mod round_rows;

#[cfg(test)]
mod apex_rows;
#[cfg(test)]
mod chord_rows;
#[cfg(test)]
mod cleared_rows;
#[cfg(test)]
mod lens_rows;
mod picture;
mod second_order;
#[cfg(test)]
mod second_order_rows;
#[cfg(test)]
mod tangent_rows;

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::panic)]

    use super::*;

    fn band() -> Band {
        Band::linear(geom_core::Tol::witness()).expect("the witness tolerance is a band")
    }

    fn p(x: f64, y: f64, z: f64) -> Point3<f64> {
        Point3::new(x, y, z)
    }

    fn v(x: f64, y: f64, z: f64) -> Vec3<f64> {
        Vec3::new(x, y, z)
    }

    fn close(got: f64, want: f64, what: &str) {
        assert!((got - want).abs() < 1e-12, "{what}: {got}, not {want}");
    }

    const O: Point3<f64> = Point3::new(0.0, 0.0, 0.0);

    /// **A link from bare fans about `p`**: each face its outward normal and
    /// the real points of its sector in turn counterclockwise about it, one
    /// wedge between each two consecutive points, each under half a turn —
    /// a sector bounded by its first ray and its last. For rows that state a
    /// cone by hand rather than build a body.
    fn of_fans(p: Point3<f64>, fans: &[(Vec3<f64>, Vec<Point3<f64>>)]) -> Link<f64> {
        let sectors = fans
            .iter()
            .map(|(m, pts)| {
                assert!(pts.len() >= 2, "a fan holds a wedge");
                FaceSector::planar(Sector {
                    outward: *m,
                    apex: p,
                    wedges: pts.windows(2).map(|w| (w[0], w[1])).collect(),
                    closed: false,
                })
            })
            .collect();
        Link::of(p, sectors).unwrap_or_else(|why| panic!("the fans make a link: {why:?}"))
    }

    /// A block's corner at the origin, its material where `x, y, z ≤ 0`,
    /// or (`hole`) the corner of an octant hole cut into material, its
    /// material wherever any coordinate is negative.
    fn corner(hole: bool) -> Link<f64> {
        let s = if hole { 1.0 } else { -1.0 };
        let (x, y, z) = (p(s, 0.0, 0.0), p(0.0, s, 0.0), p(0.0, 0.0, s));
        of_fans(
            O,
            &[
                (v(1.0, 0.0, 0.0), vec![y, z]),
                (v(0.0, 1.0, 0.0), vec![z, x]),
                (v(0.0, 0.0, 1.0), vec![x, y]),
            ],
        )
    }

    /// The reflex top corner of an L-bracket at the origin: its material
    /// below `z = 0` and outside the notch `x, y > 0`. Its two rim edges
    /// are convex and the strut down from it concave: a saddle.
    fn saddle() -> Link<f64> {
        let (x, y, z) = (p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0), p(0.0, 0.0, -1.0));
        let (nx, ny) = (p(-1.0, 0.0, 0.0), p(0.0, -1.0, 0.0));
        of_fans(
            O,
            &[
                (v(0.0, 0.0, 1.0), vec![y, nx, ny, x]),
                (v(0.0, 1.0, 0.0), vec![x, z]),
                (v(1.0, 0.0, 0.0), vec![z, y]),
            ],
        )
    }

    /// The convex edge along `y` through the origin between the top face
    /// (`+z`) and the side face (`+x`): material where `x, z ≤ 0`.
    pub(super) fn ridge() -> Link<f64> {
        let (y, ny) = (p(0.0, 1.0, 0.0), p(0.0, -1.0, 0.0));
        of_fans(
            O,
            &[
                (v(0.0, 0.0, 1.0), vec![y, p(-1.0, 0.0, 0.0), ny]),
                (v(1.0, 0.0, 0.0), vec![ny, p(0.0, 0.0, -1.0), y]),
            ],
        )
    }

    fn offset(link: &Link<f64>, q: Point3<f64>) -> f64 {
        link.offset(q, band())
            .unwrap_or_else(|why| panic!("{q:?} reads: {why:?}"))
    }

    fn lowest(link: &Link<f64>, a: Point3<f64>, b: Point3<f64>) -> f64 {
        link.lowest_on((a, b), band())
            .unwrap_or_else(|why| panic!("{a:?}–{b:?} reads: {why:?}"))
    }

    /// **A point's offset is its true distance from the cone, negative
    /// inside**, at a block's corner, a hole's and a saddle's. Red if a
    /// hole's corner reads its empty octant as material, if an inner
    /// point reads its distance from a face it does not stand over, or if
    /// the saddle refuses or reads a single face's half-space.
    #[test]
    fn an_offset_is_the_distance_from_the_cone_negative_inside() {
        let (block, hole) = (corner(false), corner(true));
        close(offset(&block, O), 0.0, "the apex");
        close(offset(&block, p(0.01, -0.02, -0.03)), 0.01, "off the block");
        close(
            offset(&block, p(-0.01, -0.02, -0.03)),
            -0.01,
            "in the block",
        );
        close(
            offset(&block, p(0.03, 0.04, -1.0)),
            0.05,
            "beside the block's x–y edge, off both faces",
        );
        close(offset(&hole, p(0.01, 0.02, 0.03)), 0.01, "in the hole");
        close(
            offset(&hole, p(0.01, -0.02, 0.03)),
            -0.02,
            "in the hole's wall",
        );
        let l = saddle();
        close(
            offset(&l, p(0.02, -0.01, -0.5)),
            -0.01,
            "in the saddle's leg",
        );
        close(
            offset(&l, p(0.02, 0.01, -0.5)),
            0.01,
            "in the saddle's notch",
        );
        close(offset(&l, p(-0.3, -0.4, 0.2)), 0.2, "over the saddle's top");
    }

    /// **The lowest offset along a segment** over a ridge: a segment
    /// crossing it in the plane `x + z = h√2` reads its distance `h` from
    /// the ridge line outside and `h/√2` inside, where the two faces stand
    /// equally deep; a segment along the ridge reads its depth; one
    /// resting on a face reads zero however near the ridge. Red if a
    /// piece's nearest point or the faces' crossing is not a candidate.
    #[test]
    fn the_lowest_offset_along_a_segment_over_a_ridge() {
        let ridge = ridge();
        let n = v(1.0, 0.0, 1.0) / 2.0_f64.sqrt();
        for (h, cross, along) in [
            (0.0, 0.0, 0.0),
            (0.01, 0.01, 0.01 * 2.0_f64.sqrt()),
            (-0.01, -0.01 / 2.0_f64.sqrt(), -0.01),
        ] {
            let at = |q: Point3<f64>| q + n * h;
            close(
                lowest(&ridge, at(p(-1.0, 0.3, 1.0)), at(p(1.0, 0.3, -1.0))),
                cross,
                &format!("a segment crossing the ridge, h {h}"),
            );
            let lift = n * (h * 2.0_f64.sqrt());
            close(
                lowest(&ridge, p(0.0, -0.5, 0.0) + lift, p(0.0, 0.5, 0.0) + lift),
                along,
                &format!("a segment along the ridge, h {h}"),
            );
        }
        let eps = geom_core::Tol::witness().eps();
        for s in [eps, 0.1] {
            close(
                lowest(&ridge, p(-s, -0.5, 0.0), p(-s, 0.5, 0.0)),
                0.0,
                &format!("a segment resting {s} in from the ridge"),
            );
        }
    }

    /// **Inside the material the lowest offset is where two faces stand
    /// equally deep**, which no end and no piece's nearest point marks: a
    /// segment through the ridge's material from `(−1, ·, −0.2)` to
    /// `(−0.2, ·, −0.6)` is deepest at `t = 2/3`, `7/15` from both faces,
    /// while its ends stand `0.2` deep and its nearest point to the ridge
    /// line `0.28`. Red if the pairwise crossings are not candidates.
    #[test]
    fn the_deepest_point_of_a_segment_is_where_two_faces_tie() {
        close(
            lowest(&ridge(), p(-1.0, 0.3, -0.2), p(-0.2, 0.3, -0.6)),
            -7.0 / 15.0,
            "the tie's depth",
        );
    }

    /// **A link built off a live body reads its cell**: a unit cube's
    /// corner at the origin (material `x, y, z ≥ 0`), inside its edge
    /// along `z` at `(0, 0, 0.5)`, and inside its top face at
    /// `(0.5, 0.5, 1)`, each reading the offset of the cube's own
    /// material. Red if a builder gathers a wrong face, a face's sense
    /// flips the material, or a builder refuses a cube.
    #[test]
    fn a_link_off_a_body_reads_its_cell() {
        let cube = crate::test_support_fixtures::geometric_cube::<f64>(geom_core::Tol::witness());
        let body = &cube.body;
        let at = |q: Point3<f64>| {
            body.vertices
                .keys()
                .find(|&v| position(body, v).is_ok_and(|x| (x - q).norm() < 1e-12))
                .expect("a vertex there")
        };
        let corner = Link::at_point(body, at(O), band()).expect("the corner's link");
        close(
            offset(&corner, p(-0.01, 0.02, 0.03)),
            0.01,
            "off the corner",
        );
        close(offset(&corner, p(0.01, 0.02, 0.03)), -0.01, "in the cube");
        let (v0, v1) = (at(O), at(p(0.0, 0.0, 1.0)));
        let strut = body
            .edges
            .iter()
            .find(|(_, e)| {
                let ends = [
                    body.half_edges[e.he_plus].start,
                    body.half_edges[e.he_minus].start,
                ];
                ends.contains(&v0) && ends.contains(&v1)
            })
            .map(|(k, _)| k)
            .expect("the strut along z");
        let edge = Link::on_edge(body, strut, p(0.0, 0.0, 0.5), band()).expect("the strut's link");
        close(offset(&edge, p(-0.01, 0.2, 0.9)), 0.01, "off the strut");
        close(
            offset(&edge, p(0.03, 0.02, 0.9)),
            -0.02,
            "beside the strut, in the cube",
        );
        let top = body
            .faces()
            .map(|(k, _)| k)
            .find(|&f| {
                crate::face_normal::face_outward_normal(body, f)
                    .is_some_and(|n| (n.vec() - v(0.0, 0.0, 1.0)).norm() < 1e-12)
            })
            .expect("the top face");
        let face = Link::in_face(body, top, p(0.5, 0.5, 1.0), band()).expect("the top's link");
        close(offset(&face, p(0.9, 0.1, 1.02)), 0.02, "over the top");
        close(offset(&face, p(0.9, 0.1, 0.97)), -0.03, "under it");
    }

    /// **A point in band of a sector's plane that lies decidedly outside
    /// the sector reads as off that plane**, for the census's reading and
    /// `offset`'s alike: over a block's corner, a point half a metre off
    /// both side faces and in the band's sliver of the top face's plane is
    /// far outside the material ([`Cone::reads_over`]). Red if either
    /// refuses it, or reads it anything but outside.
    #[test]
    fn a_point_in_a_planes_sliver_outside_its_sector_reads_out() {
        let b = band();
        let z = 0.5 * (b.zero() + b.escalate());
        let q = p(0.5, 0.5, z);
        let block = corner(false);
        assert_eq!(
            block.reads(q, b),
            Some(Material::Out),
            "the census's reading"
        );
        close(
            offset(&block, q),
            0.5_f64.hypot(0.5).hypot(z),
            "the offset reads the distance from the apex, outside",
        );
    }

    /// **A direction along a bound two sectors share reads `Boundary`,
    /// in either order of the sectors, and one in band of it reads nothing
    /// decided**: along each edge of a block's corner, a hole's and a
    /// ridge, and moved off the edge square to it by half the band's zero
    /// (still on both planes and on the ray) or by half its escalation (in
    /// band of both). Red if a direction on the material's boundary reads
    /// In, Out or one sector, if reversing the sectors moves a reading, or
    /// if an in-band direction reads In, Out or `On`.
    #[test]
    fn a_direction_along_a_shared_bound_reads_boundary() {
        let b = band();
        let rows = [
            (
                "block",
                corner(false),
                corner(false),
                [v(-1.0, 0.0, 0.0), v(0.0, -2.0, 0.0), v(0.0, 0.0, -0.5)],
            ),
            (
                "hole",
                corner(true),
                corner(true),
                [v(1.0, 0.0, 0.0), v(0.0, 2.0, 0.0), v(0.0, 0.0, 0.5)],
            ),
            (
                "ridge",
                ridge(),
                ridge(),
                [v(0.0, 1.0, 0.0), v(0.0, -3.0, 0.0), v(0.0, 0.5, 0.0)],
            ),
        ];
        for (what, link, again, dirs) in rows {
            let flipped = reversed(again);
            for d in dirs {
                let u = d.normalize();
                // Two unit directions square to the edge.
                let a = u.cross(if u.x.abs() < 0.5 {
                    v(1.0, 0.0, 0.0)
                } else {
                    v(0.0, 1.0, 0.0)
                });
                let (a, c) = (a.normalize(), u.cross(a).normalize());
                let q = O + d;
                for l in [&link, &flipped] {
                    assert_eq!(
                        l.reads(q, b),
                        Some(Material::Boundary),
                        "{what} along {d:?}: on the boundary"
                    );
                    for (k, m) in [(0.5 * b.zero(), true), (0.5 * b.escalate(), false)] {
                        for off in [a + c, a - c, c - a, -a - c] {
                            let got = l.reads(q + off * (k / off.norm()), b);
                            let ok = if m {
                                got == Some(Material::Boundary)
                            } else {
                                matches!(got, None | Some(Material::Boundary))
                            };
                            assert!(ok, "{what} along {d:?}, {k:e} off it: reads {got:?}");
                        }
                    }
                }
            }
        }
    }

    /// **The link's ball reaches its nearest wedge's far side, and no
    /// farther**: one face up `z` whose wedges run `(3, 0, 0)–(0, 4, 0)`,
    /// 2.4 from the origin, and `(0, 4, 0)–(−5, 0, 0)`, `20/√41` from it,
    /// fills the ball of radius 2.4 and no larger. Red against a ball
    /// read from the wedges' farthest end (5), or any radius past the
    /// nearer segment.
    #[test]
    fn the_links_ball_reaches_its_nearest_wedge() {
        let link = of_fans(
            O,
            &[(
                v(0.0, 0.0, 1.0),
                vec![p(3.0, 0.0, 0.0), p(0.0, 4.0, 0.0), p(-5.0, 0.0, 0.0)],
            )],
        );
        close(link.ball.ball, 2.4, "the ball's radius");
    }

    /// `link` with its faces in reverse order.
    fn reversed(link: Link<f64>) -> Link<f64> {
        let mut faces = link.into_faces();
        faces.reverse();
        Link::of(O, faces).expect("the same link")
    }

    /// **A probe within the band of a cut ray reads no face's pairing**:
    /// a half-space `z ≥ 0` folded up from the `x` axis by a sliver
    /// `f·zero` wide, against a block's corner `z ≤ 0`, the sliver's
    /// piece's ladder points landing within the band of the block's edge
    /// along `x`. The two materials only touch. Red if any width reads a
    /// crossing.
    #[test]
    fn a_shared_bound_reading_certifies_no_crossing() {
        let b = band();
        let block = corner(false);
        let s = core::f64::consts::FRAC_1_SQRT_2;
        for f in [10.0, 12.0, 14.0, 16.0] {
            let w = f * b.zero();
            let a = of_fans(
                O,
                &[
                    (
                        v(0.0, s, -s),
                        vec![
                            p(-1.0, 0.0, 0.0),
                            p(-1.0, w * s, w * s),
                            p(0.0, s, s),
                            p(1.0, 0.0, 0.0),
                        ],
                    ),
                    (
                        v(0.0, 0.0, -1.0),
                        vec![p(1.0, 0.0, 0.0), p(0.0, -1.0, 0.0), p(-1.0, 0.0, 0.0)],
                    ),
                ],
            );
            assert_ne!(
                rest::judge(&a, &block, b),
                TouchVerdict::Crossing,
                "f {f}: z ≥ 0 against z ≤ 0"
            );
        }
    }

    /// **A piece read on a face it is not coplanar with is not a coplanar
    /// pair**: a reflex corner against a hole's corner turned by a few
    /// band widths over a short reach, so one piece's ladder point reads
    /// on the hole's floor while the piece leaves it at an angle. The
    /// two materials cross. Red if the pair reads a rest.
    #[test]
    fn a_piece_off_a_faces_plane_reads_no_pairing_with_it() {
        let b = band();
        let (z, r, theta) = (b.zero(), 1e-4, 0.5_f64);
        let phi = 10.3 * z / r;
        let (a, bb, d) = (
            p(1.0, 0.0, 0.0),
            p(theta.cos(), theta.sin(), 0.0),
            p(0.0, 0.0, -1.0),
        );
        let s = of_fans(
            O,
            &[
                (v(0.0, 0.0, 1.0), vec![a, bb]),
                (v(0.0, -1.0, 0.0), vec![d, a]),
                (v(-theta.sin(), theta.cos(), 0.0), vec![bb, d]),
            ],
        );
        let (c, sn) = (phi.cos(), phi.sin());
        let (e, f) = (p(r * c, r * sn, 0.0), p(-r * sn, r * c, 0.0));
        let hole = of_fans(
            O,
            &[
                (v(0.0, 0.0, -1.0), vec![f, e]),
                (v(-sn, c, 0.0), vec![e, p(0.0, 0.0, -r)]),
                (v(c, sn, 0.0), vec![p(0.0, 0.0, -r), f]),
            ],
        );
        assert!(
            !matches!(rest::judge(&s, &hole, b), TouchVerdict::Rest(_)),
            "a crossing never rests"
        );
    }

    /// **A needle wedge is read off its rays' bisector where its centroid
    /// reads nothing**: the corner a needle channel's leaning fill face
    /// meets two walls at (`tests/shell_role_reader.rs`,
    /// `a_needle_channel_whose_fill_face_leans_reads_its_side_off_its_seam`),
    /// the fill face's wedge 30ε across one way and a unit long the
    /// other. The wedge's centroid lies along its long ray, within the
    /// band of the floor's plane, so the only reference the parity has
    /// passes over; its rays' bisector reads the edge leaving along the
    /// wall's line behind the vertex, decidedly in front of the fill face,
    /// `Out`.
    #[test]
    fn a_needle_wedge_is_read_off_its_rays_bisector() {
        // The channel 30ε across, at the session's ε.
        let w = 30.0 * geom_core::Tol::witness().get().eps;
        let p = Point3::new(1.0, 0.5 + w, 0.5);
        let (y, tip) = (
            Point3::new(1.0, 0.8, 0.5),
            Point3::new(1.0, 0.5 + 1.5 * w, 0.5 + w),
        );
        let far = Point3::new(0.0, 0.5 + w, 0.5);
        let fan = |outward: Vec3<f64>, rays: Vec<Point3<f64>>| Fan {
            outward,
            apex: p,
            rays,
        };
        let cone = Cone::gathered(
            p,
            [
                fan(Vec3::new(1.0, 0.0, 0.0), vec![y, tip]),
                fan(Vec3::new(0.0, 0.0, -1.0), vec![far, y]),
                fan(Vec3::new(0.0, -2.0, 1.0).normalize(), vec![tip, far]),
            ],
            Vec::new(),
        )
        .expect("a cone");
        assert_eq!(
            cone.reads_tied(Point3::new(1.0, 0.5, 0.5), &[], band())
                .ok(),
            Some(Material::Out),
            "the edge along the wall's line behind the vertex"
        );
    }

    /// **A point square to a face's plane, at a reach its side clears,
    /// reads that side**: the line cone of one face the line runs inside
    /// (its plane's two halves about the line, material behind), and `q`
    /// at `1.2·Kε` square to the plane, as a `Kε`-wide fin's flank stands
    /// on a face across the fin's foot. Every reference stands a quarter
    /// turn from `q`, so the segment from `q` to a reference carried in to
    /// `q`'s distance clears the apex by only `q`'s reach over √2, in band;
    /// out at the reference's own reach it clears by about `q`'s reach.
    /// At `0.5·Kε` `q`'s own side is in band and nothing reads.
    #[test]
    fn a_point_square_to_a_face_reads_its_side_at_a_reach_its_side_clears() {
        let band = band();
        let k_eps = band.escalate();
        let r = 0.25;
        let fan = |rays: Vec<Point3<f64>>| Fan {
            outward: v(0.0, 0.0, 1.0),
            apex: O,
            rays,
        };
        let cone = Cone::gathered(
            O,
            [
                fan(vec![p(0.0, -r, 0.0), p(r, 0.0, 0.0), p(0.0, r, 0.0)]),
                fan(vec![p(0.0, r, 0.0), p(-r, 0.0, 0.0), p(0.0, -r, 0.0)]),
            ],
            Vec::new(),
        )
        .expect("a cone");
        let t = 1.2 * k_eps;
        assert_eq!(
            cone.reads_tied(p(0.0, 0.0, t), &[], band).ok(),
            Some(Material::Out),
            "in front of the face at 1.2·Kε"
        );
        assert_eq!(
            cone.reads_tied(p(0.0, 0.0, -t), &[], band).ok(),
            Some(Material::In),
            "behind the face at 1.2·Kε"
        );
        assert!(
            matches!(
                cone.reads_tied(p(0.0, 0.0, 0.5 * k_eps), &[], band),
                Err(Unread::Side { .. })
            ),
            "in band of the face at 0.5·Kε"
        );
    }

    /// **The winding between two sectors a quarter turn apart reads at a
    /// reach its sides clear**: `q` on a floor at `1.2·Kε` from the
    /// apex, `w` on a wall square to it at its own reach. Carried in to
    /// `q`'s distance, the segment would clear the apex by `q`'s reach
    /// over √2, in band.
    #[test]
    fn a_winding_a_quarter_turn_across_reads_at_a_reach_its_sides_clear() {
        let band = band();
        let r = 0.25;
        let fan = |outward: Vec3<f64>, rays: Vec<Point3<f64>>| Fan {
            outward,
            apex: O,
            rays,
        };
        let cone = Cone::gathered(
            O,
            [
                fan(
                    v(0.0, 0.0, 1.0),
                    vec![p(0.0, -r, 0.0), p(r, 0.0, 0.0), p(0.0, r, 0.0)],
                ),
                fan(
                    v(1.0, 0.0, 0.0),
                    vec![p(0.0, r, 0.0), p(0.0, 0.0, r), p(0.0, -r, 0.0)],
                ),
            ],
            Vec::new(),
        )
        .expect("a cone");
        let rd = metric::Reading::tied(band, cone.tie);
        let q = p(1.2 * band.escalate(), 0.0, 0.0);
        assert_eq!(
            cone.winds((0, q), (1, p(0.0, 0.0, 0.1)), rd),
            Some(0),
            "both in front of the other's plane, nothing between"
        );
    }

    /// **A bend in band at the reference's reach still reads behind
    /// both halves**: a sheet bent along the line by an angle that puts
    /// one half's far ray `2√2·zero` off the other half's plane at the
    /// rays' reach. Read at `q`'s distance the bend reads zero, and the
    /// arc misses the bent half; read at the reach it would be in band.
    /// The reference is read at `q`'s distance first, so the reading
    /// taken there stands.
    #[test]
    fn a_bend_in_band_at_the_references_reach_still_reads_behind_both() {
        let band = band();
        let (zero, k_eps) = (band.zero(), band.escalate());
        let r = 0.25;
        let alpha = 2.0 * 2f64.sqrt() * zero / r;
        let fan = |outward: Vec3<f64>, rays: Vec<Point3<f64>>| Fan {
            outward,
            apex: O,
            rays,
        };
        let cone = Cone::gathered(
            O,
            [
                fan(
                    v(-alpha, 0.0, 1.0).normalize(),
                    vec![p(0.0, -r, 0.0), p(r, 0.0, alpha * r), p(0.0, r, 0.0)],
                ),
                fan(
                    v(0.0, 0.0, 1.0),
                    vec![p(0.0, r, 0.0), p(-r, 0.0, 0.0), p(0.0, -r, 0.0)],
                ),
            ],
            Vec::new(),
        )
        .expect("a cone");
        for t in [3.0, 10.0, 100.0] {
            assert_eq!(
                cone.reads_tied(p(0.0, 0.0, -t * k_eps), &[], band).ok(),
                Some(Material::In),
                "behind both halves at {t}·Kε"
            );
        }
    }

    /// **A point on a face's interior, given its side, is read off the
    /// face; a sector whose side only a given reading decided is no
    /// parity reference**: a floor of two halves (outward `+z`, the
    /// material below), as a solid whose one face holds a line reads
    /// about it at a tangent kiss.
    /// - `q` within the band's zero of the floor, inside the `−x` half
    ///   and on no other sector: given behind that half it lies in the
    ///   material, given in front outside it, whether the other half is
    ///   given too or not; given nothing, it is on the half.
    /// - The two halves two faces about the line, `q` inside the one given
    ///   in front and on the other's plane outside it (a slab's edge along
    ///   its top under a round's wall, the round's bottom riding the top
    ///   beside it): outside.
    /// - `q` in band of the floor over the half, outside its zero, given
    ///   behind it: its place on the plane is no reading, the other half's
    ///   plane `q` lies in band of outside it, and no sector the cone's own
    ///   reading decided is left to read from: no reference.
    #[test]
    fn a_point_on_a_faces_interior_given_its_side_reads_off_the_face() {
        let band = band();
        let r = 0.25;
        let half = |rays: Vec<Point3<f64>>| Fan {
            outward: v(0.0, 0.0, 1.0),
            apex: O,
            rays,
        };
        let cone = Cone::gathered(
            O,
            [
                half(vec![p(0.0, r, 0.0), p(-r, 0.0, 0.0), p(0.0, -r, 0.0)]),
                half(vec![p(0.0, -r, 0.0), p(r, 0.0, 0.0), p(0.0, r, 0.0)]),
            ],
            Vec::new(),
        )
        .expect("a cone");
        let read = |q, given: &[(usize, Sign)]| cone.reads_given(q, given, Reading::plain(band));
        for h in [0.0, 0.3 * band.zero(), -0.3 * band.zero()] {
            let q = p(-1.0, 0.3, h);
            for (given, want) in [
                (vec![(0, Sign::Negative)], Material::In),
                (vec![(0, Sign::Positive)], Material::Out),
                (vec![(0, Sign::Negative), (1, Sign::Negative)], Material::In),
                (
                    vec![(0, Sign::Positive), (1, Sign::Positive)],
                    Material::Out,
                ),
            ] {
                assert_eq!(
                    read(q, &given).ok(),
                    Some(want),
                    "at {h:e}, given {given:?}"
                );
            }
            assert_eq!(
                read(q, &[]).ok(),
                Some(Material::On(0)),
                "at {h:e}, given nothing"
            );
        }
        // The half `q` lies in given in front, the other riding it.
        let q = p(-1.0, 0.3, 0.0);
        assert_eq!(
            read(q, &[(0, Sign::Positive), (1, Sign::Zero)]).ok(),
            Some(Material::Out),
            "under the round's wall, beside its bottom"
        );
        let q = p(-1.0, 0.3, (band.zero() + band.escalate()) / 2.0);
        assert!(
            matches!(
                read(q, &[(0, Sign::Negative)]),
                Err(Unread::ReferenceInBand)
            ),
            "in band, no reference: {:?}",
            read(q, &[(0, Sign::Negative)])
        );
    }

    /// **A given sector in band of `q` blocks the face reading** (review
    /// probe, F1): a closed cone of the disc `z = 0` and the plane
    /// `z = s·x` as two halves, `s` the band's middle, every sector given
    /// behind. `q` on the disc lies in band of the tilted plane, which may
    /// hold it: the reading is not the disc's. By parity it is `Out`.
    #[test]
    fn a_given_sector_in_band_of_q_blocks_the_face_reading() {
        let band = band();
        let (r, rd) = (0.25, Reading::plain(band));
        let s = 0.5 * (band.zero() + band.escalate());
        let m = v(-s, 0.0, 1.0).normalize();
        let tp = |x: f64, y: f64| p(x, y, s * x);
        let half = |rays| Fan {
            outward: m,
            apex: O,
            rays,
        };
        let cone = Cone::gathered(
            O,
            [
                half(vec![tp(0.0, r), tp(-r, 0.0), tp(0.0, -r)]),
                half(vec![tp(0.0, -r), tp(r, 0.0), tp(0.0, r)]),
            ],
            [v(0.0, 0.0, 1.0)],
        )
        .expect("a cone");
        assert_eq!(cone.closes(rd), Some(true));
        let q = p(1.0, 0.0, 0.0);
        assert!(
            cone.reads_given(q, &[], rd).is_err(),
            "the cone's own reading is in band"
        );
        let got = cone.reads_given(
            q,
            &[
                (0, Sign::Negative),
                (1, Sign::Negative),
                (2, Sign::Negative),
            ],
            rd,
        );
        assert!(
            !matches!(got, Ok(Material::In)),
            "below both planes is Out by parity: {got:?}"
        );
    }

    /// **A fin a slack thin is not read off one face** (review probe,
    /// F1): a floor (outward `−z`) and a face over it `1.5·zero` thick at
    /// its far edge, on a band with `K = 1.4` read over a `0.9·zero` tie.
    /// The upper face may hold `q` within the slack: no face reading.
    #[test]
    fn a_fin_a_slack_thin_is_not_read_off_one_face() {
        let zero = band().zero();
        let band = Band::new(zero, 1.4 * zero).expect("a band");
        let (s, r) = (1.5 * zero, 0.25);
        let cone = Cone::gathered(
            O,
            [
                Fan {
                    outward: v(0.0, 0.0, -1.0),
                    apex: O,
                    rays: vec![p(0.0, -r, 0.0), p(-r, 0.0, 0.0), p(0.0, r, 0.0)],
                },
                Fan {
                    outward: v(s, 0.0, 1.0).normalize(),
                    apex: O,
                    rays: vec![p(0.0, r, 0.0), p(-r, 0.0, s * r), p(0.0, -r, 0.0)],
                },
            ],
            Vec::new(),
        )
        .expect("a cone");
        let got = cone.reads_given(
            p(-1.0, 0.3, 0.0),
            &[(0, Sign::Negative), (1, Sign::Positive)],
            Reading::tied(band, 0.9 * zero),
        );
        assert!(
            got.is_err(),
            "the upper face may hold q within the slack: {got:?}"
        );
    }

    /// **The face reading takes `q` strictly inside one face, every other
    /// sector certified off it** (F1, F2):
    /// - a convex box corner (the positive octant), `q` on the edge between
    ///   two faces both given behind: on their bound, not inside either,
    ///   so read as without them, `In`;
    /// - the disc `z = 0` and a fan on it, `q` inside both: given only the
    ///   disc's side, the fan, given none, holds `q` and it reads on the
    ///   fan, as without the disc's side; given both, it is not read off
    ///   either (no reference, as without the face reading); `q` on the
    ///   fan's ray, given nothing, is on the boundary;
    /// - a lone sector, `q` on its ray, given behind: not read off it.
    #[test]
    fn the_face_reading_takes_q_strictly_inside_one_face_alone() {
        let band = band();
        let (r, rd) = (0.25, Reading::plain(band));
        let fan = |outward, rays| Fan {
            outward,
            apex: O,
            rays,
        };
        let corner = Cone::gathered(
            O,
            [
                fan(
                    v(-1.0, 0.0, 0.0),
                    vec![p(0.0, r, 0.0), p(0.0, r, r), p(0.0, 0.0, r)],
                ),
                fan(
                    v(0.0, -1.0, 0.0),
                    vec![p(0.0, 0.0, r), p(r, 0.0, r), p(r, 0.0, 0.0)],
                ),
                fan(
                    v(0.0, 0.0, -1.0),
                    vec![p(r, 0.0, 0.0), p(r, r, 0.0), p(0.0, r, 0.0)],
                ),
            ],
            Vec::new(),
        )
        .expect("a cone");
        let edge = p(1.0, 0.0, 0.0);
        assert_eq!(
            corner
                .reads_given(edge, &[(1, Sign::Negative), (2, Sign::Negative)], rd)
                .ok(),
            Some(Material::In),
            "on the box's edge, given both faces behind"
        );
        let sm = 0.1;
        let disc = Cone::gathered(
            O,
            [fan(v(0.0, 0.0, 1.0), vec![p(r, sm, 0.0), p(0.0, r, 0.0)])],
            [v(0.0, 0.0, 1.0)],
        )
        .expect("a cone");
        let both = p(1.0, 1.0, 0.0);
        assert_eq!(
            disc.reads_given(both, &[(1, Sign::Negative)], rd).ok(),
            Some(Material::On(0)),
            "the fan, given nothing, holds q"
        );
        let got = disc.reads_given(both, &[(0, Sign::Positive), (1, Sign::Negative)], rd);
        assert!(
            matches!(got, Err(Unread::ReferenceInBand)),
            "both given: not read off either: {got:?}"
        );
        assert_eq!(
            disc.reads_given(p(r, sm, 0.0), &[], rd).ok(),
            Some(Material::Boundary),
            "on the fan's ray"
        );
        let lone = Cone::of(
            O,
            vec![Sector {
                outward: v(0.0, 0.0, 1.0),
                apex: O,
                wedges: vec![(p(r, 0.0, 0.0), p(0.0, r, 0.0))],
                closed: false,
            }],
        )
        .expect("a cone");
        let got = lone.reads_given(p(1.0, 0.0, 0.0), &[(0, Sign::Negative)], rd);
        assert!(
            !matches!(got, Ok(Material::In)),
            "on the lone sector's ray, not read off it: {got:?}"
        );
    }

    /// **A given side's crossing stretch is read from `q`'s distance on
    /// that side**: `q` `0.5·zero` above a plane whose sector (a thin
    /// wedge round `−x`) it is given behind, and `w` on the plane outside
    /// the sector. The arc meets the plane on the stretch from where `q`
    /// stands within the band's zero of it, read on the given side, to
    /// `w`: that stretch decidedly misses the sector. Read on `q`'s own
    /// side of the plane, the stretch runs back past `q` into the
    /// sector, and the crossing is unplaced.
    #[test]
    fn a_given_sides_crossing_stretch_is_read_on_the_given_side() {
        let band = band();
        let r = 0.25;
        let ray = |deg: f64| p(r * deg.to_radians().cos(), r * deg.to_radians().sin(), 0.0);
        let cone = Cone::of(
            O,
            vec![Sector {
                outward: v(0.0, 0.0, 1.0),
                apex: O,
                wedges: vec![(ray(170.0), ray(190.0))],
                closed: false,
            }],
        )
        .expect("a cone");
        let q = p(-1.0, 0.3, 0.5 * band.zero());
        let w = p(1.0, 0.3, 0.0);
        assert_eq!(
            cone.crossing(
                &cone.sectors[0],
                Some(Sign::Negative),
                q,
                w,
                None,
                Reading::plain(band)
            )
            .ok(),
            Some(0),
            "given behind the plane, the stretch to w misses the sector"
        );
    }

    /// **A given side is taken where the cone's own reading did not decide
    /// against it**: a quarter of space behind a floor (`z = 0`) and a
    /// wall (`x = 0`), `q` far behind the wall and its side of the floor
    /// given. Decided by the cone the same way, the cone's sign; decided
    /// the other way (or given on the floor where the cone puts `q` off
    /// it), refused `Contradicted`; in band, or decided by the band and
    /// refused over a slack, the given side is taken, and the floor's
    /// crossing is read on that side: given in front of the floor `q` is
    /// out of the quarter, given behind it in.
    #[test]
    fn a_given_side_is_taken_where_the_cones_reading_did_not_decide_against_it() {
        let band = band();
        let r = 0.25;
        let cone = Cone::gathered(
            O,
            [
                Fan {
                    outward: v(0.0, 0.0, 1.0),
                    apex: O,
                    rays: vec![p(0.0, r, 0.0), p(-r, 0.0, 0.0), p(0.0, -r, 0.0)],
                },
                Fan {
                    outward: v(1.0, 0.0, 0.0),
                    apex: O,
                    rays: vec![p(0.0, -r, 0.0), p(0.0, 0.0, -r), p(0.0, r, 0.0)],
                },
            ],
            Vec::new(),
        )
        .expect("a cone");
        let plain = Reading::plain(band);
        let read = |h: f64, given: Sign, rd: Reading<f64>| {
            cone.reads_given(p(-1.0, 0.3, h), &[(0, given)], rd)
        };
        let contradicted = |got: Result<Material, Unread<f64>>| {
            matches!(
                got,
                Err(Unread::Side {
                    sector: 0,
                    why: Unsettled::Contradicted
                })
            )
        };
        assert_eq!(
            cone.reads_given(p(-1.0, 0.3, 0.5), &[], plain).ok(),
            Some(Material::Out),
            "above the floor"
        );
        assert_eq!(
            read(0.5, Sign::Positive, plain).ok(),
            Some(Material::Out),
            "given as decided"
        );
        for given in [Sign::Negative, Sign::Zero] {
            assert!(
                contradicted(read(0.5, given, plain)),
                "given {given:?} against a decided side"
            );
        }
        let in_band = 0.3 * band.zero();
        assert_eq!(
            cone.reads_given(p(-1.0, 0.3, in_band), &[], plain).ok(),
            Some(Material::On(0)),
            "on the floor, to the band"
        );
        let slack_refused = 2.0 * band.escalate();
        let tied = Reading::tied(band, 2.0 * band.escalate());
        for (h, rd, what) in [
            (in_band, plain, "in band"),
            (slack_refused, tied, "over the slack"),
        ] {
            assert_eq!(
                read(h, Sign::Positive, rd).ok(),
                Some(Material::Out),
                "{what}: given in front"
            );
            assert_eq!(
                read(h, Sign::Negative, rd).ok(),
                Some(Material::In),
                "{what}: given behind"
            );
            assert_eq!(
                read(h, Sign::Zero, rd).ok(),
                Some(Material::On(0)),
                "{what}: given on the floor"
            );
        }
        assert!(
            cone.reads_given(p(-1.0, 0.3, slack_refused), &[], tied)
                .is_err(),
            "over the slack, ungiven: the floor's side is not read"
        );
    }

    /// **The arc's clearance holds over the tie**: one thin wedge's
    /// reference at its reach `R`, and `q` at height `1.8·Kε` above its
    /// plane, `R/2` behind the apex from it, so the arc nearly opposes
    /// the reference. At `q`'s distance it clears the apex by about
    /// `0.9·Kε`, in band; out at the reference's reach by about
    /// `1.2·Kε`, and it reads. With the cone's corners off the point by a
    /// tie whose slack is `0.3·Kε`, `q`'s side still clears its plane,
    /// but the arc's clearance does not: a move of the apex by the slack
    /// could pass the segment across it.
    #[test]
    fn the_arcs_clearance_holds_over_the_tie() {
        let band = band();
        let k_eps = band.escalate();
        let r = 0.25;
        let half = |apex: Point3<f64>| Fan {
            outward: v(0.0, 0.0, 1.0),
            apex,
            rays: vec![p(r, -0.1 * r, 0.0), p(r, 0.1 * r, 0.0)],
        };
        let q = p(-0.5 * r, 0.0, 1.8 * k_eps);
        let untied = Cone::gathered(O, [half(O)], Vec::new()).expect("a cone");
        assert_eq!(
            untied
                .reads_given(q, &[], metric::Reading::tied(band, 0.0))
                .ok(),
            Some(Material::Out),
            "clear of the apex at the reference's reach"
        );
        let tie = 0.15 * k_eps;
        let tied = Cone::gathered(O, [half(p(0.0, tie, 0.0))], Vec::new()).expect("a cone");
        let rd = metric::Reading::tied(band, tied.tie);
        assert!(
            metric::sign_over(LINK_PLANE, Distance::of(q, O, v(0.0, 0.0, 1.0)), rd)
                == Some(Sign::Positive),
            "q's side clears its plane over the tie"
        );
        assert!(
            tied.reads_given(q, &[], rd).is_err(),
            "the arc does not clear the apex over the tie"
        );
    }

    /// **A corner off the point by its tie reads nothing in band**: an
    /// octant's corner standing `0.9·zero` below the point read about,
    /// in a band whose gap is narrow (`K = 1.5`). A probe `0.7·zero`
    /// under the corner's own floor plane, in band of it, stands
    /// `1.6·zero` under the same plane through the point, past the
    /// escalation threshold: read about the point alone it decides
    /// `Out`, a reading a band-sized move flips. Over twice the tie
    /// ([`metric::Reading::tied`]) it reads nothing; `4·zero` under the
    /// point it still decides `Out`.
    #[test]
    fn a_corner_off_the_point_by_its_tie_reads_nothing_in_band() {
        let zero = 1e-9;
        let band = Band::new(zero, 1.5 * zero).expect("a band");
        let p = Point3::new(0.0, 0.0, 0.0);
        let apex = Point3::new(0.0, 0.0, -0.9 * zero);
        let ray = |x: f64, y: f64, z: f64| apex + Vec3::new(x, y, z);
        let fan = |outward: Vec3<f64>, rays: Vec<Point3<f64>>| Fan {
            outward,
            apex,
            rays,
        };
        let (x, y, z) = (ray(1.0, 0.0, 0.0), ray(0.0, 1.0, 0.0), ray(0.0, 0.0, 1.0));
        let cone = Cone::gathered(
            p,
            [
                fan(Vec3::new(0.0, 0.0, -1.0), vec![y, x]),
                fan(Vec3::new(-1.0, 0.0, 0.0), vec![z, y]),
                fan(Vec3::new(0.0, -1.0, 0.0), vec![x, z]),
            ],
            Vec::new(),
        )
        .expect("a cone");
        let unread = cone
            .reads_tied(Point3::new(0.5, 0.5, -1.6 * zero), &[], band)
            .expect_err("in band of the corner's own floor");
        assert!(
            matches!(
                unread,
                Unread::Side {
                    sector: 0,
                    why: Unsettled::Slack
                }
            ),
            "the floor's side, decided by the band and unsettled by the tie: {unread:?}"
        );
        assert!(
            unread.escalation_as(band).is_none(),
            "a slack escalates nothing"
        );
        assert_eq!(
            cone.reads_tied(Point3::new(0.5, 0.5, -4.0 * zero), &[], band)
                .ok(),
            Some(Material::Out),
            "clear of it"
        );
    }

    /// **The link decides only through its doors** (S4 of `CONTACT-7`'s
    /// design). A levered reading of directions decides a verdict right
    /// wherever it is definite and wrong where its Zero is taken as one:
    /// the class five review rounds found one site at a time. So every
    /// sign a link decides comes through [`metric::sign_as`], whose
    /// [`metric::Distance`] is built only from a point and a plane, or a
    /// segment and a round carrier. This
    /// reads this module's source (all but its tests), the census's
    /// touch analysis (`census.rs`, from its banner to the backstop's
    /// header), and the boolean's side of the gathered cone, which
    /// builds a cone's rays and reads an own edge through it
    /// (`boolean::sectors::fans`, the line cone's `boolean::sectors::line_fans`, `bound_side::BoundSupport::point`,
    /// `boolean::vtxfac::cone_classes`), and holds:
    /// - every `Margin` door and every `decide` call lies inside `mod
    ///   metric` (one `Margin::of`);
    /// - no reading of two normals is called (`gradient_alignment(`,
    ///   `normals_alignment(`), and no pairing (`.pairing(`) is asked
    ///   anywhere it reads: two coplanar sectors' pairing is their facing
    ///   (`Distance::facing`);
    /// - nothing reads a bare sign: no `sign_within`, no
    ///   `definitely_positive(` (`validate`'s unnamed door), no
    ///   `enclosure_probe(` (an instrument nothing may branch on), no
    ///   `is_sign_negative`, `is_sign_positive`, `signum`, `copysign`,
    ///   `select_le_zero`, `partial_cmp` or `total_cmp`, and no
    ///   `classify_dihedral` (a levered classifier of its own). No code
    ///   needs one today, so the list has no exemption;
    /// - `Distance` is built in exactly seven places: its field is
    ///   private, `mod metric` holds exactly seven `Self(`, one inside each
    ///   of its constructors (the door's doc lists them), and no
    ///   `Distance(`, and those are the module's only functions returning
    ///   a `Distance`. So a product or a lever has no way to become one,
    ///   not even through an eighth constructor.
    ///
    /// - structure (`is_poison(`, `is_bounded(`, `point_value(`,
    ///   `plain_constant(`, `enclosure_hull(`, `structure_nonzero(`) is read
    ///   only at thirteen named call sites, each
    ///   occurring once: four in `Link::lowest_on` (a candidate that is no
    ///   bounded number is skipped; a candidate's location read as a
    ///   point; a band joining two points of a point segment), four in
    ///   `Round::lowest_on` (the same skip and location, the whole segment
    ///   standing in where an enclosure has no bounded least, and a point
    ///   scalar then reading its ends), two in `Round::reach_from_axis`
    ///   (a point exactly on the axis, and whether the scalar moves it),
    ///   two in `either` (a hull where the scalar holds one), and one in
    ///   `Distance::clearance` (a segment whose length may be zero);
    /// - no text is made of a number: no `format!(`, `format_args!`,
    ///   `write!`, `writeln!`, `write_fmt` or `to_string(`;
    /// - the reading one order down (`link/second_order.rs`, a child
    ///   module in its own file) holds to the module's rules: no
    ///   `Margin::`, `decide(` or pairing, no bare sign reader, no
    ///   structure read and no text made;
    /// - the boolean's side decides nothing of its own: none of the bare
    ///   sign readers above, no structure read, no text made, no reading
    ///   through the link's door (`sign_over`, `metric::`) and none
    ///   through the boolean's side readers (`side_code(`,
    ///   `pierce_side(`, `bound_read(`) but the one bound-side reading
    ///   at the two sites `cone_classes` hands the cone a side from
    ///   (`given_side(` for a partner's face, `datum.touched_side(` for the
    ///   touched face), each once. recl's line cone (`recl::sheet_side`,
    ///   `membership`) is outside this fence: it hands its cone sides
    ///   through the same reading.
    ///
    /// **What it cannot see.**
    /// - A sign decided through structure at a named site. The sites are
    ///   pinned by their text, so a new `(-x).sqrt().is_poison()` or
    ///   `x.point_value().is_some_and(|v| v < 0.0)` anywhere goes red; but
    ///   what a site is handed is not: `t` at the skip could be built from
    ///   a sign upstream, and only reading tells a skip from a decision.
    /// - A sign spelled through a needle-free route: a `Debug` string
    ///   reached through a helper outside this module and the census's
    ///   touch analysis, or a trait method under another name that reads
    ///   a sign (`Into<f64>` and a comparison, say).
    /// - A comparison of two reals: `Real` has no order, so `<` on a `T`
    ///   does not compile and needs no needle, but a value read out to
    ///   `f64` and compared would.
    /// - What `Distance::of` is handed. It takes the plane's normal on
    ///   trust: a normal scaled by a length is a lever spelled as a plane,
    ///   and a point built as `p + (q − p)·k` is a product spelled as a
    ///   point. Every caller passes a face's outward normal or a
    ///   normalized direction, and a real face point, a point
    ///   interpolated on a face's edge, a point of a segment `offset` is
    ///   asked about, or the point a refused candidate's ball reaches
    ///   toward a read one (`lowest_on`); that is checked by reading.
    /// - A caller outside topo: `Gap`'s cell arms only call
    ///   [`Link::offset`] and [`Link::lowest_on`].
    #[test]
    fn the_link_decides_only_through_its_doors() {
        use test_utils::source::{balanced_end, code_only};
        let own = include_str!("link.rs");
        let own = code_only(own);
        let module = &own[..own
            .find("\n#[cfg(test)]\nmod tests {")
            .expect("the module's tests")];
        let census = include_str!("census.rs");
        let census_code = code_only(census);
        let start = census
            .find("// ---- The touch analysis: arm 2's clear, condition 3.")
            .expect("the touch analysis's banner");
        let end = start
            + census[start..]
                .find("\n/// **The conservative loudness backstop**")
                .expect("the backstop's header after it");
        let touch = &census_code[start..end];
        // The boolean's side of the gathered cone: its corners off the
        // orbit's sectors, and the reading of each own edge through it.
        let item = |src: &'static str, anchor: &str| -> String {
            let src = code_only(src);
            let at = src
                .find(anchor)
                .unwrap_or_else(|| panic!("the boolean holds `{anchor}`"));
            let open = at + src[at..].find('{').expect("its body");
            src[at..balanced_end(&src, open).expect("its closing brace")].to_owned()
        };
        let fans = item(include_str!("boolean/sectors.rs"), "\npub(crate) fn fans<");
        let line_fans = item(
            include_str!("boolean/sectors.rs"),
            "\npub(crate) fn line_fans<",
        );
        let classes = item(
            include_str!("boolean/vtxfac.rs"),
            "\npub(crate) fn cone_classes<",
        );
        let point = item(
            include_str!("bound_side.rs"),
            "\n    pub(crate) fn point(self, base",
        );
        let body = |anchor: &str| -> core::ops::Range<usize> {
            let at = module
                .find(anchor)
                .unwrap_or_else(|| panic!("the module holds `{anchor}`"));
            let open = at + module[at..].find('{').expect("its body");
            open..balanced_end(module, open).expect("its closing brace")
        };
        let metric = body("\npub(crate) mod metric");
        let lowest_on = body("\n    pub fn lowest_on(\n");
        let round_lowest = body(
            "\n    pub fn lowest_on(&self, (x0, x1): (Point3<T>, Point3<T>)) -> Result<T, AtTheAxis>",
        );
        let either = body("\nfn either<");
        let reach_from_axis = body("\n    fn reach_from_axis(");
        let clearance = body("\n        pub(crate) fn clearance(");
        let of_dirs = body("\n        pub(crate) fn of_dirs(");
        let outside = |section: &str, needle: &str, allowed: &[&core::ops::Range<usize>]| {
            section
                .match_indices(needle)
                .map(|(i, _)| i)
                .filter(|i| !allowed.iter().any(|r| r.contains(i)))
                .map(|i| {
                    section[i.saturating_sub(60)..(i + 40).min(section.len())]
                        .trim()
                        .to_owned()
                })
                .collect::<Vec<String>>()
        };
        // The reading one order down, a child module in its own file.
        let second = code_only(include_str!("link/second_order.rs"));
        let second = &second[..];
        let mut stray = Vec::new();
        for needle in [
            "Margin::",
            "decide(",
            "gradient_alignment(",
            "normals_alignment(",
            ".pairing(",
        ] {
            stray.extend(outside(touch, needle, &[]));
            stray.extend(outside(second, needle, &[]));
        }
        for needle in ["Margin::", "decide("] {
            stray.extend(outside(module, needle, &[&metric]));
        }
        for needle in ["gradient_alignment(", "normals_alignment(", ".pairing("] {
            stray.extend(outside(module, needle, &[]));
        }
        for needle in [
            "sign_within",
            "definitely_positive(",
            "enclosure_probe(",
            "classify_dihedral",
            "is_sign_negative",
            "is_sign_positive",
            "signum",
            "partial_cmp",
            "total_cmp",
            "copysign",
            "select_le_zero",
            "format!(",
            "format_args!",
            "write!",
            "writeln!",
            "write_fmt",
            "to_string(",
        ] {
            stray.extend(outside(module, needle, &[]));
            stray.extend(outside(touch, needle, &[]));
            stray.extend(outside(second, needle, &[]));
        }
        // Structure, read only at these call sites, each where a candidate
        // is skipped or a branch hulled, never where a sign is decided.
        // Each must occur once in its body, so a second call goes red.
        let sites: Vec<core::ops::Range<usize>> = [
            (&lowest_on, ".all(|v| v.point_value().is_some());"),
            (
                &lowest_on,
                "roots.iter().all(|t| !t.is_poison() && t.is_bounded())",
            ),
            (&lowest_on, "if t.is_poison() || !t.is_bounded() {"),
            (
                &lowest_on,
                "let t = t.point_value().map_or(t, T::from_computed);",
            ),
            (
                &round_lowest,
                "let t = if t.is_poison() || !t.is_bounded() {",
            ),
            (&round_lowest, "T::zero().enclosure_hull(T::one())"),
            (&round_lowest, "t.point_value().map_or(t, T::from_computed)"),
            (&round_lowest, "if t.is_poison() {"),
            (
                &reach_from_axis,
                "if !parts.iter().all(|c| c.point_value() == Some(0.0)) {",
            ),
            (
                &reach_from_axis,
                "if parts.iter().all(|c| c.plain_constant() == Some(0.0)) {",
            ),
            (&either, "let both = lo.enclosure_hull(hi);"),
            (&either, "if both.is_poison() && !hi.is_poison() {"),
            (
                &clearance,
                "if geom_core::structure_nonzero((w - q).norm_squared()) {",
            ),
            (
                &of_dirs,
                "let at = if !geom_core::structure_nonzero(lesser) {",
            ),
        ]
        .into_iter()
        .map(|(r, site)| {
            let found: Vec<usize> = module[r.clone()]
                .match_indices(site)
                .map(|(i, _)| r.start + i)
                .collect();
            assert_eq!(found.len(), 1, "the structure site `{site}`, once");
            found[0]..found[0] + site.len()
        })
        .collect();
        let sites: Vec<&core::ops::Range<usize>> = sites.iter().collect();
        for needle in [
            "is_poison(",
            "is_bounded(",
            "point_value(",
            "plain_constant(",
            "enclosure_hull(",
            "structure_nonzero(",
        ] {
            stray.extend(outside(module, needle, &sites));
            stray.extend(outside(touch, needle, &[]));
            stray.extend(outside(second, needle, &[]));
        }
        for needle in [
            "Margin::",
            "decide(",
            "gradient_alignment(",
            "normals_alignment(",
            "sign_within",
            "sign_over",
            "metric::",
            "definitely_positive(",
            "enclosure_probe(",
            "classify_dihedral",
            "signum",
            "partial_cmp",
            "total_cmp",
            "copysign",
            "select_le_zero",
            "is_sign_negative",
            "is_sign_positive",
            "side_code(",
            "pierce_side(",
            "bound_read(",
            "is_poison(",
            "is_bounded(",
            "point_value(",
            "plain_constant(",
            "enclosure_hull(",
            "format!(",
            "format_args!",
            "write!",
            "writeln!",
            "write_fmt",
            "to_string(",
        ] {
            for boolean_side in [&fans, &line_fans, &classes, &point] {
                stray.extend(outside(boolean_side, needle, &[]));
            }
        }
        // A bound's side is read only through the one bound-side reading,
        // and only where `cone_classes` hands it to the cone: once for a
        // partner's face, once for the touched face.
        let handed: Vec<core::ops::Range<usize>> = [
            "super::sectors::given_side(dir, reach, s.datum(), rd, Unparted::Nothing)",
            "datum.touched_side(dir, reach, band)",
        ]
        .into_iter()
        .map(|site| {
            let found: Vec<usize> = classes.match_indices(site).map(|(i, _)| i).collect();
            assert_eq!(found.len(), 1, "the bound-side site `{site}`, once");
            found[0]..found[0] + site.len()
        })
        .collect();
        let handed: Vec<&core::ops::Range<usize>> = handed.iter().collect();
        for needle in [
            "given_side(",
            "datum.given(",
            "touched_side(",
            "datum.side(",
        ] {
            for boolean_side in [&fans, &line_fans, &point] {
                stray.extend(outside(boolean_side, needle, &[]));
            }
            stray.extend(outside(&classes, needle, &handed));
        }
        assert!(
            stray.is_empty(),
            "a decision in the link outside its doors: {stray:#?}"
        );
        let count =
            |needle: &str, r: &core::ops::Range<usize>| module[r.clone()].matches(needle).count();
        assert_eq!(
            count("Margin::", &metric),
            1,
            "the metric door's one `Margin::of`"
        );
        assert_eq!(
            count("Margin::of(", &metric),
            1,
            "the metric door's one `Margin::of`"
        );
        let door = &module[metric.clone()];
        assert!(
            door.contains("struct Distance<T>(T);"),
            "`Distance`'s field is private"
        );
        let of = body("\n        pub(crate) fn of(");
        let clearance = body("\n        pub(crate) fn clearance(");
        let apart = body("\n        pub(crate) fn apart(");
        let departure = body("\n        pub(crate) fn departure(");
        let apart_at = body("\n        pub(crate) fn apart_at(");
        let of_dir = body("\n        pub(crate) fn of_dir(");
        let of_dirs = body("\n        pub(crate) fn of_dirs(");
        let chord = body("\n        pub(crate) fn of_chord(");
        let parting_at = body("\n        pub(crate) fn parting_at(");
        let circle = body("\n        pub(crate) fn circle_off(");
        let facing = body("\n        pub(crate) fn facing(");
        let off = body("\n        pub(crate) fn off(");
        let at = body("\n        pub(crate) fn at(");
        let doors = [
            &of,
            &clearance,
            &apart,
            &departure,
            &apart_at,
            &of_dir,
            &of_dirs,
            &chord,
            &parting_at,
            &circle,
            &facing,
            &off,
            &at,
        ];
        assert!(
            doors.iter().all(|r| metric.contains(&r.start)),
            "every `Distance` constructor is in `mod metric`"
        );
        // Every `Distance` the module builds is built inside one of its
        // named constructors: a quantity none of them builds cannot be
        // decided here.
        let builds: Vec<usize> = module
            .match_indices("Self(")
            .chain(module.match_indices("Distance("))
            .map(|(i, _)| i)
            .filter(|i| metric.contains(i))
            .collect();
        assert!(
            !builds.is_empty() && builds.iter().all(|i| doors.iter().any(|r| r.contains(i))),
            "a `Distance` built outside its named constructors: {builds:?}"
        );
        // No constructor of a cone of directions takes a free vector or a
        // free weight beside its named object: the directions come as
        // `UnitVec3` or as a `Dir`, a plane's normal as the one `Vec3`.
        for (name, r) in [
            ("apart_at", &apart_at),
            ("chord", &chord),
            ("parting_at", &parting_at),
        ] {
            let head = &module[r.start..module[r.start..].find('{').map_or(r.end, |e| r.start + e)];
            assert!(
                !head.contains("Vec3<T>")
                    || head.matches("Vec3<T>").count() == head.matches("UnitVec3<T>").count(),
                "`Distance::{name}` takes a free vector: {head}"
            );
        }
        assert!(
            door[departure.start - metric.start..departure.end - metric.start].contains(
                "Departure::Rise(dir) => geom_brep::rise(dir, n, arm).value(),\n                \
                 Departure::Parted(bend) => geom_brep::parting(bend, n, arm).value(),"
            ),
            "`Distance::departure` is a first-order rise or a second-order parting, and \
             nothing else"
        );
        assert!(
            door[departure.start - metric.start..departure.end - metric.start].contains(
                "Departure::Jet(dir, bend) => {\n                    \
                 geom_brep::rise(dir, n, arm).value() + geom_brep::parting(bend, n, arm).value()"
            ),
            "`Distance::departure`'s jet is the rise and the parting together, and nothing else"
        );
        // A bound's side of a face is decided at the metric's door at both
        // orders: no gate of its own in the first order or the descent.
        let bound_side = include_str!("bound_side.rs");
        for anchor in ["\nfn first_order_as<", "\n    fn read_down("] {
            let reading = item(bound_side, anchor);
            for needle in [
                "decide(",
                "decide_reported(",
                "Margin::",
                "departure_side_reported(",
                "parting_side(",
                "enters_material(",
                "metric::sign_as(",
            ] {
                assert!(
                    !reading.contains(needle),
                    "bound_side's `{anchor}` decides through `{needle}`, outside the metric door"
                );
            }
            assert!(
                reading.contains("metric::settle"),
                "bound_side's `{anchor}` decides through `metric::settle_as` or \
                 `metric::settle_reported`"
            );
        }
        assert!(
            door[facing.start - metric.start..facing.end - metric.start]
                .contains("Self(geom_brep::rise(along, n, reach).value())"),
            "`Distance::facing` is a departure's first order of a sector's normal, and nothing else"
        );
        assert!(
            door[off.start - metric.start..off.end - metric.start]
                .contains("match round.lowest_on(seg) {\n                Ok(d) => Some(Self(d)),"),
            "`Distance::off` is the round carrier's closed form, and nothing else"
        );
        assert!(
            door[at.start - metric.start..at.end - metric.start]
                .contains("match round.offset(q) {\n                Ok(d) => Some(Self(d)),"),
            "`Distance::at` is the round carrier's closed form at a point, and nothing else"
        );
        assert_eq!(
            door.matches("-> Self").count()
                + door.matches("-> Option<Self>").count()
                + door.matches("-> [Self; 2]").count()
                + door.matches("-> Distance").count()
                - door
                    .matches("impl Fn(geom_core::Lever<T>) -> Distance")
                    .count(),
            doors.len(),
            "`mod metric`'s only functions returning a `Distance` are its named constructors"
        );
    }
}

/// **A parity arc's clearance is posed so nothing vanishes with the
/// pose** (`work/onecopy/link-near-clearance-divides-by-a-vanishing-bisector.md`).
/// Two ends at one distance `ρ` from the apex, `δ` short of opposite:
/// the segment between them passes the apex at `ρ·sin(δ/2)`. Down to
/// `δ = 0`, where the old bisector `normalize(q̂ + ŵ)` was a 0/0 NaN and,
/// just above it, rounding noise that read the ends up to `±ρ` along it,
/// the clearance reads that distance to the coordinates' rounding
/// (a few ulps of their magnitude, `|p| + ρ`), the arc reads wherever
/// that clears the band, and the apex itself reads `Zero`, not a NaN's
/// escalation. Two coincident points read `0` apart, not NaN
/// ([`super::metric::Distance::apart`]). Red under the bisector reading
/// (a clear arc refused, or the NaN's escalation at `δ = 0`).
#[cfg(test)]
#[allow(clippy::expect_used)]
mod clearance_rows {
    use geom_core::{Band, Bounds, Interval, Point3, Real, Tol};

    use super::{ArcReach, Reading, Unsettled, metric::Distance};

    #[test]
    fn nearly_opposite_ends_read_the_segments_own_clearance() {
        let band = Band::linear(Tol::witness()).expect("a band");
        let p = Point3::new(0.25, -0.5, 0.75);
        let mut decided = 0;
        for rho in [1e-3, 1.0, 1.118_033_988_749_895, 2.02, 1e3] {
            for alpha in [0.0, 0.3, 1.0, 2.5, -1.9] {
                for delta in [0.0, 1e-16, 1e-14, 1e-12, 1e-9, 1e-6, 1e-3, 0.1] {
                    let at = |a: f64| p + geom_core::Vec3::new(a.cos(), a.sin(), 0.0) * rho;
                    let (q, w) = (at(alpha), at(alpha + core::f64::consts::PI + delta));
                    let truth = rho * (0.5 * delta).sin();
                    let read = Distance::clearance(p, (q, w)).metres();
                    assert!(
                        (read - truth).abs()
                            <= 8.0 * f64::EPSILON * (rho + (p - Point3::origin()).norm()),
                        "ρ {rho}, α {alpha}, δ {delta}: the clearance {read} against {truth}"
                    );
                    for arc in [ArcReach::Near, ArcReach::Out] {
                        let got = arc.clears_as(p, q, w, Reading::plain(band));
                        if truth > 2.0 * band.escalate() {
                            assert!(got.is_ok(), "ρ {rho}, δ {delta}: {got:?}");
                            decided += 1;
                        }
                    }
                }
            }
        }
        assert!(decided > 0, "the family reaches clear arcs");
        // On the apex itself: zero, the band's own refusal, not a NaN's.
        let (q, w) = (
            p + geom_core::Vec3::new(1.0, 0.0, 0.0),
            p - geom_core::Vec3::new(1.0, 0.0, 0.0),
        );
        let got = ArcReach::Near.clears_as(p, q, w, Reading::plain(band));
        assert!(matches!(got, Err(Unsettled::Zero(..))), "{got:?}");
        // Two points apart: their distance, and `0` (not NaN) on one point.
        let r = Point3::new(1.25, 0.5, -2.0);
        assert_eq!(Distance::apart(p, p).metres(), 0.0);
        assert_eq!(Distance::apart(r, p).metres(), (r - p).norm());
    }

    /// **A segment of no length clears `p` by its point's distance**:
    /// coincident ends, ends so near that the squared length underflows,
    /// and (at `Interval`) two straddling enclosures of one point read
    /// `|q − p|`, and the arc reads, where the segment reading's `0/0`
    /// foot read NaN, or an invalid enclosure, and refused in band. A reference
    /// along `q`'s own ray at `q`'s distance is `q` itself, so this is the
    /// arc a parity reading meets whenever `q` stands on a reference's
    /// ray. Red with the structural read removed from
    /// [`Distance::clearance`].
    #[test]
    fn a_segment_of_no_length_clears_by_its_points_distance() {
        let band = Band::linear(Tol::witness()).expect("a band");
        let p = Point3::new(0.25, -0.5, 0.75);
        let q = Point3::new(1.25, 0.5, -2.0);
        let truth = (q - p).norm();
        let short = q + geom_core::Vec3::new(1e-170, 0.0, 0.0);
        for w in [q, short] {
            let read = Distance::clearance(p, (q, w)).metres();
            assert!(
                (read - truth).abs() <= 4.0 * f64::EPSILON * truth,
                "{read} against {truth}"
            );
            for arc in [ArcReach::Near, ArcReach::Out] {
                let got = arc.clears_as(p, q, w, Reading::plain(band));
                assert!(got.is_ok(), "{w:?}: {got:?}");
            }
        }
        // At the interval scalar: the degenerate hull reads its point's
        // enclosure, which holds the distance.
        let iv = |x: Point3<f64>| {
            Point3::new(
                Interval::from_f64(x.x),
                Interval::from_f64(x.y),
                Interval::from_f64(x.z),
            )
        };
        let read = Distance::clearance(iv(p), (iv(q), iv(q))).metres();
        assert!(!read.is_poison(), "{read:?}");
        assert!(
            read.lo() <= truth && truth <= read.hi(),
            "{read:?} holds {truth}"
        );
        // Two straddling enclosures of one point: `|w − q|²` holds zero
        // without being it, and the segment reading's divide would be
        // invalid. The hull's distance holds the truth, and the arc reads.
        let around = |x: Point3<f64>, h: f64| {
            let b = |c: f64| Interval::from_bounds(c - h, c + h);
            Point3::new(b(x.x), b(x.y), b(x.z))
        };
        let (qi, wi) = (around(q, 1e-15), around(q, 2e-15));
        let read = Distance::clearance(iv(p), (qi, wi)).metres();
        assert!(read.is_bounded(), "{read:?}");
        assert!(
            read.lo() <= truth && truth <= read.hi(),
            "{read:?} holds {truth}"
        );
        for arc in [ArcReach::Near, ArcReach::Out] {
            let got = arc.clears_as(iv(p), qi, wi, Reading::plain(band));
            assert!(got.is_ok(), "the straddle: {got:?}");
        }
    }
}

/// **The touch analysis's ties read a distance, not a projection onto
/// its own direction** (PR 6734): a point on its foot reads `0` apart,
/// Zero, where the old spelling `Distance::of(x, f, (x − f).normalize())`
/// read a 0/0 NaN, unread.
/// - `Link::lowest_on`'s `meets` ([`super::on_foot`]): on a segment of
///   enclosures (`point == false`), a candidate on its foot is joined,
///   where the NaN fell to the `point` flag and the candidate was dropped.
///   Red under the old spelling.
/// - `Link::touches`' ray tie ([`super::off_ray`]): `q` exactly on a
///   closed ray reads the tie Zero, where the NaN left it unread. Red
///   under the old spelling. `touches`' verdict, near, is the same either
///   way, and is pinned with its reading.
#[cfg(test)]
#[allow(clippy::expect_used)]
mod tie_rows {
    use geom_core::{Band, Interval, Point3, Sign, Tol};

    use super::{Reading, off_ray, on_foot, tests::ridge};

    #[test]
    fn a_point_on_its_foot_is_joined_and_touches() {
        let band = Band::linear(Tol::witness()).expect("a band");
        let x = Point3::new(0.25, -0.5, 0.75);
        // `meets` on a segment of enclosures: a point on its foot joins.
        assert!(on_foot(x, x, false, band));
        let w = 1e-15;
        let b = |c: f64| Interval::from_bounds(c - w, c + w);
        let xi = Point3::new(b(x.x), b(x.y), b(x.z));
        assert!(on_foot(xi, xi, false, band), "an enclosure on its own foot");
        assert!(!on_foot(
            x,
            x + geom_core::Vec3::new(0.0, 0.0, 1e-3),
            false,
            band
        ));
        // `touches` with `q` on the ridge's `+y` ray: the tie reads Zero.
        let (o, y) = (Point3::new(0.0, 0.0, 0.0), Point3::new(0.0, 1.0, 0.0));
        let q = Point3::new(0.0, 0.5, 0.0);
        assert_eq!(off_ray(q, o, y, band), Some(Sign::Zero));
        assert_eq!(
            off_ray(Point3::new(0.0, 0.5, 1e-3), o, y, band),
            Some(Sign::Positive)
        );
        let ridge = ridge();
        assert!(ridge.touches(q, Reading::plain(band)));
        assert!(!ridge.touches(Point3::new(-0.5, 0.5, -0.5), Reading::plain(band)));
    }
}

/// **A lone whole plane has no reference to read by, whatever the
/// band** (PR 6637's delta review): a cone of one whole plane (no wedge),
/// read off its plane with and without a given side, refuses
/// [`Unread::NoReference`], the limit, never [`Unread::ReferenceInBand`].
#[cfg(test)]
#[allow(clippy::expect_used)]
mod no_reference_rows {
    use geom_core::{Band, Point3, Sign, Tol, Vec3};

    use super::{Cone, Reading, Unread};

    #[test]
    fn a_lone_whole_plane_has_no_reference_whatever_the_band() {
        let band = Band::linear(Tol::witness()).expect("a band");
        let o = Point3::new(0.0, 0.0, 0.0);
        let cone = Cone::gathered(o, Vec::new(), [Vec3::new(0.0, 0.0, 1.0)]).expect("a cone");
        for z in [1.0, -1.0] {
            let q = Point3::new(1.0, 0.0, z);
            let side = if z > 0.0 {
                Sign::Positive
            } else {
                Sign::Negative
            };
            for given in [vec![], vec![(0, side)]] {
                let got = cone.reads_given(q, &given, Reading::plain(band));
                assert!(
                    matches!(got, Err(Unread::NoReference)),
                    "at {q:?}, given {given:?}: {got:?}"
                );
            }
        }
    }
}

/// Each cone refusal's standing on a ladder, as its variant's doc
/// states its `[failure.taxonomy]` row: a band reading is kept in band
/// (a margin by its margin), a given side the cone contradicts aborts,
/// and where no reference read, a cone no band gives one is a limit and
/// one a tighter band may is in band.
#[cfg(test)]
#[allow(clippy::expect_used)]
mod standing_rows {
    use geom_brep::ladder::{Aborts, Refusal};
    use geom_core::{Band, Indeterminate, MarginDiag, Point3, Vec3};

    use super::{Distance, Unread, Unsettled};

    #[test]
    fn a_band_reading_is_in_band_and_a_contradiction_aborts() {
        assert_eq!(Unsettled::<f64>::Unplaced.refusal(), Ok(Refusal::InBand));
        assert_eq!(Unsettled::<f64>::Slack.refusal(), Ok(Refusal::InBand));
        assert_eq!(Unsettled::<f64>::Contradicted.refusal(), Err(Aborts));
        let arc = Unread::<f64>::Arc {
            sector: Some(1),
            why: Unsettled::Unplaced,
        };
        assert_eq!(arc.refusal(), Ok(Refusal::InBand));
        assert_eq!(Unread::<f64>::NoReference.refusal(), Ok(Refusal::Limit));
        assert_eq!(
            Unread::<f64>::ReferenceInBand.refusal(),
            Ok(Refusal::InBand)
        );
        let origin = Point3::new(0.0, 0.0, 0.0);
        let zero = Unsettled::Zero("t", Distance::of(origin, origin, Vec3::new(0.0, 0.0, 1.0)));
        assert_eq!(zero.refusal(), Ok(Refusal::InBand));
        let diag = Indeterminate {
            margin: MarginDiag::value(5e-9),
            band: Band::new(1e-9, 1e-8).expect("a valid band"),
            predicate: Some("t"),
            terminal_sliver: false,
        };
        assert_eq!(
            Unsettled::<f64>::InBand(diag).refusal(),
            Ok(Refusal::Margin(diag))
        );
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod turn_unread_rows {
    use geom_core::ladder::Undecided;
    use geom_core::{Band, Indeterminate, MarginDiag};

    use super::{TouchUnread, Unsettled, turn_unread};

    /// **A poisoned turn reading stops the piece-end argmin**: the fold
    /// classifies a side that read nothing by its escalation, so a
    /// poisoned margin aborts and is never superseded by a candidate that
    /// closes the question, while a point margin in band is kept. Red
    /// where every undecided turn maps to in band, as it did before the
    /// one classifier ([`Undecided::of`]).
    #[test]
    fn a_poisoned_turn_reading_escalates_and_an_in_band_one_is_kept() {
        let band = Band::new(1e-9, 1e-8).expect("a valid band");
        let cause = |margin| Indeterminate {
            margin,
            band,
            predicate: Some("link_wedge"),
            terminal_sliver: false,
        };
        assert_eq!(
            turn_unread::<f64>(Unsettled::InBand(cause(MarginDiag::INVALID))),
            Undecided::Aborts(TouchUnread::PieceInBand),
            "a poisoned margin aborts"
        );
        assert_eq!(
            turn_unread::<f64>(Unsettled::InBand(cause(MarginDiag::value(5e-9)))),
            Undecided::InBand(TouchUnread::PieceInBand),
            "a point margin in band is kept"
        );
        assert_eq!(
            turn_unread::<f64>(Unsettled::Slack),
            Undecided::InBand(TouchUnread::PieceInBand),
            "the slack's reading is in band"
        );
        assert_eq!(
            turn_unread::<f64>(Unsettled::Contradicted),
            Undecided::Aborts(TouchUnread::PieceInBand),
            "a contradiction aborts"
        );
    }
    /// **[`face_piece`]'s turn order keeps a poisoned side as an abort**
    /// ([`turn_order`], which the piece-end fold's argmin reads): two
    /// points at one turn whose side reads a poisoned margin (a NaN
    /// coordinate) stop the argmin, and two decided apart order. Red where
    /// the order maps a side that read nothing straight to in band, which
    /// would let a candidate decided nearer supersede the poison.
    #[test]
    fn the_piece_end_order_stops_on_a_poisoned_side() {
        use super::{Reading, Turn, turn_order};
        use core::cmp::Ordering;
        use geom_core::{Point3, Vec3};
        let band = Band::new(1e-9, 1e-8).expect("a valid band");
        let rd = Reading {
            band,
            slack: None,
            own: false,
        };
        let (p, m) = (Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let left = |x: f64, y: f64| (Turn::Left, Point3::new(x, y, 0.0));
        assert_eq!(
            turn_order(p, m, rd, left(1.0, 1.0), left(f64::NAN, 1.0)),
            Err(Undecided::Aborts(TouchUnread::PieceInBand)),
            "a poisoned side aborts"
        );
        assert!(
            matches!(
                turn_order(p, m, rd, left(1.0, 1.0), left(-1.0, 1.0)),
                Ok(Ordering::Less | Ordering::Greater)
            ),
            "two sides decided apart order"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod dir_rows {
    use super::{Dir, Reading, Sign, metric};
    use geom_brep::LeverBounds;
    use geom_core::test_support::fixture_lever;
    use geom_core::{Band, UnitVec3, Vec3};

    fn band() -> Band {
        Band::new(1e-9, 1.5e-9).unwrap()
    }

    fn between(below: f64, above: f64) -> LeverBounds<f64> {
        LeverBounds::Between {
            below: fixture_lever(below),
            above: fixture_lever(above),
        }
    }

    fn unit(x: f64, y: f64, z: f64) -> UnitVec3<f64> {
        UnitVec3::squared(Vec3::new(x, y, z))
    }

    const NAMES: (&str, &str) = (super::LINK_PLANE, super::LINK_PLANE_STRADDLE);

    /// **A direction's side of a plane is read at both bounds of its arm,
    /// and only where they agree.** A tilt `t` off the plane at an arm
    /// known within `[1, 2]`: definite at both bounds reads its sign;
    /// within the band's zero at both reads Zero; within the zero at the
    /// bound from below and past the escalation at the bound from above
    /// is no verdict (the straddle), where a reading at either bound alone
    /// would have answered.
    #[test]
    fn a_directions_side_is_agreed_at_both_bounds_of_its_arm() {
        let n = Vec3::new(0.0, 0.0, 1.0);
        let rd = Reading::plain(band());
        let side = |t: f64| Dir::at(unit(1.0, 0.0, t), between(1.0, 2.0)).side(NAMES, n, rd);
        assert_eq!(
            side(1e-6).ok(),
            Some(Sign::Positive),
            "definite at both bounds"
        );
        assert_eq!(
            side(-1e-6).ok(),
            Some(Sign::Negative),
            "definite at both bounds"
        );
        assert_eq!(side(1e-10).ok(), Some(Sign::Zero), "Zero at both bounds");
        let straddle = side(8e-10);
        assert!(
            matches!(straddle, Err(metric::Refusal::InBand(_))),
            "Zero at 1, past the escalation at 2: the straddle, not a verdict: {straddle:?}"
        );
    }

    /// **A turn between two rays is levered at the lesser of their arms**:
    /// a ray of arm 1e3 and one of arm 1, `5e-10` apart, read Zero, the
    /// stretch both run; read at the greater arm (the mutant `self.arm`
    /// in place of `self.arm.min(x.arm)` in [`Dir::turn`]) it would be a
    /// definite turn of half a micron.
    #[test]
    fn a_turn_is_levered_at_the_lesser_of_its_two_arms() {
        let m = Vec3::new(0.0, 0.0, 1.0);
        let rd = Reading::plain(band());
        let long = Dir::at(unit(1.0, 0.0, 0.0), LeverBounds::Exact(fixture_lever(1e3)));
        let short = Dir::at(
            unit(1.0, 5e-10, 0.0),
            LeverBounds::Exact(fixture_lever(1.0)),
        );
        assert_eq!(long.turn(NAMES, m, short, rd).ok(), Some(Sign::Zero));
        assert_eq!(short.turn(NAMES, m, long, rd).ok(), Some(Sign::Zero));
        // Drawn between them, the direction reads the wedge's far side
        // along it, `|v| / (1/1e3 + 1/1)`: about 2, past the short arm,
        // short of the long one.
        let drawn = Dir::drawn(long, 1.0, short, 1.0);
        let v = (unit(1.0, 0.0, 0.0).get() + unit(1.0, 5e-10, 0.0).get()).norm();
        let far = v / (1.0 / 1e3 + 1.0);
        assert!(
            matches!(drawn.arm(), LeverBounds::Exact(l) if (l.length() - far).abs() < 1e-12),
            "a drawn direction reads its wedge's far side, {far}: {:?}",
            drawn.arm()
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod probe_rows {
    use super::{Dir, Picture, Reading, Sector, Sign};
    use geom_core::{Band, Point3, Vec3};

    /// **A face hinged on a wedge's short ray, tilted `δ` off its plane,
    /// reads a probe of the wedge as the base's point does.** The wedge's
    /// rays run 1.6 along x and `h` along y; the face holds the short ray
    /// and stands `1.6·δ` off the wedge at the long ray's far end. A probe
    /// interpolated between the unit rays and read at the short arm would
    /// see about `h·δ` and refuse; the base's probe is the point on the
    /// chord between the two far points, `0.8·δ` off at the midpoint, and
    /// the direction picture's probe is that point's direction at the
    /// wedge's far side along it. Both pictures read every probe Negative,
    /// at every `h` and `δ` here.
    #[test]
    fn a_face_hinged_on_a_short_ray_reads_a_probe_as_the_base_does() {
        let rd = Reading::plain(Band::new(1e-9, 1.5e-9).unwrap());
        let p = Point3::<f64>::origin();
        for h in [1e-1, 1e-2, 1e-3, 1e-4] {
            for delta in [1e-6, 1e-7] {
                let n = Vec3::new(-delta, 0.0, 1.0).normalize();
                let (la, lb) = (Vec3::new(1.6, 0.0, 0.0), Vec3::new(0.0, h, 0.0));
                let (a, b) = (Dir::row(la), Dir::row(lb));
                let (pa, pb) = (p + la, p + lb);
                for t in [0.25, 0.5, 0.75] {
                    let (dir, point) = if t == 0.5 {
                        (a.mid(b), pa.mid(pb))
                    } else {
                        (a.between(b, t), pa.between(pb, t))
                    };
                    let sd = Picture::side(
                        dir,
                        p,
                        &Sector {
                            outward: n,
                            apex: p,
                            wedges: vec![(b, b)],
                            closed: false,
                        },
                        rd,
                    )
                    .ok();
                    let sp = Picture::side(
                        point,
                        p,
                        &Sector {
                            outward: n,
                            apex: p,
                            wedges: vec![(pb, pb)],
                            closed: false,
                        },
                        rd,
                    )
                    .ok();
                    assert_eq!(
                        sp,
                        Some(Sign::Negative),
                        "h {h:e} δ {delta:e} t {t}: the base"
                    );
                    assert_eq!(sd, sp, "h {h:e} δ {delta:e} t {t}: as the base");
                }
            }
        }
    }

    /// **A wedge's mid lies on the wedge's plane however wide the wedge**
    /// (row R3). Two rays `π − δ` apart at arm 1e3: their unit sum has
    /// length `δ`, so a reading that divides by it inflates the units'
    /// rounding by `1/δ` (at `δ = 1e-6`, a decided side). The mid's side
    /// is `Σwᵢ(ûᵢ·m) / Σ(wᵢ/lᵢ)`, no norm divided: the units' rounding at
    /// the arm, Zero at every `δ` down to `1e-12`, where the form still
    /// does not refuse.
    #[test]
    fn a_wedges_mid_lies_on_the_wedges_plane() {
        let rd = Reading::plain(Band::new(1e-9, 1.5e-9).unwrap());
        let p = Point3::<f64>::origin();
        let m = Vec3::new(1.0, 2.0, 3.0).normalize();
        let u0 = Vec3::new(2.0, -1.0, 0.0).normalize();
        let v = m.cross(u0);
        for delta in [1e-3f64, 1e-6, 1e-8, 1e-10, 1e-12] {
            let ang = core::f64::consts::PI - delta;
            let u1 = u0 * ang.cos() + v * ang.sin();
            let (a, b) = (Dir::row(u0 * 1e3), Dir::row(u1 * 1e3));
            let plane = Sector {
                outward: m,
                apex: p,
                wedges: vec![(a, b)],
                closed: false,
            };
            let side = Picture::side(a.mid(b), p, &plane, rd);
            assert_eq!(side.ok(), Some(Sign::Zero), "δ {delta:e}");
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod arm_rows {
    use super::{CornerTurn, Dir, Picture, Reading, Sign, corner_fan};
    use geom_brep::LeverBounds;
    use geom_core::test_support::fixture_lever;
    use geom_core::{Band, Point3, UnitVec3, Vec3};

    fn band() -> Band {
        Band::new(1e-9, 1.5e-9).unwrap()
    }

    fn at(x: f64, y: f64, arm: f64) -> Dir<f64> {
        Dir::at(
            UnitVec3::squared(Vec3::new(x, y, 0.0)),
            LeverBounds::Exact(fixture_lever(arm)),
        )
    }

    /// **A corner whose two reaches differ by 1e3, a third direction read
    /// against each**: the long bound reaches 1e3, the short one 1, and a
    /// direction of reach 1e3 standing `1e-11` off the short one's line
    /// and off the long one's. Each decision is levered at the lesser of
    /// the two arms it compares: against the long bound at 1e3 (a turn of
    /// `1e-8`, definite), against the short one at 1 (`1e-11`, Zero). A
    /// lever of the whole cone (its least reach, 1) would read both Zero.
    /// The corner's turned directions, drawn between its two bounds, take
    /// the lesser arm, 1, whichever bound is long. Red under the mutants
    /// that lever a turn at its second operand's arm alone, or draw a
    /// direction at its first bound's.
    #[test]
    fn each_decision_is_levered_at_the_lesser_of_its_two_arms() {
        let m = Vec3::new(0.0, 0.0, 1.0);
        let rd = Reading::plain(band());
        let p = Point3::origin();
        let long = at(1.0, 0.0, 1e3);
        let short = at(-1.0, 0.0, 1.0);
        let third = at(1.0, 1e-11, 1e3);
        assert_eq!(
            Picture::turn(long, p, m, third, rd).ok(),
            Some(Sign::Positive),
            "against the long bound, at its arm 1e3"
        );
        let near_short = at(-1.0, 1e-11, 1e3);
        assert_eq!(
            Picture::turn(short, p, m, near_short, rd).ok(),
            Some(Sign::Zero),
            "against the short bound, at its arm 1"
        );
        let Ok(CornerTurn::Fan(fan)) =
            corner_fan(p, m, (long, short), [Vec3::zero(); 2], false, band())
        else {
            panic!("half a turn is a fan")
        };
        for (a, b) in &fan {
            for d in [a, b] {
                let is_bound = [long, short].iter().any(|b| d.unit().is_exactly(b.unit()));
                if !is_bound {
                    assert!(
                        matches!(d.arm(), LeverBounds::Exact(l) if l.length() == 1.0),
                        "a turned direction takes the lesser arm: {:?}",
                        d.arm()
                    );
                }
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod depth_rows {
    use super::{Cone, Dir, Reading, Sector, Sign};
    use geom_brep::LeverBounds;
    use geom_core::test_support::fixture_lever;
    use geom_core::{Band, Point3, UnitVec3, Vec3};

    fn dir(v: Vec3<f64>, arm: f64) -> Dir<f64> {
        Dir::at(UnitVec3::squared(v), LeverBounds::Exact(fixture_lever(arm)))
    }

    /// **A query's arm is the stretch it is read over, and a parity arc's
    /// meet is placed at it** (`rest::at_apex` reads a nappe's centre as
    /// its axis direction at the nappe's arm `l`, where the point picture
    /// read the point at depth `l·cos α`; every plane side `material_round`
    /// then takes is decided alike at both depths, since `off_planes` has
    /// decided the circle's centre off each plane first, so only a parity
    /// arc's meet placement can differ). The wall is the plane `x = z`
    /// (outward `(1, 0, −1)/√2`) over the wedge from `r₀` a quarter turn
    /// on, `r₀` standing `δ = 2.5e-9` past the direction `(1, 1, 1)/√3`,
    /// its rays' arms 100. The arc from the query `+z` to the reference
    /// `(1, 1, 0)/√2`, carried to the query's arm `l` as the caller carries
    /// it, crosses the wall's plane at `(1, 1, 1)/√3`, `δ` outside the
    /// wall; the meet is drawn as the base drew it, the point of the chord
    /// between the two far points, `0.717·l` out. At the arm 1 it stands
    /// `1.8e-9` off the bound, past the escalation: placed outside, the arc
    /// does not cross the wall, which is the truth. At the arm
    /// `cos 60° = 0.5` it stands `0.9e-9` off, within the zero: unplaced,
    /// and the reference refuses.
    /// So the depth moves this reading from in band to decided; a sign
    /// decided at the shallower arm is decided alike at the deeper (the
    /// reading is the arm times one unit quantity), so it never flips one.
    #[test]
    fn a_meet_in_band_at_the_shallower_arm_places_at_the_nappes() {
        let band = Band::new(1e-9, 1.5e-9).unwrap();
        let rd = Reading::plain(band);
        // The plane `x = z`, turning counterclockwise about its outward
        // normal from `e₂ = +y` toward `e₁ = (1, 0, 1)/√2`.
        let (e1, e2) = (
            Vec3::new(1.0, 0.0, 1.0) / 2_f64.sqrt(),
            Vec3::new(0.0, 1.0, 0.0),
        );
        let at = |theta: f64| e2 * theta.cos() + e1 * theta.sin();
        let meet = 2_f64.sqrt().atan2(1.0);
        let delta = 2.5e-9;
        let wall = Sector {
            outward: Vec3::new(1.0, 0.0, -1.0) / 2_f64.sqrt(),
            apex: Point3::origin(),
            wedges: vec![(
                dir(at(meet + delta), 100.0),
                dir(at(meet + delta + core::f64::consts::FRAC_PI_2), 100.0),
            )],
            closed: false,
        };
        let cone = Cone::of(Point3::origin(), vec![wall.clone()]).unwrap();
        let cross = |arm: f64| {
            cone.crossing(
                &wall,
                Some(Sign::Negative),
                dir(Vec3::new(0.0, 0.0, 1.0), arm),
                dir(Vec3::new(1.0, 1.0, 0.0), arm),
                None,
                rd,
            )
        };
        assert_eq!(
            cross(1.0).ok(),
            Some(0),
            "at the nappe's arm the meet places outside the wall: no crossing"
        );
        assert!(
            cross(0.5).is_err(),
            "at the depth l·cos α the meet is within the zero of the wall's bound: unplaced"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod on_carrier_rows {
    use super::{Dir, LinkFace, Reading, rest};
    use geom_brep::LeverBounds;
    use geom_core::test_support::fixture_lever;
    use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};

    /// **A ray along a cylinder's ruling is read on the carrier by a real
    /// point, which only a line edge's departure has.** A cylinder of
    /// radius 1 about `z` through `(−1, 0, 0)`, so its ruling through the
    /// origin runs along `z`, its tangent plane there `x = 0` (outward
    /// `+x`). A line edge along the ruling, its far vertex `(0, 0, 2)` on
    /// the carrier, lies on it; a curved bound leaving along the same
    /// ruling (its departure has no far vertex) is not read as one, and
    /// falls to the reading one order down: the picture of directions
    /// holds no point on a curve's tangent to read against the carrier.
    #[test]
    fn a_line_bound_along_a_ruling_lies_on_the_carrier_and_a_curved_one_is_not_read_there() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let rd = Reading::plain(band);
        let face = LinkFace {
            surface: geom::Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(-1.0, 0.0, 0.0),
                    Vec3::unit_z(),
                    Vec3::unit_x(),
                ),
                radius: geom::Radius::fixture(1.0, tol),
            },
            sense: true,
            clear: None,
            tangent: None,
        };
        let (p, m) = (Point3::origin(), Vec3::unit_x());
        let up = UnitVec3::squared(Vec3::unit_z());
        let line = Dir::row_line(p, Vec3::new(0.0, 0.0, 2.0));
        assert!(
            rest::on_carrier(&face, (p, m), line, rd),
            "a line edge along the ruling"
        );
        let curved = Dir::at(up, LeverBounds::Exact(fixture_lever(2.0)));
        assert!(
            !rest::on_carrier(&face, (p, m), curved, rd),
            "a curved bound tangent to the ruling"
        );
    }
}
