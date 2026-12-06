//! **A direction of a cone of directions** ([`Dir`]) and its readings.

use super::*;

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
    pub(super) fn sum(self) -> Vec3<T> {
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
    pub(super) fn spread(self, side: geom_brep::LeverSide) -> T {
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
    pub(super) fn against(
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
