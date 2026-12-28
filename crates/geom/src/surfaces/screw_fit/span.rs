//! **One span of a screw's wall, for every span of it.**
//!
//! Each span of the turn's spline is the first one turned, and each rises
//! by as much, so but for what the stored poles and the frame's numbers are
//! off by, a wall's spans are one patch moved rigidly. [`ScrewNet::span`]
//! is that patch, grown by both. What a rigid motion keeps (a length, an
//! angle, a curvature) is so bounded over a whole wall by one read of it,
//! whatever the turns.

use geom_core::interval::certified_hi;
use geom_core::scalar_map::Included;
use geom_core::spline::{KnotVector, Knots};
use geom_core::{Bounds, Interval, Point3, Real, Share};

use super::{
    DEGREE, ScrewNet, blossom, chart_whole, cis, greville, max_size, mul, point, scale, unit_knots,
    up, up_mul,
};
use crate::NurbsSurface;

/// **What bounds a wall's partials**, the same over every span
/// ([`ScrewNet::stretch`]): certified, in metres for each unit of the
/// chart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WallStretch {
    /// Above `|S_u|` and `|S_v|`.
    pub sup: (f64, f64),
    /// Below them, signed.
    pub inf: (f64, f64),
    /// Below `|S_u × S_v|`, signed.
    pub area_inf: f64,
}

impl ScrewNet {
    /// How many spans the chart has along the screw, and how wide each is:
    /// a power of two.
    pub fn spans(&self) -> (usize, f64) {
        (
            self.spans,
            Share::of(1_usize, chart_whole(self.spans)).get(),
        )
    }

    /// **The patch that every span of the wall is, moved rigidly**, in the
    /// screw's frame and on `[0, 1]` by one span: for each span of the
    /// stored fit, some patch whose poles lie in these brackets is it,
    /// moved. `None` where a number that it needs is not finite.
    ///
    /// A span's own poles are means of the stored ones, so they are off the
    /// product's by no more than those. With the frame's matrix `Q·S`, `Q`
    /// a rotation and `|S − 1|` at most the skew, coordinates read in it
    /// are off those in `Q` by `|S⁻¹ − 1|` of their length, which is at most
    /// twice the skew where that is below a half.
    #[must_use]
    pub fn span(&self) -> Option<NurbsSurface<Interval>> {
        let skew = self.skew;
        if skew >= 0.5 || skew.is_nan() {
            return None;
        }
        let even: Vec<_> = (0..=DEGREE)
            .map(|j| cis(self.theta * greville(j)))
            .collect();
        let knots = unit_knots();
        let turn: Vec<_> = (0..=DEGREE)
            .map(|k| {
                let args: Vec<_> = (0..DEGREE)
                    .map(|i| {
                        Some(if i < k {
                            Interval::one()
                        } else {
                            Interval::zero()
                        })
                    })
                    .collect();
                scale(blossom(&knots, DEGREE, &even, &args), self.centre)
            })
            .collect();
        let reach = up(
            up_mul(max_size(&self.section), max_size(&turn)),
            up(certified_hi(self.of.rise.abs()), self.net_sup),
        );
        let off = up(self.net_sup, up_mul(2.0 * skew, reach));
        if !off.is_finite() {
            return None;
        }
        let pad = Interval::from_bounds(-off, off);
        let climb = self.climb();
        let control = self
            .section
            .iter()
            .flat_map(|q| {
                turn.iter().enumerate().map(move |(k, e)| {
                    let (x, y) = mul(*q, *e);
                    let z = climb * Interval::integer(k) / Interval::integer(DEGREE);
                    Point3::new(x + pad, y + pad, z + pad)
                })
            })
            .collect::<Vec<_>>();
        let (_, width) = self.spans();
        let ends = |x: f64| core::iter::repeat_n(x, DEGREE + 1);
        let v = KnotVector::clamped(ends(0.0).chain(ends(width)).collect(), DEGREE).ok()?;
        let u = KnotVector::clamped(self.knots(), DEGREE).ok()?;
        let on = |knots: KnotVector| Knots::<f64>::from(knots).included();
        let weights = vec![Interval::one(); control.len()];
        NurbsSurface::new(on(u), on(v), control, weights).ok()
    }

    /// [`WallStretch`], read once off the section
    /// ([`Self::partials`]): turning back a point of the wall moves no
    /// length, so the partials at every height are bounded by one read.
    #[must_use]
    pub fn stretch(&self) -> Option<WallStretch> {
        *self.held(&self.stretch, "stretch", || {
            let mut read: Option<WallStretch> = None;
            for (s_u, s_s) in self.partials() {
                let s_v = s_s / point(self.spans().1);
                let ends = |x: Interval| x.ends().map(|e| (e.lo(), e.hi()));
                let (u, v) = (ends(s_u.norm())?, ends(s_v.norm())?);
                let area = ends(s_u.cross(s_v).norm())?.0;
                read = Some(read.map_or(
                    WallStretch {
                        sup: (u.1, v.1),
                        inf: (u.0, v.0),
                        area_inf: area,
                    },
                    |r| WallStretch {
                        sup: (r.sup.0.max(u.1), r.sup.1.max(v.1)),
                        inf: (r.inf.0.min(u.0), r.inf.1.min(v.0)),
                        area_inf: r.area_inf.min(area),
                    },
                ));
            }
            read.filter(|r| r.sup.0.is_finite() && r.sup.1.is_finite())
        })
    }
}
