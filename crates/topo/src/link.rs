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
//! faces), or directions read over extents ([`Dir`]: a link of tangent
//! sectors, [`FaceSector::tangent_on`], and the boolean's gathered cone). A link of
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
//! ([`Cone::gathered`]): a cone of directions, each bound read over its
//! reach from the vertex at both bounds, never a link.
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
//! for from that reading, over the distance between the two vertices as
//! the cone reads it ([`Cone::given_reading`]) — on the band alone for
//! the face a vertex touches, which stands at the vertex's own point —
//! and the cone reads crossing parity over it ([`Cone::reads_given`]).
//! Its own reading of a plane is a point probe's. Directions — face
//! normals, ray directions, their bisectors — only PROPOSE planes. One
//! other sign stays, named where it is made: [`pairing`], of unit normals
//! of magnitude about 1. Beside the signs, [`Link::lowest_on`] and
//! [`Round::lowest_on`] branch on structure alone: a candidate that is
//! not a bounded number is skipped (or, for a round carrier's enclosure,
//! the whole segment stands in for it), and a dual reads no tangent for a
//! candidate past the least. `Round::reach_from_axis` reads a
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
//! is not read through a piece: held inside it, inside a line edge or at a
//! corner between two, it is read as the disc about `p` its other edges clear, the face's own
//! out to that radius, which bounds the link's ball, and carried past
//! the face's reach so that its readings are taken where the face's
//! would be ([`FaceSector::cleared`]). A curved face, or such a face held
//! where a curved edge ends or passes, refuses ([`crate::CurvedUnread::Unreadable`]); a sphere or
//! cylinder face is read by its carrier instead, as above, and a cylinder
//! or cone face along a line edge of it that lies in a planar face of its
//! own solid, as the half-plane through its chord across the edge, which
//! stands in for it against that face ([`FaceSector::chord`]). Where a solid
//! touches itself, a link with a curved face or edge in it is read once
//! more as its faces' tangent cones ([`FaceSector::tangent_on`]), which
//! [`rest::one_material`] reads only where its first order decides; no
//! other reading takes such a link ([`rest::judge`] and
//! [`rest::by_round`] refuse it).

use geom_core::UnitVec3;
use geom_core::ladder::{Aborts, Answering, Climb, Refusal, Rung, Undecided, climb};

use crate::validate::EdgeTangentUnread;
use geom_core::k_stats::{
    self, Answer, Answered, AttemptEnd, CandidateRead, Ended, Says, SearchSite, ask, read_candidate,
};
use geom_core::{Band, Decide, Indeterminate, Margin, Point3, Real, Sign, Vec3};

use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey, VertexKey};
use crate::live::UncheckedLoop;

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
/// A curvature charge is the one other thing decided here
/// ([`Charge`](metric::Charge)): a length whose lever may be an `f64`
/// bound, so it is held as one and is no `Distance`.
///
/// What the type cannot hold: that `n` is a unit normal. Every caller
/// passes a normalized direction or a face's outward normal, and a
/// normal scaled by a length would be a lever spelled as a plane; the
/// source row states that blind spot.
pub(crate) mod metric {
    use super::{Band, Decide, Indeterminate, Margin, Point3, Real, Sign, UnitVec3, Vec3};
    use geom_core::{Decided, Held};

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
            let at = if lesser.point_value() == Some(0.0) {
                own
            } else if !geom_core::structure_nonzero(lesser) {
                // `lesser·0`: a refused reach leaves a refused offset.
                own + lesser * T::zero()
            } else {
                (vr.norm() / lesser).min(own)
            };
            Self(across.dot(vx) * at)
        }

        /// **A parity arc's clearance of the cone's point** ([`super::Dir`]):
        /// the segment joining the two directions' far points (the base's
        /// arc's chord), the reaches at `side`, its distance from the
        /// point. Zero only where the two are opposite.
        ///
        /// The distance does not fall as either far point moves out along
        /// its ray: with `A` on the segment from the point `o` to `A′`, the
        /// triangle `oAB` lies in `oA′B`, so the segment from `o` to any
        /// point of `A′B` crosses `AB` first, and the least distance to
        /// `A′B` is no less than to `AB`. So a chord whose first end is read
        /// from below at both sides reads, at the side from above, between
        /// the chord from below and this one; [`super::Picture::clears`]
        /// passes only a decided `Positive`, which the chord from below
        /// fixes for both, so it decides alike under that mutant: an
        /// equivalent mutant, argued here rather than rowed.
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
            half: geom::ConeSlope<T>,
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
    }

    /// **A bound's tangent ray's least separation from a curved face**, in
    /// metres: the curvature charge ([`crate::bound_side::sagitta_charge`]),
    /// a [`Distance`] whose lever may be an `f64` bound.
    #[derive(Clone, Copy, Debug)]
    pub(crate) struct Charge<T: Real>(Held<T>);

    impl<T: Decide> Charge<T> {
        /// The least separation within the reach `arm` of a ray leaving at
        /// `slope` (a sine) past a bend of radius `lever`. The plane's
        /// normal does not enter it.
        pub(crate) fn of(
            slope: T,
            lever: crate::bound_side::ChargeLever<T>,
            arm: geom_core::Lever<T>,
        ) -> Charge<T> {
            Charge(crate::bound_side::sagitta_charge(
                slope,
                lever,
                arm.length(),
            ))
        }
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
    #[derive(Clone, Copy, Debug, geom_core::MapScalar)]
    pub(crate) struct Reading<T> {
        pub(crate) band: Band,
        pub(crate) slack: Option<T>,
        pub(crate) own: bool,
    }

    /// **What a cone of directions is read on** ([`super::Dir`]): one
    /// reading for every decision, or, for a gathered cone
    /// ([`super::Cone::gathered`]), the distance between the two points
    /// each decision compares. Nothing is decided on it: it becomes a
    /// [`Reading`] only once a decision's distance is given
    /// ([`ConeReading::over`]). A cone of real points is read on a
    /// [`Reading`] itself: a real point names no point it leaves.
    #[derive(Clone, Copy, Debug)]
    pub(crate) enum ConeReading<T> {
        /// Every decision on this reading, wherever its operands leave.
        Every(Reading<T>),
        /// Every decision [`Reading::apart`] on this band, over the
        /// distance between the points its two operands leave: nothing
        /// where they leave one point known exactly, and up to the point's
        /// own width where it is known to a box, which over-charges.
        ByApexes(Band),
    }

    impl<T: Real> ConeReading<T> {
        /// The reading of two operands that leave points `gap` apart.
        pub(super) fn over(self, gap: T) -> Reading<T> {
            match self {
                Self::Every(rd) => rd,
                Self::ByApexes(band) => Reading::apart(band, gap),
            }
        }
    }

    impl<T> From<Reading<T>> for ConeReading<T> {
        fn from(rd: Reading<T>) -> ConeReading<T> {
            ConeReading::Every(rd)
        }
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
        /// It stands for the touch analysis alone ([`super::rest::judge`],
        /// [`super::rest::by_round`]), whose links' rays do not carry the
        /// point they leave: a gathered cone's do, and it is read by
        /// apexes ([`ConeReading::ByApexes`]).
        ///
        /// The slack decides only where a tie is not small against the
        /// band's gap: a sign is decided past the escalation threshold
        /// `K·zero`, so with `K ≥ 3` and a tie within the zero band, a
        /// decided sign stands more than `zero` off at the apex too. `K`
        /// is the run's own, and its floor
        /// ([`geom_core::tolerance::K_FLOOR`]) is under 3, so the slack is
        /// what holds a decided sign where the gap is narrower
        /// (`link::tests::a_corner_off_the_point_by_its_tie_reads_nothing_in_band`).
        pub(crate) fn tied(band: Band, tie: T) -> Reading<T> {
            Reading {
                band,
                slack: Some(tie * T::from_f64(2.0)),
                own: false,
            }
        }

        /// **The reading of two things that leave points `gap` apart**, as
        /// if they left one: a ray moved by the gap stands off a plane or a
        /// line by at most `gap` more or less at every length, so a sign
        /// that holds with the distance moved by it is the ray's sign where
        /// both run, each from its own point. That is a straight edge's
        /// side of a plane face. A curved edge is not its tangent ray nor a
        /// curved face its tangent plane, and what they part by is not
        /// charged here ([`crate::bound_side::read`]).
        pub(crate) fn apart(band: Band, gap: T) -> Reading<T> {
            Reading {
                slack: Some(gap),
                ..Reading::plain(band)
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

        /// **[`Reading::plain`], a point read at its own distance** (`own`).
        pub(crate) fn carried_out(band: Band) -> Reading<T> {
            Reading {
                own: true,
                ..Reading::plain(band)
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
    pub(crate) fn sign_as<N: geom_core::decision::Names, T: Decide>(
        name: N,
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
    pub(crate) fn ray_ahead<N: geom_core::decision::Names, T: Decide>(
        name: N,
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
    pub(crate) fn sign_over<N: geom_core::decision::Names, T: Decide>(
        name: N,
        d: Distance<T>,
        r: Reading<T>,
    ) -> Option<Sign> {
        settle_as(name, d, r).ok()
    }

    /// **Why a distance read nothing** ([`settle_as`]): the two of a cone's
    /// reasons ([`Unsettled`](super::Unsettled)) a distance alone can give.
    /// `E` is the escalation as the reading's own family carries it
    /// ([`geom_core::Names::Escalation`]).
    #[derive(Clone, Copy, Debug)]
    pub(crate) enum Refusal<E = Indeterminate> {
        /// In band: the gate's escalation, on the log.
        InBand(E),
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
        Moved { decided: Decided, why: E },
    }

    impl<E> Refusal<E> {
        /// The refusal with its escalation out of its family, for a
        /// reader that names no question from it.
        fn erased<N: geom_core::decision::Names<Escalation = E>>(self) -> Refusal {
            match self {
                Self::InBand(why) => Refusal::InBand(N::erase(why)),
                Self::Slack {
                    decided,
                    lower,
                    upper,
                } => Refusal::Slack {
                    decided,
                    lower,
                    upper,
                },
                Self::Moved { decided, why } => Refusal::Moved {
                    decided,
                    why: N::erase(why),
                },
            }
        }
    }

    /// [`sign_over`], keeping why it read nothing ([`Refusal`]): the
    /// escalation of a reading in band, or, where the band decided it
    /// and the slack moved it to another reading, [`Refusal::Slack`] (a
    /// decided one) or [`Refusal::Moved`] (in band).
    pub(crate) fn settle_as<N: geom_core::decision::Names, T: Decide>(
        name: N,
        d: Distance<T>,
        r: Reading<T>,
    ) -> Result<Sign, Refusal> {
        settle_reported(name, d, r)
            .map(|decided| decided.sign)
            .map_err(Refusal::erased::<N>)
    }

    /// [`settle_as`], keeping the margin the band decided the sign on and
    /// the escalation's family.
    pub(crate) fn settle_reported<N: geom_core::decision::Names, T: Decide>(
        name: N,
        d: Distance<T>,
        r: Reading<T>,
    ) -> Result<Decided, Refusal<N::Escalation>> {
        settle_held(name, Held::read(d.0), r)
    }

    /// [`settle_reported`] of a curvature charge.
    pub(crate) fn settle_charge<N: geom_core::decision::Names, T: Decide>(
        name: N,
        d: Charge<T>,
        r: Reading<T>,
    ) -> Result<Decided, Refusal<N::Escalation>> {
        settle_held(name, d.0, r)
    }

    /// The length `d` decided by the band and moved by the slack: the one
    /// body of [`settle_reported`] and [`settle_charge`], whose arguments
    /// say what the length is.
    fn settle_held<N: geom_core::decision::Names, T: Decide>(
        name: N,
        d: Held<T>,
        r: Reading<T>,
    ) -> Result<Decided, Refusal<N::Escalation>> {
        // A length with a bound in it is a charge at a lever that is one: a
        // bound from below, so it is past the band or nothing is decided.
        let got = crate::validate::decide_reported(name, margin(d).lower_bound(), r.band)
            .map_err(Refusal::InBand)?;
        // The slack may shrink with the box, so it goes in as a bound: a
        // distance that it moves into the band was decided, and a smaller
        // slack leaves it so. A slack that no split shrinks (two points that
        // the model leaves apart) costs the splits down to the budget.
        let Some(slack) = r.slack.map(Held::bound_read) else {
            return Ok(got);
        };
        // A bound that the slack takes back from past the band has shown
        // nothing: no slack hid a side there, since a better bound may clear
        // it. So it escalates as one that never cleared the band does. Asked
        // of `d`, as the slack is a bound at every length.
        if d.is_bound() {
            return crate::validate::decide_reported(name, margin(d - slack).lower_bound(), r.band)
                .map(|_| got)
                .map_err(Refusal::InBand);
        }
        let (moved, away) = match got.sign {
            Sign::Zero => return Ok(got),
            Sign::Positive => (d - slack, d + slack),
            Sign::Negative => (d + slack, d - slack),
        };
        match decided_as(name, moved, r.band) {
            Ok(m) if m.sign == got.sign => Ok(got),
            // `moved` decided, so the slack is readable; `away` is the
            // band's reading moved by it farther from zero, so it decides
            // the sign that reading decided.
            Ok(moved) => {
                let away = decided_as(name, away, r.band)
                    .map_err(N::erase)
                    .unwrap_or_else(|why| {
                        unreachable!(
                            "`{}`: a reading decided {:?} moved by its slack away from zero \
                         reads in band: {why:?}",
                            name.predicate(),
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
    pub(crate) fn rise_sign<N: geom_core::Names, T: Decide>(
        names: (N, N),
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
    pub(crate) fn settle_at_arm<N: geom_core::Names, T: Decide>(
        names: (N, N),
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
    pub(crate) fn settle_at_sides<N: geom_core::Names, T: Decide>(
        names: (N, N),
        of: &[geom_brep::Spread<T>],
        read: impl Fn(geom_brep::LeverSide) -> (Distance<T>, Reading<T>),
    ) -> Result<Decided, Refusal> {
        let band = read(geom_brep::LeverSide::Below).1.band;
        geom_brep::settle_at_sides(
            names.1,
            of,
            |side| {
                let (d, r) = read(side);
                settle_reported(names.0, d, r).map_err(Refusal::erased::<N>)
            },
            band,
        )
    }

    /// [`settle_at_arm`] of a reading whose slack is charged at each
    /// bound of the arm by what it leaves there (one order down, the
    /// first order's residue at the same arm, [`Reading::charged`]):
    /// `read` gives the distance and the reading at an arm.
    pub(crate) fn settle_charged_at_arm<N: geom_core::Names, T: Decide>(
        names: (N, N),
        arm: geom_brep::LeverBounds<T>,
        band: Band,
        read: impl Fn(geom_core::Lever<T>) -> (Distance<T>, Reading<T>),
    ) -> Result<Decided, Refusal> {
        geom_brep::settle_at_bounds(
            names.1,
            arm,
            |l| {
                let (d, r) = read(l);
                settle_reported(names.0, d, r).map_err(Refusal::erased::<N>)
            },
            band,
        )
    }

    /// The nonzero gate's rejection of a distance the band decides zero
    /// where only a side would do, as the K row `name`, with its margin
    /// ([`crate::validate::decide_nonzero`]): minted, and logged, only
    /// where that zero refuses the whole reading ([`super::Unread::escalation_as`]).
    pub(crate) fn zero_refused<N: geom_core::decision::Names, T: Decide>(
        name: N,
        d: Distance<T>,
        band: Band,
    ) -> Option<Indeterminate> {
        crate::validate::decide_nonzero(name, margin(Held::read(d.0)), band)
            .map_err(N::erase)
            .err()
    }

    /// The distance's escalation under the run band, as the K row
    /// `name`, where it reads in band: what a refusal carries.
    pub(crate) fn why_as<N: geom_core::decision::Names, T: Decide>(
        name: N,
        d: Distance<T>,
        band: Band,
    ) -> Option<Indeterminate> {
        decided_as(name, Held::read(d.0), band)
            .map_err(N::erase)
            .err()
    }

    fn read_as<N: geom_core::decision::Names, T: Decide>(
        name: N,
        v: T,
        band: Band,
    ) -> Option<Sign> {
        decided_as(name, Held::read(v), band).ok().map(|d| d.sign)
    }

    fn decided_as<N: geom_core::decision::Names, T: Decide>(
        name: N,
        v: Held<T>,
        band: Band,
    ) -> Result<Decided, N::Escalation> {
        crate::validate::decide_reported(name, margin(v), band)
    }

    /// A distance as the margin the gates read: the door's one.
    fn margin<T: Decide>(v: Held<T>) -> Margin<T::Value, geom_core::HeldTerms> {
        Margin::held(v)
    }
}

use arc::{Back, Coming, Tie, Turn, first_back, turn_from, turn_order};
use metric::{ConeReading, Distance, Reading};
use picture::Picture;
use shared_run::ArcEnd;

geom_core::decisions! {
    /// What the cones of two faces' directions about a point read of each
    /// other.
    pub enum LinkRead {
        /// Which side of a face's plane a point is on.
        ///
        /// A point's signed distance from the plane of a link's
        /// face through the touch point `p`, in metres — which side
        /// of the face's plane a piece's end, a probe, a parity
        /// arc's end or a candidate of [`Link::lowest_on`] (for its
        /// derivative) lies on.
        Plane,
        /// That side's two readings disagree.
        PlaneStraddle,
        /// Which side of a sector's ray a point is on.
        ///
        /// A point's signed distance from the plane through a ray
        /// from `p` (a sector's ray, or a face vertex's while its
        /// piece is built), normal to its face, in metres — which
        /// side of the ray the point lies on, in the face's plane,
        /// read no further out than the ray's point.
        Wedge,
        /// That side's two readings disagree.
        WedgeStraddle,
        /// A point is ahead along its ray.
        Ahead,
        /// That reading's two readings disagree.
        AheadStraddle,
        /// A parity arc is clear of the point, its ends at one
        /// distance.
        Arc,
        /// That clearance's two readings disagree.
        ArcStraddle,
        /// A parity arc is clear of the point, its ends at two
        /// distances.
        ArcReach,
        /// Which of two edges a probe ray meets first.
        PieceReach,
        /// A ray meets the gap's edge between its ends.
        PieceMeet,
        /// The face's edges off the point stand clear of it.
        ///
        /// How far one of them stands from the point, in metres
        /// ([`cleared_fan`]).
        PieceClear,
        /// A point is clear of a refused point's ball.
        ///
        /// A read point of a segment against the ball a refused
        /// point's distance from the boundary clears, in metres —
        /// its signed distance from the ball's sphere, the ball
        /// read as a round carrier ([`Round::sphere`],
        /// [`Round::offset`]; [`Link::lowest_on`]).
        OffsetBall,
        /// Two points of a segment are one.
        ///
        /// A point's distance from the piece of a link's boundary
        /// it is nearest, and two points of a segment's distance
        /// apart, in metres ([`Link::lowest_on`]'s ties,
        /// [`Link::touches`]' rays), each a norm
        /// ([`metric::Distance::apart`]); and, for
        /// [`Link::lowest_on`]'s derivative at a candidate, a
        /// piece's carrier's foot against the sphere of the
        /// candidate's distance (whether the piece is nearest it),
        /// and the segment's run along the unit line from a piece's
        /// foot to the candidate, or along a plane's normal (which
        /// way the piece's offset runs).
        OffsetTie,
        /// Which side of a round carrier a point is on.
        RoundOffset,
        /// A carrier's frame direction stands off a tangent sector.
        ///
        /// A carrier's frame direction against the plane of a
        /// tangent sector through its apex, moved `0.6` either way
        /// along the normal, in metres — whether the direction is
        /// within `0.6` of square to the normal, so its part in the
        /// plane turns the sector's fan ([`in_plane`]).
        TangentFrame,
        /// Two directions that tie part at second order.
        ///
        /// One order down at a ray of a tangent link where first
        /// order ties ([`second_order`]): a curve's point, or a
        /// sheet's, against another sheet's plane or line along the
        /// ray, in metres at the arm — its bend's Taylor term
        /// (`κ·l²/2`), the first-order residue charged.
        SecondOrder,
        /// That parting's two readings disagree.
        SecondOrderStraddle,
        /// A cone's apex's two readings disagree.
        NappeStraddle,
        /// Two coplanar sectors face one way.
        Normal,
        /// Where a point on a sector's plane lies against the sector, asked of
        /// its wedges together: Positive inside, Negative outside, Zero on one
        /// of its bounds.
        InSector,
        /// Whether two materials keep apart at a touch, over the parts of
        /// their faces that are read in turn ([`Faces::in_turn`]).
        Materials,
    }
}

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

/// **What a decided reading of a touch says of its two materials**, as the
/// record states it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Materials {
    /// Their interiors are disjoint near the touch: a rest, which carries
    /// its certificate.
    Apart,
    /// Their interiors meet there.
    Cross,
}

impl k_stats::Answer for Materials {
    fn says(self) -> k_stats::Says {
        let sign = match self {
            Self::Apart => Sign::Positive,
            Self::Cross => Sign::Negative,
        };
        k_stats::Says {
            sign,
            beside: [None, None],
        }
    }

    fn carries(self) -> bool {
        self == Self::Apart
    }
}

/// A certificate says what [`Materials::Apart`] beside it says.
impl k_stats::Value for rest::Rest {}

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
    /// does not read it — held on a curved edge or an end of one, or bounded
    /// by a curve no clearance reads; and where the faces' tangent cones are read
    /// ([`FaceSector::tangent_on`]), a face with no tangent plane at the
    /// point (a cone's apex; [`CurvedUnread::NoTangentPlane`] where the census
    /// reads it at a corner), or a cusp corner or a bound or plane lying
    /// on another sheet's to first order only (a tangency) that the
    /// reading one order down does not part ([`second_order`]). (A tied
    /// edge whose key does not
    /// resolve reads the same; tier 1, which the census runs behind,
    /// admits none. A face whose surface or loops do not resolve reads
    /// [`Self::Corrupt`].)
    ///
    /// An abort of the reading of this touch: no later face rescues a germ
    /// one face makes unreadable, so it decides that reading now. It says
    /// nothing of another touch, and is no fault of the body: the census's
    /// backstop holds it for a crossing at another site of the pair, where
    /// the other aborts end the pair's reading. One control whatever the cause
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
    ///
    /// The cross-solid backstop's finding of this cause is what kept a body
    /// from passing where the chart region read two walls in contact as
    /// apart (`work/scalar/a-pair-on-a-wall-with-no-seam-is-read-apart-by-the-polygon-of-an-open-loop.md`):
    /// building the reading takes that net away.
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
    /// Two edges run together beside a spline face, and their faces were not
    /// shown to keep apart all along the run: they meet between the points
    /// read, or lie too near each other for the proof
    /// (`census::run_sheets`).
    SheetsNotShownApart,
}

impl TouchUnread {
    /// **The touch refusal a kept standing reads as**, for a reading whose
    /// standing has its home elsewhere ([`Refusal::of_apex`]): a reading
    /// in band, by margin or not, or unsettled, is [`Self::InBand`]; a
    /// limit, or a reached cap, which no arm here carries and no band
    /// decided, is [`Self::Unanalysed`]. **Lossy**, not an inverse of
    /// [`Self::refusal`]: a margin's diagnostics are dropped (no arm here
    /// carries one), and an unsettled reading reads
    /// back as in band, ranked ahead of where it stood.
    #[must_use]
    pub const fn kept(standing: Refusal) -> Self {
        match standing {
            Refusal::Margin(_) | Refusal::InBand | Refusal::Unsettled => Self::InBand,
            Refusal::Limit | Refusal::Capped(_) => Self::Unanalysed,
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
/// ([`FaceSector::tangent_on`]), the face only to first order, which only
/// [`rest::one_material`] reads ([`Tangent`]).
///
/// Its fields are this module's: a face sector is built only by its
/// builders off a face ([`FaceSector::of_face`], [`FaceSector::cleared`],
/// [`FaceSector::tangent_on`]), so a cone that is no body's faces can be a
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
    sense: geom_brep::FaceSense,
    /// Where the wedges run past the face (a cleared disc): the radius
    /// about `p` inside which they are the face's own. For a ruled face's
    /// chord ([`FaceSector::chord`]), whose wedges are no points of the
    /// face but stand in for its material, the radius inside which they
    /// do. `None` where every wedge is real points of the face.
    clear: Option<T>,
    /// Where the sector is the face's tangent cone at `p` rather than
    /// real points of it ([`FaceSector::tangent_on`]): what
    /// [`rest::one_material`] holds such a link to before it reads it.
    /// A chord is `None`: it is a planar sector whose cone reads as the
    /// face's at every scale out to `clear`, so every planar reader may
    /// take it as one.
    tangent: Option<Tangent<T>>,
}

/// **What a tangent sector keeps of its face** ([`FaceSector::tangent_on`]):
/// whether its plane is the face's own, and the edges its bounds run
/// along at the point.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tangent<T: Real> {
    /// The face is planar: the sector's plane is the face's own.
    plane_exact: bool,
    /// The edges along the sector's first ray and its last; `None` for
    /// a closed sector, which has no bound.
    bounds: Option<[Bound<T>; 2]>,
    /// The face's carrier, by its key in the body: two faces that share it
    /// lie on one surface by structure ([`second_order::joined`]). `None`
    /// where the sector was not read off a body's face.
    carrier: Option<crate::SurfaceKey>,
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

pub(crate) mod arc;
mod dir;
pub(crate) use dir::Dir;

/// A plain reading on `band`, for a caller outside the link's own readings
/// ([`arc::arcs`]).
pub(crate) fn plain_reading<T: Real>(band: Band) -> impl Into<metric::ConeReading<T>> {
    Reading::plain(band)
}

impl<T: Real> Bound<T> {
    /// Whether two bounds along one ray lie there as their faces keep
    /// them by structure: one edge, or two lines on one line. Two arcs of
    /// one circle are kept too, but only by a reading of their bends
    /// (`rest::kept_bound`, `second_order::one_circle`); a lens's pinch
    /// takes this alone.
    pub(crate) fn kept_with(self, other: Self) -> bool {
        kept_along((self.edge, self.line), (other.edge, other.line))
    }
}

/// Whether two edges along one ray, each with whether it is a line, lie there
/// as their faces keep them by structure ([`Bound::kept_with`]).
pub(crate) fn kept_along((e, line): (EdgeKey, bool), (f, other): (EdgeKey, bool)) -> bool {
    e == f || (line && other)
}

/// **Where a face meets the point, to first order** — the shape
/// [`FaceSector::tangent_on`] builds its sector in: directions from the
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
        /// The edge's two vertices where it is a line, whose rays run to
        /// them; `None` for a curve, whose vertices are on neither ray, and
        /// where a row states none.
        ends: Option<LineEnds<T>>,
    },
    /// Inside the face: its whole tangent plane, read at the face's reach
    /// from the point, its fan turned from the part in the plane of one
    /// of the carrier's own orthonormal `frame` ([`in_plane`]).
    Inside {
        reach: geom_brep::LeverBounds<T>,
        frame: [Vec3<T>; 3],
    },
}

/// **A line edge's two vertices, by the way a loop runs along it.**
#[derive(Clone, Copy, Debug)]
pub(crate) struct LineEnds<T: Real> {
    /// The one the loop comes to, along its own direction.
    pub(crate) ahead: Point3<T>,
    /// The one it came from, back along it.
    pub(crate) behind: Point3<T>,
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

impl Answer for Place {
    /// [`LinkRead::InSector`]'s sign.
    fn says(self) -> Says {
        match self {
            Self::Inside => Sign::Positive,
            Self::Outside => Sign::Negative,
            Self::Bound => Sign::Zero,
        }
        .says()
    }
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
/// half a turn apart, each a direction with the extent it is read over
/// at both bounds ([`Dir`]): a bound's own, or for a line cone's
/// opposite ray the extent of the ray it mirrors
/// (`crate::boolean::sectors::line_fans`) — what a [`Sector`] is built
/// from by [`Cone::gathered`].
#[derive(geom_core::MapScalar)]
pub(crate) struct Fan<T: Real> {
    pub(crate) outward: Vec3<T>,
    pub(crate) apex: Point3<T>,
    pub(crate) rays: Vec<Dir<T>>,
}

/// **A row's ray from `apex` to the point `q`**, a line edge's departure
/// at its exact reach: how a row hand-states a gathered cone's ray or
/// probe ([`Dir::row_line`]).
#[cfg(test)]
pub(crate) fn point_ray<T: Decide>(apex: Point3<T>, q: Point3<T>) -> Dir<T> {
    Dir::row_line(apex, q - apex)
}

/// [`point_ray`] of each of `rays`.
#[cfg(test)]
pub(crate) fn point_rays<T: Decide>(apex: Point3<T>, rays: Vec<Point3<T>>) -> Vec<Dir<T>> {
    rays.into_iter().map(|q| point_ray(apex, q)).collect()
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

/// The references that a reading of a cone went past where the box lost them
/// ([`Unsettled::lost_over_a_box`], [`Cone::reads_with`]).
pub(crate) const REFERENCES_PASSED: SearchSite = SearchSite::new(
    "link_references_passed",
    "the references that a cone's reading went past, lost to the width of a box",
);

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
    Zero(LinkRead, Distance<T>),
    /// The band decides it, and the reading's slack reads it another way
    /// ([`metric::settle_as`]): no escalation. In band (row 1(b)): a tighter
    /// band shrinks the slack.
    Slack,
    /// Decided readings that leave a parity arc's crossing of a sector
    /// unplaced: the arc runs along its plane, meets it on one of its
    /// bounds, or meets its plane, in band, on a stretch that does not
    /// miss the sector ([`Cone::crossing`]). In band (row 1(b)): each
    /// arm is a band decision ([`Unsettled::refusal`]).
    Unplaced,
    /// The place on a parity arc where it comes to a sector's plane has no
    /// extent ([`Picture::between`]'s and [`Picture::meet`]'s `None`),
    /// though each end's side of it is decided: the chord's place is taken
    /// over all the readings stand for, and spreads with them. In band (row
    /// 1(b)): it is placed at one member of a box where it is not over the
    /// box.
    Spread,
    /// `q`'s side of the sector's plane was given, and the cone's own
    /// reading decided another ([`Cone::reads_given`]). An abort: two
    /// readings of one fact disagree (row 4).
    Contradicted,
}

impl<T> Unsettled<T> {
    /// The K row of the gate that refused, where one did: in band, or a
    /// decided zero.
    pub(crate) fn predicate(&self) -> Option<geom_core::Predicate> {
        match self {
            Self::InBand(why) => Some(why.predicate),
            Self::Zero(name, _) => Some(name.erased()),
            Self::Slack | Self::Unplaced | Self::Spread | Self::Contradicted => None,
        }
    }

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
            Self::Zero(..) | Self::Slack | Self::Unplaced | Self::Spread => Ok(Refusal::InBand),
            Self::Contradicted => Err(Aborts),
        }
    }

    /// **Whether a member of a box may read what the box did not, with no
    /// escalation to say so.** Exhaustive with no catch-all arm, so an added
    /// variant states it here before it compiles.
    pub(crate) const fn lost_over_a_box(&self) -> bool {
        match self {
            // The place is taken over the box, and a member's has an extent.
            Self::Spread => true,
            // On the record already where a member may decide it.
            Self::InBand(_) => false,
            // Decided, and so for every member. A slack is a distance
            // between two points, and the box's holds each member's: one that
            // a member could decide past straddles the band's edge, and
            // escalates. By reading alone, [`Sector::runs_along`] may give a
            // box a length shorter than a member's, which reaches a slack
            // only where the points stand `K - 1` of the band's zero apart.
            Self::Zero(..) | Self::Slack | Self::Unplaced | Self::Contradicted => false,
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
    pub(crate) fn predicate(&self) -> Option<geom_core::Predicate> {
        self.why()?.predicate()
    }

    /// Whether the refusal carries an escalation
    /// ([`Self::escalation_as`]), minting none.
    pub(crate) fn in_band(&self) -> bool {
        matches!(self.why(), Some(Unsettled::InBand(_) | Unsettled::Zero(..)))
    }

    /// **The escalation the refusal carries**: the in-band reading's, or
    /// the nonzero gate's rejection of a decided zero, minted here (and
    /// so logged only for a reading that refuses as a whole). `None` for
    /// a slack, a crossing unplaced or with no extent, or no reference: no
    /// gate's margin refused those.
    pub(crate) fn escalation_as(&self, band: Band) -> Option<Indeterminate> {
        match *self.why()? {
            Unsettled::InBand(why) => Some(why),
            Unsettled::Zero(name, d) => metric::zero_refused(name, d, band),
            Unsettled::Slack
            | Unsettled::Unplaced
            | Unsettled::Spread
            | Unsettled::Contradicted => None,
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
/// under the K row `LinkRead::Normal`,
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
        LinkRead::Normal,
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

/// **Which part of each planar face a touch is read over.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Faces {
    /// The part that `p` sees ([`face_piece`]): real points of the face, all
    /// the way out.
    Pieces,
    /// The whole sector at `p` ([`cleared_fan`]), which places nothing but
    /// the edges that hold `p`.
    Sectors,
}

impl Faces {
    /// **What `read` says of a touch**: over the faces' pieces, and where
    /// that is left in band, over their sectors. The one ladder of the two,
    /// for a touch of one solid and of two.
    ///
    /// Either rung's decided verdict stands, each for its own reason, and
    /// where neither decides, the pieces' cause does.
    ///
    /// - *A crossing* is read again on the faces themselves, inside the ball
    ///   they fill ([`Link::ball`]), and is one only where it is decided
    ///   there. Read only farther out it is in band: the faces may have
    ///   stopped, and the overlap they do have be within the band.
    /// - *A rest* needs no second reading, because the sectors' rays run past
    ///   that ball and never short of it. Every reading is of planes and rays
    ///   through `p`, so a sign decided far out is the sign near by, and
    ///   what reads as zero far out is nearer to zero near by. The converse
    ///   does not hold: a rest read on rays drawn in would take planes that
    ///   part past the band farther along the faces for one plane.
    ///
    /// The two are one question of the reader door: the record holds the
    /// verdict that decides it, and nothing of a reading that it went past.
    /// A cause that is no band's stops the turn, since the sectors would
    /// meet it too.
    pub(crate) fn in_turn(read: impl Fn(Self) -> TouchVerdict) -> TouchVerdict {
        let turn = [Self::Pieces, Self::Sectors];
        let read =
            k_stats::read_in_turn_with(LinkRead::Materials, turn, |faces, _| match read(faces) {
                TouchVerdict::Rest(rest) => Ok(Ok(Answered::with(Materials::Apart, rest))),
                TouchVerdict::Crossing => Ok(Ok(Answered::bare(Materials::Cross))),
                TouchVerdict::Unread(why @ (TouchUnread::InBand | TouchUnread::PieceInBand)) => {
                    Ok(Err(Ended {
                        ending: AttemptEnd::Unsettled,
                        report: why,
                    }))
                }
                TouchVerdict::Unread(why) => Err(why),
            });
        match read {
            Ok(Ok(Answered {
                value: Some(rest), ..
            })) => TouchVerdict::Rest(rest),
            Ok(Ok(Answered { value: None, .. })) => TouchVerdict::Crossing,
            Ok(Err(open)) => {
                // reader_door: refusal — neither part answered: the pieces' cause is the touch's
                let first = open.into_attempts().into_iter().next();
                first.map_or(TouchUnread::InBand, |(_, why)| why).into()
            }
            Err(why) => why.into(),
        }
    }
}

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
    use core::cmp::Ordering::{Equal, Greater};
    use metric::sign_as;
    // The fan is built about its own apex: no slack.
    let rd = Reading::plain(band);
    // Which side of the ray from `p` through the point `r` a point is
    // on ([`wedge_side`], read no further out than `r`).
    let side = |r: Point3<T>, q: Point3<T>| wedge_side(p, m, r, q, rd);
    let unit = |q: Point3<T>| (q - p).normalize();
    let (points, edges) = off_the_point(rings, at, also);
    // The reference ray the turns count from: the outgoing edge, or a
    // vertex of the face inside it.
    let start = match at {
        PieceAt::Corner(r, k) | PieceAt::Edge(r, k) => rings[r][(k + 1) % rings[r].len()],
        PieceAt::Inside => *points.first().ok_or(TouchUnread::Corrupt)?,
    };
    let turn = |q: Point3<T>| turn_from(p, m, start, q, rd);
    // The order of two points' turns about `p` ([`turn_order`]).
    let order = |a: (Turn, Point3<T>), b: (Turn, Point3<T>)| {
        turn_order(p, m, rd, a, b).map_err(|why| match why {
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
    let incoming = |pass: PieceAt| match pass {
        PieceAt::Corner(r, k) => Some(rings[r][(k + rings[r].len() - 1) % rings[r].len()]),
        PieceAt::Edge(r, k) => Some(rings[r][k]),
        PieceAt::Inside => None,
    };
    let into = core::iter::once(at).chain(also.iter().copied());
    let end = sector_end((p, m), start, into.filter_map(incoming), rd)?;
    // Only the turns inside the piece's sector.
    if let Some(last) = end {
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
                    match sign_as(LinkRead::PieceReach, Distance::of(cross, c, probe), band) {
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
            let past_x = sign_as(LinkRead::PieceMeet, Distance::of(q, x, along), band);
            let past_y = sign_as(LinkRead::PieceMeet, Distance::of(q, y, -along), band);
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

/// **The vertices and the edges of a face off the point `p`** that its
/// passes `at` and `also` hold: every ring vertex that is no corner of a
/// pass, and every boundary edge that holds `p` neither inside nor at an
/// end.
fn off_the_point<T: Real>(
    rings: &[Vec<Point3<T>>],
    at: PieceAt,
    also: &[PieceAt],
) -> (Vec<Point3<T>>, Vec<Segment<T>>) {
    let passes = || core::iter::once(at).chain(also.iter().copied());
    let (mut points, mut edges) = (Vec::new(), Vec::new());
    for (r, ring) in rings.iter().enumerate() {
        let n = ring.len();
        for k in 0..n {
            let holds = |pass: PieceAt| match pass {
                PieceAt::Corner(rr, kk) => rr == r && (k == kk || (k + 1) % n == kk),
                PieceAt::Edge(rr, kk) => rr == r && k == kk,
                PieceAt::Inside => false,
            };
            if !passes().any(holds) {
                edges.push((ring[k], ring[(k + 1) % n]));
            }
            if !passes().any(|pass| pass == PieceAt::Corner(r, k)) {
                points.push(ring[k]);
            }
        }
    }
    (points, edges)
}

/// **Where the sector of a pass ends**, with its turn from `start`, its
/// outgoing ray: at the first incoming ray of ANY pass counterclockwise
/// from it, its own included, since the face's interior lies left of the
/// outgoing edge until the loop next reaches `p`. (A loop through two
/// vertices on one point, a pinch, returns to `p` on another lobe's edge,
/// so its own pass's incoming edge is not where it ends.) `into` holds a
/// point of each incoming ray: a corner's runs to its loop's previous
/// vertex, and an edge through `p` comes in from its start. An incoming ray
/// along the outgoing one (a slit's two edges, a crack's tip) closes the
/// turn: the interior lies left of the outgoing edge just off it, so the
/// sector ends there a full turn round, never at its start. `None` where
/// every incoming ray does, and the sector is that full turn, and inside the
/// face, which no ray bounds.
fn sector_end<T: Decide>(
    (p, m): (Point3<T>, Vec3<T>),
    start: Point3<T>,
    into: impl Iterator<Item = Point3<T>>,
    rd: Reading<T>,
) -> Result<Option<(Turn, Point3<T>)>, TouchUnread> {
    let backs: Vec<Point3<T>> = into.collect();
    let slit = |_| Ok::<_, TouchUnread>(Tie::FullTurn);
    let coming = backs.iter().copied().map(Coming::Along);
    Ok(match first_back(p, m, start, coming, slit, rd)? {
        Back::At(k, turn) => Some((turn, backs[k])),
        Back::FullTurn => None,
    })
}

/// **A face's whole sector at the pass `at`, cut at no other vertex of the
/// face**, and the radius about `p` inside which it is the face's own: how
/// far `p` stands from the nearest edge that does not hold it. What a face
/// is read by where its piece leaves the touch in band ([`Faces::in_turn`]):
/// [`face_piece`] places the face's other edges about the point, and runs
/// its rays no farther than a corner near by, neither of which a touch needs.
///
/// Inside that radius the face's boundary is the edges the passes hold
/// alone, so the sector from the pass's outgoing ray to the first incoming
/// one ([`sector_end`]) is the face's there: the argument of
/// [`FaceSector::cleared`]. Each ray runs as far as what fixes it: a
/// corner's two bounds to their edges' other ends, and those of an edge that
/// holds `p` inside it, however near one of its ends, along it for its whole
/// length; the rays between them as far as the longer; and inside the face,
/// past its farthest vertex. So a coincidence read on the fan holds at least
/// as far out as the radius, and a crossing read on it may lie past the face
/// ([`Faces::in_turn`] says what each is worth). A face bends nowhere, so where two planes that
/// read as one there part past the band further out, they do so at a vertex
/// of one or where two edges cross, a site of its own.
///
/// [`TouchUnread::PieceInBand`] where one of those edges does not read past
/// the band from `p`: the sector is then the face's nowhere that a reading
/// reaches.
fn cleared_fan<T: Decide>(
    p: Point3<T>,
    m: Vec3<T>,
    rings: &[Vec<Point3<T>>],
    at: PieceAt,
    also: &[PieceAt],
    band: Band,
) -> Result<(Vec<Segment<T>>, T), TouchUnread> {
    let rd = Reading::plain(band);
    let (points, edges) = off_the_point(rings, at, also);
    let mut stands = points.iter().map(|&q| (q - p).norm());
    let first = stands.next().ok_or(TouchUnread::Corrupt)?;
    let (near, far) = stands.fold((first, first), |(near, far), d| (near.min(d), far.max(d)));
    let clears = |&edge: &Segment<T>| {
        let stands = Distance::clearance(p, edge);
        metric::sign_as(LinkRead::PieceClear, stands, band) == Some(Sign::Positive)
    };
    if !edges.iter().all(clears) {
        return Err(TouchUnread::PieceInBand);
    }
    let clear = edges
        .iter()
        .map(|&edge| to_segment(p, edge))
        .fold(near, T::min);
    // The two rays of a pass, out along the loop and back.
    let rays = |pass: PieceAt| match pass {
        PieceAt::Corner(r, k) => {
            let n = rings[r].len();
            Some((rings[r][(k + 1) % n], rings[r][(k + n - 1) % n]))
        }
        PieceAt::Edge(r, k) => {
            let run = rings[r][(k + 1) % rings[r].len()] - rings[r][k];
            let run = run - m * m.dot(run);
            Some((p + run, p - run))
        }
        PieceAt::Inside => None,
    };
    let Some((start, _)) = rays(at) else {
        return Ok((fan(p, m, in_the_plane(points[0] - p, m), far, false), clear));
    };
    let into = core::iter::once(at).chain(also.iter().copied());
    let end = sector_end((p, m), start, into.filter_map(|q| Some(rays(q)?.1)), rd)?;
    let long = (start - p).norm();
    let long = end.map_or(long, |(_, end)| long.max((end - p).norm()));
    let along = in_the_plane(start - p, m);
    let fan = |half| octagon(m, along, half, |t| p + t * long);
    let mut wedges = match end {
        Some((Turn::Left, _)) => vec![(start, start)],
        Some(_) => fan(true),
        None => fan(false),
    };
    wedges[0].0 = start;
    let last = wedges.len() - 1;
    match end {
        Some((Turn::Right, end)) => wedges.push((wedges[last].1, end)),
        Some((_, end)) => wedges[last].1 = end,
        None => wedges[last].1 = start,
    }
    Ok((wedges, clear))
}

/// The direction of `v` in the plane of unit normal `m`.
fn in_the_plane<T: Real>(v: Vec3<T>, m: Vec3<T>) -> Vec3<T> {
    (v - m * m.dot(v)).normalize()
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

/// **A turn's side that read nothing, as the decided argmin keeps it**
/// ([`arc::first_back`]): a distance in band is classified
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
        // A limit no tolerance moves, a reached cap, which no tighter band
        // parts, or an abort, stops the argmin.
        Ok(Refusal::Limit | Refusal::Capped(_)) | Err(Aborts) => Undecided::Aborts(()),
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
    metric::settle_as(LinkRead::Wedge, wedge_distance(p, m, r, x, rd), rd).map_err(Into::into)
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
/// ([`metric`], whose single `Margin::held` a row pins).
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
    metric::settle_as(LinkRead::Ahead, ahead_distance(p, r, x, rd), rd).map_err(Into::into)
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
    /// (`LinkRead::Arc`).
    Near,
    /// At the reference's own reach where it stands farther than `q`,
    /// the segment's clearance of `p` read (`LinkRead::ArcReach`).
    Out,
}

impl ArcReach {
    /// The K row the arc's clearance is read under.
    pub(crate) fn name(self) -> LinkRead {
        match self {
            Self::Near => LinkRead::Arc,
            Self::Out => LinkRead::ArcReach,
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
fn on_ray<T: Decide, R: Picture<T>>(c: Point3<T>, m: Vec3<T>, q: R, x: R, rd: R::On) -> bool {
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
                sense: geom_brep::FaceSense::ALONG,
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
    ///
    /// `faces` says which part of the face each sector is.
    pub(crate) fn of_face_as(
        faces: Faces,
        face: &Planar<'_, T>,
        p: Point3<T>,
        holds: &[Hold],
        band: Band,
    ) -> Result<Vec<Self>, TouchUnread> {
        match faces {
            Faces::Pieces => Self::of_face(face, p, holds, band),
            Faces::Sectors => Self::of_whole_sectors(face, p, holds, band),
        }
    }

    /// [`Self::of_face_as`] by the face's pieces.
    pub(crate) fn of_face(
        face: &Planar<'_, T>,
        p: Point3<T>,
        holds: &[Hold],
        band: Band,
    ) -> Result<Vec<Self>, TouchUnread> {
        Self::of_passes(face, p, holds, |at, place, also| {
            let piece = face_piece(at, face.outward, &face.rings, place, also, band)?;
            let wedges = piece.chunks_exact(2).map(|w| (w[0], w[1])).collect();
            Ok((wedges, None))
        })
    }

    /// [`Self::of_face`]'s passes, each as its whole sector ([`cleared_fan`]).
    fn of_whole_sectors(
        face: &Planar<'_, T>,
        p: Point3<T>,
        holds: &[Hold],
        band: Band,
    ) -> Result<Vec<Self>, TouchUnread> {
        Self::of_passes(face, p, holds, |at, place, also| {
            cleared_fan(at, face.outward, &face.rings, place, also, band)
                .map(|(wedges, clear)| (wedges, Some(clear)))
        })
    }

    /// The sectors [`Self::of_face`] names, the wedges of each pass and
    /// their clear radius ([`LinkFace::clear`]) as `built` gives them for
    /// the point it is read about, its place and the other passes.
    fn of_passes(
        face: &Planar<'_, T>,
        p: Point3<T>,
        holds: &[Hold],
        built: impl Fn(
            Point3<T>,
            PieceAt,
            &[PieceAt],
        ) -> Result<(Vec<Segment<T>>, Option<T>), TouchUnread>,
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
            let (wedges, clear) = built(at, place, also)?;
            Ok(Self {
                sector: Sector {
                    outward: face.outward,
                    apex: at,
                    wedges,
                    closed: matches!(place, PieceAt::Inside),
                },
                face: LinkFace {
                    surface: face.surface.clone(),
                    sense: face.sense,
                    clear,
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
    ///
    /// One question, [`LinkRead::InSector`]. A wedge that holds `x` over a box
    /// holds it at every member, whatever another wedge left undecided; a
    /// bound, or outside, has every wedge decided or ruled out by one of its
    /// turns, and there the other turn may be left open beside the answer.
    ///
    /// Refused on no margin, it leaves nothing where every member is refused
    /// alike ([`Unsettled::lost_over_a_box`]): [`Link::reading`] and the
    /// references of [`Cone::reads_given`] go past it and answer.
    fn place(&self, p: Point3<T>, x: R, rd: R::On) -> Result<Place, Unsettled<T>> {
        let read = || {
            self.place_by_wedges(p, x, rd)
                .map(Answered::<Place, ()>::bare)
        };
        let ending = |why: &Unsettled<T>| match why {
            Unsettled::InBand(diag) => AttemptEnd::Undecided(*diag),
            _ if why.lost_over_a_box() => AttemptEnd::Unsettled,
            _ => AttemptEnd::Decided,
        };
        Ok(ask(LinkRead::InSector, read, ending)?.answer)
    }

    /// [`Self::place`]'s reading.
    fn place_by_wedges(&self, p: Point3<T>, x: R, rd: R::On) -> Result<Place, Unsettled<T>> {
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
        // any-climb: pin — a_wedge_that_holds_a_point_answers_past_one_in_band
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
    fn misses(&self, p: Point3<T>, (x0, x1): (R, R), rd: R::On) -> bool {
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

impl<T: Decide> Cone<T, Dir<T>> {
    /// **The cone of a solid at `p`, gathered across the keys the point
    /// ties**, a cone of directions: a sector for each face corner
    /// (`corners`), its first ray and its last the sector's bounds, and
    /// for each face `p` lies inside, by its outward unit normal
    /// (`inside`), its whole plane about `p`, which no ray of a
    /// construction's own choosing bounds or divides ([`Sector::wedges`]).
    /// Each ray is read over its extent at both bounds ([`Dir`]), so every
    /// turn the cone reads between two directions is levered at the lesser
    /// of their extents, a direction's side of a sector's plane at the
    /// direction's own extent, and no reading at the extent of a ray it
    /// does not compare. Nothing is decided here: a corner on another key
    /// of the point keeps its own apex, and each of its rays leaves it
    /// ([`Dir::leaving`]), so a decision charges the distance between the
    /// two points it compares ([`metric::ConeReading::ByApexes`]). Such a
    /// cone closes by construction ([`Cone::reads_tied`] says why), so [`Cone::reads_tied`] does not hold
    /// it to close.
    pub(crate) fn gathered(
        p: Point3<T>,
        corners: impl IntoIterator<Item = Fan<T>>,
        inside: impl IntoIterator<Item = Vec3<T>>,
    ) -> Result<Self, TouchUnread> {
        let fans = corners.into_iter().enumerate().map(|(k, f)| Sector {
            outward: f.outward,
            apex: f.apex,
            wedges: f
                .rays
                .windows(2)
                .map(|w| (w[0].leaving(k, f.apex - p), w[1].leaving(k, f.apex - p)))
                .collect(),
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

    /// **The reading a side of sector `k`'s face is given on**
    /// ([`Cone::reads_given`]), read for a bound leaving the cone's point:
    /// the run band, over the distance between that point and the sector's
    /// apex ([`metric::Reading::apart`]), as the cone reads the bound
    /// against the sector's plane. A whole plane ([`Cone::inside`]) stands
    /// at the point, so its distance is nothing, but for the width of a
    /// point known to a box, which over-charges.
    pub(crate) fn given_reading(&self, k: usize, band: Band) -> Reading<T> {
        Reading::apart(band, (self.sectors[k].apex - self.p).norm())
    }

    /// **Where the direction to `q` lies against a gathered cone's
    /// material** ([`Cone::gathered`]): [`Cone::reads_given`], every
    /// reading taken over the distance between the points it compares
    /// ([`metric::ConeReading::ByApexes`]): a corner on another key of the
    /// point stands up to the tie off `p`. [`Unread`] where a reading the
    /// answer needs is in band.
    ///
    /// The cone is not held to close ([`Cone::held_closed`]): it closes by
    /// construction. Its corners are whole orbits of vertices, or a face's
    /// corners cut where its arcs end (`boolean::pinch`'s `held`). Either way
    /// each edge at the point starts one sector and ends one, at the same point
    /// both times, over all of the point's vertices together; and a whole plane
    /// has no bound. A
    /// reading of it in band (two bounds of one orbit a hair apart) would
    /// refuse a cone the parity reads. A debug build checks it: a cone
    /// [`Cone::closes`] decides open panics there.
    ///
    /// A reference's side of another sector is read as far out as both
    /// faces run ([`Cone::end_on_sheets`]).
    pub(crate) fn reads_tied(
        &self,
        q: Dir<T>,
        given: &[(usize, Sign)],
        band: Band,
    ) -> Result<Material, Unread<T>> {
        self.reads_tied_departed(q, given, (&[], &[]), band)
    }

    /// [`Cone::reads_tied`], the sides of the sectors `departed` given
    /// by their bounds' departures ([`Cone::reads_given`]), and the
    /// sectors `unreferenced` no parity arc's reference sector.
    pub(crate) fn reads_tied_departed(
        &self,
        q: Dir<T>,
        given: &[(usize, Sign)],
        (departed, unreferenced): (&[usize], &[usize]),
        band: Band,
    ) -> Result<Material, Unread<T>> {
        let rd = ConeReading::ByApexes(band);
        debug_assert_ne!(
            self.closes(rd),
            Some(false),
            "a gathered cone closes by construction"
        );
        self.reads_with(q, given, (departed, unreferenced), rd, Self::end_on_sheets)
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

    /// The cone where it closes ([`Cone::closes`]): its sectors bound a
    /// region of directions, so the parity reading reads it.
    /// `Unanalysed` where they do not pair up at their bounds, `InBand`
    /// where a bound's reading is in band.
    pub(crate) fn held_closed(&self, rd: R::On) -> Result<(), TouchUnread> {
        match self.closes(rd) {
            Some(true) => Ok(()),
            Some(false) => Err(TouchUnread::Unanalysed),
            None => Err(TouchUnread::InBand),
        }
    }

    /// `q`'s side of sector `s`'s plane through `p`.
    fn side(&self, s: &Sector<T, R>, q: R, rd: R::On) -> Option<Sign> {
        self.settle_side(s, q, rd).ok()
    }

    /// [`Cone::side`], keeping why it read nothing ([`metric::settle_as`]).
    fn settle_side(&self, s: &Sector<T, R>, q: R, rd: R::On) -> Result<Sign, Unsettled<T>> {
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
    fn closes(&self, rd: R::On) -> Option<bool> {
        let bounds: Vec<(Vec3<T>, R)> = self
            .sectors
            .iter()
            .filter_map(|s| Some(s.bounds()?.map(|q| (s.outward, q))))
            .flatten()
            .collect();
        for &(m, q) in &bounds {
            let mut count = 0usize;
            for &(_, x) in &bounds {
                count += usize::from(self.on_ray((m, q), x, rd)?);
            }
            if count % 2 == 1 {
                return Some(false);
            }
        }
        Some(true)
    }

    /// Whether `x` lies on `q`, a bound of the sector of normal `m`: within
    /// zero of the sector's plane and of the ray's line in it, and ahead. Any
    /// one reading decided otherwise puts `x` off it, whatever the others read.
    /// All three ask one thing about the ray, which its real point `q` fixes,
    /// so `x` is drawn in to `q`'s reach for each, the plane's too
    /// ([`within`]). [`Cone::side`] reads a point against a face's plane, a
    /// surface, at its own radius.
    fn on_ray(&self, (m, q): (Vec3<T>, R), x: R, rd: R::On) -> Option<bool> {
        let p = self.p;
        let readings = [
            q.side_along(p, m, x, rd).map(|s| s == Sign::Zero),
            q.turn(p, m, x, rd).ok().map(|s| s == Sign::Zero),
            q.ahead(p, x, rd).ok().map(|s| s == Sign::Positive),
        ];
        if readings.contains(&Some(false)) {
            return Some(false);
        }
        readings.iter().all(Option::is_some).then_some(true)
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
    fn against(&self, k: usize, q: R, rd: R::On) -> Result<Against<T>, Unread<T>> {
        self.against_on(k, q, self.settle_side(&self.sectors[k], q, rd), rd)
    }

    /// [`Cone::against`], `q`'s side of the sector's plane read as
    /// `side`.
    fn against_on(
        &self,
        k: usize,
        q: R,
        side: Result<Sign, Unsettled<T>>,
        rd: R::On,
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
                Ok(Place::Outside) => Ok(Against::Off(Some(q.off_reach(
                    p,
                    s.outward,
                    q.against_plane(p, s, rd).slack(),
                )))),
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
    /// to the wedge's shorter ray's reach ([`ArcReach`]), or, where none of
    /// those reads, a ray of `T` between two of its wedges, where the link's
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
    pub(crate) fn reads_over(&self, q: R, rd: R::On) -> Option<Material> {
        self.reads_given(q, &[], rd).ok()
    }

    /// **The material round `q`** where a thorn, a needle, a lens or a
    /// nappe of the link's other sheets lies ([`Cone::reads_over`]): a cone
    /// of no sector has its material nowhere, so `q` is outside it.
    pub(crate) fn material_round(&self, q: R, rd: R::On) -> Option<Material> {
        if self.sectors.is_empty() {
            Some(Material::Out)
        } else {
            self.reads_over(q, rd)
        }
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
    /// ([`Unsettled::Contradicted`]), unless the sector is one of
    /// `departed`, whose given side is where the bound `q` stands for
    /// goes past the vertex (`boolean::sectors::departure_side`): that
    /// reads the bound's curve, which the cone's point at the bound's
    /// reach can stand across from, so it is taken as a side given in
    /// band is. Where the cone's own reading puts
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
        rd: R::On,
    ) -> Result<Material, Unread<T>> {
        self.reads_with(q, given, (&[], &[]), rd, |w, _, _| ArcEnd::at(w))
    }

    /// [`Cone::reads_given`], the sides of the sectors `departed` given
    /// by their bounds' departures. A sector of `unreferenced` is crossed
    /// by every parity arc as any is, its face being the cone's, but is no
    /// arc's reference sector: the caller holds that nothing given decides
    /// `q`'s side of it. `end` is a reference on its sector as the end of
    /// an arc that may cross another ([`ArcEnd`]).
    fn reads_with(
        &self,
        q: R,
        given: &[(usize, Sign)],
        (departed, unreferenced): (&[usize], &[usize]),
        rd: R::On,
        end: impl Fn(R, &Sector<T, R>, &Sector<T, R>) -> ArcEnd<R>,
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
        // Whether the cone's own reading of `q`'s side of each plane decided.
        let mut decided = Vec::with_capacity(self.sectors.len());
        let (read, certified): (Vec<(Against<T>, bool)>, Vec<bool>) = self
            .sectors
            .iter()
            .enumerate()
            .map(|(k, s)| {
                let read = self.settle_side(s, q, rd);
                decided.push(read.is_ok());
                let decided_off = matches!(read, Ok(Sign::Positive | Sign::Negative));
                // A given side is taken where the cone's own reading did not
                // decide its sign, or a departure gave it.
                let taken = departed.contains(&k) || !decided_off;
                let (side, own) = match (given.iter().find(|&&(j, _)| j == k), read, taken) {
                    (None, read, _) => (read, !unreferenced.contains(&k)),
                    (Some(&(_, side)), Ok(sign), _) if sign == side => (Ok(side), true),
                    (Some(&(_, side)), read, true) => {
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
                    // Not taken: the cone's own reading decided the other
                    // sign.
                    (Some(_), _, false) => {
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
        // The sides that place a crossing on a ray that two sectors share. One
        // given where the cone reads the plane in band was read over a length
        // that `q` may not run, and places nothing.
        let at_a_ray: Vec<_> = sides
            .iter()
            .zip(&decided)
            .map(|(side, decided)| side.filter(|_| *decided))
            .collect();
        // Every reference reads one material where the cone closes, so any
        // reference that reads would answer alike. That is a premise about
        // the input, not a theorem of the rule
        // (`work/honeone/a-cones-parity-reference-is-off-its-sectors-plane-by-the-tie.md`
        // shows it failing), so the ladder climbs under
        // [`Answering::First`]: a reference refused ahead of the answer
        // stays live on the record, by its escalation or, where the box lost
        // it ([`Unsettled::lost_over_a_box`]), by name. Every reference is
        // read at `q`'s distance first; only where none answers there is each
        // read again out at its wedge's reach ([`ArcReach::Out`]). A reference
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
                s0.wedges.iter().flat_map(move |&(a, b)| {
                    a.references(b, p, q, arc)
                        .into_iter()
                        .flatten()
                        .map(move |w| (arc, t, base, w))
                })
            });
        // Then each ray inside a sector, between two of its wedges, where no
        // reference inside a wedge answers. On a sheet a few ε across, one
        // of those stands off its neighbour by a share of what the ray
        // between them does, and that share can be in band.
        let between = R::REACHES.iter().copied().flat_map(|arc| {
            self.sectors.iter().enumerate().flat_map(move |(t, s0)| {
                let base = sides_at[t].filter(|_| own_at[t]);
                let rays = s0.wedges.iter().skip(usize::from(!s0.closed));
                rays.filter_map(move |&(ray, _)| Some((arc, t, base?, ray.carried(p, q, arc))))
            })
        });
        let references = references.chain(between);
        // Whether a tighter band may give a reference where none read: a
        // plane `q` reads in band of, a side the cone's own reading did not
        // decide, or a reference refused out at its reach.
        let mut in_band =
            (0..against.len()).any(|t| !own[t] || matches!(against[t], Against::Off(_)));
        let references = references.enumerate();
        let climbed = climb(Answering::First, references, |(n, (arc, t, base, w))| {
            let mut refused = |why: Unread<T>| {
                if why.why().is_some_and(Unsettled::lost_over_a_box) {
                    read_candidate(REFERENCES_PASSED, [n, t], || (CandidateRead::Unread, ()));
                }
                match arc {
                    ArcReach::Near => Rung::refused(why, Unread::refusal, Err),
                    ArcReach::Out => {
                        in_band = true;
                        Rung::Passes
                    }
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
                let end = end(w, &self.sectors[t], s);
                let crossed = match self.crossing(s, sides[k], q, end, reach[k], rd) {
                    Err(Unsettled::Unplaced) => self
                        .crossing_at_a_shared_ray(k, &at_a_ray, q, end, rd)
                        .ok_or(Unsettled::Unplaced),
                    read => read,
                };
                match crossed {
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
    /// band's zero, the slack that end's reading charges added
    /// ([`Picture::against_plane`]), or `reach` where [`Cone::reads_over`]
    /// read `q` in band of the plane outside the sector), so a crossing,
    /// if any, lies on the stretch of the arc where the plane can then be
    /// met: not crossed only where that whole stretch misses the sector
    /// ([`Sector::misses`]). Unsettled where that does not decide.
    ///
    /// `w`'s side is read where its end says ([`ArcEnd::read_at`]). A decided
    /// side is `w`'s at every greater extent, so the arc is drawn to `w` as
    /// it stands. One read zero is within the band there alone, and the
    /// stretch ends there.
    fn crossing(
        &self,
        s: &Sector<T, R>,
        sq: Option<Sign>,
        q: R,
        w: ArcEnd<R>,
        reach: Option<T>,
        rd: R::On,
    ) -> Result<i32, Unsettled<T>> {
        let p = self.p;
        let at_w = self.settle_side(s, w.read_at, rd)?;
        let w = if at_w == Sign::Zero {
            w.read_at
        } else {
            w.drawn_to
        };
        let (oq, ow) = (q.offset(p, s.outward), w.offset(p, s.outward));
        let oq = match sq {
            Some(Sign::Positive) => oq.abs(),
            Some(Sign::Negative) => -oq.abs(),
            _ => oq,
        };
        let zero = |end: R| {
            let rd = end.against_plane(p, s, rd);
            rd.band.zero_width().at::<T>() + rd.slack()
        };
        let at = |t: T| q.between(w, t).ok_or(Unsettled::Spread);
        let missed = |hit: bool| if hit { Ok(0) } else { Err(Unsettled::Unplaced) };
        match (sq, at_w) {
            (None, Sign::Zero) => Err(Unsettled::Unplaced),
            (None, sw) => {
                let ow = if sw == Sign::Positive { ow } else { -ow };
                let zero = reach.unwrap_or_else(|| zero(q));
                missed(s.misses(p, (q, at(zero / (zero + ow))?), rd))
            }
            // No arc misses a whole plane, so no member is placed either,
            // whether or not the box gives the place an extent.
            (Some(_), Sign::Zero) if s.whole() => Err(Unsettled::Unplaced),
            (Some(sq), Sign::Zero) => {
                let zero = zero(w);
                let z = if sq == Sign::Positive { zero } else { -zero };
                missed(s.misses(p, (at(oq / (oq + z))?, w), rd))
            }
            (Some(at_q), at_w) if at_q == at_w => Ok(0),
            (Some(at_q), _) => {
                let x = q.meet(w, (oq, at_q), (ow, at_w)).ok_or(Unsettled::Spread)?;
                match s.place(p, x, rd)? {
                    Place::Inside if at_q == Sign::Negative => Ok(1),
                    Place::Inside => Ok(-1),
                    Place::Outside => Ok(0),
                    Place::Bound => Err(Unsettled::Unplaced),
                }
            }
        }
    }

    /// **[`Cone::crossing`] of sector `k`, met on a bound that one other
    /// sector shares**, placed by the other's plane. The bound is where the two
    /// planes meet, so a crossing of `k`'s plane is on `k`'s side of it exactly
    /// where it is on the other plane's side that `k` lies on. Where the arc
    /// crosses the other plane there too, it passes the bound on one hand or on
    /// the other, and the cone closing, both wind alike: the two are read as one
    /// way round, the first sector's plane crossed first.
    ///
    /// `sides` are `q`'s of every plane, `None` where the cone's own reading of
    /// one is in band. `None` where the crossing is not met so, where more
    /// sectors than two end on the ray, or where a reading that this needs is in
    /// band or decided zero (the two lie in one plane).
    fn crossing_at_a_shared_ray(
        &self,
        k: usize,
        sides: &[Option<Sign>],
        q: R,
        w: ArcEnd<R>,
        rd: R::On,
    ) -> Option<i32> {
        let strict = |s: Sign| (s != Sign::Zero).then_some(s);
        let of_w = |s: &Sector<T, R>| strict(self.settle_side(s, w.read_at, rd).ok()?);
        let (p, s) = (self.p, &self.sectors[k]);
        let (at_q, at_w) = (strict(sides[k]?)?, of_w(s)?);
        if at_q == at_w {
            return None;
        }
        let (oq, ow) = (q.offset(p, s.outward), w.drawn_to.offset(p, s.outward));
        let oq = if at_q == Sign::Positive {
            oq.abs()
        } else {
            -oq.abs()
        };
        let x = q.meet(w.drawn_to, (oq, at_q), (ow, at_w))?;
        let [first, last] = s.bounds()?;
        // The bound that `x` is on, and a ray of the sector beside it.
        let (bound, beside) = if self.on_ray((s.outward, first), x, rd)? {
            (first, s.wedges.first()?.1)
        } else if self.on_ray((s.outward, last), x, rd)? {
            (last, s.wedges.last()?.0)
        } else {
            return None;
        };
        let mut shared = None;
        for (j, other) in self.sectors.iter().enumerate() {
            for ray in other.bounds().into_iter().flatten() {
                if j != k
                    && self.on_ray((s.outward, bound), ray, rd)?
                    && shared.replace(j).is_some()
                {
                    return None;
                }
            }
        }
        let j = shared?;
        let other = &self.sectors[j];
        let (other_q, other_w) = (strict(sides[j]?)?, of_w(other)?);
        let on_it_too = || {
            matches!(
                self.crossing(other, sides[j], q, w, None, rd),
                Err(Unsettled::Unplaced)
            )
        };
        if other_q != other_w && !on_it_too() {
            return None;
        }
        let crossed_on = if k < j { other_w } else { other_q };
        Some(
            if strict(self.settle_side(other, beside, rd).ok()?)? != crossed_on {
                0
            } else if at_q == Sign::Negative {
                1
            } else {
                -1
            },
        )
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
    fn winds(&self, (on, q): (usize, R), (from, w): (usize, R), rd: R::On) -> Option<i32> {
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
    fn winds_from(&self, (on, q): (usize, R), (from, w): (usize, R), rd: R::On) -> Option<i32> {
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
            n += self.crossing(s, sq, q, ArcEnd::at(w), reach, rd).ok()?;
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

    /// **Where the ray `r` cuts the wedge `(a, b)` of sector `s`**: where it
    /// meets the wedge's far side ([`picture::Picture::cut`]), a real point
    /// of the face for points, the direction at the wedge's far side along
    /// it for directions. `None` where it is off the plane, on one of the
    /// wedge's rays or outside it. One in band of the plane or of either
    /// ray, and not decided outside, is [`TouchUnread::InBand`].
    fn cut_at(
        &self,
        s: &Sector<T, R>,
        (a, b): (R, R),
        r: R,
        rd: Reading<T>,
    ) -> Result<Option<R>, TouchUnread> {
        use Sign::{Negative, Positive, Zero};
        let (p, m) = (self.cone.p, s.outward);
        let sides = (
            a.turn(p, m, r, rd.into()).ok(),
            b.turn(p, m, r, rd.into()).ok(),
        );
        if matches!(sides, (Some(Negative), _) | (_, Some(Positive))) {
            return Ok(None);
        }
        match (self.cone.side(s, r, rd.into()), sides) {
            (Some(Positive | Negative), _)
            | (Some(Zero), (Some(Zero), Some(Negative)) | (Some(Positive), Some(Zero))) => Ok(None),
            (Some(Zero), (Some(Positive), Some(Negative))) => {
                r.cut(p, m, (a, b)).map(Some).ok_or(TouchUnread::InBand)
            }
            _ => Err(TouchUnread::InBand),
        }
    }

    /// **Sector `s`'s pieces**: each wedge cut at every ray in `rays`
    /// lying strictly inside it ([`Self::cut_at`]), each piece as its two
    /// bounding rays.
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
                let Some(c) = self.cut_at(s, (a, b), r, rd)? else {
                    continue;
                };
                // In turn from `a`: after every cut it is left of.
                let mut slot = cuts.len();
                while slot > 0 {
                    match cuts[slot - 1].turn(p, m, c, rd.into()).ok() {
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
    pub(crate) sense: geom_brep::FaceSense,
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
                // loop-discard: audited — answered as TouchUnread::LoneLoop — a lone vertex is no
                // ring of the polygon reading; FaceSector::cleared, the arm beside it, reads the
                // vertex as a point of the boundary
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
    /// at `p`**, held inside the face, inside one of its line edges, or at
    /// a corner where two line edges meet: the disc about `p` that every
    /// other edge of the face clears ([`clearance`]) — whole for a point
    /// inside the face; inside an edge, the half of it left of each pass of
    /// the face's loops along the edge about the outward normal (the face's
    /// side, [`face_piece`]'s orientation); at a corner, about its vertex,
    /// the part of it from the edge that leaves counterclockwise to the one
    /// that comes in ([`cleared_corner`]) — carried out past the face's reach.
    ///
    /// Inside the disc the sector is the face's own: every edge but the
    /// held ones stands at least the radius off `p`, and so do the held
    /// edges' far ends, so inside the disc the face's boundary is the held
    /// edge alone, a diameter, or a corner's two, a radius each, or nothing.
    /// The open part of the disc on the face's side is connected, meets no
    /// boundary, and holds points of the face as near `p` as any, so it lies
    /// inside the face, and the sector spans the face's whole sector at `p`.
    /// The radius is the sector's [`LinkFace::clear`], which bounds the
    /// link's ball.
    ///
    /// The fan itself runs further, past the face ([`fan`]): its every
    /// chord stands past the farthest the face stands from `p`
    /// ([`face_reach_from`](crate::cover::face_reach_from)),
    /// so every point of the rim lies past every point of the face, and a
    /// coincidence read there holds over the whole face.
    ///
    /// A corner of a curved edge, a corner that the loops pass more than
    /// once, a curved edge held, two holds on the boundary at once, a face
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
        // A hold on the boundary beside an inside hold names the touch.
        let mut held = holds.iter().filter(|h| !matches!(h, Hold::Inside));
        let (corner, edge) = match held.next() {
            None | Some(Hold::Inside) => (None, None),
            Some(&Hold::Edge(a, b)) => (None, Some((a, b))),
            Some(&Hold::Corner(v)) => (Some(v), None),
        };
        if held.next().is_some() {
            return Err(TouchUnread::Curved(CurvedUnread::Unreadable));
        }
        // A corner is read about its own vertex.
        let p = match corner {
            Some(v) => position(body, v)?,
            None => p,
        };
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
        // The far ends of the edges that leave a held corner and come into it.
        let (mut leaves, mut comes) = (Vec::new(), Vec::new());
        for read in body.unchecked_face_boundary(face.record()) {
            let cycle = match read.map_err(|_| TouchUnread::Corrupt)? {
                UncheckedLoop::Cycle(cycle) => cycle,
                // A lone vertex is a point of the boundary the disc meets
                // none of.
                UncheckedLoop::Lone(vertex) => {
                    if corner == Some(vertex) {
                        return Err(TouchUnread::LoneLoop);
                    }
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
                // An edge of the held corner bounds the radius by its far
                // end; one that runs from the corner to itself is curved.
                let far_end = match corner {
                    Some(v) if v == half.start => Some((&mut leaves, end)),
                    Some(v) if v == end => Some((&mut comes, half.start)),
                    _ => None,
                };
                let c = match far_end {
                    Some((ends, far)) => {
                        if !crate::census::edge_is_line(body, half.edge) {
                            return Err(TouchUnread::Curved(CurvedUnread::Unreadable));
                        }
                        let far = position(body, far)?;
                        ends.push(far);
                        (far - p).norm()
                    }
                    None => clearance(body, he, p)?,
                };
                radius = Some(radius.map_or(c, |r| r.min(c)));
            }
        }
        let radius = radius.ok_or(TouchUnread::Corrupt)?;
        // cover-reader: two-sided — a face's ball about the link point sizes the cleared fan's rim beside the radius, whose wedges are compared on either sign: a bigger cover carries the rim farther, a smaller one stops it short of the face
        let far = crate::cover::face_ball_about(body, f, p, band)
            .map_err(|_| TouchUnread::Corrupt)?
            .radius();
        for length in [radius, far] {
            if !geom_core::is_finite_length(length) || geom_core::is_zero_length(length, length) {
                return Err(TouchUnread::ChordScale);
            }
        }
        let sector = |wedges, closed| Self {
            sector: Sector {
                outward,
                apex: p,
                wedges,
                closed,
            },
            face: LinkFace {
                surface: surface.clone(),
                sense: face.sense(),
                clear: Some(radius),
                tangent: None,
            },
        };
        if corner.is_some() {
            return match (&leaves[..], &comes[..]) {
                (&[a], &[b]) => {
                    let wedges = cleared_corner(p, outward, (a, b), far, band)?;
                    Ok(vec![sector(wedges, false)])
                }
                ([], []) => Err(TouchUnread::Corrupt),
                // The loops pass the corner more than once.
                _ => Err(TouchUnread::Curved(CurvedUnread::Unreadable)),
            };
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
            .map(|(a, half)| sector(fan(p, outward, a, far, half), !half))
            .collect())
    }
}

impl<T: Decide> Link<T, Dir<T>> {
    /// **A link of faces' tangent cones, horns and cone apices**
    /// ([`FaceSector::tangent_on`], [`ApexLobe`]): [`Link::of`] over the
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
    ///
    /// `carrier` is the key of the face's surface ([`Tangent::carrier`]). A
    /// horn keeps none: it is no sector, and nothing joins it.
    pub(crate) fn tangent_on(
        (carrier, surface): (Option<crate::SurfaceKey>, geom::Surface<T>),
        sense: geom_brep::FaceSense,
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
            TangentFan::Edge {
                along,
                reach,
                edge,
                ends,
            } => {
                let mut wedges = turned(outward, along, reach, true);
                if let Some(LineEnds { ahead, behind }) = ends {
                    let [(first, _), .., (_, last)] = wedges.as_mut_slice() else {
                        unreachable!("a half plane's fan is four wedges");
                    };
                    *first = first.to_vertex(ahead);
                    *last = last.to_vertex(behind);
                }
                (wedges, false, Some([edge, edge]))
            }
            TangentFan::Inside { reach, frame } => {
                let along = in_plane(apex, outward, frame, band)?;
                (
                    turned(outward, UnitVec3::along(along), reach, false),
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
                    carrier,
                }),
            },
        }))
    }
}

/// **A face's tangent cone at the point, or its horn** ([`FaceSector::tangent_on`]),
/// or a cone face's corner at its apex, which has none ([`ApexLobe`]).
pub(crate) enum TangentPiece<T: Real> {
    Sector(FaceSector<T, Dir<T>>),
    Horn(Horn<T>),
    Apex(ApexLobe<T>),
}

#[cfg(test)]
impl<T: Decide> FaceSector<T, Dir<T>> {
    /// [`Self::tangent_on`] a carrier no other face of the row names.
    pub(crate) fn tangent(
        surface: geom::Surface<T>,
        sense: geom_brep::FaceSense,
        outward: Vec3<T>,
        apex: Point3<T>,
        fan_of: TangentFan<T>,
        band: Band,
    ) -> Result<TangentPiece<T>, TouchUnread> {
        Self::tangent_on((None, surface), sense, outward, apex, fan_of, band)
    }
}

#[cfg(test)]
impl<T: Real> TangentPiece<T> {
    /// This piece on the carrier `key` ([`Tangent::carrier`]), for a row.
    pub(crate) fn on_carrier(mut self, key: crate::SurfaceKey) -> Self {
        if let Self::Sector(s) = &mut self
            && let Some(tangent) = &mut s.face.tangent
        {
            tangent.carrier = Some(key);
        }
        self
    }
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
    /// The half of the double cone the face lies on, read where its corners
    /// stand ([`crate::offset_nappe::face_nappe_reading`]) and never off
    /// the way an edge leaves the apex.
    pub(crate) nappe: crate::offset_nappe::Nappe,
    /// The departure out of the vertex and the one back into it, each at its
    /// edge's reach, with its edge.
    pub(crate) ends: [(Dir<T>, EdgeKey); 2],
    /// Whether each departure's direction is the ruling its edge leaves
    /// along: whether the edge is on a line. Any other edge is known only
    /// to lie within ε of the cone, and may leave toward the other nappe. No
    /// conic but a line lies on a cone through its apex, so one that ends
    /// there is no better than a spline.
    pub(crate) along: [bool; 2],
    /// The loop leaves back along the half-edge it came in by: the
    /// corner is the whole turn.
    pub(crate) spur: bool,
}

impl<T: Decide> ApexLobe<T> {
    /// The cone's unit axis turned to the half the face lies on.
    pub(crate) fn axis(&self) -> geom_core::UnitVec3<T> {
        match self.nappe {
            crate::offset_nappe::Nappe::Opening => self.cone.axis(),
            crate::offset_nappe::Nappe::Mirror => self.cone.axis().reversed(),
        }
    }
}

#[cfg(test)]
impl<T: Decide> ApexLobe<T> {
    /// A row's corner on the half `nappe` of `cone`, whose `ends` leave along
    /// their rulings.
    pub(crate) fn of_rulings(
        (cone, nappe): (crate::sector_face::ConeApex<T>, crate::offset_nappe::Nappe),
        carrier: crate::SurfaceKey,
        vertex: Point3<T>,
        ends: [(Dir<T>, EdgeKey); 2],
        spur: bool,
    ) -> Self {
        Self {
            cone,
            carrier,
            vertex,
            nappe,
            ends,
            along: [true; 2],
            spur,
        }
    }
}

/// **A face between two edges that leave the point along one tangent, a horn
/// about its ray**: a cusp corner at its vertex, or a face held inside both
/// edges ([`ends_at_other`]). To first order it is the ray alone, no sector.
/// One order down it is the segment between its edges' bends across the ray,
/// which [`second_order::thorns`] reads.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Horn<T: Real> {
    /// The face's outward unit normal at the point.
    pub(crate) outward: Vec3<T>,
    /// The corner's vertex, or the point inside the two edges.
    pub(crate) apex: Point3<T>,
    /// The way out along the face's boundary and the way back in, each at
    /// its edge's reach from the point, with its edge.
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
/// as the K row `LinkRead::TangentFrame`), normalized. The three are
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
        if metric::sign_as(LinkRead::TangentFrame, below, band) == Some(Sign::Negative)
            && metric::sign_as(LinkRead::TangentFrame, above, band) == Some(Sign::Positive)
        {
            return Ok((e - m * m.dot(e)).normalize());
        }
    }
    Err(TouchUnread::InBand)
}

/// **Whether a face holding the point inside two edges ends, left of one of
/// them, at the other** (`census::tangent_sectors`): `out` the way one pass
/// of its loops leaves `p`, with its edge's bend, and `back` the way the
/// other's edge runs back from `p`, against its pass, with that edge's bend.
/// The face lies left of `out`, about its outward unit normal `m`, as far as
/// the first edge back it meets ([`arc::first_back`]). Its own pass's is at half a turn, so the
/// other's comes first where it lies left of `out`; along `out` itself, where
/// the two edges are tangent, it comes first where it bends to the left of
/// `out`'s ([`second_order::cusp`]), the face then the horn between them.
///
/// # Errors
///
/// [`TouchUnread::InBand`] where a reading is in band. The other edge back
/// along the pass's own is [`crate::CurvedUnread::Unreadable`]: the two
/// passes then run one way, and a face left of both would lie on both sides
/// of one. So are two edges that bend alike.
pub(crate) fn ends_at_other<T: Decide>(
    p: Point3<T>,
    m: Vec3<T>,
    (out, bend): (Dir<T>, Vec3<T>),
    (back, other): (Dir<T>, Vec3<T>),
    band: Band,
) -> Result<bool, TouchUnread> {
    let unread = || TouchUnread::Curved(CurvedUnread::Unreadable);
    let cusp = |_| tied(m, (out, bend), (back, other), band);
    // The other's ray first, so that it stands for both where the two lie
    // along each other.
    let backs = [Coming::Along(back), Coming::Straight];
    match first_back(p, m, out, backs, cusp, Reading::plain(band).into()) {
        Ok(Back::At(0, Turn::Back)) => Err(unread()),
        Ok(Back::At(0, _)) => Ok(true),
        Ok(Back::At(..)) => Ok(false),
        Ok(Back::FullTurn) => unreachable!("the pass's own ray back is straight back"),
        Err(TouchUnread::PieceInBand) => Err(TouchUnread::InBand),
        Err(why) => Err(why),
    }
}

/// **How a face that leaves a point along `out` and comes back along `back`,
/// the two on one ray, turns between them**, by the two edges' bends
/// ([`second_order::cusp`]), about its outward unit normal `m`.
///
/// # Errors
///
/// [`second_order::cusp`]'s.
pub(crate) fn tied<T: Decide>(
    m: Vec3<T>,
    (out, bend): (Dir<T>, Vec3<T>),
    (back, other): (Dir<T>, Vec3<T>),
    band: Band,
) -> Result<Tie, TouchUnread> {
    let cusp = second_order::cusp(m, (out, back), [bend, other], band)?;
    Ok(match cusp {
        second_order::Cusp::Horn => Tie::AtStart,
        second_order::Cusp::Whole => Tie::FullTurn,
    })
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
    let rd = Reading::plain(band);
    let u = d0.unit();
    let quarter = Dir::corner_turned(UnitVec3::along(m.cross(u.get())), d0, d1);
    let back = Dir::corner_turned(u.reversed(), d0, d1);
    let three = Dir::corner_turned(quarter.unit().reversed(), d0, d1);
    let mut rays = vec![d0];
    let fan = |rays: Vec<Dir<T>>| CornerTurn::Fan(rays.windows(2).map(|w| (w[0], w[1])).collect());
    if spur {
        rays.extend([quarter, back, three, d0]);
        return Ok(fan(rays));
    }
    match Picture::turn(d0, apex, m, d1, rd.into()).ok() {
        Some(Sign::Positive) => {}
        Some(Sign::Negative) => {
            rays.push(quarter);
            rays.push(back);
            if Picture::turn(three, apex, m, d1, rd.into()).ok() == Some(Sign::Positive) {
                rays.push(three);
            }
        }
        Some(Sign::Zero) => match Picture::ahead(d0, apex, d1, rd.into()).ok() {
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
        Dir::at(UnitVec3::along(t), reach)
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

/// **A cylinder, elliptic cylinder or cone face along a line edge of it,
/// at `p` inside the edge**: what [`FaceSector::chord`] reads it by.
pub(crate) struct Ruled<T: Real> {
    /// The face's carrier.
    pub(crate) surface: geom::Surface<T>,
    /// `Face::sense`.
    pub(crate) sense: geom_brep::FaceSense,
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

/// **How far out a ruled face's arc is read, and the one verdict that a
/// reading that far gives** ([`FaceSector::chord`]; `src/link/README.md`,
/// the chord reading, has the argument for each). What a reading hands
/// back is [`Self::Read`], so none is handed a verdict that its reach does
/// not license.
pub(crate) trait ChordReach<T: Decide>: Copy {
    /// What a reading this far out says.
    type Read;

    /// Whether the arc's point decidedly behind the plane is enough, with
    /// the tangent undecided or decided off it.
    const TAKES_A_POINT_BEHIND: bool;

    /// How far the arc's point may stand from `p`: `half`, half the length
    /// given, of the wall's own (`own`) and of any other bound; `level` is
    /// where the arc runs level with the plane.
    fn lever(self, own: T, half: impl Fn(T) -> T, level: impl Fn() -> T) -> T;

    /// What the judged stand-in says at this reach, or why it did not
    /// stand.
    fn read(judged: Result<TouchVerdict, TouchUnread>) -> Self::Read;
}

/// **The reach of a rest**: the wall's own lever, however little of its
/// plane the other face covers. A crossing read here may lie past that
/// face's end, so it is in the band.
#[derive(Clone, Copy)]
pub(crate) struct RestReach;

impl<T: Decide> ChordReach<T> for RestReach {
    type Read = Result<rest::Rest, TouchUnread>;
    const TAKES_A_POINT_BEHIND: bool = false;

    fn lever(self, own: T, half: impl Fn(T) -> T, _: impl Fn() -> T) -> T {
        half(own)
    }

    fn read(judged: Result<TouchVerdict, TouchUnread>) -> Self::Read {
        match judged? {
            TouchVerdict::Rest(rest) => Ok(rest),
            TouchVerdict::Crossing => Err(TouchUnread::InBand),
            TouchVerdict::Unread(why) => Err(why),
        }
    }
}

/// **The reach of a crossing**, which reads whether there is one: `filled`
/// is a radius about `p` that the other face fills, and the arc's point
/// stands within half of it. A rest read here may end where the wall comes
/// back through the face, so it reads as no crossing and nothing more.
#[derive(Clone, Copy)]
pub(crate) enum CrossingReach<T> {
    /// As far out as the wall and `filled` allow.
    Filled(T),
    /// No farther than where the arc runs level with the plane, its
    /// deepest: a crossing that the arc comes back from.
    Level(T),
}

impl<T: Decide> ChordReach<T> for CrossingReach<T> {
    type Read = bool;
    const TAKES_A_POINT_BEHIND: bool = true;

    fn lever(self, own: T, half: impl Fn(T) -> T, level: impl Fn() -> T) -> T {
        match self {
            Self::Filled(filled) => half(own.min(filled)),
            Self::Level(filled) => half(own.min(filled)).min(level()),
        }
    }

    fn read(judged: Result<TouchVerdict, TouchUnread>) -> bool {
        matches!(judged, Ok(TouchVerdict::Crossing))
    }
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
    /// **A cylinder, elliptic cylinder or cone face whose ruling is a line edge, read across
    /// the edge by its chord**, at `p`, the middle of the cell read
    /// inside the edge, against the plane through `p` of unit normal
    /// `plane` (the face the edge lies in).
    ///
    /// The face's parallel circle through `p` leaves it along the face's
    /// tangent `h`, square to the edge, and reaches the face's real point
    /// `q` at the lever `ℓ`, at most half the lesser of the face's clearance
    /// and the circle's radius, held in by `reach`. `q` and the tangent
    /// point `p + h·ℓ` are read against the plane: both decided alike, or
    /// the tangent Zero and `q` decided, put the arc on `q`'s side (to
    /// within `z/(2K)` of the plane, `z` the band's zero). For a crossing
    /// `q` behind the plane is enough, whatever the tangent reads
    /// ([`ChordReach::TAKES_A_POINT_BEHIND`]). The face is then read as the
    /// half-plane from the edge through `q`, oriented as the face. Its
    /// ball is the distance from `p` to the carrier's ruling through `q`,
    /// inside which the face lies between its two rulings: the radius the
    /// stand-in answers for, which the fan's own chords stand past.
    /// **An elliptic cylinder's parallel is an ellipse**, and the reading
    /// takes no more of a circle than it has: it is convex, so between `p`
    /// and `q` it lies in the lens between its tangent and its chord. The
    /// circle's radius is there the section's sharpest, so the arc turns
    /// less than a radian, and `q` stands about `ℓ` off
    /// ([`geom_brep::round_section`]), which the ball reads as it is.
    ///
    /// The argument is `src/link/README.md`'s (the chord reading); it needs
    /// every other sheet of the edge outside the lens between the arc and
    /// the chord, which [`chords_clear`] reads before
    /// it hands the stand-in out, and a cone's apex outside the edge.
    ///
    /// A face on another carrier, an edge off the carrier's ruling
    /// through `p`, or a cone's apex decidedly inside the edge, is
    /// [`crate::CurvedUnread::Unreadable`]; a reading in band, or an arc
    /// decided to cross the plane short of `q`, but for one read for a
    /// crossing that ends behind it, [`TouchUnread::InBand`]; the arc lying
    /// in the plane to `q`, [`TouchUnread::Degenerate`]; a lever that is not
    /// a positive number, [`TouchUnread::ChordScale`].
    pub(crate) fn chord<R: ChordReach<T>>(
        face: &Ruled<T>,
        p: Point3<T>,
        plane: Vec3<T>,
        reach: R,
        band: Band,
    ) -> Result<RuledChord<T>, TouchUnread> {
        use Sign::{Negative, Positive, Zero};
        let apex = match face.surface {
            geom::Surface::Cylinder { .. } | geom::Surface::EllipticCylinder { .. } => None,
            geom::Surface::Cone(cone) => {
                let apex = cone.apex();
                Some(apex)
            }
            _ => return Err(TouchUnread::Curved(CurvedUnread::Unreadable)),
        };
        let line = face
            .surface
            .frame()
            .ok_or(TouchUnread::Curved(CurvedUnread::Unreadable))?
            .axis_line();
        let axis = line.dir;
        let (along, m0) = (face.along, face.outward);
        // Out of the parallel at `p` along its normal, as long as the
        // radius that the lever is held under.
        let radial = match face.surface {
            geom::Surface::EllipticCylinder { section, .. } => {
                geom_brep::implicit_gradient(&face.surface, p).normalize() * section.sharpest()
            }
            _ => p - line.foot(p),
        };
        let rho = radial.norm();
        let lever = reach.lever(
            face.clear.min(rho),
            |length| length * T::from_f64(0.5),
            || {
                // The circle runs level with the plane at its two points
                // farthest off it.
                let across = (plane - axis.get() * axis.get().dot(plane)).normalize() * rho;
                (radial - across).norm().min((radial + across).norm())
            },
        );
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
            let on_plane = metric::sign_as(LinkRead::Plane, Distance::of(end, p, m0), band);
            let on_ruling = metric::sign_as(LinkRead::Wedge, Distance::of(end, p, around), band);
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
            let d = UnitVec3::along(b - a);
            // `Ray::ahead`'s decision, read through the touch door ([`ahead`]).
            let past = |from: Point3<T>, dir: UnitVec3<T>| {
                metric::ray_ahead(LinkRead::Ahead, apex, from, dir, band)
            };
            match (past(b, d), past(a, -d)) {
                (Some(Positive | Zero), _) | (_, Some(Positive | Zero)) => {}
                (None, _) | (_, None) => return Err(TouchUnread::InBand),
                _ => return Err(TouchUnread::Curved(CurvedUnread::Unreadable)),
            }
        }
        let bend = -radial;
        let q = match face.surface {
            geom::Surface::EllipticCylinder { frame, section } => {
                geom_brep::round_section(&frame, section, p, (around, lever))
            }
            // The parallel circle's point at chord `lever` from `p`: it rises
            // `lever²/2ρ` toward the axis, read off `p` rather than the axis.
            _ => {
                let half = lever / (rho * T::from_f64(2.0));
                p + bend * (half.powi(2) * T::from_f64(2.0))
                    + around * (lever * (T::one() - half.powi(2)).sqrt())
            }
        };
        let side = |x: Point3<T>| metric::sign_as(LinkRead::Plane, Distance::of(x, p, plane), band);
        match (side(p + h * lever), side(q)) {
            (Some(a @ (Positive | Negative)), Some(b)) if a == b => {}
            (Some(Zero), Some(Positive | Negative)) => {}
            (_, Some(Negative)) if R::TAKES_A_POINT_BEHIND => {}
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
            match metric::sign_as(LinkRead::Plane, Distance::of(x, p, n), band) {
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

/// **The fan of a corner at `p` between two straight edges**, whose every
/// chord stands past `reach`: from the ray toward `a`, the far end of the
/// edge that leaves, counterclockwise about `outward` to the ray toward `b`,
/// the far end of the one that comes in. The face lies to the left of its
/// loops, so that turn is the face's, less than half a turn or more.
///
/// The turn is halved twice, so each of the four wedges is under half a turn
/// whatever the corner is, and its half-angle is under `π/4`. The halving ray
/// of a turn from `u` to `w` is along `outward × (u − w)`: that is
/// `2·sin(θ/2)` long, and stands half the turn `θ` from `u`, for every `θ`
/// between nothing and a whole turn. It vanishes at the two ends, a spike and
/// a slit, and there the rays are too near each other to read.
///
/// # Errors
///
/// [`TouchUnread::PieceInBand`] where a wedge's two rays do not stand
/// decidedly apart, in turn.
fn cleared_corner<T: Decide>(
    p: Point3<T>,
    outward: Vec3<T>,
    (a, b): Segment<T>,
    reach: T,
    band: Band,
) -> Result<Vec<Segment<T>>, TouchUnread> {
    // As in [`fan`], for a half-angle under π/4.
    let rim = reach * T::from_f64(1.01) * T::from_f64(core::f64::consts::SQRT_2);
    let half = |u: Vec3<T>, w: Vec3<T>| outward.cross(u - w).normalize();
    let (u, w) = ((a - p).normalize(), (b - p).normalize());
    let mid = half(u, w);
    let rays = [u, half(u, mid), mid, half(mid, w), w].map(|t| p + t * rim);
    let rd = Reading::plain(band);
    rays.windows(2)
        .map(|pair| match wedge_side(p, outward, pair[0], pair[1], rd) {
            Some(Sign::Positive) => Ok((pair[0], pair[1])),
            _ => Err(TouchUnread::PieceInBand),
        })
        .collect()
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
/// metres: a line's distance from its segment, a circle's from its arc
/// ([`geom::Curve3::distance_within`]), another curve's from its whole
/// carrier ([`geom::Curve3::clearance`]), which a point beside the edge may
/// lie on. [`crate::CurvedUnread::Unreadable`]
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
    let carrier = curve.carrier();
    carrier
        .distance_within(p, curve.params())
        .or_else(|| carrier.clearance(p))
        .ok_or(TouchUnread::Curved(CurvedUnread::Unreadable))
}

impl<T: Decide> Link<T> {
    /// The radius about the link's point that its faces' wedges fill.
    pub(crate) fn filled(&self) -> T {
        self.ball.ball
    }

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
        self.cone.held_closed(Reading::plain(band))?;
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
        self.cone.reads_over(q, Reading::plain(band))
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
        let rd = Reading::carried_out(band);
        self.reading(q, rd).map(|(d, held)| signed(d, held))
    }

    /// `q`'s distance from the boundary and whether the material holds
    /// it: `Some(true)` In, `Some(false)` Out or On, `None` where `q`
    /// lies on a sector within the band (the offset is then of either
    /// sign, [`signed`]).
    fn reading(&self, q: Point3<T>, rd: Reading<T>) -> Result<(T, Option<bool>), LinkRefusal> {
        let d = self
            .distance(q, rd)
            .ok_or(LinkRefusal::Unread(TouchUnread::Corrupt))?;
        match self.cone.reads_over(q, rd) {
            Some(Material::In) => Ok((d, Some(true))),
            Some(Material::Out | Material::On(_)) => Ok((d, Some(false))),
            Some(Material::Boundary) | None if self.touches(q, rd) => Ok((d, None)),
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
            .map(|d| metric::why_as(LinkRead::Plane, d, rd.band))
            .chain(bounds.map(|d| metric::why_as(LinkRead::Wedge, d, rd.band)))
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
    ///   equated, each in both of its forms so that one is stable. A line
    ///   counts once, and a seam, a ray that only parts one face's wedges,
    ///   not at all: it is nowhere nearer than its plane, and over a box its
    ///   ties would be read over the whole of a wide place.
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
    /// Over a box a root may have no place: its divisor holds zero, and the
    /// members that do not vanish it have the root. Nothing is read there, and
    /// [`past_lost_roots`] takes the low end down by what such roots can hide.
    /// A turned edge parallel to a face has one for no more than rounding, so
    /// reading the whole segment instead would refuse it.
    ///
    /// A gap of two edges, its one caller, reads it at an edge
    /// ([`Link::on_edge`]). There the edge is one line, every other ray only
    /// parts a face's wedges, and the two planes make the one tie inside. The
    /// ties of rays, and an apex where an edge ends, are a vertex's, whose
    /// link nothing asks. *Not yet* for that one: an edge that a seam runs on
    /// from is left out with the seam, and over a box of the link two places
    /// far apart can be read as one (`joins`):
    /// `work/pointlink/a-links-least-is-asked-of-an-edge-alone.md`.
    ///
    /// **Its record is empty where it read nothing in band**
    /// ([`geom_core::k_stats::step`]): the least is the answer, and the places
    /// read for it are the route. A box reads no place that it loses, and its
    /// members read each. A refusal, or any reading in band, keeps the whole
    /// record. That a box so read has no member with one in band is an edge's
    /// link's: a vertex's can have one (the same row).
    ///
    /// **Its derivative** is the envelope's ([`geom::StoresFoot::found`]).
    /// Each candidate is read with its root along the segment held fixed,
    /// since moving the root of a least moves the least at second order
    /// only, and the least's tangent is the least candidate's: at a point
    /// scalar the first listed of those tied, as `T::min` keeps the first,
    /// and at an enclosure the hull of every one that can be the least.
    /// Only a dual reads for a tangent, and what it decides there moves no
    /// value and no refusal.
    ///
    /// What a candidate's own tangent is, `b` a nearest piece's offset
    /// differentiated at the fixed root and `a` its run along the segment:
    /// - one piece nearest, or two at a double root: `b`;
    /// - two whose runs are decidedly opposite (a kink the segment
    ///   crosses): `λ·b_i + (1 − λ)·b_j`, `λ = a_j / (a_j − a_i)`, the tie's
    ///   own motion;
    /// - a tie in which a piece's run is not decided, or at an end of the
    ///   segment runs into it: that piece alone counts too, as `b`;
    /// - of several that count so, the first listed ([`pick_admissible`]),
    ///   which is one side's derivative where two or three count, and
    ///   between the sides' where more do. The `f64` tangent that carries
    ///   both slopes, which Ev ratified on #8890, makes each side's exact
    ///   (`work/atrest/an-f64-dual-tangent-carries-left-and-right-slopes.md`);
    /// - a candidate whose own side refused: the same, on the side it took;
    /// - a root that is an enclosure of some width: that root's own
    ///   tangent and the piece's, by the chain rule, since no one point of
    ///   it can be held. It encloses the derivative, and at a double root
    ///   it has no bound;
    /// - a root that a box leaves without a place, where the least may be
    ///   there: the pieces' own derivatives over the whole segment.
    ///
    /// A piece is nearest where its carrier's foot is on the sphere of the
    /// candidate's distance and on the piece; a ray in a nearest plane is
    /// that plane's, and an edge's two rays are one line.
    ///
    /// Its cost: a root for each pair of pieces, each root read once, and
    /// at a dual each candidate that can be the least read against every
    /// piece for its nearest ones. No row holds a timing, since one flakes; a link is read at
    /// one cell, whose faces are few.
    ///
    /// # Errors
    ///
    /// A candidate's refusal of [`Link::offset`] that no nearer reading
    /// settles, or a link with no wedge.
    pub fn lowest_on(&self, on: (Point3<T>, Point3<T>), band: Band) -> Result<T, LinkRefusal>
    where
        T: geom::StoresFoot,
    {
        let (least, _) = geom_core::k_stats::step(
            LEAST_OF_EVERY_MEMBER,
            || geom_core::k_stats::rests_undecided(|| self.least_along(on, band)),
            |(least, undecided)| least.is_ok() && !undecided,
        );
        least
    }

    /// [`Link::lowest_on`]'s reading, every place it reads on the record.
    fn least_along(&self, (x0, x1): (Point3<T>, Point3<T>), band: Band) -> Result<T, LinkRefusal>
    where
        T: geom::StoresFoot,
    {
        let e = x1 - x0;
        let two = T::from_f64(2.0);
        let rd = Reading::carried_out(band);
        // A ray's real points read against one another drawn in.
        let drawn = Reading::plain(band);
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
        // Each plane's offset from x(t), as [t, 1].
        let mut planes: Vec<[T; 2]> = Vec::new();
        // Each ray's line: its squared distance from x(t), as [t², t, 1],
        // and the planes it lies in.
        let mut rays: Vec<RayPiece<T>> = Vec::new();
        // The segment's place at `t`, held to it. Its end is `x1`: `x0 + e` is
        // that a rounding off, and over a box as wide as both ends together.
        // Of two places that tie, the rounding can say which one's tangent a
        // dual takes: each is one side's slope.
        let on_segment = |t: T| {
            let t = t.max(T::zero()).min(T::one());
            if t.point_value() == Some(1.0) {
                x1
            } else {
                x0 + e * t
            }
        };
        // Each ray once: an edge's ray is a bound of both its faces'
        // sectors.
        let mut kept: Vec<(Point3<T>, Vec3<T>, Point3<T>)> = Vec::new();
        // For each ray, the earlier one it is the other half of, opposite
        // it from the apex along one line: an edge's two directions, or a
        // fan's collinear bounds. The two read as one piece, the line.
        let mut half_of: Vec<Option<usize>> = Vec::new();
        // Whether each ray only parts the wedges of one sector: the face
        // goes on past it, so it is nowhere nearer than the plane.
        // `past_lost_roots` rests on it: a seam's lost root is not counted.
        let mut seams: Vec<bool> = Vec::new();
        // The wedges each ray bounds, as a point of the ray and the way from
        // it into the wedge.
        let mut wedge_sides: Vec<Vec<(Point3<T>, Vec3<T>)>> = Vec::new();
        for s in &self.cone.sectors {
            let w = x0 - s.apex;
            planes.push([s.outward.dot(e), s.outward.dot(w)]);
            let last = s.wedges.len().saturating_sub(1);
            for (k, &(a, b)) in s.wedges.iter().enumerate() {
                let ends = if k == last { vec![a, b] } else { vec![a] };
                for (end, r) in ends.into_iter().enumerate() {
                    // A ray between two wedges of one sector.
                    let seam = s.closed || (end == 0 && k > 0);
                    let into = s.outward.cross(r - s.apex);
                    let side = (s.apex, if end == 0 { into } else { -into });
                    let known = kept.iter().position(|&(c, m, q)| on_ray(c, m, q, r, drawn));
                    if let Some(i) = known {
                        seams[i] &= seam;
                        wedge_sides[i].push(side);
                        continue;
                    }
                    seams.push(seam);
                    wedge_sides.push(vec![side]);
                    half_of.push(
                        kept.iter()
                            .position(|&(c, m, q)| on_ray(c, m, c + (c - q), r, drawn)),
                    );
                    kept.push((s.apex, s.outward, r));
                    let lies_in = self
                        .cone
                        .sectors
                        .iter()
                        .enumerate()
                        .filter(|(_, t)| {
                            metric::sign_over(
                                LinkRead::Plane,
                                Distance::of(r, t.apex, t.outward),
                                rd,
                            ) == Some(Sign::Zero)
                        })
                        .map(|(j, _)| j)
                        .collect();
                    let u = UnitVec3::along(r - s.apex);
                    let (wp, ep) = (w - u.get() * u.get().dot(w), e - u.get() * u.get().dot(e));
                    let f = [ep.norm_squared(), two * wp.dot(ep), wp.norm_squared()];
                    rays.push((f, lies_in));
                }
            }
        }
        // A piece's carrier's nearest point to `x`, and whether that is a
        // point of the piece: over a wedge of a plane's sector, ahead of
        // a ray's apex.
        let foot = |piece: TiePiece, x: Point3<T>| match piece {
            TiePiece::TiedPlane(j) => {
                let s = &self.cone.sectors[j];
                x - s.outward * s.outward.dot(x - s.apex)
            }
            TiePiece::TiedRay(k) => {
                let (c, _, r) = kept[k];
                geom::Line {
                    origin: c,
                    dir: UnitVec3::along(r - c),
                }
                .foot(x)
            }
        };
        let on_piece = |piece: TiePiece, x: Point3<T>| match piece {
            TiePiece::TiedPlane(j) => {
                let s = &self.cone.sectors[j];
                s.wedges
                    .iter()
                    .any(|&w| self.wedge(s, w, x, rd).1 != Some(false))
            }
            TiePiece::TiedRay(k) if half_of.contains(&Some(k)) => true,
            TiePiece::TiedRay(k) => {
                let (c, _, r) = kept[k];
                ahead(c, r, x, rd) != Some(Sign::Negative)
            }
        };
        // The segment's whole parameter, and whether the scalar holds a box.
        let span = T::zero().enclosure_hull(T::one());
        let boxed = !span.is_poison();
        // Where the segment's line is nearest a piece's carrier (a plane's
        // crossing, a ray's nearest point), and there the point of the
        // segment, where it meets the piece within the band; `None` where
        // it stands decidedly off.
        //
        // `None` too where that point has no place: a member's own is counted
        // as lost (`placeless`), and no tie is pruned by it. At points the
        // piece is level with the segment, and the ends read its distance.
        let nearest_t = |piece: TiePiece| match piece {
            TiePiece::TiedPlane(j) => -planes[j][1] / planes[j][0],
            TiePiece::TiedRay(k) => -rays[k].0[1] / (two * rays[k].0[0]),
        };
        let meets = |piece: TiePiece| {
            let t = nearest_t(piece);
            if !t.is_bounded() {
                return None;
            }
            let x = on_segment(t);
            on_foot(x, foot(piece, x), point, band).then_some(x)
        };
        let every: Vec<TiePiece> = (0..planes.len())
            .map(TiePiece::TiedPlane)
            .chain((0..rays.len()).map(TiePiece::TiedRay))
            .collect();
        let met: Vec<Option<Point3<T>>> = every.iter().map(|&piece| meets(piece)).collect();
        let met_at = |piece: TiePiece| match piece {
            TiePiece::TiedPlane(j) => met[j],
            TiePiece::TiedRay(k) => met[planes.len() + k],
        };
        let squared = |[o1, o0]: [T; 2]| [o1.powi(2), two * o0 * o1, o0.powi(2)];
        // Two pieces the segment's line meets at one point, within the
        // band's zero, tie only there: a double root already a candidate
        // (where each meets it), which rounding would scatter about it.
        // Only what `joined` joins is pruned.
        let apart = |x: Option<Point3<T>>, y: Option<Point3<T>>| match (x, y) {
            (Some(x), Some(y)) => !joined(Distance::apart(x, y)),
            _ => true,
        };
        // Both ends are always read: `past_lost_roots` rests on it.
        let mut ts = vec![T::zero(), T::one()];
        // The roots a box leaves without a place ([`past_lost_roots`]); none
        // at a scalar that holds points, where a root with no place is no root.
        let mut lost: Vec<LostRoot<T>> = Vec::new();
        // Whether a root is lost, by the forms it is given in: none bounded,
        // and not every one poison. A quotient is poison only where its
        // divisor is zero at every member, and no member has a root there.
        let placeless = |forms: &[T]| {
            boxed && forms.iter().all(|t| !t.is_bounded()) && forms.iter().any(|t| !t.is_poison())
        };
        // A quadratic `[t², t, 1]` over the whole segment.
        let over = |[a, b, c]: [T; 3]| c + span * (b + a * span);
        // The pieces that a lost nearest point is counted at: a line once, not
        // where it is a seam, and the apex where some edge ends there.
        // `past_lost_roots` rests on no other being nearest. An edge that a seam
        // runs on from is one, at a vertex alone ([`Link::lowest_on`]).
        let other_half = |k: usize| half_of.iter().position(|&h| h == Some(k));
        let counted = |piece: Option<TiePiece>| match piece {
            Some(TiePiece::TiedPlane(_)) => true,
            Some(TiePiece::TiedRay(k)) => !seams[k] && half_of[k].is_none(),
            None => (0..rays.len())
                .any(|k| !seams[k] && half_of[k].is_none() && other_half(k).is_none()),
        };
        // Whether the whole segment stands over a wedge that ray `k` bounds, on
        // the wedge's side of the ray: a step from the ray into the wedge is
        // then a step nearer, and the ray is nowhere nearest.
        let passed_over = |k: usize| {
            wedge_sides[k]
                .iter()
                .any(|&(c, into)| (into.dot(x0 - c) + span * into.dot(e)).structure_positive())
        };
        // The pieces that a lost tie is counted at: `past_lost_roots` rests on a
        // ray that is passed over being nowhere nearest.
        let tied = |piece: TiePiece| {
            counted(Some(piece))
                && match piece {
                    TiePiece::TiedPlane(_) => true,
                    TiePiece::TiedRay(k) => {
                        !(passed_over(k) && other_half(k).is_none_or(passed_over))
                    }
                }
        };
        for piece in core::iter::once(None).chain(every.iter().copied().map(Some)) {
            let t = piece.map_or_else(|| -apex[1] / (two * apex[0]), nearest_t);
            ts.push(t);
            if placeless(&[t]) && counted(piece) {
                let square = match piece {
                    Some(TiePiece::TiedPlane(j)) => squared(planes[j]),
                    Some(TiePiece::TiedRay(k)) => rays[k].0,
                    None => apex,
                };
                lost.push(LostRoot::Nearest {
                    piece,
                    bend: square[0],
                    range: over(square),
                });
            }
        }
        // Every pair of pieces that can stand equally far, and whether
        // its tie is a double root.
        let mut pairs: Vec<(TiePiece, TiePiece, bool)> = Vec::new();
        // The greatest of a convex quadratic over the segment is an end's.
        let top = |[o1, o0]: [T; 2]| o0.powi(2).max((o0 + o1).powi(2));
        for (i, &[a1, a0]) in planes.iter().enumerate() {
            for (j, &[b1, b0]) in planes.iter().enumerate().skip(i + 1) {
                let tie = -(a0 - b0) / (a1 - b1);
                ts.extend([tie, -(a0 + b0) / (a1 + b1)]);
                // The planes nearest a point of the material each have it on
                // their inner side, so of the two roots only this one is a
                // tie there.
                if placeless(&[tie]) {
                    let apart = a0 - b0 + span * (a1 - b1);
                    if !geom_core::structure_nonzero(apart) {
                        let sum = a0 + b0;
                        lost.push(LostRoot::Tie {
                            pieces: (TiePiece::TiedPlane(i), TiePiece::TiedPlane(j)),
                            drop: (a1 - b1).abs() * sum.abs().max((sum + a1 + b1).abs()),
                            top: top([a1, a0]).min(top([b1, b0])),
                        });
                    }
                }
                pairs.push((TiePiece::TiedPlane(i), TiePiece::TiedPlane(j), false));
            }
        }
        // The rays that tie: a line once, by its first half, and not where the
        // whole of it is a seam, which is nowhere nearer than its plane.
        let ties: Vec<usize> = (0..rays.len())
            .filter(|&k| half_of[k].is_none())
            .filter(|&k| !(seams[k] && other_half(k).is_none_or(|h| seams[h])))
            .collect();
        let mut quadratics: Vec<(TiePiece, TiePiece)> = Vec::new();
        for j in 0..planes.len() {
            for &k in &ties {
                let lies_in = &rays[k].1;
                let (p, q) = (TiePiece::TiedPlane(j), TiePiece::TiedRay(k));
                if !lies_in.contains(&j) && apart(met_at(p), met_at(q)) {
                    quadratics.push((p, q));
                }
            }
        }
        for (n, &i) in ties.iter().enumerate() {
            for &k in &ties[n + 1..] {
                let (p, q) = (TiePiece::TiedRay(i), TiePiece::TiedRay(k));
                if apart(met_at(p), met_at(q)) {
                    quadratics.push((p, q));
                }
            }
        }
        // A piece's squared distance from `x(t)`, as [t², t, 1].
        let squared_distance = |piece: TiePiece| match piece {
            TiePiece::TiedPlane(j) => squared(planes[j]),
            TiePiece::TiedRay(k) => rays[k].0,
        };
        for (p, q) in quadratics {
            let (f, g) = (squared_distance(p), squared_distance(q));
            let (a, b, c) = (f[0] - g[0], f[1] - g[1], f[2] - g[2]);
            let r = (b.powi(2) - T::from_f64(4.0) * a * c).max(T::zero()).sqrt();
            let roots = [(-b + r) / (two * a), (-b - r) / (two * a)];
            // Two roots within the band's zero of each other along the
            // segment, decided, are one double root, taken in closed form:
            // its square root is all rounding.
            let twin = roots.iter().all(|t| !t.is_poison() && t.is_bounded())
                && joined(Distance::apart(on_segment(roots[0]), on_segment(roots[1])));
            if twin {
                ts.push(-b / (two * a));
            } else {
                let other = [two * c / (-b - r), two * c / (-b + r)];
                ts.extend(roots);
                ts.extend([other[1], other[0]]);
                // The two squares' difference runs along the segment at `r`
                // where it meets its first root, and at `-r` at its second.
                for (first, forms) in [(true, [roots[0], other[0]]), (false, [roots[1], other[1]])]
                {
                    if !placeless(&forms) || !tied(p) || !tied(q) {
                        continue;
                    }
                    let run = two * a * span + b;
                    let run = if first { run } else { -run };
                    if !geom_core::structure_nonzero(over([a, b, c]))
                        && !(-run).structure_positive()
                    {
                        let end = |[a, b, c]: [T; 3]| c.max(a + b + c);
                        lost.push(LostRoot::Tie {
                            pieces: (p, q),
                            drop: run.max(T::zero()),
                            top: end(f).min(end(g)),
                        });
                    }
                }
            }
            pairs.push((p, q, twin));
        }
        // Whether `x` stands `d` from a piece's carrier, within the band:
        // its foot on the sphere of radius `d` about `x`.
        let at_distance = |piece: TiePiece, x: Point3<T>, d: T| {
            let y = foot(piece, x);
            match Distance::at(&Round::sphere(x, d, true), y) {
                Some(o) => joined(o),
                None => joined(Distance::apart(x, y)),
            }
        };
        // A point scalar reads a candidate as the point it is; an
        // enclosure keeps every point it stands for.
        let point_of = |t: T| t.point_value();
        let flip = |sign: Option<Sign>| match sign {
            Some(Sign::Positive) => Some(Sign::Negative),
            Some(Sign::Negative) => Some(Sign::Positive),
            other => other,
        };
        // A piece's own offset at `x`, outside its material or not (the
        // point held still, its tangent the piece's own derivative), its
        // run along the segment, and that run's decided sign.
        let own = |piece: TiePiece, x: Point3<T>, outside: bool| match piece {
            TiePiece::TiedPlane(j) => {
                let s = &self.cone.sectors[j];
                // The plane's signed offset, smooth through contact, read
                // on the side the reading stands.
                let side =
                    metric::sign_over(LinkRead::Plane, Distance::of(x, s.apex, s.outward), rd);
                let away = matches!(
                    (side, outside),
                    (Some(Sign::Negative), true) | (Some(Sign::Positive), false)
                );
                let k = if away { -T::one() } else { T::one() };
                let run =
                    metric::sign_as(LinkRead::OffsetTie, Distance::of(x + e, x, s.outward), band);
                (
                    k * s.outward.dot(x - s.apex),
                    k * s.outward.dot(e),
                    if away { flip(run) } else { run },
                )
            }
            TiePiece::TiedRay(_) => {
                let u = x - foot(piece, x);
                let n = u.normalize();
                let k = if outside { T::one() } else { -T::one() };
                let run = metric::sign_as(LinkRead::OffsetTie, Distance::of(x + e, x, n), band);
                (
                    k * u.norm(),
                    k * n.dot(e),
                    if outside { run } else { flip(run) },
                )
            }
        };
        // `v`'s value with the tangent `w` reads.
        let found = |v: T, w: T| {
            let [v] = T::found([v.without_tangent()], |_| [w]);
            v
        };
        // The offsets a candidate at the point `x` of a root held fixed,
        // read `d` from the boundary with offset `v`, may be read as
        // ("Its derivative", above), each of `v`'s value; none where one
        // piece is nearest.
        let admissible = |x: Point3<T>, d: T, v: T, outside: bool| {
            let mut nearest: Vec<TiePiece> = every
                .iter()
                .copied()
                .filter(|&piece| !matches!(piece, TiePiece::TiedRay(k) if half_of[k].is_some()))
                .filter(|&piece| at_distance(piece, x, d) && on_piece(piece, x))
                .collect();
            // A ray in a nearest plane bounds its wedge: past the ray the
            // plane's distance becomes the ray's, with no kink between.
            let planes_near: Vec<usize> = nearest
                .iter()
                .filter_map(|&piece| match piece {
                    TiePiece::TiedPlane(j) => Some(j),
                    TiePiece::TiedRay(_) => None,
                })
                .collect();
            nearest.retain(|&piece| match piece {
                TiePiece::TiedPlane(_) => true,
                TiePiece::TiedRay(k) => !rays[k].1.iter().any(|j| planes_near.contains(j)),
            });
            let mut out: Vec<T> = Vec::new();
            let smooth = match nearest[..] {
                [_] | [] => true,
                [p, q] => pairs.iter().any(|&(a, b, twin)| twin && (a, b) == (p, q)),
                _ => false,
            };
            if smooth {
                return out;
            }
            let (start, end) = (
                joined(Distance::apart(x, x0)),
                joined(Distance::apart(x, x1)),
            );
            let runs: Vec<(T, T, Option<Sign>)> = nearest
                .iter()
                .map(|&piece| own(piece, x, outside))
                .collect();
            for (i, &(oi, ai, si)) in runs.iter().enumerate() {
                let alone = match si {
                    None | Some(Sign::Zero) => true,
                    Some(Sign::Positive) => start,
                    Some(Sign::Negative) => end,
                };
                if alone && point_of(oi).is_some() {
                    out.push(found(v, oi));
                }
                for &(oj, aj, sj) in &runs[i + 1..] {
                    let opposite = matches!(
                        (si, sj),
                        (Some(Sign::Positive), Some(Sign::Negative))
                            | (Some(Sign::Negative), Some(Sign::Positive))
                    );
                    if opposite && [oi, oj, ai, aj].iter().all(|&w| point_of(w).is_some()) {
                        // `λ`, held fixed as the root is.
                        let lambda = aj / (aj - ai);
                        let [tie, _] = T::found([v, lambda].map(T::without_tangent), |[_, l]| {
                            [oi * l + oj * (T::one() - l), lambda]
                        });
                        out.push(tie);
                    }
                }
            }
            out
        };
        // Each candidate read where its root stands.
        let mut read: Vec<Candidate<T>> = Vec::new();
        let mut refused: Vec<(T, Point3<T>, T, LinkRefusal)> = Vec::new();
        for t in ts {
            if t.is_poison() || !t.is_bounded() {
                continue;
            }
            let x = on_segment(t);
            match self.reading(x, rd) {
                Ok((d, held)) => {
                    let v = signed(d, held);
                    read.push(Candidate { t, x, v, held, d });
                }
                Err(why) => refused.push((
                    t,
                    x,
                    self.distance(x, rd)
                        .ok_or(LinkRefusal::Unread(TouchUnread::Corrupt))?,
                    why,
                )),
            }
        }
        for (t, x, d, why) in refused {
            let held = read.iter().find_map(|c| {
                let ball = Round::sphere(x, d, true);
                let inside = Distance::at(&ball, c.x)
                    .and_then(|o| metric::sign_as(LinkRead::OffsetBall, o, band))
                    == Some(Sign::Negative);
                if inside { c.held } else { None }
            });
            if held.is_none() {
                return Err(why);
            }
            let v = signed(d, held);
            read.push(Candidate { t, x, v, held, d });
        }
        let least = read.iter().map(|c| c.v).reduce(T::min);
        // Whether `v` is past the least, so that its tangent is nobody's:
        // structure, and a saving alone (`T::min` drops it either way).
        let past = |v: T| least.is_some_and(|m| (v - m).structure_positive());
        // A candidate's offset with its envelope tangent, its root `t`
        // held fixed ("Its derivative", above).
        let envelope = |c: &Candidate<T>, v: T, t: T| {
            if point_of(t).is_none() || past(v) {
                return c.v;
            }
            let x = on_segment(t);
            pick_admissible(admissible(x, c.d, v, c.held != Some(true))).unwrap_or_else(|| {
                let Some(d) = self.distance(x, rd) else {
                    unreachable!("a link with no wedge refused at its first candidate")
                };
                signed(d, c.held)
            })
        };
        let least = read
            .iter()
            .map(|c| {
                let [v, _] = T::found([c.v, c.t].map(T::without_tangent), |[v, t]| {
                    [envelope(c, v, t), c.t]
                });
                v
            })
            .reduce(T::min)
            .ok_or(LinkRefusal::Unread(TouchUnread::Corrupt))?;
        let (value, owed) = past_lost_roots(least, &lost);
        // The least may be at a lost root, where its tangent is that of a
        // piece nearest there, the root held fixed: somewhere on the segment.
        let [value] = T::found([value.without_tangent()], |_| {
            let x = x0 + e * span;
            let hull = owed.into_iter().fold(least, |all, (piece, inside)| {
                let own = match piece {
                    Some(TiePiece::TiedPlane(j)) => {
                        let s = &self.cone.sectors[j];
                        s.outward.dot(x - s.apex)
                    }
                    Some(piece @ TiePiece::TiedRay(_)) => (x - foot(piece, x)).norm(),
                    None => (x - self.cone.p).norm(),
                };
                let ray = !matches!(piece, Some(TiePiece::TiedPlane(_)));
                all.enclosure_hull(if inside && ray { -own } else { own })
            });
            [hull]
        });
        Ok(value)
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
    /// through the door (`LinkRead::Wedge`). Read in band, `q` stands within
    /// the band of the ray's line; where it stands decidedly behind the
    /// apex along the ray (`LinkRead::Ahead`) it is beyond the wedge, which lies
    /// under half a turn ahead, and otherwise it stands within the band of
    /// the ray itself, where the two branches differ by at most the band: a
    /// point scalar takes the plane, and an enclosure takes both
    /// ([`either`]). An enclosure whose side is open stands in no band of the
    /// line: some of its members can be over a wedge wider than a right angle
    /// and behind its ray's apex, so it takes both there too. The plane is taken outright in every tie, so a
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
                dir: UnitVec3::along(r - c),
            };
            (q - ray.foot_from(q, T::zero())).norm()
        };
        let side = |r: Point3<T>, inner: Sign| match wedge_side(c, m, r, q, rd) {
            Some(sign @ (Sign::Positive | Sign::Negative)) => Some(sign == inner),
            on_line => match ahead(c, r, q, rd) {
                Some(Sign::Negative) if on_line.is_some() || !holds_a_box::<T>() => Some(false),
                _ => None,
            },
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
    /// of its ray (`LinkRead::Plane`), or of one of its closed rays, read as
    /// `q`'s distance from the ray's nearest point to it (`LinkRead::OffsetTie`; `q`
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
                    && near_as(Distance::of(q, s.apex, s.outward), LinkRead::Plane);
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
/// `LinkRead::OffsetTie`): decided within the band's zero, or, for a segment of
/// points (`point`), in band, since rounding cannot part what the band
/// does not. An enclosure read in band stands for points the band does
/// not join, so it joins nothing.
fn joins<T: Decide>(d: Distance<T>, point: bool, band: Band) -> bool {
    match metric::sign_as(LinkRead::OffsetTie, d, band) {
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
/// ([`Link::touches`]' tie, `LinkRead::OffsetTie`): its distance apart from its
/// foot on the ray. A norm, so `q` on the ray reads Zero.
fn off_ray<T: Decide>(q: Point3<T>, apex: Point3<T>, r: Point3<T>, band: Band) -> Option<Sign> {
    let ray = geom::Line {
        origin: apex,
        dir: UnitVec3::along(r - apex),
    };
    metric::sign_as(
        LinkRead::OffsetTie,
        Distance::apart(q, ray.foot_from(q, T::zero())),
        band,
    )
}

/// Why [`Link::lowest_on`]'s answer rests on none of the places it reads.
const LEAST_OF_EVERY_MEMBER: &str =
    "the least encloses every member's, whichever places it is read at (`past_lost_roots`)";

/// A candidate [`Link::lowest_on`] read.
struct Candidate<T: Real> {
    /// Its root along the segment.
    t: T,
    /// Its point.
    x: Point3<T>,
    /// Its offset.
    v: T,
    /// The side it is read on: its own ([`Link::reading`]), or where that
    /// refused a nearer candidate's.
    held: Option<bool>,
    /// Its distance from the boundary.
    d: T,
}

/// The distance `d` signed by the side it is read on ([`Link::reading`]'s):
/// negative in the material, and of either sign on a sector within the band.
fn signed<T: Decide>(d: T, held: Option<bool>) -> T {
    match held {
        Some(true) => -d,
        Some(false) => d,
        None => either(d, -d),
    }
}

/// **A root of [`Link::lowest_on`] that a box leaves without a place**: every
/// quotient that gives it divides by an enclosure that holds zero.
enum LostRoot<T> {
    /// Where two pieces stand equally far.
    Tie {
        pieces: (TiePiece, TiePiece),
        /// At least how much less one's squared distance runs than the
        /// other's there.
        drop: T,
        /// At least the squared distance there.
        top: T,
    },
    /// A piece's nearest point (`None`, the apex).
    Nearest {
        piece: Option<TiePiece>,
        /// The leading coefficient of its squared distance.
        bend: T,
        /// Its squared distance over the whole segment.
        range: T,
    },
}

/// A piece at whose lost root the least may be, `None` the apex, and whether
/// the root is one inside the material.
type Owed = (Option<TiePiece>, bool);

/// **The least over a segment, from the least `least` of the offsets read and
/// the roots `lost`**: its enclosure over the box, and the pieces at whose
/// roots a member's least may be. No sign is decided here and no point read:
/// the low end goes down by what the lost roots can hide, and nothing refuses.
///
/// **It answers for every place that the box of an edge's link loses**, and
/// [`Link::lowest_on`] leaves its places off the record on that word. (A
/// vertex's link has one that is not counted: `counted`, below.) A member's
/// least is at an end of the segment, at a piece's nearest point, or at a tie.
/// Outside the material it is at no tie alone, since there the nearer of two
/// pieces changes, and inside it is at no piece's nearest point alone.
///
/// What the two bounds rest on, each kept in [`Link::lowest_on`]'s reading
/// (`least_along`) by the name given:
///
/// - both ends are read (`ts`);
/// - every lost nearest point is in `lost`, but of a piece that is nowhere
///   nearest (`counted`), and every lost tie, but of a ray that is passed over
///   (`tied`);
/// - a seam is nowhere nearer than its plane (`seams`), and a line's two halves
///   are one function (`half_of`).
///
/// Write `G` for the square of a member's distance from the boundary along the
/// segment, of length one in its parameter: the least over the wedges, each
/// one's square convex and C1.
///
/// **Inside, `G ≤ M² + Σ drop`**, `M` the depth read, 0 where none is. Walk
/// from `G`'s greatest point towards an end. Between kinks `G`'s slope only
/// grows, and at a kink, a tie, it falls by the difference of the two runs (of
/// the steepest pair, where more tie). The walk is done at a tie that is read,
/// at the end and at the boundary, with `G ≤ M²`. Every kink before that is a
/// lost tie, passed once. So the slope is nowhere under `−Σ drop`, and `G`
/// comes down by no more. `G` is also at most the greatest `top` or `M²`, since
/// its greatest point is a lost tie or a read place. A tie whose `top` is under
/// `M²` is on no walk.
///
/// **Outside, `G ≥ least² − Σ bend`.** `G` is least at some piece's nearest
/// point. Where that is lost, follow the piece's square to the segment's end,
/// going on with a ray's square where a plane's foot leaves its wedge by that
/// ray, and with the apex's where a ray's foot passes it, and never back. What
/// is followed is smooth, never under `G`, and turns along each piece at twice
/// its `bend`. So it rises by no more than `Σ bend`, up to an end or to a piece
/// whose nearest point is read, which is then behind it and no farther. A piece
/// that stays farther than `least` is on no walk, and one that stays nearer
/// than the bound is nowhere nearest.
///
/// Where the low ends of `least` and of `least² − Σ bend` are positive, no
/// member has an inside, and that bound is the answer. Otherwise the inside's is
/// given too. A scalar that holds points has no lost root and is given `least`
/// back, so the choice is not one that a member could make otherwise.
fn past_lost_roots<T: Decide>(least: T, lost: &[LostRoot<T>]) -> (T, Vec<Owed>) {
    let square = least.powi(2);
    let below = |x: T, y: T| (y - x).structure_positive();
    let (outside, inside) = (least.structure_positive(), (-least).structure_positive());
    let mut near: Vec<(Option<TiePiece>, T, T)> = lost
        .iter()
        .filter_map(|root| match *root {
            LostRoot::Nearest { piece, bend, range } => Some((piece, bend, range)),
            LostRoot::Tie { .. } => None,
        })
        .filter(|&(_, _, range)| !inside && !below(square, range))
        .collect();
    let owed = |near: &[(Option<TiePiece>, T, T)]| -> Vec<Owed> {
        near.iter().map(|&(piece, _, _)| (piece, false)).collect()
    };
    let bent = |near: &[(Option<TiePiece>, T, T)]| {
        near.iter().fold(square, |sum, &(_, bend, _)| sum - bend)
    };
    let floor = bent(&near);
    if outside && below(T::zero(), floor) {
        near.retain(|&(_, _, range)| !below(range, floor));
        if near.is_empty() {
            return (least, Vec::new());
        }
        return (least.enclosure_hull(bent(&near).sqrt()), owed(&near));
    }
    let mut owed = owed(&near);
    let depth = (-least).max(T::zero()).powi(2);
    let (mut fall, mut top) = (depth, depth);
    for root in lost {
        if let LostRoot::Tie {
            pieces: (p, q),
            drop,
            top: highest,
        } = *root
            && !below(highest, depth)
        {
            fall = fall + drop;
            top = top.max(highest);
            owed.extend([(Some(p), true), (Some(q), true)]);
        }
    }
    if owed.is_empty() {
        return (least, owed);
    }
    (least.enclosure_hull(-fall.min(top).sqrt()), owed)
}

/// A ray's line as [`Link::lowest_on`] reads it along a segment: its
/// squared distance's `[t², t, 1]` coefficients, and the sectors whose
/// planes hold it.
type RayPiece<T> = ([T; 3], Vec<usize>);

/// A piece [`Link::lowest_on`] reads a segment against: a sector's
/// plane, by the sector's index, or a ray, by its index among the
/// link's rays.
#[derive(Clone, Copy, PartialEq)]
enum TiePiece {
    TiedPlane(usize),
    TiedRay(usize),
}

/// **The least's tangent among the admissible ones** at a candidate of
/// [`Link::lowest_on`], each of the candidate's value: their
/// `T::max`, which at equal values keeps the first listed, not the
/// greatest tangent. Two or three admissible (a pair's tie and each piece alone)
/// read one side's derivative. With four or more (a pyramid's apex on
/// the segment, a block's corner at its end) the one tangent lies in
/// the one-sided derivatives' hull and within the nearest pieces' own
/// derivatives, but need not be either side's; the `f64` tangent that
/// carries both slopes (`work/atrest/an-f64-dual-tangent-carries-left-and-right-slopes.md`)
/// makes it exact, a `max` per side.
fn pick_admissible<T: Real>(admissible: Vec<T>) -> Option<T> {
    admissible.into_iter().reduce(T::max)
}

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

/// Whether the scalar holds a box of values, and not one: a hull is a number.
fn holds_a_box<T: Decide>() -> bool {
    !T::zero().enclosure_hull(T::one()).is_poison()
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
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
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
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
enum Axis<T: Real> {
    Centre(Point3<T>),
    Line(geom::Line<T>),
}

impl<T: Real> Round<T> {}

impl<T: Decide> Round<T> {
    /// The material of a face on `surface` with `Face::sense` `sense`;
    /// `None` off a sphere or a cylinder.
    pub fn of(surface: &geom::Surface<T>, sense: geom_brep::FaceSense) -> Option<Self> {
        match *surface {
            geom::Surface::Sphere { frame, radius, .. } => {
                let center = frame.origin();
                Some(Self::sphere(center, radius.get(), sense.same_sense()))
            }
            geom::Surface::Cylinder { frame, radius, .. } => {
                let (origin, axis) = (frame.origin(), frame.axis_unit());
                Some(Self::cylinder(
                    geom::Line { origin, dir: axis },
                    radius.get(),
                    sense.same_sense(),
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
    /// whole segment. ([`Link::lowest_on`] bounds what such a root can hide
    /// instead: over a whole segment its reading of a side can refuse, and
    /// this one has none.)
    ///
    /// # Errors
    ///
    /// [`AtTheAxis`] where a candidate is ([`Round::offset`]).
    pub fn lowest_on(&self, (x0, x1): (Point3<T>, Point3<T>)) -> Result<T, AtTheAxis> {
        let e = x1 - x0;
        let (w, u) = (self.across(self.off_centre(x0)), self.across(e));
        let ends = self.offset(x0)?.min(self.offset(x1)?);
        let t = -w.dot(u) / u.dot(u);
        // The least's place is a closed form and keeps its tangent: at
        // a smooth stationary point it adds nothing to the offset's own
        // derivative, and held to an end it is the end's constant. An
        // enclosure with no bounded least reads every point of the
        // segment.
        let t = if t.is_poison() || !t.is_bounded() {
            T::zero().enclosure_hull(T::one())
        } else {
            t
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
    use super::{CurvedUnread, Distance, Germ, Round, metric};
    use super::{Dir, Picture, UnitVec3, Vec3};
    use super::{pairing, within};
    use geom_core::k_stats::OpenRuns;
    use geom_core::ladder::Evidence;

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
        pieces.keep(geom_core::ladder::Refusal::InBand, TouchUnread::InBand);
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
        let below = |seg| {
            Distance::off(round, seg)
                .and_then(|d| metric::sign_over(crate::link::LinkRead::RoundOffset, d, rd))
        };
        let mut in_band = false;
        for s in &a.cone.sectors {
            for r in s.wedges.iter().flat_map(|&(x, y)| [x, y]) {
                let drawn = within(s.apex, r, near);
                let enters = if round.convex {
                    match metric::sign_over(crate::link::LinkRead::Plane, Distance::of(r, p, n), rd)
                    {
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
            Picture::turn(b, p, t.outward, r, rd.into()).ok() == Some(Sign::Zero)
                && Picture::ahead(b, p, r, rd.into()).ok() == Some(Sign::Positive)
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
        let along = Dir::at(frame.axis_unit(), r.arm());
        Picture::turn(along, p, m, r, rd.into()).ok() == Some(Sign::Zero)
            && Round::of(&face.surface, face.sense)
                .and_then(|round| Distance::off(&round, (far, far)))
                .is_some_and(|d| {
                    metric::sign_as(crate::link::LinkRead::RoundOffset, d, rd.band)
                        == Some(Sign::Zero)
                })
    }

    /// **Whether a link of tangent sectors reads its faces' germ**
    /// ([`FaceSector::tangent_on`](super::FaceSector::tangent_on)): `None` where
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
                    match link.cone.side(t, r, rd.into()) {
                        Some(Sign::Positive | Sign::Negative) => continue,
                        Some(Sign::Zero) => {}
                        None => return Some(TouchUnread::InBand),
                    }
                    let kept = match t.place(p, r, rd.into()) {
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
                let read = |d: [Dir<T>; 2], on: usize| {
                    d.map(|d| link.cone.side(&sectors[on], d, rd.into()))
                };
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

    mod apex;
    use apex::at_apex;
    #[cfg(test)]
    mod crosses_rows;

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
    ///    sectors, one passing through the other's plane across it, all
    ///    confirmed inside the ball ([`passes_in_ball`]).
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
    /// horns but the lunes' caps among it ([`lensed`]), or where that does
    /// not read, a crossing (1) still reads there, and any other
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
        let joined = super::second_order::joined(link, rd);
        let link = joined.as_ref().unwrap_or(link);
        if slit(link, rd) {
            return TouchVerdict::Unread(TouchUnread::Degenerate);
        }
        if let Some(why) = first_order(link, rd) {
            return TouchVerdict::Unread(why);
        }
        // A link with lenses or lunes reads its horns against its
        // remainder, which their doubled sheets do not cloud. Where they do
        // not read, a crossing decided elsewhere in the link is one still.
        let or_crossing = |unread: TouchVerdict| match sectors_material(link, rd) {
            TouchVerdict::Crossing => TouchVerdict::Crossing,
            _ => unread,
        };
        match super::second_order::lenses(link, rd) {
            Ok(lenses) if lenses.is_empty() => {}
            Ok(lenses) => {
                return match lensed(link, &lenses, band, rd) {
                    unread @ TouchVerdict::Unread(_) => or_crossing(unread),
                    decided => decided,
                };
            }
            Err(why) => return or_crossing(TouchVerdict::Unread(why)),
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
                let Some(probe) = c0.mid(c1) else {
                    notes.in_band = true;
                    probes.push((k, (c0, c1)));
                    continue;
                };
                for &j in &others {
                    let t = &link.cone.sectors[j];
                    if link.cone.side(t, probe, rd.into()) != Some(Sign::Zero) {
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
            let mut through = Vec::new();
            for (k, t) in link.cone.sectors.iter().enumerate() {
                if link.cone.side(t, r, rd.into()) != Some(Sign::Zero) {
                    continue;
                }
                match t.place(link.cone.p, r, rd.into()).ok() {
                    Some(Place::Inside) => through.push(k),
                    None => notes.in_band = true,
                    _ => {}
                }
            }
            let pairs = || {
                through
                    .iter()
                    .flat_map(|&k| through.iter().map(move |&j| (k, j)))
            };
            if pairs().any(|pair| pair.0 != pair.1 && passes_in_ball(link, pair, r, rd)) {
                return TouchVerdict::Crossing;
            }
            if through.len() >= 2 {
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
        // reads, it reads the pieces' one cell each. A winding that reads is
        // decided whole, so a verdict rests on those that read, and on none
        // of the places, or of the pairs, where nothing did.
        let ladder = ladder::<T>();
        let mut tried = OpenRuns::default();
        let at = |(k, (c0, c1)): (usize, (R, R)), t: T| Some((k, c0.between(c1, t)?));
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
                            let (q, w) = (at(probes[j], tj)?, at(probes[i], ti)?);
                            let read = tried.hold(|| link.cone.winds(q, w, rd.into()));
                            read.map(|d| (d, q, w))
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
                                    let read = || link.cone.winds((on, nq), (from, nw), rd.into());
                                    tried.hold(read) == Some(d)
                                }
                                _ => true,
                            };
                            if confirmed {
                                tried.passed("the crossing is read whole, near by");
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
            tried.stands();
            TouchVerdict::Unread(TouchUnread::InBand)
        } else {
            tried.passed("every probe is tied to the first by windings read whole");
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
                .all(|q| link.cone.side(t, q, rd.into()) == Some(Sign::Zero))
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
        match cone.side(t, q, rd.into())? {
            Sign::Positive | Sign::Negative => Some(false),
            Sign::Zero => Some(t.place(cone.p, q, rd.into()).ok()? != Place::Outside),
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

    /// **Whether sector `k` passes through sector `j` along the ray `r`,
    /// confirmed in the link's ball**: `r` drawn in lies strictly inside
    /// both, and the two ends of the wedge of `k` about `r`, drawn in, stand
    /// decidedly on opposite sides of `j`'s plane. `r` lies on both planes
    /// at every distance, so its place alone says nothing of the ball: two
    /// sheets that part only past it lie on each other in the ball, to
    /// within the band. A picture with no ball read `r` at its arm.
    fn passes_in_ball<T: Decide, R: Picture<T>>(
        link: &Link<T, R>,
        (k, j): (usize, usize),
        r: R,
        rd: Reading<T>,
    ) -> bool {
        use Sign::{Negative, Positive, Zero};
        let p = link.cone.p;
        let near = |q| R::near(link.ball, p, q);
        let Some(at) = near(r) else {
            return true;
        };
        let (s, t) = (&link.cone.sectors[k], &link.cone.sectors[j]);
        if [s, t]
            .iter()
            .any(|s| s.place(p, at, rd.into()).ok() != Some(Place::Inside))
        {
            return false;
        }
        let turn = |a: R, b: R| a.turn(p, s.outward, b, rd.into()).ok();
        let side = |q| link.cone.side(t, near(q)?, rd.into());
        // The sides of `j` that the wedges' ends past `r` stand on, and those
        // of the ends short of it: a ray two wedges share has one in each.
        let (mut past, mut short) = (Vec::new(), Vec::new());
        for &(a, b) in &s.wedges {
            let turns = (turn(a, r), turn(r, b));
            if matches!(turns, (Some(Positive | Zero), Some(Positive))) {
                past.extend(side(b));
            }
            if matches!(turns, (Some(Positive), Some(Positive | Zero))) {
                short.extend(side(a));
            }
        }
        [(Positive, Negative), (Negative, Positive)]
            .iter()
            .any(|(x, y)| past.contains(x) && short.contains(y))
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
                    let inside = |q| sectors[j].place(p, q, rd.into()).ok() == Some(Place::Inside);
                    sectors[k]
                        .wedges
                        .iter()
                        .any(|&(a, b)| inside(a) || inside(b) || a.mid(b).is_none_or(inside))
                })
        })
    }

    /// **A tangent link whose lenses and lunes one order down are read**
    /// ([`super::second_order::lenses`]) over its remainder: its other
    /// sectors, each sector a lune's wedge ends inside cut short there (both
    /// of the pair, where each runs on past the other's edge; a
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
            .chain(lenses.iter().flat_map(|w| {
                w.rest.iter().map(|f| super::FaceSector {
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
            // The wedge as a sector of the one sheet that turns with it.
            let s = &super::Sector {
                outward: sectors[j].outward,
                apex: sectors[j].apex,
                wedges: vec![w.wedge],
                closed: false,
            };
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
                    .chain(w.rest.iter().map(|f| &f.sector))
                    .any(|t| on_sector(&link.cone, t, r, rd) != Some(false))
            });
            if reaches || crowded {
                notes.in_band = true;
            }
            let probe = Picture::mid(a, b);
            let around = match &remainder {
                // A remainder of horns alone is thorns of material.
                Some(r) => probe.and_then(|probe| r.cone.material_round(probe, rd.into())),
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
        links.iter().find_map(|link| {
            link.cone
                .held_closed(rd.into())
                .err()
                .map(TouchVerdict::Unread)
        })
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
    /// notes it, unless the point is decidedly outside the face; where the
    /// ends' sides are not decided apart that point is the base's,
    /// extrapolated ([`Picture::meet_to_clear`]), and clears the note only.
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
            let sides = (other.side(t, c0, rd.into()), other.side(t, c1, rd.into()));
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
            let (o0, o1) = (c0.offset(p, t.outward), c1.offset(p, t.outward));
            let x = c0.meet(c1, (o0, s0), (o1, s1));
            // Undecided, the base's extrapolated point only clears the
            // in-band note (`Picture::meet_to_clear`).
            let place = match x {
                Some(x) => t.place(p, x, rd.into()).ok(),
                None => c0
                    .meet_to_clear(c1, o0, o1)
                    .and_then(|x| t.place(p, x, rd.into()).ok()),
            };
            if decided && place == Some(Place::Inside) {
                // On a cut: a ray lying on the face, the point on it.
                let mut on_cut = Some(false);
                for &r in rays {
                    let on = match other.side(t, r, rd.into()) {
                        Some(Zero) => match x.and_then(|x| r.turn(p, t.outward, x, rd.into()).ok())
                        {
                            Some(Zero) => x
                                .and_then(|x| r.ahead(p, x, rd.into()).ok())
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
mod arc_rows;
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
mod cleared_fan_rows;
#[cfg(test)]
mod cleared_rows;
#[cfg(test)]
mod lens_rows;
mod picture;
mod second_order;
#[cfg(test)]
mod second_order_rows;
mod shared_run;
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
            rays: point_rays(p, rays),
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
            cone.reads_tied(point_ray(p, Point3::new(1.0, 0.5, 0.5)), &[], band())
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
            rays: point_rays(O, rays),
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
            cone.reads_tied(point_ray(O, p(0.0, 0.0, t)), &[], band)
                .ok(),
            Some(Material::Out),
            "in front of the face at 1.2·Kε"
        );
        assert_eq!(
            cone.reads_tied(point_ray(O, p(0.0, 0.0, -t)), &[], band)
                .ok(),
            Some(Material::In),
            "behind the face at 1.2·Kε"
        );
        assert!(
            matches!(
                cone.reads_tied(point_ray(O, p(0.0, 0.0, 0.5 * k_eps)), &[], band),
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
            rays: point_rays(O, rays),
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
        let rd = ConeReading::ByApexes(band);
        let q = p(1.2 * band.escalate(), 0.0, 0.0);
        assert_eq!(
            cone.winds(
                (0, point_ray(O, q)),
                (1, point_ray(O, p(0.0, 0.0, 0.1))),
                rd
            ),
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
            rays: point_rays(O, rays),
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
                cone.reads_tied(point_ray(O, p(0.0, 0.0, -t * k_eps)), &[], band)
                    .ok(),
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
            rays: point_rays(O, rays),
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
        let read =
            |q, given: &[(usize, Sign)]| cone.reads_given(q, given, Reading::plain(band).into());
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
                    read(point_ray(O, q), &given).ok(),
                    Some(want),
                    "at {h:e}, given {given:?}"
                );
            }
            assert_eq!(
                read(point_ray(O, q), &[]).ok(),
                Some(Material::On(0)),
                "at {h:e}, given nothing"
            );
        }
        // The half `q` lies in given in front, the other riding it.
        let q = p(-1.0, 0.3, 0.0);
        assert_eq!(
            read(point_ray(O, q), &[(0, Sign::Positive), (1, Sign::Zero)]).ok(),
            Some(Material::Out),
            "under the round's wall, beside its bottom"
        );
        let q = p(-1.0, 0.3, (band.zero() + band.escalate()) / 2.0);
        assert!(
            matches!(
                read(point_ray(O, q), &[(0, Sign::Negative)]),
                Err(Unread::ReferenceInBand)
            ),
            "in band, no reference: {:?}",
            read(point_ray(O, q), &[(0, Sign::Negative)])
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
            rays: point_rays(O, rays),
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
        assert_eq!(cone.closes(rd.into()), Some(true));
        let q = p(1.0, 0.0, 0.0);
        assert!(
            cone.reads_given(point_ray(O, q), &[], rd.into()).is_err(),
            "the cone's own reading is in band"
        );
        let got = cone.reads_given(
            point_ray(O, q),
            &[
                (0, Sign::Negative),
                (1, Sign::Negative),
                (2, Sign::Negative),
            ],
            rd.into(),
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
                    rays: point_rays(O, vec![p(0.0, -r, 0.0), p(-r, 0.0, 0.0), p(0.0, r, 0.0)]),
                },
                Fan {
                    outward: v(s, 0.0, 1.0).normalize(),
                    apex: O,
                    rays: point_rays(O, vec![p(0.0, r, 0.0), p(-r, 0.0, s * r), p(0.0, -r, 0.0)]),
                },
            ],
            Vec::new(),
        )
        .expect("a cone");
        let got = cone.reads_given(
            point_ray(O, p(-1.0, 0.3, 0.0)),
            &[(0, Sign::Negative), (1, Sign::Positive)],
            Reading::tied(band, 0.9 * zero).into(),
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
            rays: point_rays(O, rays),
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
                .reads_given(
                    point_ray(O, edge),
                    &[(1, Sign::Negative), (2, Sign::Negative)],
                    rd.into()
                )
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
            disc.reads_given(point_ray(O, both), &[(1, Sign::Negative)], rd.into())
                .ok(),
            Some(Material::On(0)),
            "the fan, given nothing, holds q"
        );
        let got = disc.reads_given(
            point_ray(O, both),
            &[(0, Sign::Positive), (1, Sign::Negative)],
            rd.into(),
        );
        assert!(
            matches!(got, Err(Unread::ReferenceInBand)),
            "both given: not read off either: {got:?}"
        );
        assert_eq!(
            disc.reads_given(point_ray(O, p(r, sm, 0.0)), &[], rd.into())
                .ok(),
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

    /// The faces of the corner of a cube, the material in `x, y, z ≤ 0`
    /// (`1`) or all but it (`-1`), counterclockwise about their outward
    /// normals: the top `z = 0` and the wall `y = 0`, which share the edge
    /// along `−x`, and the wall `x = 0`.
    /// Its edge along `−x` is `long`.
    fn cube_corner<T: Decide>(sign: f64, long: T) -> [Sector<T, Dir<T>>; 3] {
        let k = T::from_f64;
        let o = Point3::new(k(0.0), k(0.0), k(0.0));
        let v = |x, y, z| Vec3::new(k(x), k(y), k(z));
        let ray = |x: T, y: f64, z: f64| point_ray(o, Point3::new(-x, k(-y), k(-z)));
        let (x, y, z) = (
            ray(long, 0.0, 0.0),
            ray(k(0.0), 1.0, 0.0),
            ray(k(0.0), 0.0, 1.0),
        );
        let face = |outward: Vec3<T>, (a, b)| Sector {
            outward: outward * k(sign),
            apex: o,
            wedges: vec![if sign > 0.0 { (a, b) } else { (b, a) }],
            closed: false,
        };
        [
            face(v(0.0, 0.0, 1.0), (x, y)),
            face(v(0.0, 1.0, 0.0), (z, x)),
            face(v(1.0, 0.0, 0.0), (y, z)),
        ]
    }

    /// **An edge along an edge of the cone is read by its sides of the two
    /// faces there**, whichever of them the arc is taken to cross first: along
    /// `−x` at first order, it is in a cube's corner where it is behind the top
    /// and the wall both, and out of a cube's notch where it is in front of
    /// both. The faces are listed in every order, which is what says which of
    /// two crossings at the ray comes first.
    #[test]
    fn an_edge_along_a_shared_ray_is_read_by_its_side_of_both_faces() {
        let rd = Reading::plain(band());
        let q = point_ray(O, p(-1.0, 0.0, 0.0));
        let orders = [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ];
        let strict = [Sign::Negative, Sign::Positive];
        for sign in [1.0, -1.0] {
            let faces = cube_corner(sign, 1.0);
            for (top, wall) in strict.into_iter().flat_map(|s| strict.map(|t| (s, t))) {
                let behind = [top, wall].map(|s| s == Sign::Negative);
                let inside = if sign > 0.0 {
                    behind[0] && behind[1]
                } else {
                    behind[0] || behind[1]
                };
                let want = if inside { Material::In } else { Material::Out };
                for order in orders {
                    let cone =
                        Cone::of(O, order.map(|k| faces[k].clone()).to_vec()).expect("a cone");
                    let given: Vec<_> = order
                        .iter()
                        .enumerate()
                        .filter_map(|(at, &k)| Some((at, *[top, wall].get(k)?)))
                        .collect();
                    let got = cone.reads_given(q, &given, rd.into());
                    assert_eq!(
                        got.as_ref().ok(),
                        Some(&want),
                        "sign {sign}, top {top:?}, wall {wall:?}, listed {order:?}: {got:?}"
                    );
                }
            }
        }
    }

    /// The class of an edge that leaves a cube's corner along `(−1, by, 0)`, for
    /// first-order readings that its bend gives sides of, behind the top and the
    /// wall; with what went on the record.
    fn along_the_cubes_edge<T: Decide>(
        long: T,
        by: T,
    ) -> (Option<Material>, geom_core::k_stats::Recorded) {
        let k = T::from_f64;
        let o = Point3::new(k(0.0), k(0.0), k(0.0));
        let cone = Cone::of(o, cube_corner(-1.0, long).to_vec()).expect("a cone");
        let q = point_ray(o, Point3::new(k(-1.0), by, k(0.0)));
        // In front of both faces of a notch: out of it.
        let given = [(0, Sign::Positive), (1, Sign::Positive)];
        let bracket = geom_core::k_stats::Bracket::open();
        let got = cone.reads_given(q, &given, Reading::plain(band()).into());
        (got.ok(), bracket.finish())
    }

    /// **A box of edges is placed at a shared ray as its members are.** Where
    /// the cone's edge is longer or shorter, each member's crossing is on the
    /// ray, and the box reads and records what they do. Where the other edge
    /// turns, it is on the ray at one member and beside it at the others: the
    /// box does not place it, and says so on the record.
    #[test]
    fn a_box_of_edges_is_placed_at_a_shared_ray_as_its_members_are() {
        let half = 1e-3;
        let about = |mid: f64| geom_core::Interval::from_bounds(mid - half, mid + half);
        let point = |x: f64| geom_core::Interval::from_bounds(x, x);
        let over = along_the_cubes_edge(about(1.0), point(0.0));
        assert!(over.1.escalations.is_empty());
        for long in [1.0 - half, 1.0, 1.0 + half] {
            let member = along_the_cubes_edge(long, 0.0);
            assert_eq!(member.0, Some(Material::Out), "{long}");
            assert_eq!(over.0, member.0, "{long}");
            assert_eq!(over.1.verdicts, member.1.verdicts, "{long}");
        }
        let turned = along_the_cubes_edge(point(1.0), about(0.0));
        assert_eq!(turned.0, None);
        assert!(!turned.1.escalations.is_empty(), "left open on the record");
    }

    /// **A ray that more than two faces end on places no crossing**, nor one
    /// whose two faces lie in one plane: beside the top and the wall of a
    /// cube's corner, a thin fin's two faces end on the same edge; and a top in
    /// two halves meets itself along `−x`.
    #[test]
    fn a_crossing_on_a_ray_of_more_than_two_faces_is_left_unplaced() {
        let rd = Reading::plain(band());
        let q = point_ray(O, p(-1.0, 0.0, 0.0));
        let end = ArcEnd::at(point_ray(O, p(0.0, -0.5, 0.5)));
        let at = |k: usize, faces: Vec<_>, sides: &[Option<Sign>]| {
            let cone = Cone::of(O, faces).expect("a cone");
            cone.crossing_at_a_shared_ray(k, sides, q, end, rd.into())
        };
        let back = Some(Sign::Negative);
        let [top, wall, side] = cube_corner(1.0, 1.0);
        let two = vec![top.clone(), wall.clone(), side.clone()];
        assert_eq!(at(0, two.clone(), &[back, back, back]), Some(1));
        // The same two faces and a third: the fin's side in `y + z = 0`.
        let fin = Sector {
            outward: v(0.0, 1.0, 1.0) * std::f64::consts::FRAC_1_SQRT_2,
            apex: O,
            wedges: vec![(
                point_ray(O, p(-1.0, 0.0, 0.0)),
                point_ray(O, p(0.0, 0.5, -0.5)),
            )],
            closed: false,
        };
        let three = [two, vec![fin]].concat();
        assert_eq!(
            at(0, three, &[back, back, back, back]),
            None,
            "a third face"
        );
        let other_half = Sector {
            wedges: vec![(
                point_ray(O, p(0.0, 1.0, 0.0)),
                point_ray(O, p(-1.0, 0.0, 0.0)),
            )],
            ..top.clone()
        };
        assert_eq!(
            at(0, vec![top, other_half], &[back, back]),
            None,
            "one face, twice"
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
                ArcEnd::at(w),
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
                    rays: point_rays(O, vec![p(0.0, r, 0.0), p(-r, 0.0, 0.0), p(0.0, -r, 0.0)]),
                },
                Fan {
                    outward: v(1.0, 0.0, 0.0),
                    apex: O,
                    rays: point_rays(O, vec![p(0.0, -r, 0.0), p(0.0, 0.0, -r), p(0.0, r, 0.0)]),
                },
            ],
            Vec::new(),
        )
        .expect("a cone");
        let plain = Reading::plain(band);
        let read = |h: f64, given: Sign, rd: Reading<f64>| {
            cone.reads_given(point_ray(O, p(-1.0, 0.3, h)), &[(0, given)], rd.into())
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
            cone.reads_given(point_ray(O, p(-1.0, 0.3, 0.5)), &[], plain.into())
                .ok(),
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
        // A departure's side is taken against a decided side: the floor's
        // crossing read on the given side, behind the floor in, on it on
        // the floor.
        let departed = |given: Sign| {
            cone.reads_with(
                point_ray(O, p(-1.0, 0.3, 0.5)),
                &[(0, given)],
                (&[0], &[]),
                plain.into(),
                |w, _, _| ArcEnd::at(w),
            )
            .ok()
        };
        assert_eq!(
            departed(Sign::Negative),
            Some(Material::In),
            "a departure behind the floor against a decided side"
        );
        assert_eq!(
            departed(Sign::Zero),
            Some(Material::On(0)),
            "a departure on the floor against a decided side"
        );
        let in_band = 0.3 * band.zero();
        assert_eq!(
            cone.reads_given(point_ray(O, p(-1.0, 0.3, in_band)), &[], plain.into())
                .ok(),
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
            cone.reads_given(point_ray(O, p(-1.0, 0.3, slack_refused)), &[], tied.into())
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
    /// tie of `0.3·Kε`, `q`'s side still clears its plane,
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
            rays: point_rays(apex, vec![p(r, -0.1 * r, 0.0), p(r, 0.1 * r, 0.0)]),
        };
        let q = p(-0.5 * r, 0.0, 1.8 * k_eps);
        let untied = Cone::gathered(O, [half(O)], Vec::new()).expect("a cone");
        assert_eq!(
            untied
                .reads_given(
                    point_ray(O, q),
                    &[],
                    metric::Reading::tied(band, 0.0).into()
                )
                .ok(),
            Some(Material::Out),
            "clear of the apex at the reference's reach"
        );
        let tie = 0.3 * k_eps;
        let tied = Cone::gathered(O, [half(p(0.0, tie, 0.0))], Vec::new()).expect("a cone");
        assert!(
            metric::sign_over(
                LinkRead::Plane,
                Distance::of(q, O, v(0.0, 0.0, 1.0)),
                Reading::apart(band, tie)
            ) == Some(Sign::Positive),
            "q's side clears its plane over the tie"
        );
        assert!(
            tied.reads_given(point_ray(O, q), &[], ConeReading::ByApexes(band))
                .is_err(),
            "the arc does not clear the apex over the tie"
        );
    }

    /// **A corner off the point by its tie reads nothing in band**: an
    /// octant's corner standing `0.9·zero` below the point read about,
    /// in a band whose gap is narrow (`K = 1.5`). A probe `0.7·zero`
    /// under the corner's own floor plane, in band of it, stands
    /// `1.6·zero` under the same plane through the point, past the
    /// escalation threshold: read about the point alone it decides
    /// `Out`, a reading a band-sized move flips. Over the corner's own
    /// distance ([`ConeReading::ByApexes`]) it reads nothing; `2.6·zero`
    /// under the point it decides `Out`, where over twice the distance it
    /// would not.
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
            rays: point_rays(apex, rays),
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
            .reads_tied(point_ray(p, Point3::new(0.5, 0.5, -1.6 * zero)), &[], band)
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
            cone.reads_tied(point_ray(p, Point3::new(0.5, 0.5, -2.6 * zero)), &[], band)
                .ok(),
            Some(Material::Out),
            "clear of it"
        );
    }

    /// **Each term of the bound on lost roots** ([`past_lost_roots`]), given
    /// the roots by hand: a nearest point outside takes the square down by its
    /// `bend`, a tie inside takes it up by its `drop` and to no more than its
    /// `top`, a root that no member's least can be at gives nothing, and where
    /// a nearest point may reach the boundary the ties inside count too.
    #[test]
    fn each_lost_root_takes_the_least_down_by_its_own_term() {
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        let of = |lo: f64, hi: f64| Interval::from_bounds(lo, hi);
        let near = |bend: f64, lo: f64, hi: f64| LostRoot::Nearest {
            piece: None,
            bend: of(0.0, bend),
            range: of(lo, hi),
        };
        let tie = |drop: f64, top: f64| LostRoot::Tie {
            pieces: (TiePiece::TiedPlane(0), TiePiece::TiedPlane(1)),
            drop: of(0.0, drop),
            top: of(0.0, top),
        };
        let (out, inside, level) = (of(0.5, 0.6), of(-0.6, -0.5), of(-0.1, 0.1));
        for (what, least, lost, low, owed) in [
            ("none", out, vec![], 0.5, 0),
            ("a nearest point", out, vec![near(0.09, 0.0, 1.0)], 0.4, 1),
            (
                "two of them",
                out,
                vec![near(0.05, 0.0, 1.0), near(0.04, 0.0, 1.0)],
                0.4,
                2,
            ),
            ("one farther off", out, vec![near(0.09, 0.5, 1.0)], 0.5, 0),
            (
                "one nearer than any",
                out,
                vec![near(0.09, 0.0, 0.1)],
                0.5,
                0,
            ),
            ("a tie, read outside", out, vec![tie(0.13, 1.0)], 0.5, 0),
            (
                "a nearest point that may meet the boundary, and a tie",
                out,
                vec![near(0.3, 0.0, 1.0), tie(0.04, 1.0)],
                -0.2,
                3,
            ),
            ("a tie", inside, vec![tie(0.13, 1.0)], -0.7, 2),
            (
                "two of them",
                inside,
                vec![tie(0.1, 1.0), tie(0.03, 1.0)],
                -0.7,
                4,
            ),
            (
                "a tie under its top",
                inside,
                vec![tie(0.13, 0.4225)],
                -0.65,
                2,
            ),
            ("a tie less deep", inside, vec![tie(0.13, 0.2)], -0.6, 0),
            (
                "a nearest point, inside",
                inside,
                vec![near(0.09, 0.0, 1.0)],
                -0.6,
                0,
            ),
            (
                "a tie, at the boundary",
                level,
                vec![tie(0.03, 1.0)],
                -0.2,
                2,
            ),
        ] {
            let (got, pieces) = past_lost_roots(least, &lost);
            assert!(
                (got.lo() - low).abs() < 1e-12 && (got.hi() - least.hi()).abs() < 1e-12,
                "{what}: [{}, {}], not [{low}, {}]",
                got.lo(),
                got.hi(),
                least.hi()
            );
            assert_eq!(pieces.len(), owed, "{what}: the pieces owed");
        }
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
    /// (`boolean::sectors::fans`, the line cone's `boolean::sectors::line_fans`,
    /// `boolean::vtxfac::cone_classes`, and `bound_side::BoundSupport::point`,
    /// which places an own edge's far point for a partner's nappe), and
    /// holds:
    /// - every `Margin` door and every `decide` call lies inside `mod
    ///   metric` (one `Margin::held`), and so would a `DistanceFloor` and
    ///   the `decide_apart` that takes it;
    /// - no reading of two normals is called (`gradient_alignment(`,
    ///   `normals_alignment(`), and no pairing (`.pairing(`) is asked
    ///   anywhere it reads: two coplanar sectors' pairing is their facing
    ///   (`Distance::facing`);
    /// - nothing reads a bare sign: no `sign_within`, no
    ///   `shown_apart(` (`validate`'s door for a lower bound), no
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
    ///   not even through an eighth constructor. A `Charge` is built in
    ///   its `of` alone;
    ///
    /// - structure (`is_poison(`, `is_bounded(`, `point_value(`,
    ///   `plain_constant(`, `enclosure_hull(`, `structure_nonzero(`,
    ///   `structure_positive(`) is read only at named call sites, each
    ///   occurring once: in `Link::lowest_on` (a candidate that is no
    ///   bounded number is skipped; a candidate's root, the least's own
    ///   candidate, and a piece's offset and a pair's runs read as points,
    ///   through one `point_of`; the segment's end; a band joining two points of a point
    ///   segment; a candidate past the least; whether the scalar holds a
    ///   box, a root that the box leaves without a place, whether any
    ///   member may have one, and a hull of tangents), in
    ///   `past_lost_roots` (what such roots can hide, and the end of an
    ///   enclosure that it moves), in
    ///   `Round::lowest_on` (the same skip, the whole segment standing in
    ///   where an enclosure has no bounded least, and a point scalar then
    ///   reading its ends), in `Round::reach_from_axis`
    ///   (a point exactly on the axis, and whether the scalar moves it),
    ///   in `either` and `holds_a_box` (a hull where the scalar holds one), in
    ///   `Distance::clearance` (a segment whose length may be zero), and
    ///   in `Distance::of_dirs` (a lesser reach exactly zero, and one
    ///   that may be);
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
        let fans = item(include_str!("boolean/sectors.rs"), " fn fans<");
        let line_fans = item(include_str!("boolean/sectors.rs"), " fn line_fans<");
        let classes = item(include_str!("boolean/vtxfac.rs"), " fn cone_classes<");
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
        let lowest_on =
            body("\n    fn least_along(&self, (x0, x1): (Point3<T>, Point3<T>), band: Band)");
        let round_lowest = body(
            "\n    pub fn lowest_on(&self, (x0, x1): (Point3<T>, Point3<T>)) -> Result<T, AtTheAxis>",
        );
        let past_lost_roots = body("\nfn past_lost_roots<");
        let either = body("\nfn either<");
        let holds_a_box = body("\nfn holds_a_box<");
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
        // The reading one order down, the two pictures, the direction with
        // its readings, and the apex reader: child modules in their own
        // files.
        let second = code_only(include_str!("link/second_order.rs"));
        let picture = code_only(include_str!("link/picture.rs"));
        let dir = code_only(include_str!("link/dir.rs"));
        let apex = code_only(include_str!("link/rest/apex.rs"));
        let children = [&second[..], &picture[..], &dir[..], &apex[..]];
        let mut stray = Vec::new();
        for needle in [
            "Margin::",
            "decide(",
            "decide_apart(",
            "DistanceFloor",
            "gradient_alignment(",
            "normals_alignment(",
            ".pairing(",
        ] {
            stray.extend(outside(touch, needle, &[]));
            for child in children {
                stray.extend(outside(child, needle, &[]));
            }
        }
        for needle in ["Margin::", "decide(", "decide_apart(", "DistanceFloor"] {
            stray.extend(outside(module, needle, &[&metric]));
        }
        for needle in ["gradient_alignment(", "normals_alignment(", ".pairing("] {
            stray.extend(outside(module, needle, &[]));
        }
        for needle in [
            "sign_within",
            "shown_apart(",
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
            for child in children {
                stray.extend(outside(child, needle, &[]));
            }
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
            (&lowest_on, "if t.point_value() == Some(1.0) {"),
            (&lowest_on, "let point_of = |t: T| t.point_value();"),
            // A root that a box leaves without a place, whether some member
            // may have it, and the pieces' tangents there.
            (&lowest_on, "(v - m).structure_positive()"),
            (
                &lowest_on,
                "(into.dot(x0 - c) + span * into.dot(e)).structure_positive()",
            ),
            (&lowest_on, "!(-run).structure_positive()"),
            (&lowest_on, "let span = T::zero().enclosure_hull(T::one());"),
            (&lowest_on, "let boxed = !span.is_poison();"),
            (&lowest_on, "if !t.is_bounded() {"),
            (&lowest_on, "forms.iter().all(|t| !t.is_bounded())"),
            (&lowest_on, "forms.iter().any(|t| !t.is_poison())"),
            (&lowest_on, "!geom_core::structure_nonzero(apart)"),
            (&lowest_on, "!geom_core::structure_nonzero(over([a, b, c]))"),
            (
                &lowest_on,
                "all.enclosure_hull(if inside && ray { -own } else { own })",
            ),
            // What they can hide, on the enclosure's low ends.
            (&past_lost_roots, "(y - x).structure_positive()"),
            (
                &past_lost_roots,
                "(least.structure_positive(), (-least).structure_positive())",
            ),
            (&past_lost_roots, "least.enclosure_hull(bent(&near).sqrt())"),
            (
                &past_lost_roots,
                "least.enclosure_hull(-fall.min(top).sqrt())",
            ),
            (
                &round_lowest,
                "let t = if t.is_poison() || !t.is_bounded() {",
            ),
            (&round_lowest, "T::zero().enclosure_hull(T::one())"),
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
            (
                &holds_a_box,
                "!T::zero().enclosure_hull(T::one()).is_poison()",
            ),
            (&either, "if both.is_poison() && !hi.is_poison() {"),
            (
                &clearance,
                "if geom_core::structure_nonzero((w - q).norm_squared()) {",
            ),
            (&of_dirs, "let at = if lesser.point_value() == Some(0.0) {"),
            (
                &of_dirs,
                "} else if !geom_core::structure_nonzero(lesser) {",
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
            "structure_positive(",
        ] {
            stray.extend(outside(module, needle, &sites));
            stray.extend(outside(touch, needle, &[]));
            for child in children {
                stray.extend(outside(child, needle, &[]));
            }
        }
        for needle in [
            "Margin::",
            "decide(",
            "decide_apart(",
            "DistanceFloor",
            "gradient_alignment(",
            "normals_alignment(",
            "sign_within",
            "sign_over",
            "metric::",
            "shown_apart(",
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
            "super::sectors::given_side(dir, reach, datum, rd, Unparted::Nothing)",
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
            "the metric door's one `Margin::held`"
        );
        assert_eq!(
            count("Margin::held(", &metric),
            1,
            "the metric door's one `Margin::held`"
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
        assert_eq!(
            [
                module.matches("Charge(").count(),
                door.matches("Charge(crate::bound_side::sagitta_charge(")
                    .count(),
            ],
            // The struct's own declaration spells `Charge<T: Real>(`.
            [1, 1],
            "a `Charge` is the sagitta charge"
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
                "geom_brep::EntersRead::Enters(",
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
        // Two doors with one reader each: the extrapolated meet clears
        // `rest::crosses`' in-band note and nothing else (the direction
        // picture's own `meet` draws through it once it has decided the
        // offsets apart), and a direction's offset in metres is read only
        // by `Picture::offset`.
        let census = |needle: &str| {
            (
                module.matches(needle).count(),
                children
                    .iter()
                    .map(|c| c.matches(needle).count())
                    .sum::<usize>(),
            )
        };
        assert_eq!(
            census(".meet_to_clear("),
            (1, 1),
            "`Picture::meet_to_clear`: read by `rest::crosses`, and by the direction's `meet`"
        );
        assert_eq!(
            census(".metres_of()"),
            (0, 1),
            "`Distance::metres_of`: read by the direction picture's `offset` alone"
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
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Band, Interval, Point3, Real, Tol};

    use super::{ArcReach, Reading, Unsettled, metric::Distance};

    /// **A distance its slack moves into the band is no final refusal**
    /// (E6): 13.1 nm, decided, less a slack of 10 nm, which shrinks with
    /// the box. Red where the slack is entered as a value. A distance in
    /// band by itself is final, slack or none.
    #[test]
    fn a_distance_its_slack_moves_into_the_band_is_not_final() {
        use super::metric::{Refusal, settle_reported};
        let band = Band::new(1e-9, 1e-8).expect("a band");
        let at = |x: f64| {
            let p = |x| Point3::new(Interval::from_f64(x), Interval::zero(), Interval::zero());
            let read = Reading::apart(band, Interval::from_f64(1e-8));
            settle_reported(super::LinkRead::Ahead, Distance::apart(p(x), p(0.0)), read)
        };
        let moved = at(1.31e-8);
        assert!(
            matches!(&moved, Err(Refusal::Moved { why, .. }) if !why.erased().terminal_sliver),
            "{moved:?}"
        );
        let own = at(5e-9);
        assert!(
            matches!(&own, Err(Refusal::InBand(why)) if why.erased().terminal_sliver),
            "{own:?}"
        );
    }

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
                let got =
                    cone.reads_given(super::point_ray(o, q), &given, Reading::plain(band).into());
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
    use geom_core::ladder::{Aborts, Refusal};
    use geom_core::{Band, Indeterminate, MarginDiag, Point3, Vec3};

    use super::{Distance, Unread, Unsettled};

    #[test]
    fn a_band_reading_is_in_band_and_a_contradiction_aborts() {
        assert_eq!(Unsettled::<f64>::Unplaced.refusal(), Ok(Refusal::InBand));
        assert_eq!(Unsettled::<f64>::Slack.refusal(), Ok(Refusal::InBand));
        assert_eq!(Unsettled::<f64>::Spread.refusal(), Ok(Refusal::InBand));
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
        let zero = Unsettled::Zero(
            crate::link::LinkRead::Arc,
            Distance::of(origin, origin, Vec3::new(0.0, 0.0, 1.0)),
        );
        assert_eq!(zero.refusal(), Ok(Refusal::InBand));
        let diag = Indeterminate {
            margin: MarginDiag::value(5e-9),
            band: Band::new(1e-9, 1e-8).expect("a valid band"),
            predicate: geom_core::test_support::StandIn::Reading.erased(),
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
            predicate: crate::link::LinkRead::Wedge.erased(),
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
        let rd = Reading::plain(band);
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
mod apart_rows;
#[cfg(test)]
mod dir_rows;
#[cfg(test)]
mod passed_reference_rows;
#[cfg(test)]
mod tied_sheet_rows;

#[cfg(test)]
mod probe_rows;

#[cfg(test)]
mod arm_rows;

#[cfg(test)]
mod depth_rows;

#[cfg(test)]
mod meet_rows;
#[cfg(test)]
mod on_carrier_rows;

#[cfg(test)]
#[path = "link/place_question_rows.rs"]
mod place_question_rows;
