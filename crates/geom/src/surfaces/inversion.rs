//! **Point inversion onto a spline surface, all answers**
//! ([`NurbsSurface::invert_within`]): every foot of a point on the
//! surface within a radius of it, on whichever sheet, cell or side of the
//! chart it lies.
//!
//! [`NurbsSurface::project`] answers one foot, the one Newton reaches
//! from the nearest point of a fixed seed grid. On a wall folded closer
//! than the grid's step that is the wrong sheet's as often as not, and on
//! a closed wall's seam it is one of two chart points with nothing to say
//! which. This door does not choose. It subdivides the chart and reads
//! each cell's piece of the surface as its Bernstein net, restricted in
//! interval arithmetic (`geom_core::spline::SpanRow::restrict`), so every
//! reading below encloses the exact piece.
//!
//! - **Discarded.** A cell whose control hull is farther from the point
//!   than the radius holds no point of the surface within it: a rational
//!   piece with positive weights lies in the hull of its control points,
//!   and the distance to the hull's box is bounded below by its largest
//!   gap along an axis, read outward. A block of knot cells is discarded
//!   whole on the box of the control points active over it, before any
//!   of its cells is restricted.
//! - **Proved empty.** A cell over which one chart partial of the squared
//!   distance keeps a sign holds no stationary point of the distance, and
//!   no foot clamped to a side unless it touches the side the distance
//!   falls toward. A side is an end of the chart or a knot line the
//!   surface is only continuous across.
//! - **Proved to hold one foot at most.** A cell over which the squared
//!   distance's chart Hessian is positive definite: the distance is
//!   convex on it, so it has one least point there, stationary or clamped.
//!   Away from every side, a Hessian whose determinant keeps either sign
//!   does the same for stationary points. Newton
//!   ([`NurbsSurface::project_from_seed`]) from such a cell's centre whose
//!   best iterate the caller reads as a foot and that lands in the cell
//!   has found that foot, and the cell is settled. One
//!   that lands elsewhere has found some other cell's foot, which says
//!   nothing of this one unless it is in the cell's margin (next), and the
//!   cell is cut again.
//! - **Proved to hold no foot but one already reached.** Newton's
//!   parameter is rounded, so a foot on the line a cell was halved along
//!   is reached just past the edge of a cell it bounds. Where the cell
//!   grown by what feet are told apart ([`INVERT_SAME_FOOT`]) is still
//!   proved to hold one foot at most, and Newton from the cell's centre
//!   reaches a foot in that margin, it is the only foot the cell can hold.
//!   The cell is cut again, and a cut of it farther from that foot than
//!   the margin is settled with no proof of its own: it holds none. The
//!   margin ends at a knot line, past which the surface is another
//!   polynomial piece, so a foot there is looked for from each side.
//! - **The floor.** A cell none of the above settles is cut, across the
//!   chart direction it runs farther along in space, until along each
//!   direction it runs no farther than [`INVERT_FLOOR`] of the radius or
//!   is no wider in the chart than feet are told apart
//!   ([`INVERT_SAME_FOOT`]), or it is [`INVERT_DEPTH`] deep. There it is
//!   answered by Newton alone, proved to hold one foot or not: a foot
//!   reached in the cell, or outside it by no more than feet are told
//!   apart, stands for whatever feet the cell holds, which lie that near
//!   it. Nothing proves it is the only one. The margin is what a foot on
//!   the cell's edge needs: Newton's parameter is rounded, and can fall
//!   just past the edge of the one cell that holds the foot.
//!
//! **What an answer establishes.** The cells that survive the discard
//! and touch one another in the chart are a **patch**: one stretch of the
//! surface within the radius of the point. With
//! [`SurfaceInversion::unsettled`] empty, every foot within the radius
//! that lies in a cell proved above the floor is among the feet, each
//! floor cell has its
//! foot or lies in a patch one was read in, and every patch a floor cell
//! lies in holds a foot. So no stretch of the surface within the radius
//! goes unanswered, and an empty answer means no foot is within the
//! radius. A floor cell Newton does not settle from, in a patch with a
//! foot, is not reported: it is that foot's surroundings (a point near a
//! focal line or a collapsed side of the surface leaves them round its
//! foot), and it may hold a foot of its own the answer lacks, within the
//! radius of the one read. In a patch with no foot it is reported, never
//! dropped. A surface that is only continuous across a knot line has feet
//! on the line that are stationary on neither side; those are not read,
//! and the cells beside them are reported.
//!
//! Structure is `f64` (C6): which cells are cut and where Newton starts.
//! What is discarded or proved is decided on enclosures. The feet are the
//! projection's, at the caller's scalar.

use geom_core::interval::{dot, norm_sq};
use geom_core::spline::Span;
use geom_core::{Bounds, CertifiedBounds, Ends, Interval, Point3, Real, SpanLocate};

use crate::surfaces::{NurbsSurface, SurfaceProjection, SurfaceProjectionRun, SurfaceWindow};

/// The most halvings of a knot-span cell, both directions together
/// (D9). Each cut goes across the direction the cell runs farther
/// along.
///
/// A cell that deep is answered by Newton alone, as one at
/// [`INVERT_FLOOR`] is.
/// It is part of the construction, and no factor may reach it
/// (`docs/DESIGN.md` `[failure]`).
// work-bound: construction — the cell is answered by Newton alone
pub const INVERT_DEPTH: u32 = 64;

/// The most cells one inversion keeps (D9): the blocks and cells that
/// survive the discard. A radius wide enough to hold more of the surface
/// than this many resolve is refused
/// ([`SurfaceInversionRefusal::Budget`]).
/// It is part of the construction, and no factor may reach it
/// (`docs/DESIGN.md` `[failure]`).
// work-bound: construction — a section's branch is marched in place of the carrier whose image has no entry; everywhere else it refuses as `SurfaceInversionRefusal::Budget`
pub const INVERT_MAX_CELLS: usize = 1 << 16;

/// The share of a chart direction's width within which two feet are one
/// answer (D9): Newton reaches one foot from neighbouring cells to a few
/// ulps of the parameter, far inside this. So it is also how far past a
/// cell's edge a foot of the cell may be reached (module docs).
pub const INVERT_SAME_FOOT: f64 = 1e-9;

/// The share of the radius a cell that is not proved is cut down to in
/// space before Newton alone answers it (module docs, D9).
///
/// **Part of the construction, and no cap** (`docs/DESIGN.md` `[failure]`):
/// a cell cut finer may be proved, so the share can move which feet are
/// found, and a wall's image is entered at one of them.
pub const INVERT_FLOOR: f64 = 1.0 / 1024.0;

/// Every foot of a point on a surface within a radius
/// ([`NurbsSurface::invert_within`]).
#[derive(Clone, Debug)]
pub struct SurfaceInversion<T: Real> {
    /// The feet within the radius, each a stationary point of the
    /// distance (or a foot clamped to the chart's rectangle), no two the
    /// same chart point. In the order the subdivision reached them, which
    /// is fixed by the surface and the point (D9).
    pub feet: Vec<SurfaceProjection<T>>,
    /// The centres of the floor cells Newton did not settle from, in a
    /// patch of surviving cells that holds no foot (module docs). Where
    /// this is not empty a stretch of the surface within the radius has
    /// no answer. Where it is empty the answer is what the module docs
    /// say it establishes, which is not that no floor cell hides a
    /// second foot.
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
    /// The point or the surface's net is not finite where it was read,
    /// or a piece of the net could not be restricted to its cell.
    NotFinite,
    /// More blocks and cells survived the discard than
    /// [`INVERT_MAX_CELLS`]: the radius holds too much of the surface
    /// for this door, or a stretch of it no cell is proved on.
    Budget {
        /// The cells that had survived.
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
                "a point inversion kept {cells} cells of the surface within its radius and more \
                 survive: the radius holds too much of the surface to answer every foot"
            ),
        }
    }
}

impl core::error::Error for SurfaceInversionRefusal {}

/// A homogeneous control point, `(w·x, w·y, w·z, w)`, enclosed.
pub(super) type Hom = [Interval; 4];

fn point(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

/// A nonempty knot span of one chart direction: its index, its outer
/// ends, and whether each end is a side (module docs): an end of the
/// chart, or a knot the surface is only continuous across.
#[derive(Clone, Copy)]
pub(super) struct KnotCell {
    pub(super) span: usize,
    pub(super) a: f64,
    pub(super) b: f64,
    side: (bool, bool),
}

/// One direction's nonempty spans. A knot that does not certify bounds
/// its span at no finite place, so the span is held rather than dropped.
pub(super) fn knot_cells<T: CertifiedBounds>(knots: &geom_core::spline::Knots<T>) -> Vec<KnotCell> {
    let degree = knots.degree();
    let runs: Vec<(Interval, usize)> = knots
        .runs()
        .map(|(k, m)| (Interval::from_certified(k), m))
        .collect();
    let mut last = 0usize;
    runs.windows(2)
        .filter_map(|pair| {
            let ((k0, m0), (k1, m1)) = (pair[0], pair[1]);
            last += m0;
            let a = k0.ends().map_or(f64::NEG_INFINITY, Ends::lo);
            let b = k1.ends().map_or(f64::INFINITY, Ends::hi);
            (a < b).then_some(KnotCell {
                span: last - 1,
                a,
                b,
                side: (m0 >= degree, m1 >= degree),
            })
        })
        .collect()
}

/// One direction of a cell: the knot cell it is cut from and the
/// parameter interval cut.
#[derive(Clone, Copy)]
struct Cut {
    of: KnotCell,
    a: f64,
    b: f64,
}

impl Cut {
    /// The cut grown by `slack` at each end, inside its knot cell: past
    /// that is another polynomial piece.
    fn grown(self, slack: f64) -> Self {
        Self {
            a: (self.a - slack).max(self.of.a),
            b: (self.b + slack).min(self.of.b),
            ..self
        }
    }

    /// Whether a foot reached at `x` was read on this cut's piece: a run
    /// evaluates a knot on the piece above it, so one that ends on the
    /// upper knot of a cell was read on the next piece, which past a
    /// crease is another surface. `last` is the chart's end, whose piece
    /// is the one below it.
    fn reads(self, x: f64, last: f64) -> bool {
        !(self.of.side.1 && x == self.of.b && self.of.b < last)
    }

    /// Whether each end of the cut is a side of the surface.
    fn sides(self) -> (bool, bool) {
        (
            self.of.side.0 && self.a == self.of.a,
            self.of.side.1 && self.b == self.of.b,
        )
    }
}

/// What the subdivision still holds: a block of knot cells (index ranges
/// into each direction's), or one cell of a knot cell, its depth, and the
/// one foot it can hold where a cell it is cut from proved that (module
/// docs).
enum Held {
    Block(core::ops::Range<usize>, core::ops::Range<usize>),
    Cell(Cut, Cut, u32, Option<(f64, f64)>),
}

/// Whether `x` lies in `[a, b]` or past it by no more than `slack`.
fn within(x: f64, (a, b): (f64, f64), slack: f64) -> bool {
    a - slack <= x && x <= b + slack
}

/// The largest gap along an axis between `p` and the box `[lo, hi]`,
/// read downward: a lower bound on the distance from `p` to the box,
/// zero along an axis `p` does not certify on.
fn gap(p: [Interval; 3], lo: [f64; 3], hi: [f64; 3]) -> f64 {
    (0..3)
        .map(|k| {
            let least = |x: Interval| x.ends().map_or(0.0, Ends::lo);
            let below = least(point(lo[k]) - p[k]);
            let above = least(p[k] - point(hi[k]));
            below.max(above).max(0.0)
        })
        .fold(0.0, f64::max)
}

/// The box of enclosed points: its lower and upper corners, `None`
/// where a coordinate does not certify or is not finite.
fn bounding(points: impl Iterator<Item = [Interval; 3]>) -> Option<([f64; 3], [f64; 3])> {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for q in points {
        for c in 0..3 {
            let (a, b) = q[c].ends()?.pair();
            if !(a.is_finite() && b.is_finite()) {
                return None;
            }
            lo[c] = lo[c].min(a);
            hi[c] = hi[c].max(b);
        }
    }
    Some((lo, hi))
}

/// **The Bernstein net of a window's piece over `u × v`**, homogeneous:
/// `net[k][l]`, restricted along `u` and then along `v`
/// ([`geom_core::spline::SpanRow::restrict`]). `None` where the blossom
/// door refuses.
pub(super) fn restricted<T: Real>(
    win: SurfaceWindow<'_, T>,
    lifted: &[Hom],
    u: (f64, f64),
    v: (f64, f64),
) -> Option<Vec<Vec<Hom>>> {
    let (pu, pv) = (win.span_u().degree(), win.span_v().degree());
    let channels = |span: Span<'_>, cells: &[Hom], (a, b): (f64, f64)| {
        let mut out: Vec<Hom> = vec![[Interval::zero(); 4]; cells.len()];
        for c in 0..4 {
            let row: Vec<Interval> = cells.iter().map(|h| h[c]).collect();
            let cut = span
                .with_window(&row)?
                .restrict((point(a), point(b)))
                .ok()?;
            for (slot, x) in out.iter_mut().zip(cut) {
                slot[c] = x;
            }
        }
        Some(out)
    };
    let along_u = (0..=pv)
        .map(|j| {
            let column: Vec<Hom> = (0..=pu).map(|i| lifted[win.row(i) + j]).collect();
            channels(win.span_u(), &column, u)
        })
        .collect::<Option<Vec<_>>>()?;
    (0..=pu)
        .map(|k| {
            let row: Vec<Hom> = along_u.iter().map(|column| column[k]).collect();
            channels(win.span_v(), &row, v)
        })
        .collect()
}

/// The hull of a Bernstein net's forward differences of order
/// `(du, dv)`, each scaled to the partial derivative it is a control
/// point of (in the cell's own unit parameters): an enclosure of that
/// partial of the piece over the cell. Zero past the degree.
fn partial(net: &[Vec<Hom>], du: usize, dv: usize) -> Hom {
    let (pu, pv) = (net.len() - 1, net[0].len() - 1);
    if du > pu || dv > pv {
        return [Interval::zero(); 4];
    }
    #[allow(clippy::cast_precision_loss)]
    let falling = |p: usize, d: usize| (0..d).map(|i| (p - i) as f64).product::<f64>();
    let scale = point(falling(pu, du) * falling(pv, dv));
    // The binomial signs of a forward difference of order at most two.
    let stencil = |d: usize| -> &'static [f64] {
        match d {
            0 => &[1.0],
            1 => &[-1.0, 1.0],
            _ => &[1.0, -2.0, 1.0],
        }
    };
    let mut hull: Option<Hom> = None;
    for k in 0..=pu - du {
        for l in 0..=pv - dv {
            let mut d = [Interval::zero(); 4];
            for (i, si) in stencil(du).iter().enumerate() {
                for (j, sj) in stencil(dv).iter().enumerate() {
                    let weight = point(si * sj);
                    for c in 0..4 {
                        d[c] = d[c] + weight * net[k + i][l + j][c];
                    }
                }
            }
            let d = d.map(|x| scale * x);
            hull = Some(match hull {
                None => d,
                Some(h) => [0, 1, 2, 3].map(|c| h[c].enclosure_hull(d[c])),
            });
        }
    }
    hull.unwrap_or([Interval::zero(); 4])
}

/// What a cell's enclosures prove of the feet it holds (module docs).
#[derive(Clone, Copy, PartialEq)]
enum Proved {
    /// No foot.
    Empty,
    /// One foot at most.
    One,
    /// Nothing.
    Nothing,
}

/// What the Bernstein net of a cell proves of the feet of `target` in
/// it: with `h = S − target`, the partials of `½|h|²` in the cell's unit
/// parameters, `h·h_s` and `h·h_t`, and its Hessian
/// `h_a·h_b + h·h_ab`, each enclosed over the cell. `h` is the hull of
/// the net's own points; its partials follow from the homogeneous
/// net's by the quotient rule, `h·w = N − target·w`.
fn proved(net: &[Vec<Hom>], target: [Interval; 3], su: (bool, bool), sv: (bool, bool)) -> Proved {
    // The net about the target, `(N − target·w, w)`.
    let about: Vec<Vec<Hom>> = net
        .iter()
        .map(|row| {
            row.iter()
                .map(|n| {
                    [
                        n[0] - target[0] * n[3],
                        n[1] - target[1] * n[3],
                        n[2] - target[2] * n[3],
                        n[3],
                    ]
                })
                .collect()
        })
        .collect();
    let split = |g: Hom| ([g[0], g[1], g[2]], g[3]);
    let hull = |points: &mut dyn Iterator<Item = Interval>| {
        points
            .reduce(Interval::enclosure_hull)
            .unwrap_or_else(Interval::zero)
    };
    let cells = || about.iter().flatten();
    let w = hull(&mut cells().map(|g| g[3]));
    let h = [0, 1, 2].map(|c| hull(&mut cells().map(|g| g[c] / g[3])));
    let (gs, ws) = split(partial(&about, 1, 0));
    let (gt, wt) = split(partial(&about, 0, 1));
    let (gss, wss) = split(partial(&about, 2, 0));
    let (gst, wst) = split(partial(&about, 1, 1));
    let (gtt, wtt) = split(partial(&about, 0, 2));
    let two = point(2.0);
    let hs = [0, 1, 2].map(|c| (gs[c] - h[c] * ws) / w);
    let ht = [0, 1, 2].map(|c| (gt[c] - h[c] * wt) / w);
    let hss = [0, 1, 2].map(|c| (gss[c] - two * hs[c] * ws - h[c] * wss) / w);
    let hst = [0, 1, 2].map(|c| (gst[c] - hs[c] * wt - ht[c] * ws - h[c] * wst) / w);
    let htt = [0, 1, 2].map(|c| (gtt[c] - two * ht[c] * wt - h[c] * wtt) / w);
    // A partial that keeps a sign: the distance falls toward one end of
    // that direction all over the cell, and a foot can only be clamped
    // to that end, where it is a side. An enclosure that does not
    // certify, here and below, proves nothing.
    let positive = |f: Interval| f.ends().is_some_and(|f| f.lo() > 0.0);
    let negative = |f: Interval| f.ends().is_some_and(|f| f.hi() < 0.0);
    let falls_to_no_side =
        |f: Interval, (low, high): (bool, bool)| (positive(f) && !low) || (negative(f) && !high);
    if falls_to_no_side(dot(&h, &hs), su) || falls_to_no_side(dot(&h, &ht), sv) {
        return Proved::Empty;
    }
    let h11 = norm_sq(&hs) + dot(&h, &hss);
    let h12 = dot(&hs, &ht) + dot(&h, &hst);
    let h22 = norm_sq(&ht) + dot(&h, &htt);
    let det = h11 * h22 - h12.powi(2);
    let convex = positive(det) && positive(h11);
    let regular = positive(det) || negative(det);
    let sided = su.0 || su.1 || sv.0 || sv.1;
    if convex || (regular && !sided) {
        Proved::One
    } else {
        Proved::Nothing
    }
}

impl<T: CertifiedBounds> NurbsSurface<T> {
    /// **Every foot of `p` on this surface within `radius` of it**
    /// (module docs, which say what an answer establishes): the chart is
    /// subdivided, a cell discarded only where its control hull is
    /// farther from `p` than `radius`, and each surviving cell cut until
    /// it is proved to hold no foot, or one at most that Newton from its
    /// centre reaches in it, or is at the floor.
    ///
    /// `foot` reads a Newton run ([`Self::project_from_seed`]) as a foot
    /// or not, at the caller's band: the run holds no tolerance, so its
    /// best iterate is a foot only where the caller's reading says so
    /// (`geom_brep::stopped_foot::foot`).
    ///
    /// # Errors
    ///
    /// [`SurfaceInversionRefusal`]: a radius that is no finite positive
    /// length, a point or a net that is not finite, or more surviving
    /// cells than [`INVERT_MAX_CELLS`].
    #[allow(clippy::too_many_lines)]
    pub fn invert_within(
        &self,
        p: Point3<T>,
        radius: f64,
        foot: impl Fn(SurfaceProjectionRun<T>) -> Option<SurfaceProjection<T>>,
    ) -> Result<SurfaceInversion<T>, SurfaceInversionRefusal> {
        if !(radius.is_finite() && radius > 0.0) {
            return Err(SurfaceInversionRefusal::Radius { radius });
        }
        let lift = |x: T| Interval::from_certified(x);
        let target = [lift(p.x), lift(p.y), lift(p.z)];
        if target
            .iter()
            .any(|c| !c.ends().is_some_and(|c| c.mag().is_finite()))
        {
            return Err(SurfaceInversionRefusal::NotFinite);
        }
        let (p_u, p_v) = (self.knot_values_u().degree(), self.knot_values_v().degree());
        let (_, nv) = self.control_counts();
        let points: Vec<[Interval; 3]> = self
            .control()
            .iter()
            .map(|q| [lift(q.x), lift(q.y), lift(q.z)])
            .collect();
        let lifted: Vec<Hom> = points
            .iter()
            .zip(self.held_weights())
            .map(|(q, w)| {
                let w = lift(*w);
                [q[0] * w, q[1] * w, q[2] * w, w]
            })
            .collect();
        let (su, sv) = (
            knot_cells(self.knot_values_u()),
            knot_cells(self.knot_values_v()),
        );
        let width = |cells: &[KnotCell]| match (cells.first(), cells.last()) {
            (Some(first), Some(last)) => last.b - first.a,
            _ => 0.0,
        };
        let last = |cells: &[KnotCell]| cells.last().map_or(f64::NAN, |cell| cell.b);
        let (last_u, last_v) = (last(&su), last(&sv));
        let same = (INVERT_SAME_FOOT * width(&su), INVERT_SAME_FOOT * width(&sv));
        let mut out = SurfaceInversion {
            feet: Vec::new(),
            unsettled: Vec::new(),
        };
        if su.is_empty() || sv.is_empty() {
            return Ok(out);
        }
        let mut stack = vec![Held::Block(0..su.len(), 0..sv.len())];
        let mut cells = 0usize;
        // The surviving leaves: each one's chart rectangle, and whether
        // it is settled.
        let mut leaves: Vec<([f64; 4], bool)> = Vec::new();
        while let Some(held) = stack.pop() {
            let (cu, cv, depth, mut only) = match held {
                Held::Block(iu, iv) => {
                    // The control points active over the block's knot
                    // cells: the block's piece of the surface lies in
                    // their hull.
                    let rows = su[iu.start].span - p_u..=su[iu.end - 1].span;
                    let columns = sv[iv.start].span - p_v..=sv[iv.end - 1].span;
                    let Some((lo, hi)) = bounding(
                        rows.flat_map(|i| columns.clone().map(move |j| i * nv + j))
                            .map(|at| points[at]),
                    ) else {
                        return Err(SurfaceInversionRefusal::NotFinite);
                    };
                    if gap(target, lo, hi) > radius {
                        continue;
                    }
                    cells += 1;
                    if cells > INVERT_MAX_CELLS {
                        return Err(SurfaceInversionRefusal::Budget { cells });
                    }
                    // The far half first, so the near one is read next
                    // and the order of the feet is the chart's.
                    if iu.len() == 1 && iv.len() == 1 {
                        let cut = |of: KnotCell| Cut {
                            of,
                            a: of.a,
                            b: of.b,
                        };
                        stack.push(Held::Cell(cut(su[iu.start]), cut(sv[iv.start]), 0, None));
                    } else if iu.len() >= iv.len() {
                        let half = iu.start + iu.len() / 2;
                        stack.push(Held::Block(half..iu.end, iv.clone()));
                        stack.push(Held::Block(iu.start..half, iv));
                    } else {
                        let half = iv.start + iv.len() / 2;
                        stack.push(Held::Block(iu.clone(), half..iv.end));
                        stack.push(Held::Block(iu, iv.start..half));
                    }
                    continue;
                }
                Held::Cell(cu, cv, depth, only) => (cu, cv, depth, only),
            };
            let net_over = |cu: Cut, cv: Cut| {
                self.window(cu.of.span, cv.of.span)
                    .and_then(|win| restricted(win, &lifted, (cu.a, cu.b), (cv.a, cv.b)))
            };
            let net = net_over(cu, cv).ok_or(SurfaceInversionRefusal::NotFinite)?;
            let cartesian = |h: &Hom| [h[0] / h[3], h[1] / h[3], h[2] / h[3]];
            let Some((lo, hi)) = bounding(net.iter().flatten().map(cartesian)) else {
                return Err(SurfaceInversionRefusal::NotFinite);
            };
            if gap(target, lo, hi) > radius {
                continue;
            }
            cells += 1;
            if cells > INVERT_MAX_CELLS {
                return Err(SurfaceInversionRefusal::Budget { cells });
            }
            let rectangle = [cu.a, cu.b, cv.a, cv.b];
            // Whether a chart point lies in the cell or past its edge by no
            // more than feet are told apart.
            let beside = |(u, v): (f64, f64)| {
                within(u, (cu.a, cu.b), same.0) && within(v, (cv.a, cv.b), same.1)
            };
            if only.is_some_and(|foot| !beside(foot)) {
                leaves.push((rectangle, true));
                continue;
            }
            let what = proved(&net, target, cu.sides(), cv.sides());
            if what == Proved::Empty {
                leaves.push((rectangle, true));
                continue;
            }
            let (mu, mv) = (crate::mid_param(cu.a, cu.b), crate::mid_param(cv.a, cv.b));
            // How far the cell runs in space along each chart direction:
            // its net's longest control polygon that way, which is no
            // shorter than any of its iso-curves.
            let point =
                |k: usize, l: usize| cartesian(&net[k][l]).map(|x| x.middle().unwrap_or(f64::NAN));
            let step = |a: [f64; 3], b: [f64; 3]| {
                (0..3).map(|c| (a[c] - b[c]).powi(2)).sum::<f64>().sqrt()
            };
            let run_u = (0..=p_v)
                .map(|l| {
                    (0..p_u)
                        .map(|k| step(point(k, l), point(k + 1, l)))
                        .sum::<f64>()
                })
                .fold(0.0, f64::max);
            let run_v = (0..=p_u)
                .map(|k| {
                    (0..p_v)
                        .map(|l| step(point(k, l), point(k, l + 1)))
                        .sum::<f64>()
                })
                .fold(0.0, f64::max);
            // A direction is cut while the chart tells the halves apart
            // and the cell runs farther along it than the floor.
            let small = INVERT_FLOOR * radius;
            let cuts_u = cu.a < mu && mu < cu.b && cu.b - cu.a > same.0 && run_u > small;
            let cuts_v = cv.a < mv && mv < cv.b && cv.b - cv.a > same.1 && run_v > small;
            let floor = depth >= INVERT_DEPTH || !(cuts_u || cuts_v);
            if what == Proved::One || floor {
                // At the floor a foot lies within what the chart tells
                // apart of its cell. Above it a proved cell's lies in it,
                // and one just past an edge can be the next cell's.
                let slack = if floor { same } else { (0.0, 0.0) };
                let reached = foot(self.project_from_seed(p, mu, mv));
                let landed = reached.filter(|foot| {
                    within(foot.u, (cu.a, cu.b), slack.0) && within(foot.v, (cv.a, cv.b), slack.1)
                });
                if let Some(foot) = &landed {
                    let known = out
                        .feet
                        .iter()
                        .any(|f| (f.u - foot.u).abs() <= same.0 && (f.v - foot.v).abs() <= same.1);
                    // A distance that does not certify is not known to
                    // pass the radius: the foot is kept.
                    let past = foot.distance.ends().is_some_and(|d| d.lo() > radius);
                    if !past && !known {
                        out.feet.push(*foot);
                    }
                }
                if landed.is_some() || floor {
                    leaves.push((rectangle, landed.is_some()));
                    continue;
                }
                // A foot reached in the cell's margin is the only one its
                // cuts can hold, where one at most is proved over the cell
                // and the margin together.
                if only.is_none() {
                    let (wide_u, wide_v) = (cu.grown(same.0), cv.grown(same.1));
                    only = reached
                        .map(|foot| (foot.u, foot.v))
                        .filter(|&(u, v)| {
                            within(u, (wide_u.a, wide_u.b), 0.0)
                                && within(v, (wide_v.a, wide_v.b), 0.0)
                                && cu.reads(u, last_u)
                                && cv.reads(v, last_v)
                        })
                        .filter(|_| {
                            net_over(wide_u, wide_v).is_some_and(|net| {
                                proved(&net, target, wide_u.sides(), wide_v.sides()) == Proved::One
                            })
                        });
                }
            }
            // The cut goes across the direction the cell runs farther
            // along, so a long thin cell is not cut along its length.
            let along_u = if cuts_u && cuts_v {
                run_u >= run_v
            } else {
                cuts_u
            };
            // The far half first, so the near one is read next and the
            // order of the feet is the chart's.
            if along_u {
                stack.push(Held::Cell(Cut { a: mu, ..cu }, cv, depth + 1, only));
                stack.push(Held::Cell(Cut { b: mu, ..cu }, cv, depth + 1, only));
            } else {
                stack.push(Held::Cell(cu, Cut { a: mv, ..cv }, depth + 1, only));
                stack.push(Held::Cell(cu, Cut { b: mv, ..cv }, depth + 1, only));
            }
        }
        out.unsettled = unanswered(&leaves, &out.feet);
        Ok(out)
    }
}

/// The centres of the floor cells Newton did not settle from whose patch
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
            along: [crate::Along::Free(0.0); 2],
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
