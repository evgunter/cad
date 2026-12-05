//! **What a cone's rays and probes are: its picture.** A link of real
//! points ([`super::FaceSector::of_face`], [`super::FaceSector::cleared`],
//! the chord reading) and the Boolean's gathered cone hold points, each
//! ray fixed by its point at its reach, and every length read off them
//! is geometry. A cone of directions holds unit directions and their
//! arms ([`super::Dir`]), and nothing in it is a direction times a lever.
//! The cone's readers ([`super::Sector::place`], [`super::Cone::reads_given`],
//! [`super::Cone::crossing`], [`super::Cone::winds`], …) are written once
//! over these primitives; each picture supplies them.

use super::{
    ArcReach, Decide, Dir, Distance, LINK_AHEAD, LINK_PLANE, LINK_WEDGE, Point3, Reading, Sign,
    Unsettled, Vec3, ahead_distance, ahead_settle, metric, on_plane, wedge_distance, wedge_settle,
    within,
};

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
    /// The ball the wedges `wedges` about `p` fill, inside each face's
    /// `clear` radius where it has one.
    fn ball_of(
        p: Point3<T>,
        wedges: impl Iterator<Item = (Self, Self)> + Clone,
        clear: impl Iterator<Item = T>,
    ) -> Self::Ball;

    /// The ball of a link of no sector.
    fn point_ball(p: Point3<T>) -> Self::Ball;

    /// **`q` drawn into the ball**, where the picture confirms a reading
    /// there; `None` where it has no ball to confirm in.
    fn near(ball: Self::Ball, p: Point3<T>, q: Self) -> Option<Self>;

    /// `self`'s side of the plane through `p` of unit normal `n`.
    fn side(self, p: Point3<T>, n: Vec3<T>, rd: Reading<T>) -> Result<Sign, Unsettled<T>>;

    /// `x`'s side of the ray along `self` from `p`, in the plane of unit
    /// normal `m`: Positive to its left about `m`.
    fn turn(self, p: Point3<T>, m: Vec3<T>, x: Self, rd: Reading<T>) -> Result<Sign, Unsettled<T>>;

    /// The refusal of [`Picture::turn`] read Zero where only a side would do.
    fn turn_zero(self, p: Point3<T>, m: Vec3<T>, x: Self, rd: Reading<T>) -> Unsettled<T>;

    /// Whether `x` lies ahead along the ray along `self` from `p`.
    fn ahead(self, p: Point3<T>, x: Self, rd: Reading<T>) -> Result<Sign, Unsettled<T>>;

    /// The refusal of [`Picture::ahead`] read Zero where only a side would do.
    fn ahead_zero(self, p: Point3<T>, x: Self, rd: Reading<T>) -> Unsettled<T>;

    /// `x`'s side of the plane through `p` of unit normal `m`, read over
    /// the stretch the ray along `self` runs ([`super::Cone::closes`]).
    fn side_along(self, p: Point3<T>, m: Vec3<T>, x: Self, rd: Reading<T>) -> Option<Sign>;

    /// `self`'s signed offset from the plane through `p` of unit normal
    /// `n`, in the picture's own measure.
    fn offset(self, p: Point3<T>, n: Vec3<T>) -> T;

    /// **Where the ray along `self` cuts the wedge `(a, b)`** in the plane
    /// of unit normal `m` ([`super::Link::pieces`]): a point of its far
    /// side, or the direction itself, drawn between the wedge's rays.
    fn cut(self, p: Point3<T>, m: Vec3<T>, wedge: (Self, Self)) -> Self;

    /// **`self`'s distance off a plane outside its sector, as the
    /// widened stretch of a parity arc reads it** ([`super::Cone::against`]):
    /// `|offset|` with the slack added, in the picture's own measure.
    fn off_reach(self, p: Point3<T>, n: Vec3<T>, slack: T) -> T;

    /// **A length in metres, in the picture's own measure along the arc
    /// from `self` to `w`** ([`super::Cone::crossing`]'s widened
    /// stretch): itself for points; over the arc's arm from below for
    /// directions, which widens the stretch the most.
    fn zero_over(self, w: Self, metres: T) -> T;

    /// The probe a fraction `t` of the way from `self` to `w`.
    fn between(self, w: Self, t: T) -> Self;

    /// The probe midway from `self` to `w`.
    fn mid(self, w: Self) -> Self;

    /// Where a quantity affine from `self` to `w`, `ox` at `self` and
    /// `oy` at `w`, vanishes ([`on_plane`]).
    fn meet(self, w: Self, ox: T, oy: T) -> Self;

    /// A parity arc's two references off the wedge `(self, b)`, for the
    /// probe `q` ([`ArcReach::reference`]): its centroid's, then its
    /// rays' bisector's.
    fn references(self, b: Self, p: Point3<T>, q: Self, arc: ArcReach) -> [Self; 2];

    /// The probe `w` carried as a parity arc's end for the probe `q`.
    fn carried(self, p: Point3<T>, q: Self, arc: ArcReach) -> Self;

    /// That the arc from `self` to `w` reads ([`ArcReach::clears_as`]).
    fn clears(
        self,
        p: Point3<T>,
        w: Self,
        arc: ArcReach,
        rd: Reading<T>,
    ) -> Result<(), Unsettled<T>>;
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

    fn point_ball(p: Point3<T>) -> PointBall<T> {
        PointBall {
            reach: geom_brep::ExtentBall::point(p).lever(),
            ball: T::zero(),
        }
    }

    fn near(ball: PointBall<T>, p: Point3<T>, q: Self) -> Option<Self> {
        Some(within(p, q, ball.ball))
    }

    fn side(self, p: Point3<T>, n: Vec3<T>, rd: Reading<T>) -> Result<Sign, Unsettled<T>> {
        metric::settle_as(LINK_PLANE, Distance::of(self, p, n), rd).map_err(Into::into)
    }

    fn turn(self, p: Point3<T>, m: Vec3<T>, x: Self, rd: Reading<T>) -> Result<Sign, Unsettled<T>> {
        wedge_settle(p, m, self, x, rd)
    }

    fn turn_zero(self, p: Point3<T>, m: Vec3<T>, x: Self, rd: Reading<T>) -> Unsettled<T> {
        Unsettled::Zero(LINK_WEDGE, wedge_distance(p, m, self, x, rd))
    }

    fn ahead(self, p: Point3<T>, x: Self, rd: Reading<T>) -> Result<Sign, Unsettled<T>> {
        ahead_settle(p, self, x, rd)
    }

    fn ahead_zero(self, p: Point3<T>, x: Self, rd: Reading<T>) -> Unsettled<T> {
        Unsettled::Zero(LINK_AHEAD, ahead_distance(p, self, x, rd))
    }

    fn side_along(self, p: Point3<T>, m: Vec3<T>, x: Self, rd: Reading<T>) -> Option<Sign> {
        metric::sign_over(
            LINK_PLANE,
            Distance::of(within(p, x, (self - p).norm()), p, m),
            rd,
        )
    }

    fn offset(self, p: Point3<T>, n: Vec3<T>) -> T {
        n.dot(self - p)
    }

    fn cut(self, p: Point3<T>, m: Vec3<T>, wedge: (Self, Self)) -> Self {
        super::ray_meets(p, m, self, wedge)
    }

    fn off_reach(self, p: Point3<T>, n: Vec3<T>, slack: T) -> T {
        self.offset(p, n).abs() + slack
    }

    fn zero_over(self, _: Self, metres: T) -> T {
        metres
    }

    fn between(self, w: Self, t: T) -> Self {
        self + (w - self) * t
    }

    fn mid(self, w: Self) -> Self {
        Point3::mid(self, w)
    }

    fn meet(self, w: Self, ox: T, oy: T) -> Self {
        on_plane(self, w, ox, oy)
    }

    fn references(self, b: Self, p: Point3<T>, q: Self, arc: ArcReach) -> [Self; 2] {
        let ray = (self - p).norm().min((b - p).norm());
        [
            (self - p) + (b - p),
            (self - p).normalize() + (b - p).normalize(),
        ]
        .map(|c| arc.reference(p, q, c, ray))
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

/// The K rows a cone of directions' two bounds straddle under.
const LINK_PLANE_STRADDLE: &str = "link_plane_straddle";
const LINK_WEDGE_STRADDLE: &str = "link_wedge_straddle";
const LINK_AHEAD_STRADDLE: &str = "link_ahead_straddle";
const LINK_ARC_STRADDLE: &str = "link_arc_straddle";

/// **A cone of directions**: every reading an arm times a quantity of
/// unit vectors at the lesser of its operands' arms, decided at both
/// bounds of it ([`metric::settle_at_arm`]); a probe drawn between two
/// is their unit sum's direction at the lesser arm ([`Dir::drawn`]);
/// nothing is a direction times a lever. Its readings are about the
/// cone's point `p`: a sector standing on its own apex off `p` is read
/// over the reading's slack, as every link's is.
impl<T: Decide> Picture<T> for Dir<T> {
    fn ball_of(
        _: Point3<T>,
        _: impl Iterator<Item = (Self, Self)> + Clone,
        _: impl Iterator<Item = T>,
    ) {
    }

    fn point_ball(_: Point3<T>) {}

    fn near((): (), _: Point3<T>, _: Self) -> Option<Self> {
        None
    }

    fn side(self, _: Point3<T>, n: Vec3<T>, rd: Reading<T>) -> Result<Sign, Unsettled<T>> {
        Dir::side(self, (LINK_PLANE, LINK_PLANE_STRADDLE), n, rd).map_err(Into::into)
    }

    fn turn(self, _: Point3<T>, m: Vec3<T>, x: Self, rd: Reading<T>) -> Result<Sign, Unsettled<T>> {
        Dir::turn(self, (LINK_WEDGE, LINK_WEDGE_STRADDLE), m, x, rd).map_err(Into::into)
    }

    fn turn_zero(self, _: Point3<T>, m: Vec3<T>, x: Self, _: Reading<T>) -> Unsettled<T> {
        let arm = self.arm().min(x.arm()).above();
        let left = m.cross(self.unit().get());
        Unsettled::Zero(
            LINK_WEDGE,
            Distance::departure(metric::Departure::Rise(x.unit().get()), left, arm),
        )
    }

    fn ahead(self, _: Point3<T>, x: Self, rd: Reading<T>) -> Result<Sign, Unsettled<T>> {
        Dir::ahead(self, (LINK_AHEAD, LINK_AHEAD_STRADDLE), x, rd).map_err(Into::into)
    }

    fn ahead_zero(self, _: Point3<T>, x: Self, _: Reading<T>) -> Unsettled<T> {
        let arm = self.arm().min(x.arm()).above();
        Unsettled::Zero(
            LINK_AHEAD,
            Distance::departure(
                metric::Departure::Rise(x.unit().get()),
                self.unit().get(),
                arm,
            ),
        )
    }

    fn side_along(self, _: Point3<T>, m: Vec3<T>, x: Self, rd: Reading<T>) -> Option<Sign> {
        metric::settle_at_arm(
            (LINK_PLANE, LINK_PLANE_STRADDLE),
            self.arm().min(x.arm()),
            |l| Distance::departure(metric::Departure::Rise(x.unit().get()), m, l),
            rd,
        )
        .ok()
        .map(|d| d.sign)
    }

    fn offset(self, _: Point3<T>, n: Vec3<T>) -> T {
        n.dot(self.unit().get())
    }

    fn cut(self, _: Point3<T>, _: Vec3<T>, (a, b): (Self, Self)) -> Self {
        Dir::drawn(self.unit(), Dir::drawn(self.unit(), a, b), self)
    }

    fn off_reach(self, p: Point3<T>, n: Vec3<T>, slack: T) -> T {
        self.offset(p, n).abs() + slack / self.arm().below().length()
    }

    fn zero_over(self, w: Self, metres: T) -> T {
        metres / self.arm().min(w.arm()).below().length()
    }

    fn between(self, w: Self, t: T) -> Self {
        let (q, x) = (self.unit().get(), w.unit().get());
        Dir::drawn(geom_core::UnitVec3::squared(q + (x - q) * t), self, w)
    }

    fn mid(self, w: Self) -> Self {
        Dir::drawn(
            geom_core::UnitVec3::squared(self.unit().get() + w.unit().get()),
            self,
            w,
        )
    }

    fn meet(self, w: Self, ox: T, oy: T) -> Self {
        self.between(w, ox / (ox - oy))
    }

    fn references(self, b: Self, _: Point3<T>, _: Self, _: ArcReach) -> [Self; 2] {
        // A wedge's centroid and its rays' bisector are one direction
        // here: the unit sum of its two rays.
        let c = self.mid(b);
        [c, c]
    }

    fn carried(self, _: Point3<T>, _: Self, _: ArcReach) -> Self {
        self
    }

    fn clears(
        self,
        _: Point3<T>,
        w: Self,
        arc: ArcReach,
        rd: Reading<T>,
    ) -> Result<(), Unsettled<T>> {
        let name = arc.name();
        let d = metric::settle_at_arm(
            (name, LINK_ARC_STRADDLE),
            self.arm().min(w.arm()),
            |l| Distance::chord_clearance(self.unit(), w.unit(), l),
            rd,
        )?;
        match d.sign {
            Sign::Positive => Ok(()),
            _ => Err(Unsettled::Zero(
                name,
                Distance::chord_clearance(self.unit(), w.unit(), self.arm().min(w.arm()).above()),
            )),
        }
    }
}
