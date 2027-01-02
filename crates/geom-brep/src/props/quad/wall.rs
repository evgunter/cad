//! **A cylinder's wall as the rotational lane's Green form reads it**
//! ([`WallQ`]): the forms `F` and `G` of a circular one and of an elliptic
//! one, at a level and at a projected image's frame point.
//!
//! On the elliptic wall `S(u, v) = o + û·a·cos u + v̂·b·sin u + â·v`, `u` the
//! eccentric anomaly, the area vector is `(û·b·cos u + v̂·a·sin u) du dv`, so
//! about the chart's origin the flux density is `a·b du dv` and the area
//! density is `w(u) du dv`, `w` the section's own speed. Hence
//!
//! ```text
//! F(v) = a·b·(v − v_a),   G(u, v) = w(u)·(v − v_a),
//! w = √((a·sin u)² + (b·cos u)²)
//! ```
//!
//! the circular wall's forms at `a = b = r`. The flux is as elementary as
//! there. The area reads `u` too, by its cosine and sine alone.
//!
//! **The frame point stands on the round image** ([`crate::RoundWall`]): its
//! two components off the axis are stretched along the section's axes until
//! the section is a circle, of any one radius. There the eccentric anomaly is
//! the azimuth, so `u′` is the lane's one formula for it, and
//!
//! ```text
//! w = √((a·y)² + (b·x)²) / √(x² + y²)
//! ```
//!
//! is of degree 0 in the point: neither the radius of the image nor a net's
//! weight enters it. It is algebraic, and smooth off the axis, where `u′` is
//! refused already.

use geom_core::interval::certification::Certification;
use geom_core::interval::{Interval, certified_hi, certified_lo, max_bound};

use super::rotational::{FrameJets, ProjectedEdgeQ, RotationalChartQ};
use crate::props::bracket::pt;
use crate::props::taylor::Jet;

/// A cylinder's wall: what its forms read of its section.
#[derive(Clone, Copy, Debug)]
pub(super) enum WallQ {
    /// A circular cylinder's, of this radius.
    Round(Interval),
    /// An elliptic cylinder's, by its semi-axes along the frame's `u_ref`
    /// and `v_ref`.
    Elliptic([Interval; 2]),
}

impl WallQ {
    /// The chart's wall; `None` off a cylinder.
    pub(super) fn of(chart: RotationalChartQ) -> Option<Self> {
        match chart {
            RotationalChartQ::Cylinder { radius } => Some(Self::Round(radius)),
            RotationalChartQ::EllipticCylinder { semi } => Some(Self::Elliptic(semi)),
            RotationalChartQ::Sphere { .. } | RotationalChartQ::Torus { .. } => None,
        }
    }

    /// The flux density per unit of the chart: `a·b`.
    pub(super) fn flux(self) -> Interval {
        match self {
            Self::Round(r) => r.sqr(),
            Self::Elliptic([a, b]) => a * b,
        }
    }

    /// The farthest the wall stands from its axis: the most that a radian of
    /// the azimuth moves a point of it, and the flux density's sup per unit
    /// of area about the chart's origin.
    pub(super) fn reach(self) -> Interval {
        match self {
            Self::Round(r) => r,
            Self::Elliptic([a, b]) => Interval::from_bounds(
                max_bound(certified_lo(a), certified_lo(b)),
                max_bound(certified_hi(a), certified_hi(b)),
            ),
        }
    }

    /// The section's speed over the whole turn.
    fn speeds(self) -> Interval {
        match self {
            Self::Round(r) => r,
            Self::Elliptic([a, b]) => Interval::hull(a, b),
        }
    }

    /// The section's speed at a frame point.
    pub(super) fn speed_at<const K: usize>(self, at: &FrameJets<K>) -> Jet<K> {
        match self {
            Self::Round(r) => Jet::cst(r),
            Self::Elliptic([a, b]) => {
                let [x, y, _] = at.p;
                let rho = x.sqr().add(y.sqr());
                let own = y.scale(a).sqr().add(x.scale(b).sqr());
                own.mul(rho.recip()).sqrt()
            }
        }
    }

    /// `[F, G]` at a level, whatever the azimuth there: an elliptic wall's
    /// `G` over the whole turn.
    pub(super) fn forms(self, level: Interval, anchor: f64) -> [Interval; 2] {
        let up = level - pt(anchor);
        match self {
            Self::Round(r) => {
                let g = r * up;
                [r * g, g]
            }
            Self::Elliptic(_) => [self.flux() * up, self.speeds() * up],
        }
    }

    /// `[F, G]` as jets at a projected image's frame point, at the frame
    /// height `z = p_z/w` under its deck map's level `v_off + v_sign·z`.
    pub(super) fn projected_forms(
        self,
        p: &ProjectedEdgeQ,
        at: &FrameJets,
        anchor: f64,
    ) -> [Jet; 2] {
        let up = at
            .height()
            .scale(pt(p.v_sign))
            .add(Jet::cst(p.v_off - pt(anchor)));
        match self {
            Self::Round(r) => {
                let g = up.scale(r);
                [g.scale(r), g]
            }
            Self::Elliptic(_) => [up.scale(self.flux()), up.mul(self.speed_at(at))],
        }
    }

    /// Whether two walls are one, bit for bit.
    pub(super) fn same(self, other: Self) -> bool {
        let bits = |x: Interval| (certified_lo(x).to_bits(), certified_hi(x).to_bits());
        match (self, other) {
            (Self::Round(r), Self::Round(s)) => bits(r) == bits(s),
            (Self::Elliptic(s), Self::Elliptic(t)) => s.map(bits) == t.map(bits),
            _ => false,
        }
    }
}
