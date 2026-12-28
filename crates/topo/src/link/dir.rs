//! **A direction of a cone of directions** ([`Dir`]) and its readings.

use super::*;

/// **A direction of a cone of directions**: a direction out of the
/// cone's point and the extent it is read over, known from below and
/// from above. A bound's is its departure's (its edge's direction and
/// reach from the vertex, [`crate::star::Departure`]). A direction drawn
/// in a wedge (a cut, a probe, a reference, a nappe's axis among its
/// rulings) is a weighted sum of rays `v = Σ wᵢ·ûᵢ`, read over the wedge's
/// far side along it, `|v| / Σ(wᵢ / lᵢ)` ([`geom_brep::Spread`]): the
/// base's point on the segment joining the rays' far points, as an
/// extent, so no reader chooses an arm. It is held as that sum and the
/// sum `Σ(wᵢ / lᵢ)` bounded from both sides, both linear in the weights,
/// so drawing among drawn directions needs no list of rays. A half or
/// whole tangent plane's directions are read at the face's reach
/// ([`Dir::at`]); a corner past half a turn reads its turned rays at
/// the lesser of its bounds ([`Dir::corner_turned`]). It holds no point but
/// a line edge's far vertex, which one reader takes (`rest::on_carrier`);
/// every reading of it is decided at both bounds of its reaches together
/// ([`metric::settle_at_sides`]).
///
/// It carries where its rays leave ([`Leaves`]), as offsets from the
/// cone's point. Two things of a gathered cone read against each other
/// are read as if both left one point, so a decision between them charges
/// the distance between the points they leave, and an extent read at one
/// of the points and used at another widens by it ([`Dir::extent_at`]).
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub(crate) struct Dir<T: Real> {
    /// `Σ wᵢ·ûᵢ`.
    v: Vec3<T>,
    /// `Σ(wᵢ / lᵢ)`, from both sides.
    spread: geom_brep::Spread<T>,
    /// The far side along `v`, from both sides: positive by construction
    /// ([`geom_brep::Spread::far_side`]). It is `|v| / spread` at each
    /// bound, written by the two places a `Dir` is made: [`Dir::at`]
    /// (a ray's reach itself, not re-divided) and [`Dir::drawn`]. Held
    /// beside the spread so a ray's extent is its reach exactly; the row
    /// `dir_rows::a_directions_extent_is_its_sum_over_its_spread_at_each_bound`
    /// holds the two together.
    extent: geom_brep::LeverBounds<T>,
    /// The vertex a line edge along this ray runs to ([`Dir::far`]).
    far: Option<Point3<T>>,
    /// Where its rays leave: the cone's point, but for a corner standing
    /// off it ([`Dir::leaving`]) and what is drawn from its rays.
    leaves: Leaves<T>,
    /// **How far its face runs along it**, a ray of a sector: what a sheet
    /// is there over ([`super::Sector::runs_along`]). Its extent, but for a
    /// corner's divider, which is read over a length its corner's edges give
    /// and which says nothing of the face's width: the face's own there, or
    /// `None` where that is not known ([`crate::bound_side`]).
    run: Option<geom_brep::LeverBounds<T>>,
    /// How far `v` can stand from the sum of the rays' true directions,
    /// in `v`'s own scale (`Σ |wᵢ|·eᵢ`, `eᵢ` a ray's error as a unit
    /// vector): `None` where every ray is known as the readings take it.
    /// A spline edge's ray has one ([`Dir::astray`]), and every reading
    /// charges it ([`metric::Reading::drifted`]).
    stray: Option<T>,
}

/// **Where a direction's rays leave**: the cone's point, a corner's own,
/// or, for a direction drawn between rays of two of these (a parity arc's
/// crossing), somewhere between the two. The weight it is drawn at is a
/// quotient of two offsets read at the band's scale, so what is charged is
/// the farther of the two and never the weight's own point.
///
/// Two directions are known to leave one point where they are of one
/// corner, or both of the cone's point: which corner a ray is of is
/// structure. Two corners whose points read alike are charged the distance
/// they read apart: nothing where one vertex is known exactly, and up to
/// its width where it is known to a box, though both be faces of it, which
/// over-charges.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub(crate) enum Leaves<T: Real> {
    /// The cone's point.
    Cone,
    /// The point of the face corner of this index (`Cone::gathered`'s
    /// order), at this offset from the cone's. A corner is one face's, so
    /// the corners of two faces at one vertex are two points here, the
    /// distance between them what the two offsets read.
    Corner(usize, Vec3<T>),
    /// Between the points at these two offsets.
    Between(Vec3<T>, Vec3<T>),
}

impl<T: Decide> Leaves<T> {
    /// The one point the rays leave, by its offset; `None` between two.
    fn point(self) -> Option<Vec3<T>> {
        match self {
            Self::Cone => Some(Vec3::zero()),
            Self::Corner(_, at) => Some(at),
            Self::Between(..) => None,
        }
    }

    /// The farthest a ray leaves from the point at offset `at`.
    pub(super) fn from(self, at: Vec3<T>) -> T {
        match self {
            Self::Cone => at.norm(),
            Self::Corner(_, a) => (a - at).norm(),
            Self::Between(a, b) => (a - at).norm().max((b - at).norm()),
        }
    }

    /// The farthest a ray of `self` leaves from one of `other`: nothing
    /// where the two are one point.
    fn apart(self, other: Self) -> T {
        if self.same(other) {
            return T::zero();
        }
        match other {
            Self::Cone => self.from(Vec3::zero()),
            Self::Corner(_, b) => self.from(b),
            Self::Between(b, c) => self.from(b).max(self.from(c)),
        }
    }

    /// Whether the two are one point: both the cone's, or one corner's.
    fn same(self, other: Self) -> bool {
        match (self, other) {
            (Self::Cone, Self::Cone) => true,
            (Self::Corner(i, _), Self::Corner(j, _)) => i == j,
            _ => false,
        }
    }

    /// Where a direction drawn between the two leaves.
    ///
    /// # Panics
    ///
    /// Where one is itself drawn between two points: three points have no
    /// place here, and no reader draws from a parity arc's crossing.
    fn between(self, other: Self) -> Self {
        if self.same(other) {
            return self;
        }
        match (self.point(), other.point()) {
            (Some(a), Some(b)) => Self::Between(a, b),
            _ => unreachable!("a direction is drawn from an arc's crossing"),
        }
    }
}

impl<T: Decide> Dir<T> {
    /// **The unit `u` over `reach`**, a ray of weight one, its far side its
    /// reach. The caller owes the extent the reading of it runs over, from
    /// below and from above: a face's reach from the point for a direction of
    /// its tangent plane, a curved edge's own to its end that way, the
    /// lobes' least for a nappe's ruling, or the extent of the ray it is read
    /// against.
    pub(crate) fn at(u: UnitVec3<T>, reach: geom_brep::LeverBounds<T>) -> Self {
        Self {
            v: u.get(),
            spread: geom_brep::Spread::of_reach(reach),
            extent: reach,
            far: None,
            leaves: Leaves::Cone,
            run: Some(reach),
            stray: None,
        }
    }

    /// **This ray, a ray of the cone's corner `k`, leaving the corner's
    /// point at offset `from` from the cone's**
    /// ([`super::Cone::gathered`]). Its extent is its own, read from there.
    pub(super) fn leaving(self, k: usize, from: Vec3<T>) -> Self {
        Self {
            leaves: Leaves::Corner(k, from),
            ..self
        }
    }

    /// **This ray, its unit direction known within `error`** of the true
    /// one, as a distance between unit vectors (`census::ground`).
    pub(crate) fn astray(self, error: Option<T>) -> Self {
        Self {
            stray: error.map(|e| e * self.v.norm()),
            ..self
        }
    }

    /// **How far its unit direction can stand from the true one**: a
    /// vector within `s` of `v` has a unit within `2s/|v|` of `v`'s.
    pub(super) fn error(self) -> Option<T> {
        self.stray.map(|s| s * T::from_f64(2.0) / self.v.norm())
    }

    /// How far its far point can stand from the true one's, the reaches at
    /// `side`: what a plane side of it charges.
    pub(super) fn drift(self, side: geom_brep::LeverSide) -> Option<T> {
        self.stray.map(|s| s / self.spread.at(side))
    }

    /// Where its rays leave.
    pub(super) fn leaves(self) -> Leaves<T> {
        self.leaves
    }

    /// **The distance between the points `self` and `x` leave**, what a
    /// decision between the two charges: zero where they leave one point.
    pub(super) fn apart(self, x: Self) -> T {
        self.leaves.apart(x.leaves)
    }

    /// **This ray read from `from`, used as one leaving `at`**: its extent
    /// widened by the distance between the two
    /// ([`geom_brep::LeverBounds::widened`]), known from both sides whatever
    /// the two points read. It keeps no far vertex, the line's far point not
    /// lying along it from `at`. `boolean::sectors::line_fans` parts one solid's
    /// half-planes by the other's edge so.
    pub(crate) fn moved(self, from: Point3<T>, at: Point3<T>) -> Self {
        let moved = (from - at).norm();
        Self {
            run: self.run.map(|run| run.widened(moved)),
            ..Self::at(self.unit(), self.extent.widened(moved)).astray(self.error())
        }
    }

    /// **This direction's extent, used by one leaving where `x` does**:
    /// widened by the distance between the points the two leave
    /// ([`geom_brep::LeverBounds::widened`]), as it is where the two leave
    /// one point ([`Leaves`]).
    pub(super) fn extent_at(self, x: Self) -> geom_brep::LeverBounds<T> {
        if self.leaves.same(x.leaves) {
            self.extent
        } else {
            self.extent.widened(self.apart(x))
        }
    }

    /// **How far this ray's face runs along it** ([`Dir::run`]), used by a
    /// direction leaving where `x` does, widened as [`Dir::extent_at`]
    /// widens an extent.
    pub(super) fn run_at(self, x: Self) -> Option<geom_brep::LeverBounds<T>> {
        let run = self.run?;
        Some(if self.leaves.same(x.leaves) {
            run
        } else {
            run.widened(self.apart(x))
        })
    }

    /// **This ray over its face's run** ([`Dir::run`]), and as it stands where
    /// that is not known: what a reference on the face is drawn from.
    pub(super) fn on_its_face(self) -> Self {
        self.run.map_or(self, |run| self.at_extent(run))
    }

    /// **This direction at another extent**, leaving where it leaves: a
    /// parity arc's reference or far end at the probe's extent or out at
    /// its own ([`super::picture::Picture::carried`]).
    pub(super) fn at_extent(self, extent: geom_brep::LeverBounds<T>) -> Self {
        Self {
            leaves: self.leaves,
            ..Self::at(self.unit(), extent).astray(self.error())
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
            ..Self::at(d.dir(), d.reach().outside_the_arm())
        }
    }

    /// **A Boolean sector's bound leaving the vertex along `dir`**, as its
    /// support stands behind it (`boolean::sectors::BoolSector`): a line
    /// edge at its exact reach, its far vertex held; a curved edge at its
    /// reach from the vertex, from below and from above; a divider over the
    /// extent the walk drew it in (`star::walk::Divider`). Refuses with why
    /// for a divider that has none ([`crate::bound_side::NoReach`]).
    pub(crate) fn of_bound(
        dir: Vec3<T>,
        support: crate::bound_side::BoundSupport<T>,
    ) -> Result<Self, crate::bound_side::NoReach> {
        use crate::bound_side::BoundSupport;
        Ok(match support {
            BoundSupport::Chord { far, .. } => Self {
                far: Some(far),
                ..Self::at(
                    UnitVec3::along(dir),
                    geom_brep::LeverBounds::Exact(support.lever()),
                )
            },
            BoundSupport::Conic { reach, .. } => Self::at(UnitVec3::along(dir), reach),
            BoundSupport::Bisector { reach, run, .. } => Self {
                run,
                ..Self::at(UnitVec3::along(dir), reach.over()?)
            },
            BoundSupport::Extent(l) => {
                Self::at(UnitVec3::along(dir), geom_brep::LeverBounds::Exact(l))
            }
        })
    }

    /// **The ray opposite this ray**, at its extent: a line cone's
    /// half-plane, parted by the line, holds the line's two rays, the
    /// line's own bound and the one turned half a turn from it, which runs
    /// as far as the bound it mirrors (`boolean::sectors::line_fans`).
    /// For a ray, a bound of weight one: it keeps no far vertex and remakes
    /// its spread from its extent, so a drawn direction's sum is not kept.
    pub(crate) fn opposite(self) -> Self {
        Self {
            leaves: self.leaves,
            run: self.run,
            ..Self::at(self.unit().reversed(), self.extent).astray(self.error())
        }
    }

    /// **A corner's turned ray past half a turn** (`corner_fan`): the unit
    /// `u` at the lesser of the corner's two bounds' extents. Its open
    /// point is filed (`a-reflex-corners-turned-rays-read-at-the-lesser-bound`).
    /// It is exact whatever error the bounds carry: the fan may be cut at
    /// any ray between them, and this one is the cut chosen.
    pub(crate) fn corner_turned(u: UnitVec3<T>, d0: Self, d1: Self) -> Self {
        Self::at(u, d0.extent.min(d1.extent))
    }

    /// **A horn cycle's ray** (`second_order::thorns`): the unit `u` at the
    /// least extent of the cycle's horns' ends.
    pub(crate) fn cycle_ray(
        u: UnitVec3<T>,
        first: Self,
        ends: impl IntoIterator<Item = Self>,
    ) -> Self {
        let extent = ends
            .into_iter()
            .map(|d| d.extent)
            .fold(first.extent, geom_brep::LeverBounds::min);
        Self::at(u, extent)
    }

    /// **The weighted sum `a·wa + b·wb` of two directions' rays**, read
    /// over the far side of the wedge they span ([`Dir`]), each weight of
    /// either sign or zero ([`geom_brep::Spread::weighted`]). `None` where
    /// the result has no extent ([`geom_brep::Spread::far_side`]): a sum
    /// `Σ(wᵢ / lᵢ)` that can vanish or change sign (a point extrapolated
    /// past an end), or rays that cancel. Every reader but
    /// [`super::picture::Picture::meet_to_clear`] draws with weights of one
    /// sign that do not all vanish, where it is never `None`.
    pub(crate) fn drawn(a: Self, wa: T, b: Self, wb: T) -> Option<Self> {
        let spread = a.spread.weighted(wa).plus(b.spread.weighted(wb));
        let v = a.v * wa + b.v * wb;
        let extent = spread.far_side(v.norm())?;
        Some(Self {
            v,
            spread,
            extent,
            far: None,
            leaves: a.leaves.between(b.leaves),
            run: Some(extent),
            stray: match (a.stray, b.stray) {
                (None, None) => None,
                (x, y) => {
                    let of = |s: Option<T>, w: T| s.map_or(T::zero(), |s| s * w.abs());
                    Some(of(x, wa) + of(y, wb))
                }
            },
        })
    }

    /// The parts' weighted sum `v = Σ wᵢ·ûᵢ`.
    pub(super) fn sum(self) -> Vec3<T> {
        self.v
    }

    /// **`Σ(wᵢ / lᵢ)` at one side**: the far side's denominator.
    pub(super) fn spread(self, side: geom_brep::LeverSide) -> T {
        self.spread.at(side)
    }

    /// `Σ(wᵢ / lᵢ)` from both sides, for [`metric::settle_at_sides`].
    pub(super) fn spreads(self) -> geom_brep::Spread<T> {
        self.spread
    }

    /// The norm of the weighted sum: a drawn direction's weights over its
    /// unit are its parts' over this.
    pub(crate) fn sum_norm(self) -> T {
        self.v.norm()
    }

    /// The unit direction.
    pub(crate) fn unit(self) -> UnitVec3<T> {
        UnitVec3::along(self.v)
    }

    /// **The extent it is read over**, from below and from above: a
    /// bound's reach, or a drawn direction's far side ([`Dir`]).
    pub(crate) fn arm(self) -> geom_brep::LeverBounds<T> {
        self.extent
    }

    /// **The ray from the cone's point `base` to a line edge's vertex `far`**,
    /// one way along an edge the point lies inside, `far` held: its unit and
    /// its reach are the chord's own, both from the two points and neither the
    /// caller's to state. `None` where the chord has no reach.
    pub(crate) fn to_far(base: Point3<T>, far: Point3<T>) -> Option<Self> {
        use crate::bound_side::BoundSupport;
        Self::of_bound(
            UnitVec3::chord(far - base).0.get(),
            BoundSupport::Chord { base, far },
        )
        .ok()
    }

    /// **This ray as a line edge runs along it to its vertex `far`**: an
    /// edge that holds the cone's point inside it ([`Dir::at`]) leaves
    /// it both ways, each to its own vertex.
    pub(super) fn to_vertex(self, far: Point3<T>) -> Self {
        Self {
            far: Some(far),
            ..self
        }
    }

    /// The vertex a line edge along this ray runs to: the edge's other end
    /// where it leaves a corner, and one of its two where it holds the
    /// cone's point inside it. `None` along a curve, and for a direction no
    /// edge runs along.
    pub(crate) fn far(self) -> Option<Point3<T>> {
        self.far
    }

    /// **A row's direction stated at its length**: the unit along `v`
    /// at the extent `|v|`, exact, as a row hand-states a departure.
    #[cfg(test)]
    pub(crate) fn row(v: Vec3<T>) -> Self {
        Self::at(
            UnitVec3::along(v),
            geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(v.norm())),
        )
    }

    /// **A row's line edge** from `apex` along `v`: [`Dir::row`] with the
    /// edge's far vertex `apex + v`, which a reader that needs a real
    /// point takes.
    #[cfg(test)]
    pub(crate) fn row_line(apex: Point3<T>, v: Vec3<T>) -> Self {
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
    pub(crate) fn side<N: geom_core::Names>(
        self,
        names: (N, N),
        n: Vec3<T>,
        rd: Reading<T>,
    ) -> Result<Sign, metric::Refusal> {
        metric::settle_at_sides(names, &[self.spread], |side| {
            (
                Distance::of_dir(self, n, side),
                rd.drifted(self.drift(side)),
            )
        })
        .map(|d| d.sign)
    }

    /// **`x` against the line of `self`, in the direction of the unit
    /// `across`** (`m × û` for a turn, `û` for a lead): `x`'s offset along
    /// `across` at the lesser of the two extents, the stretch both run.
    pub(super) fn against<N: geom_core::Names>(
        self,
        names: (N, N),
        across: Vec3<T>,
        x: Self,
        rd: Reading<T>,
    ) -> Result<Sign, metric::Refusal> {
        metric::settle_at_sides(names, &[self.spread, x.spread], |side| {
            // Both unit directions' errors, over the stretch both run.
            let error = match (self.error(), x.error()) {
                (None, None) => None,
                (r, x) => Some(r.unwrap_or(T::zero()) + x.unwrap_or(T::zero())),
            };
            let far = |d: Self| d.v.norm() / d.spread.at(side);
            let drift = error.map(|e| e * far(self).min(far(x)));
            (Distance::of_dirs(self, across, x, side), rd.drifted(drift))
        })
        .map(|d| d.sign)
    }

    /// **`x`'s side of the ray along `self`**, in the plane of unit
    /// normal `m`: Positive to its left about `m`, at the lesser of the
    /// two extents.
    pub(crate) fn turn<N: geom_core::Names>(
        self,
        names: (N, N),
        m: Vec3<T>,
        x: Self,
        rd: Reading<T>,
    ) -> Result<Sign, metric::Refusal> {
        self.against(names, m.cross(self.unit().get()), x, rd)
    }

    /// **Whether `x` leads ahead along `self` or behind**, at the lesser of
    /// the two extents.
    pub(crate) fn ahead<N: geom_core::Names>(
        self,
        names: (N, N),
        x: Self,
        rd: Reading<T>,
    ) -> Result<Sign, metric::Refusal> {
        self.against(names, self.unit().get(), x, rd)
    }
}
