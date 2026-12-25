//! **What a cone's rays and probes are: its picture.** A link of real
//! points ([`super::FaceSector::of_face`], [`super::FaceSector::cleared`],
//! the chord reading) holds points, each ray fixed by its point at its
//! reach, and every length read off them is geometry. A cone of
//! directions (the census tangent link, the Boolean's gathered cone)
//! holds unit directions and their arms ([`super::Dir`]), and nothing in
//! it is a direction times a lever.
//! The cone's readers ([`super::Sector::place`], [`super::Cone::reads_given`],
//! [`super::Cone::crossing`], [`super::Cone::winds`], …) are written once
//! over these primitives; each picture supplies them.

// census-origin: crates/topo/src/link.rs (the point picture's ball fold, moved
// from `Link::of` with this file's readers).
use super::{
    ArcReach, ConeReading, Decide, Dir, Distance, Point3, Reading, Sector, Sign, Unsettled, Vec3,
    ahead_distance, ahead_settle, metric, on_plane, wedge_distance, wedge_settle, within,
};
use crate::link::LinkRead;

/// **What a link of a picture holds of the ball its wedges fill**: for
/// points, the farthest wedge point and the ball's radius
/// ([`PointBall`]); a cone of directions holds none, every reading of it
/// already at its arm. The one part of a picture a [`super::Link`]'s
/// type names.
pub trait Pictured<T> {
    /// The ball.
    type Ball: Copy + core::fmt::Debug;
}

impl<T: geom_core::Real> Pictured<T> for Point3<T> {
    type Ball = PointBall<T>;
}

/// **A ray or a probe of a cone, as its picture reads it**: every act a
/// cone's readers take on one, about the cone's point `p`.
pub(crate) trait Picture<T: Decide>: Pictured<T> + Copy + core::fmt::Debug {
    /// What a cone of this picture is read on: real points a [`Reading`],
    /// directions a [`ConeReading`], which decides nothing until a decision
    /// gives it the distance between its two operands' points.
    type On: Copy + From<Reading<T>>;

    /// The reaches a parity arc's reference is read at, in turn: at the
    /// probe's distance or extent, then out at the reference's own where
    /// that reads nothing ([`ArcReach`]), in both pictures: a direction's
    /// reference has an extent of its own as a point's has a reach.
    const REACHES: &'static [ArcReach];

    /// The ball the wedges `wedges` about `p` fill, inside each face's
    /// `clear` radius where it has one.
    fn ball_of(
        p: Point3<T>,
        wedges: impl Iterator<Item = (Self, Self)> + Clone,
        clear: impl Iterator<Item = T>,
    ) -> Self::Ball;

    /// **`q` drawn into the ball**, where the picture confirms a reading
    /// there; `None` where it has no ball to confirm in.
    fn near(ball: Self::Ball, p: Point3<T>, q: Self) -> Option<Self>;

    /// `self`'s side of sector `s`'s plane through `p`, read at `self`'s
    /// own extent: the sector is what a direction lying over it may one
    /// day be read against; today only its outward normal is read.
    fn side(self, p: Point3<T>, s: &Sector<T, Self>, rd: Self::On) -> Result<Sign, Unsettled<T>>;

    /// `x`'s side of the ray along `self` from `p`, in the plane of unit
    /// normal `m`: Positive to its left about `m`.
    fn turn(self, p: Point3<T>, m: Vec3<T>, x: Self, rd: Self::On) -> Result<Sign, Unsettled<T>>;

    /// The refusal of [`Picture::turn`] read Zero where only a side would do.
    fn turn_zero(self, p: Point3<T>, m: Vec3<T>, x: Self, rd: Self::On) -> Unsettled<T>;

    /// Whether `x` lies ahead along the ray along `self` from `p`.
    fn ahead(self, p: Point3<T>, x: Self, rd: Self::On) -> Result<Sign, Unsettled<T>>;

    /// The refusal of [`Picture::ahead`] read Zero where only a side would do.
    fn ahead_zero(self, p: Point3<T>, x: Self, rd: Self::On) -> Unsettled<T>;

    /// `x`'s side of the plane through `p` of unit normal `m`, read over
    /// the stretch the ray along `self` runs ([`super::Cone::closes`]).
    fn side_along(self, p: Point3<T>, m: Vec3<T>, x: Self, rd: Self::On) -> Option<Sign>;

    /// `self`'s signed offset from the plane through `p` of unit normal
    /// `n`, in metres: a point's own, a direction's far point from below.
    fn offset(self, p: Point3<T>, n: Vec3<T>) -> T;

    /// **Where the ray along `self` cuts the wedge `(a, b)`** in the plane
    /// of unit normal `m` ([`super::Link::pieces`]): a point of its far
    /// side, or the direction itself, drawn between the wedge's rays.
    fn cut(self, p: Point3<T>, m: Vec3<T>, wedge: (Self, Self)) -> Option<Self>;

    /// **`self`'s distance off a plane outside its sector, as the
    /// widened stretch of a parity arc reads it** ([`super::Cone::against`]):
    /// `|offset|` with the slack added, in metres in both pictures: one
    /// rule with the stretch [`super::Cone::crossing`] widens by the band's
    /// zero and the slack, also in metres.
    fn off_reach(self, p: Point3<T>, n: Vec3<T>, slack: T) -> T {
        self.offset(p, n).abs() + slack
    }

    /// **The reading `self` is taken against sector `s`'s plane on**
    /// ([`Picture::side`]), whose slack a crossing's stretch widens by.
    fn against_plane(self, p: Point3<T>, s: &Sector<T, Self>, rd: Self::On) -> Reading<T>;

    /// The probe a fraction `t` of the way from `self` to `w`.
    fn between(self, w: Self, t: T) -> Option<Self>;

    /// The probe midway from `self` to `w`.
    fn mid(self, w: Self) -> Option<Self>;

    /// Where a quantity affine from `self` to `w`, `ox` at `self` and
    /// `oy` at `w`, vanishes ([`on_plane`]), given the signs the two were
    /// decided at (`Zero` where undecided). A point is the line
    /// through the two, wherever it falls; a direction is `None` unless the
    /// signs are opposite and nonzero, since `ox/(ox−oy)` then places
    /// nothing between the ends and a direction past an end is
    /// extrapolated.
    fn meet(self, w: Self, x: (T, Sign), y: (T, Sign)) -> Option<Self>;

    /// **Where the line through `self` and `w` meets the plane, wherever
    /// it falls**, `ox` and `oy` the two ends' offsets: a point,
    /// extrapolated past an end where the two are not decided apart. Read
    /// by one reader alone, `rest::crosses`, and only to clear its in-band
    /// note: what it claims is that where the piece can meet the plane at
    /// all, it meets it outside the face, so a placement decidedly
    /// [`super::Place::Outside`] clears the note and no other placement
    /// decides anything. Where one end is decided and the other in band
    /// the point lies within the in-band end's offset of it, and that
    /// claim stands. Where both ends are in band it is a point of no
    /// particular standing (its quotient divides two in-band offsets), and
    /// the claim is not obviously covered: both pictures read it so; it
    /// is filed on the unit's track.
    fn meet_to_clear(self, w: Self, ox: T, oy: T) -> Option<Self>;

    /// A parity arc's two references off the wedge `(self, b)`, for the
    /// probe `q` ([`ArcReach::reference`]): its centroid's, then its
    /// rays' bisector's.
    fn references(self, b: Self, p: Point3<T>, q: Self, arc: ArcReach) -> [Option<Self>; 2];

    /// **A parity arc's reference `self`, on sheet `on`, as the arc's
    /// crossing of sheet `s` reads it**: no farther out than the least any
    /// bound of either runs. Two sheets a corner ties lie within the band of
    /// each other as far as both run, and part past it farther out, where
    /// neither is. A reference read there, at the probe's distance, would
    /// find between them a wedge of material, or a gap, that no solid holds.
    /// Which way the arc leaves is one at every extent, so where it crosses
    /// `s` does not move.
    ///
    /// A link of points is read in its ball, inside every sheet's reach
    /// ([`PointBall`]), so its reference stays where it is.
    fn as_far_as(self, on: &Sector<T, Self>, s: &Sector<T, Self>) -> Self;

    /// The probe `w` carried as a parity arc's end for the probe `q`.
    fn carried(self, p: Point3<T>, q: Self, arc: ArcReach) -> Self;

    /// That the arc from `self` to `w` reads ([`ArcReach::clears_as`]).
    fn clears(self, p: Point3<T>, w: Self, arc: ArcReach, rd: Self::On)
    -> Result<(), Unsettled<T>>;
}

/// **A link of points' ball** ([`Pictured::Ball`]).
#[derive(Clone, Copy, Debug)]
pub struct PointBall<T> {
    /// The farthest wedge point from `p`.
    pub(crate) reach: geom_core::Lever<T>,
    /// The radius of the ball about `p` the link's wedges fill: the
    /// least distance from `p` to a wedge's far side, or to a cleared
    /// sector's edge of the face ([`super::LinkFace::clear`]). Inside it
    /// each of the link's faces covers its whole sector; a face of the
    /// solid that reaches into the ball without being tied to the point
    /// is not in the link, and is the backstop's to answer for (its
    /// material probe and findings).
    pub(crate) ball: T,
}

impl<T: Decide> Picture<T> for Point3<T> {
    type On = Reading<T>;

    const REACHES: &'static [ArcReach] = &[ArcReach::Near, ArcReach::Out];

    fn ball_of(
        p: Point3<T>,
        wedges: impl Iterator<Item = (Self, Self)> + Clone,
        clear: impl Iterator<Item = T>,
    ) -> PointBall<T> {
        let reach = wedges
            .clone()
            .flat_map(|(a, b)| [a, b])
            .map(|q| geom_brep::ExtentBall::point(q).lever_from(p))
            .fold(
                geom_brep::ExtentBall::point(p).lever(),
                geom_core::Lever::max,
            );
        // No wedge fills no ball; a cleared sector's poison stays poison.
        let near = wedges
            .map(|(a, b)| super::to_segment(p, (a, b)))
            .reduce(T::min)
            .unwrap_or_else(T::zero);
        PointBall {
            reach,
            ball: clear.fold(near, T::min),
        }
    }

    fn near(ball: PointBall<T>, p: Point3<T>, q: Self) -> Option<Self> {
        Some(within(p, q, ball.ball))
    }

    fn side(self, p: Point3<T>, s: &Sector<T, Self>, rd: Reading<T>) -> Result<Sign, Unsettled<T>> {
        metric::settle_as(LinkRead::Plane, Distance::of(self, p, s.outward), rd).map_err(Into::into)
    }

    fn turn(self, p: Point3<T>, m: Vec3<T>, x: Self, rd: Reading<T>) -> Result<Sign, Unsettled<T>> {
        wedge_settle(p, m, self, x, rd)
    }

    fn turn_zero(self, p: Point3<T>, m: Vec3<T>, x: Self, rd: Reading<T>) -> Unsettled<T> {
        Unsettled::Zero(LinkRead::Wedge, wedge_distance(p, m, self, x, rd))
    }

    fn ahead(self, p: Point3<T>, x: Self, rd: Reading<T>) -> Result<Sign, Unsettled<T>> {
        ahead_settle(p, self, x, rd)
    }

    fn ahead_zero(self, p: Point3<T>, x: Self, rd: Reading<T>) -> Unsettled<T> {
        Unsettled::Zero(LinkRead::Ahead, ahead_distance(p, self, x, rd))
    }

    fn side_along(self, p: Point3<T>, m: Vec3<T>, x: Self, rd: Reading<T>) -> Option<Sign> {
        metric::sign_over(
            LinkRead::Plane,
            Distance::of(within(p, x, (self - p).norm()), p, m),
            rd,
        )
    }

    fn offset(self, p: Point3<T>, n: Vec3<T>) -> T {
        n.dot(self - p)
    }

    fn cut(self, p: Point3<T>, m: Vec3<T>, wedge: (Self, Self)) -> Option<Self> {
        Some(super::ray_meets(p, m, self, wedge))
    }

    fn against_plane(self, _: Point3<T>, _: &Sector<T, Self>, rd: Reading<T>) -> Reading<T> {
        rd
    }

    fn between(self, w: Self, t: T) -> Option<Self> {
        Some(self + (w - self) * t)
    }

    fn mid(self, w: Self) -> Option<Self> {
        Some(Point3::mid(self, w))
    }

    fn meet(self, w: Self, (ox, _): (T, Sign), (oy, _): (T, Sign)) -> Option<Self> {
        Some(on_plane(self, w, ox, oy))
    }

    fn meet_to_clear(self, w: Self, ox: T, oy: T) -> Option<Self> {
        Some(on_plane(self, w, ox, oy))
    }

    fn references(self, b: Self, p: Point3<T>, q: Self, arc: ArcReach) -> [Option<Self>; 2] {
        let ray = (self - p).norm().min((b - p).norm());
        [
            (self - p) + (b - p),
            (self - p).normalize() + (b - p).normalize(),
        ]
        .map(|c| Some(arc.reference(p, q, c, ray)))
    }

    fn as_far_as(self, _: &Sector<T, Self>, _: &Sector<T, Self>) -> Self {
        self
    }

    fn carried(self, p: Point3<T>, q: Self, arc: ArcReach) -> Self {
        arc.reference(p, q, self - p, (self - p).norm())
    }

    fn clears(
        self,
        p: Point3<T>,
        w: Self,
        arc: ArcReach,
        rd: Reading<T>,
    ) -> Result<(), Unsettled<T>> {
        arc.clears_as(p, self, w, rd)
    }
}

impl<T: geom_core::Real> Pictured<T> for Dir<T> {
    type Ball = ();
}

/// **A cone of directions** ([`Dir`]): each reading is decided with every
/// reach it is set by at its bound from below together and from above
/// together ([`metric::settle_at_sides`]); a plane side at the direction's
/// own extent, a turn or a lead at the lesser of its two operands'. A cut,
/// a probe and a parity reference are drawn as the point picture draws
/// its points:
/// a cut stands at its wedge's far side along the cutting ray, a probe on
/// the chord between two ends' far points (read from below, so its
/// direction is fixed once), a reference at the wedge's far points' sum
/// and its rays' unit bisector, each read over the far side along it.
/// Offsets that place a meet are the far points' from below, in metres,
/// as the point picture's.
///
/// Every reading takes its two operands as if they left one point. On a
/// reading by apexes ([`ConeReading::ByApexes`]) each charges the distance
/// between the points they do leave ([`Dir::apart`]), a crossing's from
/// the farther of its arc's two ends.
///
/// A plane side is read at the direction's own extent, however short the
/// sector's rays are. The charge makes its sign the ray's true one at that
/// extent, against the sector's plane; at the end of a shorter partner's
/// face, where both still run, it can be off by up to the one offset
/// between the two points, and a curved edge or face stands off its ray or
/// plane by what no charge here holds.
impl<T: Decide> Picture<T> for Dir<T> {
    type On = ConeReading<T>;

    const REACHES: &'static [ArcReach] = &[ArcReach::Near, ArcReach::Out];

    fn ball_of(
        _: Point3<T>,
        _: impl Iterator<Item = (Self, Self)> + Clone,
        _: impl Iterator<Item = T>,
    ) {
    }

    fn near((): (), _: Point3<T>, _: Self) -> Option<Self> {
        None
    }

    /// At the direction's own extent: a plane carries no arm, and the
    /// base read its point at the point's own distance.
    fn side(
        self,
        p: Point3<T>,
        s: &Sector<T, Self>,
        rd: ConeReading<T>,
    ) -> Result<Sign, Unsettled<T>> {
        let rd = self.against_plane(p, s, rd);
        Dir::side(
            self,
            (LinkRead::Plane, LinkRead::PlaneStraddle),
            s.outward,
            rd,
        )
        .map_err(Into::into)
    }

    /// At the lesser of the two extents, the stretch both run, as the
    /// base drew the farther point in to the nearer's distance.
    fn turn(
        self,
        _: Point3<T>,
        m: Vec3<T>,
        x: Self,
        rd: ConeReading<T>,
    ) -> Result<Sign, Unsettled<T>> {
        let rd = rd.over(self.apart(x));
        Dir::turn(self, (LinkRead::Wedge, LinkRead::WedgeStraddle), m, x, rd).map_err(Into::into)
    }

    fn turn_zero(self, _: Point3<T>, m: Vec3<T>, x: Self, _: ConeReading<T>) -> Unsettled<T> {
        let across = m.cross(self.unit().get());
        Unsettled::Zero(
            LinkRead::Wedge,
            Distance::of_dirs(self, across, x, geom_brep::LeverSide::Above),
        )
    }

    /// At the lesser of the two extents, as [`Picture::turn`].
    fn ahead(self, _: Point3<T>, x: Self, rd: ConeReading<T>) -> Result<Sign, Unsettled<T>> {
        let rd = rd.over(self.apart(x));
        Dir::ahead(self, (LinkRead::Ahead, LinkRead::AheadStraddle), x, rd).map_err(Into::into)
    }

    fn ahead_zero(self, _: Point3<T>, x: Self, _: ConeReading<T>) -> Unsettled<T> {
        Unsettled::Zero(
            LinkRead::Ahead,
            Distance::of_dirs(self, self.unit().get(), x, geom_brep::LeverSide::Above),
        )
    }

    /// `x` against the plane of normal `m` through the line of `self`, at
    /// the lesser of the two extents, as [`Picture::turn`]. A gathered
    /// cone reads it in a debug build alone, where [`super::Cone::closes`]
    /// checks that it closes.
    fn side_along(self, _: Point3<T>, m: Vec3<T>, x: Self, rd: ConeReading<T>) -> Option<Sign> {
        let rd = rd.over(self.apart(x));
        Dir::against(self, (LinkRead::Plane, LinkRead::PlaneStraddle), m, x, rd).ok()
    }

    fn against_plane(self, p: Point3<T>, s: &Sector<T, Self>, rd: ConeReading<T>) -> Reading<T> {
        rd.over(self.leaves().from(s.apex - p))
    }

    /// The far point's offset from below, in metres, as the point
    /// picture's.
    fn offset(self, _: Point3<T>, n: Vec3<T>) -> T {
        Distance::of_dir(self, n, geom_brep::LeverSide::Below).metres_of()
    }

    /// A cut stands at the wedge's far side along the cutting ray: its
    /// unit `r̂ = α·â + β·b̂` in the wedge's plane, the wedge's own rays
    /// weighted so; the cutting ray's reach does not enter. Its caller
    /// (`Link::pieces`) has decided the ray strictly inside the wedge, so
    /// `α` and `β` are positive; where rounding leaves one about zero, the
    /// other carries the sum and the cut has its extent still
    /// ([`Dir::drawn`]).
    fn cut(self, _: Point3<T>, m: Vec3<T>, (a, b): (Self, Self)) -> Option<Self> {
        let (r, ua, ub) = (self.unit().get(), a.unit().get(), b.unit().get());
        let d = ua.cross(ub).dot(m);
        let alpha = r.cross(ub).dot(m) / d;
        let beta = ua.cross(r).dot(m) / d;
        Dir::drawn(a, alpha / a.sum_norm(), b, beta / b.sum_norm())
    }

    /// The probe on the chord between the two ends' far points from
    /// below, `(1 − t)·P₀ + t·P₁`.
    fn between(self, w: Self, t: T) -> Option<Self> {
        let below = geom_brep::LeverSide::Below;
        Dir::drawn(
            self,
            (T::one() - t) / self.spread(below),
            w,
            t / w.spread(below),
        )
    }

    fn mid(self, w: Self) -> Option<Self> {
        self.between(w, T::from_f64(0.5))
    }

    fn meet(self, w: Self, (ox, sx): (T, Sign), (oy, sy): (T, Sign)) -> Option<Self> {
        if opposite(sx, sy) {
            self.meet_to_clear(w, ox, oy)
        } else {
            None
        }
    }

    /// The chord's point at `ox/(ox − oy)`, past an end where it falls
    /// there, as the point picture's. Past an end one weight is negative, so
    /// the sum `Σ(wᵢ / lᵢ)` is bounded with that end's reach the other way
    /// round; where it can vanish or change sign the point has no extent
    /// and `None` keeps the note ([`Dir::drawn`]).
    fn meet_to_clear(self, w: Self, ox: T, oy: T) -> Option<Self> {
        self.between(w, ox / (ox - oy))
    }

    /// The base's two: the far points' sum, and the rays' unit bisector,
    /// each at the probe's extent ([`ArcReach::Near`]) or out at the
    /// greater of that and the wedge's shorter ray's
    /// ([`ArcReach::Out`]), as the point picture carries its references.
    /// The probe's extent, used by a reference leaving another point,
    /// widens by the distance between the two ([`Dir::extent_at`]).
    fn references(self, b: Self, _: Point3<T>, q: Self, arc: ArcReach) -> [Option<Self>; 2] {
        let centroid = self.mid(b);
        let bisector = Dir::drawn(self, T::one() / self.sum_norm(), b, T::one() / b.sum_norm());
        let ray = self.arm().min(b.arm());
        [centroid, bisector].map(|c| {
            c.map(|c| {
                c.at_extent(arc_extent(
                    arc,
                    if matches!(super::review_fault(), 7 | 17) {
                        q.arm()
                    } else {
                        q.extent_at(c)
                    },
                    ray,
                ))
            })
        })
    }

    fn as_far_as(self, on: &Sector<T, Self>, s: &Sector<T, Self>) -> Self {
        let f = super::review_fault();
        if f == 1 || f == 17 || f == 20 {
            return self;
        }
        if f == 21 || f == 22 {
            let m = s.outward;
            let own = self.gauge().map_or(self.arm(), |g| g.min(self.arm()));
            let far = s
                .wedges
                .iter()
                .filter_map(|&(a, b)| {
                    let (r, ua, ub) = (self.unit().get(), a.unit().get(), b.unit().get());
                    let d = ua.cross(ub).dot(m);
                    let alpha = r.cross(ub).dot(m) / d;
                    let beta = ua.cross(r).dot(m) / d;
                    if !(geom_core::structure_ascends(T::zero(), alpha)
                        && geom_core::structure_ascends(T::zero(), beta))
                    {
                        return None;
                    }
                    Some(Dir::drawn(a, alpha / a.sum_norm(), b, beta / b.sum_norm())?.arm())
                })
                .fold(own, geom_brep::LeverBounds::min);
            return self.at_extent(far);
        }
        if f == 8 {
            // A sketch: the reference's own wedge's far side along it.
            let far = on
                .wedges
                .iter()
                .filter_map(|&(a, b)| {
                    let bisector =
                        Dir::drawn(a, T::one() / a.sum_norm(), b, T::one() / b.sum_norm());
                    Some(a.mid(b)?.arm().min(bisector?.arm()))
                })
                .fold(self.arm(), geom_brep::LeverBounds::min);
            return self.at_extent(far);
        }
        let sheets = match f {
            2 => vec![on],
            3 => vec![s],
            _ => vec![on, s],
        };
        let reach = sheets
            .into_iter()
            .flat_map(|sheet| &sheet.wedges)
            .flat_map(|&(a, b)| [a, b])
            .map(|ray| {
                if f == 6 {
                    ray.arm()
                } else {
                    ray.extent_at(self)
                }
            })
            .fold(self.arm(), geom_brep::LeverBounds::min);
        self.at_extent(reach)
    }

    /// The end `self` at the probe's extent ([`ArcReach::Near`]) or out at
    /// the greater of that and its own ([`ArcReach::Out`]), as the point
    /// picture carries an end; the probe's widened as
    /// [`Picture::references`]'.
    fn carried(self, _: Point3<T>, q: Self, arc: ArcReach) -> Self {
        self.at_extent(arc_extent(
            arc,
            if super::review_fault() == 9 {
                q.arm()
            } else {
                q.extent_at(self)
            },
            self.arm(),
        ))
    }

    /// The chord between the two ends' far points, each end at its own
    /// extent and the chord read at each bound, as the point picture reads
    /// the segment between its two points.
    ///
    /// Read at both bounds, the clearance is decided by its bound from
    /// below alone, and no row can tell the two apart: the chord's
    /// distance from the point does not fall as either far point moves out
    /// along its ray ([`Distance::of_chord`]), so the reading from above is
    /// never less than the one from below, and only a decided `Positive`
    /// passes. A `Positive` from below is then a `Positive` from above; a
    /// `Zero` or an in-band reading from below fails under either (as a
    /// straddle or as a `Zero`, both refusals). Reading from below at both
    /// sides is an equivalent mutant of this site, argued here rather than
    /// rowed.
    fn clears(
        self,
        _: Point3<T>,
        w: Self,
        arc: ArcReach,
        rd: ConeReading<T>,
    ) -> Result<(), Unsettled<T>> {
        let name = arc.name();
        let rd = rd.over(self.apart(w));
        let d = metric::settle_at_sides(
            (name, LinkRead::ArcStraddle),
            &[self.spreads(), w.spreads()],
            |side| (Distance::of_chord(self, w, side), rd),
        )?;
        match d.sign {
            Sign::Positive => Ok(()),
            _ => Err(Unsettled::Zero(
                name,
                Distance::of_chord(self, w, geom_brep::LeverSide::Above),
            )),
        }
    }
}

/// Whether two decided signs are opposite and neither is zero: the one case
/// in which [`Picture::meet`] places a direction between its ends.
fn opposite(a: Sign, b: Sign) -> bool {
    matches!(
        (a, b),
        (Sign::Positive, Sign::Negative) | (Sign::Negative, Sign::Positive)
    )
}

/// **The extent a parity arc's far end is read at** ([`ArcReach`]): the
/// probe's, `q`, or out at the greater of that and `ray`, the end's own
/// reach, as [`ArcReach::reference`] places a point.
fn arc_extent<T: Decide>(
    arc: ArcReach,
    q: geom_brep::LeverBounds<T>,
    ray: geom_brep::LeverBounds<T>,
) -> geom_brep::LeverBounds<T> {
    match arc {
        ArcReach::Near => q,
        ArcReach::Out => q.max(ray),
    }
}
