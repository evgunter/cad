//! **Point inversion onto a spline surface, all answers**
//! ([`NurbsSurface::invert_within`]): every foot of a point on the
//! surface within a radius of it, on whichever sheet, cell or side of the
//! chart it lies.
//!
//! [`NurbsSurface::project`] answers one foot, the one Newton reaches
//! from the nearest point of a fixed seed grid. On a wall folded closer
//! than the grid's step that is the wrong sheet's as often as not, and on
//! a closed wall's seam it is one of two chart points with nothing to say
//! which. This door does not choose. It subdivides the chart and
//! **discards a cell only where its control hull is farther from the
//! point than the radius**, which is sound: a rational piece with
//! positive weights lies in the hull of its control points, the hull of
//! a sub-rectangle's control points is read by blossoming the piece in
//! interval arithmetic (so it encloses the exact sub-net), and the
//! distance to the hull's box is bounded below by its largest gap along
//! an axis, read outward. No region that holds a point of the surface
//! within the radius is ever discarded.
//!
//! What survives is answered by Newton ([`NurbsSurface::project_from_seed`])
//! from each surviving leaf's centre. A foot within the radius is an
//! answer; feet that agree in the chart are one answer. The surviving
//! leaves that touch one another in the chart are a **patch**: one
//! stretch of the surface within the radius of the point. A leaf Newton
//! does not settle from, in a patch no foot was found in, is reported
//! ([`SurfaceInversion::unsettled`]), never dropped: that patch may hold
//! a foot the answer lacks. Beside a foot of its own patch such a leaf
//! is that foot's surroundings (a point near a focal line of a tightly
//! curved surface leaves them round its foot). An empty answer with
//! nothing unsettled means no point of the surface is within the
//! radius.
//!
//! Structure is `f64` (C6): which cells are cut and where Newton starts.
//! The discard is decided on enclosures. The feet are the projection's,
//! at the caller's scalar.

use geom_core::{Bounds, CertifiedBounds, Interval, Point3, Real};

use crate::surfaces::{NurbsSurface, SurfaceProjection};

/// The most halvings of a knot-span cell, both directions together
/// (D9). Each cut goes across the direction the cell runs farther
/// along, so a leaf is the cell's longer run halved this many times at
/// the least.
pub const INVERT_DEPTH: u32 = 64;

/// The most cells one inversion reads (D9). A radius wide enough to hold
/// more of the surface than this many cells resolve is refused
/// ([`SurfaceInversionRefusal::Budget`]).
pub const INVERT_MAX_CELLS: usize = 1 << 16;

/// The share of a chart direction's width within which two feet are one
/// answer (D9): Newton reaches one foot from neighbouring leaves to a few
/// ulps of the parameter, far inside this.
pub const INVERT_SAME_FOOT: f64 = 1e-9;

/// Every foot of a point on a surface within a radius
/// ([`NurbsSurface::invert_within`]).
#[derive(Clone, Debug)]
pub struct SurfaceInversion<T: Real> {
    /// The feet within the radius, each a stationary point of the
    /// distance (or a foot clamped to the chart's rectangle), no two the
    /// same chart point. In the order the subdivision reached them, which
    /// is fixed by the surface and the point (D9).
    pub feet: Vec<SurfaceProjection<T>>,
    /// The centres of surviving leaves Newton did not settle from, in a
    /// patch of surviving leaves (module docs) that holds no foot. Where
    /// this is not empty the feet may not be all of them.
    pub unsettled: Vec<(f64, f64)>,
}

/// Why an inversion was not read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SurfaceInversionRefusal {
    /// The radius is not a finite positive length.
    Radius {
        /// The radius asked.
        radius: f64,
    },
    /// The point or the surface's net is not finite where it was read.
    NotFinite,
    /// More cells survived than [`INVERT_MAX_CELLS`]: the radius holds
    /// too much of the surface for this door.
    Budget {
        /// The cells read.
        cells: usize,
    },
}

impl core::fmt::Display for SurfaceInversionRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Radius { radius } => write!(
                f,
                "a point inversion was asked within {radius:e} m, which is not a finite positive \
                 length"
            ),
            Self::NotFinite => f.write_str(
                "a point inversion read a coordinate that is not finite, of the point or of the \
                 surface's net",
            ),
            Self::Budget { cells } => write!(
                f,
                "a point inversion read {cells} cells of the surface and more survive: the \
                 radius holds too much of the surface to answer every foot"
            ),
        }
    }
}

impl core::error::Error for SurfaceInversionRefusal {}

/// A homogeneous control point, `(w·x, w·y, w·z, w)`, enclosed.
type Hom = [Interval; 4];

fn point(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

/// One direction of a cell: its knot span and the parameter interval cut
/// from it.
#[derive(Clone, Copy)]
struct Cut {
    span: usize,
    a: f64,
    b: f64,
}

/// A direction's blossom of the `degree + 1` points active on `span`, at
/// `count` arguments `b` and the rest `a`: a control point of the piece
/// restricted to `[a, b]`.
fn blossom(points: &[Hom], knots: &[Interval], degree: usize, cut: Cut, count: usize) -> Hom {
    let mut d = points.to_vec();
    for r in 1..=degree {
        let arg = point(if r <= count { cut.b } else { cut.a });
        for j in (r..=degree).rev() {
            let i = cut.span + j - degree;
            let (lo, hi) = (knots[i], knots[i + degree + 1 - r]);
            let alpha = (arg - lo) / (hi - lo);
            let beta = point(1.0) - alpha;
            let before = d[j - 1];
            for (x, b) in d[j].iter_mut().zip(before) {
                *x = beta * b + alpha * *x;
            }
        }
    }
    d[degree]
}

/// The largest gap along an axis between `p` and the box `[lo, hi]`,
/// read downward: a lower bound on the distance from `p` to the box.
fn gap(p: [Interval; 3], lo: [f64; 3], hi: [f64; 3]) -> f64 {
    (0..3)
        .map(|k| {
            let below = Bounds::lo(point(lo[k]) - p[k]);
            let above = Bounds::lo(p[k] - point(hi[k]));
            below.max(above).max(0.0)
        })
        .fold(0.0, f64::max)
}

impl<T: CertifiedBounds> NurbsSurface<T> {
    /// **Every foot of `p` on this surface within `radius` of it**
    /// (module docs): the chart is subdivided, a cell discarded only
    /// where its control hull is farther from `p` than `radius`, and
    /// each surviving leaf answered by Newton from its centre.
    ///
    /// # Errors
    ///
    /// [`SurfaceInversionRefusal`]: a radius that is no finite positive
    /// length, a point or a net that is not finite, or more surviving
    /// cells than [`INVERT_MAX_CELLS`].
    pub fn invert_within(
        &self,
        p: Point3<T>,
        radius: f64,
    ) -> Result<SurfaceInversion<T>, SurfaceInversionRefusal> {
        if !(radius.is_finite() && radius > 0.0) {
            return Err(SurfaceInversionRefusal::Radius { radius });
        }
        let lift = |x: T| Interval::from_certified(x);
        let target = [lift(p.x), lift(p.y), lift(p.z)];
        if target
            .iter()
            .any(|c| !(Bounds::lo(*c).is_finite() && Bounds::hi(*c).is_finite()))
        {
            return Err(SurfaceInversionRefusal::NotFinite);
        }
        let knots = |values: &geom_core::spline::Knots<T>| -> Vec<Interval> {
            values
                .runs()
                .flat_map(|(k, m)| core::iter::repeat_n(lift(k), m))
                .collect()
        };
        let (ku, kv) = (knots(self.knot_values_u()), knots(self.knot_values_v()));
        let (p_u, p_v) = (self.knot_values_u().degree(), self.knot_values_v().degree());
        let (_, nv) = self.control_counts();
        let net: Vec<Hom> = self
            .control()
            .iter()
            .zip(self.weights())
            .map(|(q, w)| {
                let w = lift(*w);
                [lift(q.x) * w, lift(q.y) * w, lift(q.z) * w, w]
            })
            .collect();
        // The spans of positive width, each cut to its outer ends.
        let spans = |k: &[Interval], degree: usize| -> Vec<Cut> {
            (degree..k.len() - degree - 1)
                .filter_map(|span| {
                    let (a, b) = (Bounds::lo(k[span]), Bounds::hi(k[span + 1]));
                    (a < b).then_some(Cut { span, a, b })
                })
                .collect()
        };
        let (su, sv) = (spans(&ku, p_u), spans(&kv, p_v));
        let width = |cuts: &[Cut]| match (cuts.first(), cuts.last()) {
            (Some(first), Some(last)) => last.b - first.a,
            _ => 0.0,
        };
        let same = (INVERT_SAME_FOOT * width(&su), INVERT_SAME_FOOT * width(&sv));
        let mut stack: Vec<(Cut, Cut, u32)> = Vec::new();
        for cu in su.iter().rev() {
            for cv in sv.iter().rev() {
                stack.push((*cu, *cv, 0));
            }
        }
        let mut out = SurfaceInversion {
            feet: Vec::new(),
            unsettled: Vec::new(),
        };
        let mut cells = 0usize;
        // The surviving leaves: each one's chart rectangle, and whether
        // Newton settled from its centre.
        let mut leaves: Vec<([f64; 4], bool)> = Vec::new();
        while let Some((cu, cv, depth)) = stack.pop() {
            cells += 1;
            if cells > INVERT_MAX_CELLS {
                return Err(SurfaceInversionRefusal::Budget { cells });
            }
            // The cell's control box: its sub-net by blossoming, `u` on
            // each active column and then `v`.
            let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
            // Three corners of the sub-net, at their middles: how far
            // the cell runs along each chart direction.
            let mut corners = [[0.0_f64; 3]; 3];
            for k in 0..=p_u {
                let column: Vec<Hom> = (0..=p_v)
                    .map(|j| {
                        let active: Vec<Hom> = (0..=p_u)
                            .map(|i| net[(cu.span + i - p_u) * nv + (cv.span + j - p_v)])
                            .collect();
                        blossom(&active, &ku, p_u, cu, k)
                    })
                    .collect();
                for l in 0..=p_v {
                    let h = blossom(&column, &kv, p_v, cv, l);
                    for c in 0..3 {
                        let x = h[c] / h[3];
                        let (a, b) = (Bounds::lo(x), Bounds::hi(x));
                        if !(a.is_finite() && b.is_finite()) {
                            return Err(SurfaceInversionRefusal::NotFinite);
                        }
                        lo[c] = lo[c].min(a);
                        hi[c] = hi[c].max(b);
                        let corner = match (k, l) {
                            (0, 0) => Some(0),
                            (k, 0) if k == p_u => Some(1),
                            (0, l) if l == p_v => Some(2),
                            _ => None,
                        };
                        if let Some(corner) = corner {
                            corners[corner][c] = 0.5 * (a + b);
                        }
                    }
                }
            }
            if gap(target, lo, hi) > radius {
                continue;
            }
            let diagonal = (0..3).map(|c| hi[c] - lo[c]).fold(0.0, f64::max);
            let (mu, mv) = (0.5 * (cu.a + cu.b), 0.5 * (cv.a + cv.b));
            let cuts_u = cu.a < mu && mu < cu.b;
            let cuts_v = cv.a < mv && mv < cv.b;
            // The cut goes across the direction the cell runs farther
            // along, so a long thin cell is not cut along its length.
            let run = |to: usize| {
                (0..3)
                    .map(|c| (corners[to][c] - corners[0][c]).abs())
                    .fold(0.0, f64::max)
            };
            let along_u = if cuts_u && cuts_v {
                run(1) >= run(2)
            } else {
                cuts_u
            };
            if diagonal <= radius || depth >= INVERT_DEPTH || !(cuts_u || cuts_v) {
                let settled = self.project_from_seed(p, mu, mv);
                leaves.push(([cu.a, cu.b, cv.a, cv.b], settled.is_ok()));
                if let Ok(foot) = settled {
                    let d = Bounds::lo(foot.distance);
                    let known = out
                        .feet
                        .iter()
                        .any(|f| (f.u - foot.u).abs() <= same.0 && (f.v - foot.v).abs() <= same.1);
                    if d <= radius && !known {
                        out.feet.push(foot);
                    }
                }
                continue;
            }
            // The far half first, so the near one is read next and the
            // order of the feet is the chart's.
            if along_u {
                stack.push((Cut { a: mu, ..cu }, cv, depth + 1));
                stack.push((Cut { b: mu, ..cu }, cv, depth + 1));
            } else {
                stack.push((cu, Cut { a: mv, ..cv }, depth + 1));
                stack.push((cu, Cut { b: mv, ..cv }, depth + 1));
            }
        }
        out.unsettled = unanswered(&leaves, &out.feet);
        Ok(out)
    }
}

/// The centres of the leaves Newton did not settle from whose patch
/// holds no foot (module docs): the patches are the runs of `leaves`
/// whose rectangles touch, and a foot is a patch's where its chart point
/// lies in one of the patch's leaves.
fn unanswered<T: Real>(
    leaves: &[([f64; 4], bool)],
    feet: &[SurfaceProjection<T>],
) -> Vec<(f64, f64)> {
    if leaves.iter().all(|(_, settled)| *settled) {
        return Vec::new();
    }
    let touch =
        |a: &[f64; 4], b: &[f64; 4]| a[0] <= b[1] && b[0] <= a[1] && a[2] <= b[3] && b[2] <= a[3];
    let holds_a_foot = |r: &[f64; 4]| {
        feet.iter()
            .any(|f| r[0] <= f.u && f.u <= r[1] && r[2] <= f.v && f.v <= r[3])
    };
    // Each leaf's patch, grown from each leaf not yet in one.
    let mut patch = vec![usize::MAX; leaves.len()];
    let mut answered: Vec<bool> = Vec::new();
    for start in 0..leaves.len() {
        if patch[start] != usize::MAX {
            continue;
        }
        let id = answered.len();
        let (mut frontier, mut foot) = (vec![start], false);
        patch[start] = id;
        while let Some(i) = frontier.pop() {
            foot |= holds_a_foot(&leaves[i].0);
            for j in 0..leaves.len() {
                if patch[j] == usize::MAX && touch(&leaves[i].0, &leaves[j].0) {
                    patch[j] = id;
                    frontier.push(j);
                }
            }
        }
        answered.push(foot);
    }
    leaves
        .iter()
        .zip(&patch)
        .filter(|((_, settled), id)| !settled && !answered[**id])
        .map(|((r, _), _)| (crate::mid_param(r[0], r[1]), crate::mid_param(r[2], r[3])))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn foot(u: f64, v: f64) -> SurfaceProjection<f64> {
        SurfaceProjection {
            u,
            v,
            foot: Point3::new(0.0, 0.0, 0.0),
            distance: 0.0,
            iterations: 0,
        }
    }

    /// **A leaf Newton did not settle from is reported where its patch
    /// holds no foot, and only there.** Two patches of two touching
    /// leaves each, far apart in the chart, each with one unsettled
    /// leaf: with a foot in the first patch's settled leaf, the second
    /// patch's unsettled leaf alone is reported; with no foot, both are;
    /// with a foot in each, none.
    ///
    /// Red against: every unsettled leaf reported (the first case lists
    /// two), and none reported beside any foot (the first case lists
    /// none).
    #[test]
    fn an_unsettled_leaf_is_reported_where_its_patch_holds_no_foot() {
        let leaves = [
            ([0.0, 0.1, 0.0, 0.1], true),
            ([0.1, 0.2, 0.0, 0.1], false),
            ([0.7, 0.8, 0.5, 0.6], true),
            ([0.7, 0.8, 0.6, 0.7], false),
        ];
        let (first, second) = (
            (crate::mid_param(0.1, 0.2), 0.05),
            (0.75, crate::mid_param(0.6, 0.7)),
        );
        assert_eq!(
            unanswered(&leaves, &[foot(0.05, 0.05)]),
            vec![second],
            "a foot in the first patch"
        );
        assert_eq!(
            unanswered::<f64>(&leaves, &[]),
            vec![first, second],
            "no foot"
        );
        assert_eq!(
            unanswered(&leaves, &[foot(0.05, 0.05), foot(0.75, 0.55)]),
            Vec::new(),
            "a foot in each patch"
        );
    }
}
