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
    ArcReach, Decide, Distance, LINK_AHEAD, LINK_PLANE, LINK_WEDGE, Point3, Reading, Sign,
    Unsettled, Vec3, ahead_distance, ahead_settle, metric, on_plane, wedge_distance, wedge_settle,
    within,
};

/// **A ray or a probe of a cone, as its picture reads it**: every act a
/// cone's readers take on one, about the cone's point `p`.
pub(crate) trait Picture<T: Decide>: Copy + core::fmt::Debug {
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

    /// The probe a fraction `t` of the way from `self` to `w`.
    fn between(self, w: Self, t: T) -> Self;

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

impl<T: Decide> Picture<T> for Point3<T> {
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

    fn between(self, w: Self, t: T) -> Self {
        self + (w - self) * t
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
